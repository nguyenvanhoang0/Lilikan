//! Chỉ dấu và độ phủ được tái tạo từ các thế hệ đã công bố.

use std::{
    fs::{self, File},
    io::{self, BufReader},
    path::{Path, PathBuf},
};

use rusqlite::{Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::foundation::n1_vault::{
    package::{
        BACKUP_PACKAGE, CodecRegistry, PackageManifest, PackageScope, StagingIo, open_package,
    },
    storage::{DbFile, Vault},
};

use super::BackupPolicy;

const PUBLICATION: &str = "publication.json";
const MANIFEST: &str = "manifest.json";
const CURRENT: &str = "current.json";
const TEMP_CURRENT: &str = ".tmp-current";
pub(super) const JOURNAL: &str = "journal.sqlite3";

#[derive(Clone, Copy)]
pub(super) struct Source {
    pub vault_id: Uuid,
    pub scope_id: Uuid,
    pub scope: PackageScope,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Generation {
    pub number: u64,
    pub id: Uuid,
}

impl Generation {
    fn from_name(name: &str) -> Option<Self> {
        let (number, id) = name.split_once('-')?;
        let generation = Self {
            number: number.parse().ok()?,
            id: Uuid::parse_str(id).ok()?,
        };
        (generation.number > 0 && generation.name() == name).then_some(generation)
    }

    pub fn name(self) -> String {
        format!("{}-{}", self.number, self.id)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Publication {
    pub generation: Generation,
    pub policy: BackupPolicy,
    pub published_utc_ms: i64,
    pub manifest_hash: String,
    pub shared_deps_stamp: Option<String>,
    pub journal_hash: Option<String>,
}

pub(super) struct Verified {
    pub path: PathBuf,
    pub info: Publication,
    pub manifest: PackageManifest,
}

impl Verified {
    pub fn label(&self) -> super::BackupGeneration {
        super::BackupGeneration {
            id: self.info.generation.id,
            directory: self.path.clone(),
            commit_seq: self.manifest.snapshot_commit_seq,
            journal_included: self.info.journal_hash.is_some(),
        }
    }
}

pub(super) fn write_metadata(
    io: StagingIo<'_>,
    stage: &Path,
    info: &Publication,
) -> Result<(), AppError> {
    write_json(io, &stage.join(PUBLICATION), info)
}

pub(super) fn manifest_hash(io: StagingIo<'_>, root: &Path) -> Result<String, AppError> {
    io.run(|| hash_file(&root.join(BACKUP_PACKAGE).join(MANIFEST)))
}

pub(super) fn hash_file(path: &Path) -> io::Result<String> {
    let mut digest = Sha256::new();
    io::copy(&mut BufReader::new(File::open(path)?), &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}

fn write_json<T: Serialize>(io: StagingIo<'_>, path: &Path, value: &T) -> Result<(), AppError> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    let mut file = io.create("backup.open_metadata", path)?;
    io.write("backup.write_metadata", &mut file, &bytes)?;
    io.sync("backup.sync_metadata", &file)
}

pub(super) fn read_generations(
    root: &Path,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
    cleanup: bool,
) -> Result<(Vec<Verified>, u64), AppError> {
    let entries = match root.read_dir() {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), 0)),
        Err(error) => return Err(error.into()),
    };
    let mut generations = Vec::new();
    let mut max_generation = 0;
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if cleanup && name == TEMP_CURRENT && entry.file_type()?.is_file() {
            io.run(|| fs::remove_file(entry.path()))?;
            continue;
        }
        if !entry.file_type()?.is_dir() {
            continue;
        }
        if cleanup
            && let Some(id) = name.strip_prefix(".tmp-")
            && Uuid::parse_str(id).is_ok_and(|id| id.to_string() == name[5..])
        {
            // Thư mục thuộc riêng đích đã khóa. Tiến trình trước không còn giữ lượt nào.
            io.run(|| fs::remove_dir_all(entry.path()))?;
            continue;
        }
        let Some(generation) = Generation::from_name(name) else {
            continue;
        };
        max_generation = max_generation.max(generation.number);
        if let Some(verified) = verify(entry.path(), generation, source, codecs, io)? {
            generations.push(verified);
        }
    }
    generations.sort_unstable_by_key(|item| (item.info.generation.number, item.info.generation.id));
    Ok((generations, max_generation))
}

fn verify(
    path: PathBuf,
    generation: Generation,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
) -> Result<Option<Verified>, AppError> {
    let Some(info) = read_json::<Publication>(io, &path.join(PUBLICATION))? else {
        return Ok(None);
    };
    if info.generation != generation {
        return Ok(None);
    }
    let opened = match open_package(&path.join(BACKUP_PACKAGE), codecs) {
        Ok(opened) => opened,
        Err(error) if error.code == "io.unreadable" => return Ok(None),
        Err(error) => return Err(error),
    };
    if opened.manifest.vault_id != Some(source.vault_id)
        || opened.manifest.scope != source.scope
        || manifest_hash(io, &path)? != info.manifest_hash
    {
        return Ok(None);
    }
    if let Some(hash) = &info.journal_hash {
        let journal = path.join(JOURNAL);
        if !matches!(fs::symlink_metadata(&journal), Ok(meta) if meta.file_type().is_file())
            || io.run(|| hash_file(&journal))? != *hash
        {
            return Ok(None);
        }
    }
    Ok(Some(Verified {
        path,
        info,
        manifest: opened.manifest,
    }))
}

fn read_json<T: serde::de::DeserializeOwned>(
    io: StagingIo<'_>,
    path: &Path,
) -> Result<Option<T>, AppError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.file_type().is_file() => return Ok(None),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    }
    let bytes = io.run(|| fs::read(path))?;
    Ok(serde_json::from_slice(&bytes).ok())
}

pub(super) fn update_pointer(
    root: &Path,
    io: StagingIo<'_>,
    generation: Generation,
) -> Result<(), AppError> {
    let current = root.join(CURRENT);
    if read_json::<Generation>(io, &current)? == Some(generation) {
        return Ok(());
    }
    let temporary = root.join(TEMP_CURRENT);
    write_json(io, &temporary, &generation)?;
    io.rename("backup.rename_pointer", &temporary, &current)?;
    sync_directory(io, root)?;
    if read_json::<Generation>(io, &current)? != Some(generation) {
        return Err(
            AppError::new("io.unreadable").with_detail("Backup pointer could not be verified")
        );
    }
    Ok(())
}

pub(super) fn reconcile(
    vault: &Vault,
    source: Source,
    generations: &[Verified],
) -> Result<(), AppError> {
    if generations.is_empty() {
        return Ok(());
    }
    vault.write(DbFile::Workspace, |tx| {
        for verified in generations {
            confirm(tx, source, verified)?;
        }
        Ok(())
    })
}

fn confirm(tx: &Transaction<'_>, source: Source, verified: &Verified) -> Result<(), AppError> {
    let info = &verified.info;
    let id = info.generation.id;
    let parameters = params![
        id.as_bytes(),
        source.scope_id.as_bytes(),
        source.vault_id.as_bytes(),
        verified.manifest.snapshot_commit_seq,
        info.shared_deps_stamp,
        info.manifest_hash,
        info.policy.code(),
        info.journal_hash.is_some(),
        info.published_utc_ms,
    ];
    if tx.execute(
        "INSERT INTO backup_publications (generation_id, scope_id, source_vault_id,
         snapshot_commit_seq, shared_deps_stamp, manifest_hash, policy_code, journal_included, published_utc_ms)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(generation_id) DO NOTHING",
        parameters,
    )? == 0
        && !tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM backup_publications
             WHERE generation_id=?1 AND scope_id=?2 AND source_vault_id=?3
               AND snapshot_commit_seq=?4 AND shared_deps_stamp IS ?5 AND manifest_hash=?6
               AND policy_code=?7 AND journal_included=?8 AND published_utc_ms=?9)",
            parameters,
            |row| row.get::<_, bool>(0),
        )?
    {
        return Err(AppError::new("db.integrity").with_detail("Conflicting backup generation"));
    }
    Ok(())
}

pub(super) fn prune(
    io: StagingIo<'_>,
    root: &Path,
    generations: &[Verified],
    retain: usize,
) -> Result<(), AppError> {
    let Some(newest) = generations.last() else {
        return Ok(());
    };
    if read_json::<Generation>(io, &root.join(CURRENT))? != Some(newest.info.generation) {
        return Err(
            AppError::new("io.unreadable").with_detail("Backup pointer changed before pruning")
        );
    }
    for stale in &generations[..generations.len().saturating_sub(retain)] {
        io.run(|| fs::remove_dir_all(&stale.path))?;
    }
    sync_directory(io, root)
}

pub(super) fn sync_tree(io: StagingIo<'_>, path: &Path) -> Result<(), AppError> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            sync_tree(io, &entry.path())?;
        }
    }
    sync_directory(io, path)
}

pub(super) fn sync_directory(io: StagingIo<'_>, path: &Path) -> Result<(), AppError> {
    // NTFS xác nhận đổi tên sau khi tệp đã flush. Unix còn đồng bộ mục thư mục.
    #[cfg(unix)]
    io.run(|| File::open(path)?.sync_all())?;
    #[cfg(not(unix))]
    let _ = (io, path);
    Ok(())
}
