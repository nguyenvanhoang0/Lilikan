//! Chỉ dấu và độ phủ được tái tạo từ các thế hệ đã công bố.

use std::{
    collections::BTreeSet,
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

use super::{BackupCoverage, BackupPolicy, BackupState, BackupStatus};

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

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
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

pub(super) fn metadata_bytes(info: &Publication) -> Result<u64, AppError> {
    Ok((encode_json(info)?.len() + encode_json(&info.generation)?.len()) as u64)
}

fn encode_json<T: Serialize>(value: &T) -> Result<Vec<u8>, AppError> {
    serde_json::to_vec(value)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

fn write_json<T: Serialize>(io: StagingIo<'_>, path: &Path, value: &T) -> Result<(), AppError> {
    let bytes = encode_json(value)?;
    let mut file = io.create("backup.open_metadata", path)?;
    io.write("backup.write_metadata", &mut file, &bytes)?;
    io.sync("backup.sync_metadata", &file)
}

#[derive(Default)]
pub(super) struct Inventory {
    pub verified: Vec<Verified>,
    pub managed: Vec<Generation>,
    pub max_number: u64,
}

impl Inventory {
    pub fn status(&self, source: Source, state: BackupState) -> BackupStatus {
        BackupStatus {
            state,
            generations: self.verified.iter().map(Verified::label).collect(),
            coverage: self.verified.last().map(|current| BackupCoverage {
                generation_id: current.info.generation.id,
                source_vault_id: source.vault_id,
                scope: source.scope,
                commit_seq: current.manifest.snapshot_commit_seq,
                shared_deps_stamp: current.info.shared_deps_stamp.clone(),
                policy_version: current.manifest.policy_version,
            }),
        }
    }
}

pub(super) fn read_generations(
    root: &Path,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
    cleanup: bool,
) -> Result<Inventory, AppError> {
    let entries = io.run(|| match root.read_dir() {
        Ok(entries) => Ok(Some(entries)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    })?;
    let mut inventory = Inventory::default();
    let Some(entries) = entries else {
        return Ok(inventory);
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let kind = io.run(|| entry.file_type())?;
        if cleanup && name == TEMP_CURRENT && kind.is_file() {
            io.run(|| fs::remove_file(entry.path()))?;
            continue;
        }
        if !kind.is_dir() {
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
        inventory.max_number = inventory.max_number.max(generation.number);
        inventory.managed.push(generation);
        if let Some(verified) = verify(entry.path(), generation, source, codecs, io)? {
            inventory.verified.push(verified);
        }
    }
    inventory
        .verified
        .sort_unstable_by_key(|item| item.info.generation);
    inventory.managed.sort_unstable();
    Ok(inventory)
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
    inventory: &mut Inventory,
    retain: usize,
) -> Result<(), AppError> {
    let Some(newest) = inventory.verified.last() else {
        return Ok(());
    };
    if read_json::<Generation>(io, &root.join(CURRENT))? != Some(newest.info.generation) {
        return Err(
            AppError::new("io.unreadable").with_detail("Backup pointer changed before pruning")
        );
    }
    // Gói hợp lệ mới nhất và bản tốt liền trước có ưu tiên. Gói hỏng
    // vẫn chiếm chỗ trong hạn mức, nhưng không thể đẩy bản tốt ra ngoài.
    let keep_verified = inventory
        .verified
        .iter()
        .rev()
        .take(retain)
        .map(|item| item.info.generation)
        .collect::<BTreeSet<_>>();
    let keep_other = inventory
        .managed
        .iter()
        .rev()
        .filter(|item| !keep_verified.contains(item))
        .take(retain - keep_verified.len())
        .copied()
        .collect::<BTreeSet<_>>();
    let keep = |generation: &Generation| {
        keep_verified.contains(generation) || keep_other.contains(generation)
    };
    for stale in inventory.managed.iter().filter(|item| !keep(item)) {
        io.run(|| fs::remove_dir_all(root.join(stale.name())))?;
    }
    inventory.managed.retain(keep);
    inventory
        .verified
        .retain(|item| keep(&item.info.generation));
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
