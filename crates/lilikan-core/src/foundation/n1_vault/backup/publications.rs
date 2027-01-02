//! Chỉ dấu và độ phủ được tái tạo từ các thế hệ đã công bố.

use std::{
    fs::{self, File},
    io::{self, BufReader, Read},
    path::{Path, PathBuf},
};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::{clock::Clock, error::AppError};
use crate::foundation::n1_vault::{
    package::{
        BACKUP_PACKAGE, CodecRegistry, PackageManifest, PackageScope, StagingIo, VerifiedPackage,
        check_reader_version, verify_backup_package,
    },
    storage::{DbFile, Vault},
};

use super::{
    BackupCoverage, BackupPolicy, BackupState, BackupStatus, GenerationJournal,
    discovery::{FoundGeneration, damaged},
    owner::Check,
    support,
};

mod coverage;
mod retention;
use coverage::TEMP_COVERAGE;
pub(super) use retention::ContentDay;

const PUBLICATION: &str = "publication.json";
pub(super) const MANIFEST: &str = "manifest.json";
const CURRENT: &str = "current.json";
const TEMP_CURRENT: &str = ".tmp-current";
pub(in crate::foundation::n1_vault) const JOURNAL: &str = "journal.sqlite3";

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
    pub(super) fn from_name(name: &str) -> Option<Self> {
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
    /// Giờ ghi cuối của nhật ký trong gói (P-G65). Gói cũ không có.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_through_utc_ms: Option<i64>,
    /// Dấu của nhật ký trong gói, để biết nhật ký có đổi khi truyện không đổi. Gói cũ không có.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_stamp: Option<String>,
    /// Gói tự động liền trước, cùng truyện, mà gói này thay chỗ vì nhật ký đã viết thêm. Ghi vào kê khai để
    /// lượt bị ngắt trước khi dọn vẫn dọn đúng gói đó, không đẩy gói cũ hơn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<Generation>,
    /// Số Truyện đang hoạt động trong ảnh chụp của gói Toàn Thư viện (P-E71). Gói cũ không có.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_count: Option<u32>,
    /// Ngày của bản, dùng khi dọn (P-G15). Gói Toàn Thư viện và gói cũ không có.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_day: Option<ContentDay>,
}

impl Publication {
    /// Nhật ký đúng như lúc công bố, khi tệp còn nguyên.
    pub fn intact_journal(&self) -> GenerationJournal {
        if self.journal_hash.is_none() {
            return GenerationJournal::NotIncluded;
        }
        GenerationJournal::Present {
            through_utc_ms: self.journal_through_utc_ms.unwrap_or(self.published_utc_ms),
        }
    }
}

/// Thế hệ trong một thư mục phạm vi, chỉ theo tên.
#[derive(Default)]
pub(super) struct GenerationFolders {
    pub complete: Vec<(Generation, PathBuf)>,
    /// Có vùng tạm của lượt sao lưu bị ngắt.
    pub partial: bool,
}

pub(super) enum Peeked {
    Readable(FoundGeneration),
    Unreadable(AppError),
}

pub(super) struct Verified {
    pub covered_seq: i64,
    pub trusted: bool,
    pub path: PathBuf,
    pub info: Publication,
    pub manifest: PackageManifest,
    /// Xét riêng: nhật ký hỏng thì truyện trong gói vẫn phục hồi được.
    pub journal: GenerationJournal,
}

impl Verified {
    pub fn label(&self) -> super::BackupGeneration {
        super::BackupGeneration {
            id: self.info.generation.id,
            directory: self.path.clone(),
            commit_seq: self.manifest.snapshot_commit_seq,
            published_utc_ms: self.info.published_utc_ms,
            journal: self.journal,
        }
    }
}

/// Công bố một thế hệ sau khi bên gọi đã kiểm gói và chép các tệp đi kèm.
/// Điểm kiểm hủy của P-A16 vẫn nằm giữa flush và đổi tên.
pub(super) fn publish_generation(
    io: StagingIo<'_>,
    stage: &Path,
    root: &Path,
    info: &Publication,
    before_rename: impl FnOnce() -> Result<(), AppError>,
) -> Result<PathBuf, AppError> {
    write_json(io, &stage.join(PUBLICATION), info)?;
    sync_tree(io, stage)?;
    before_rename()?;
    let path = root.join(info.generation.name());
    io.rename("backup.rename_generation", stage, &path)?;
    Ok(path)
}

/// Đặt gói đã đọc kiểm vào cây thư mục mới của A17, trước khi đổi tên cả cây ra đích.
/// Cây riêng của lượt dựng chưa có thế hệ. Chỉ dấu nằm trong cây, độ phủ do P-A16 quản lý.
pub(in crate::foundation::n1_vault) fn publish_rebuilt_library(
    vault: &Vault,
    destination: &Path,
    stage: &Path,
    job_id: Uuid,
    package: &VerifiedPackage,
    clock: &dyn Clock,
) -> Result<(), AppError> {
    let io = StagingIo(Some(clock));
    let base = support::destination(io, destination)?;
    let source = support::source(vault, PackageScope::Library)?;
    if package.manifest.vault_id != Some(source.vault_id) || package.manifest.scope != source.scope
    {
        return Err(AppError::new("io.unreadable").with_detail("Invalid rebuilt library identity"));
    }
    let root = support::root(io, &base, source)?;
    let generation = Generation {
        number: 1,
        id: job_id,
    };
    let info = Publication {
        generation,
        policy: BackupPolicy::FullLibrary,
        published_utc_ms: vault.utc_now_ms()?,
        manifest_hash: read_hash(io, &stage.join(BACKUP_PACKAGE).join(MANIFEST))?,
        shared_deps_stamp: None,
        journal_hash: None,
        journal_through_utc_ms: None,
        journal_stamp: None,
        replaces: None,
        story_count: Some(vault.read_transaction(DbFile::Workspace, support::active_story_count)?),
        content_day: None,
    };
    io.run(|| fs::create_dir_all(&root))?;
    publish_generation(io, stage, &root, &info, || Ok(()))?;
    sync_directory(io, &root)?;
    update_pointer(&root, io, generation)?;
    sync_tree(io, &base)
}

pub(super) fn hash_file(path: &Path) -> io::Result<String> {
    let mut digest = Sha256::new();
    io::copy(&mut BufReader::new(File::open(path)?), &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}

fn read_hash(io: StagingIo<'_>, path: &Path) -> Result<String, AppError> {
    let mut digest = Sha256::new();
    read_blocks(io, path, |block| digest.update(block))?;
    Ok(format!("{:x}", digest.finalize()))
}

fn read_blocks(
    io: StagingIo<'_>,
    path: &Path,
    mut consume: impl FnMut(&[u8]),
) -> Result<(), AppError> {
    let mut file = io.run(|| File::open(path))?;
    let mut buffer = [0; 8192];
    loop {
        let count = io.run(|| file.read(&mut buffer))?;
        if count == 0 {
            return Ok(());
        }
        consume(&buffer[..count]);
    }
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
    // Bản tốt liền trước có thể phục hồi, nhưng không thay cho bản mới nhất bị hỏng.
    pub fn current(&self) -> Option<&Verified> {
        self.verified
            .last()
            .filter(|v| Some(&v.info.generation) == self.managed.last())
    }

    /// Gói đã có gói sau thay chỗ, khi gói sau đó còn nguyên cả truyện lẫn nhật ký.
    fn replaced(&self) -> Vec<Generation> {
        self.verified
            .iter()
            .filter(|item| item.journal.is_intact())
            .filter_map(|item| {
                item.info
                    .replaces
                    .filter(|older| *older < item.info.generation)
            })
            .filter(|older| self.managed.contains(older))
            .collect()
    }

    pub fn status(&self, source: Source, state: BackupState) -> BackupStatus {
        BackupStatus {
            state,
            generations: self.verified.iter().map(Verified::label).collect(),
            coverage: self.verified.last().map(|current| BackupCoverage {
                generation_id: current.info.generation.id,
                source_vault_id: source.vault_id,
                scope: source.scope,
                commit_seq: current.covered_seq,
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
    before_verify: &mut dyn FnMut() -> Result<(), AppError>,
) -> Result<Inventory, AppError> {
    let mode = Scan::Recover { cleanup };
    scan(root, source, codecs, io, mode, before_verify)
}

pub(super) fn latest_full_library(
    root: &Path,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
) -> Result<Option<Verified>, AppError> {
    let inventory = read_generations(root, source, codecs, io, false, &mut || Ok(()))?;
    Ok(inventory
        .verified
        .into_iter()
        .rfind(|item| item.manifest.history_level == "full"))
}

/// Xét một thế hệ ở độ sâu `check`. Trả lỗi của chính gói đó, trống khi gói đạt (P-E90).
pub(super) fn check_generation(
    path: PathBuf,
    generation: Generation,
    source: Source,
    check: Check<'_>,
    io: StagingIo<'_>,
) -> Result<Option<AppError>, AppError> {
    Ok(match check {
        Check::Manifest => {
            match peek_manifest(&path, generation, source.vault_id, source.scope, io) {
                Ok(_) => None,
                Err(error) if error.code == "internal.bug" => return Err(error),
                Err(error) => Some(error),
            }
        }
        Check::Package(codecs) => match verify(path, generation, source, codecs, io) {
            Ok(Some(_)) => None,
            Ok(None) => Some(damaged("Backup generation is damaged")),
            Err(error) => Some(error),
        },
    })
}

/// Liệt kê thế hệ theo tên thư mục, không mở tệp nào.
pub(super) fn generation_folders(
    root: &Path,
    io: StagingIo<'_>,
) -> Result<GenerationFolders, AppError> {
    io.run(|| {
        let mut folders = GenerationFolders::default();
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if !entry.file_type()?.is_dir() {
                continue;
            }
            if let Some(generation) = Generation::from_name(name) {
                folders.complete.push((generation, entry.path()));
            } else if name.starts_with(".tmp-") {
                folders.partial = true;
            }
        }
        Ok(folders)
    })
}

/// Đọc `publication.json`, `manifest.json`, so mã băm của kê khai và của nhật ký; không đọc nội dung gói.
/// Lỗi của riêng một thế hệ là `Unreadable`, để thế hệ khác trong thư mục vẫn được xét.
pub(super) fn peek_generation(
    path: &Path,
    generation: Generation,
    vault_id: Uuid,
    scope: PackageScope,
    io: StagingIo<'_>,
) -> Result<Peeked, AppError> {
    match peek_manifest(path, generation, vault_id, scope, io) {
        Ok((info, manifest)) => Ok(Peeked::Readable(FoundGeneration {
            generation: super::BackupGeneration {
                id: generation.id,
                directory: path.to_path_buf(),
                commit_seq: manifest.snapshot_commit_seq,
                published_utc_ms: info.published_utc_ms,
                // Riêng tệp nhật ký không đọc được thì truyện vẫn chọn được để phục hồi.
                journal: journal_state(path, &info, io).unwrap_or(GenerationJournal::Damaged),
            },
            story_count: info.story_count,
            later: None,
        })),
        Err(error) if error.code == "internal.bug" => Err(error),
        Err(error) => Ok(Peeked::Unreadable(error)),
    }
}

/// Phần của `peek_generation` không mở tệp nhật ký, cho nơi chỉ cần số mốc.
pub(super) fn peek_manifest(
    path: &Path,
    generation: Generation,
    vault_id: Uuid,
    scope: PackageScope,
    io: StagingIo<'_>,
) -> Result<(Publication, PackageManifest), AppError> {
    let info = read_json::<Publication>(io, &path.join(PUBLICATION))?
        .ok_or_else(|| damaged("Backup publication is missing or invalid"))?;
    let manifest_path = path.join(BACKUP_PACKAGE).join(MANIFEST);
    if !managed_metadata(io, &manifest_path)?.is_some_and(|meta| meta.is_file()) {
        return Err(damaged("Backup manifest is missing"));
    }
    if info.generation != generation || read_hash(io, &manifest_path)? != info.manifest_hash {
        return Err(damaged("Backup manifest does not match its publication"));
    }
    let mut bytes = Vec::new();
    read_blocks(io, &manifest_path, |block| bytes.extend_from_slice(block))?;
    // Xét phiên bản trước hình dạng: gói của bản app mới hơn có thể không đọc được theo kiểu hiện tại.
    check_reader_version(&bytes)?;
    let manifest: PackageManifest = serde_json::from_slice(&bytes)
        .map_err(|error| damaged("Backup manifest is invalid").with_detail(error.to_string()))?;
    if manifest.vault_id != Some(vault_id) || manifest.scope != scope {
        return Err(damaged("Backup manifest belongs to another vault or scope"));
    }
    Ok((info, manifest))
}

/// So tệp nhật ký với kê khai của thế hệ.
fn journal_state(
    generation: &Path,
    info: &Publication,
    io: StagingIo<'_>,
) -> Result<GenerationJournal, AppError> {
    let Some(hash) = &info.journal_hash else {
        return Ok(info.intact_journal());
    };
    let path = generation.join(JOURNAL);
    Ok(match managed_metadata(io, &path)? {
        None => GenerationJournal::Missing,
        Some(metadata) if metadata.is_file() && read_hash(io, &path)? == *hash => {
            info.intact_journal()
        }
        Some(_) => GenerationJournal::Damaged,
    })
}

pub(super) fn uuid_directories(
    path: &Path,
    io: StagingIo<'_>,
) -> Result<Vec<(Uuid, PathBuf)>, AppError> {
    if !managed_metadata(io, path)?.is_some_and(|metadata| metadata.is_dir()) {
        return Ok(Vec::new());
    }
    io.run(|| {
        let mut directories = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(id) = name.to_str().and_then(|name| Uuid::parse_str(name).ok()) else {
                continue;
            };
            if name == id.to_string().as_str() && entry.file_type()?.is_dir() {
                directories.push((id, entry.path()));
            }
        }
        Ok(directories)
    })
}

// Đọc cùng chỉ dấu đã quan sát và chỉ nhận hàng độ phủ khớp gói đã xác thực.
pub(super) fn read_committed(
    vault: &Vault,
    root: &Path,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
) -> Result<Inventory, AppError> {
    if !directory_exists(io, root)? {
        return Ok(Inventory::default());
    }
    let Some(current) = read_json::<Generation>(io, &root.join(CURRENT))? else {
        return Ok(Inventory::default());
    };
    let mode = Scan::CommittedThrough(current);
    let mut inventory = scan(root, source, codecs, io, mode, &mut || Ok(()))?;
    if !inventory
        .verified
        .iter()
        .any(|item| item.info.generation == current)
    {
        return Ok(Inventory::default());
    }
    inventory.verified = vault.read(DbFile::Workspace, |conn| {
        let mut confirmed = Vec::new();
        for item in inventory.verified.drain(..) {
            if recorded(conn, source, &item)? {
                confirmed.push(item);
            }
        }
        Ok(confirmed)
    })?;
    if let Some(item) = inventory.verified.last_mut() {
        item.load_marker(vault, io, root)?;
    }
    Ok(inventory)
}

/// Phạm vi chưa có gói nào thì cả cây thư mục của nó còn thiếu, không chỉ thư mục cuối.
fn directory_exists(io: StagingIo<'_>, path: &Path) -> Result<bool, AppError> {
    io.run(|| match path.symlink_metadata() {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    })
}

#[derive(Clone, Copy)]
enum Scan {
    Recover { cleanup: bool },
    CommittedThrough(Generation),
}

fn scan(
    root: &Path,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
    mode: Scan,
    before_verify: &mut dyn FnMut() -> Result<(), AppError>,
) -> Result<Inventory, AppError> {
    let mut opened = io.run(|| match root.read_dir() {
        Ok(entries) => Ok(Some(entries)),
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && matches!(mode, Scan::Recover { .. }) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    })?;
    if opened.is_none() {
        return Ok(Inventory::default());
    }
    let entries = io.run(|| {
        let entries = match opened.take() {
            Some(entries) => entries,
            None => root.read_dir()?,
        };
        entries.collect::<io::Result<Vec<_>>>()
    })?;
    let mut inventory = Inventory::default();
    let mut temporary = Vec::new();
    let mut leftovers = Vec::new();
    for entry in entries {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if let Some(generation) = Generation::from_name(name) {
            if matches!(mode, Scan::CommittedThrough(current) if generation > current)
                || !io.run(|| entry.file_type())?.is_dir()
            {
                continue;
            }
            inventory.max_number = inventory.max_number.max(generation.number);
            inventory.managed.push(generation);
            before_verify()?;
            if let Some(verified) = verify(entry.path(), generation, source, codecs, io)? {
                inventory.verified.push(verified);
            }
        } else if matches!(mode, Scan::Recover { cleanup: true })
            && (name == TEMP_CURRENT
                || name == TEMP_COVERAGE
                || name.strip_prefix(".tmp-").is_some_and(|id| {
                    Uuid::parse_str(id).is_ok_and(|id| id.to_string() == name[5..])
                }))
        {
            temporary.push((entry.path(), io.run(|| entry.file_type())?));
        } else if matches!(mode, Scan::Recover { cleanup: true })
            && retention::is_leftover(name)
            && entry.file_type().is_ok_and(|kind| kind.is_dir())
        {
            leftovers.push(entry.path());
        }
    }
    // Đợi xác thực tất cả ứng viên trước khi dọn. Một lượt chưa đọc được
    // không làm mất dữ liệu, chỉ dấu hay độ phủ đã chốt trước đó.
    for (path, kind) in temporary {
        if kind.is_dir()
            && path
                .file_name()
                .is_some_and(|name| name != TEMP_CURRENT && name != TEMP_COVERAGE)
        {
            io.run(|| fs::remove_dir_all(&path))?;
        } else if kind.is_file()
            && path
                .file_name()
                .is_some_and(|name| name == TEMP_CURRENT || name == TEMP_COVERAGE)
        {
            io.run(|| fs::remove_file(&path))?;
        }
    }
    for path in leftovers {
        retention::discard(&path);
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
    let package = path.join(BACKUP_PACKAGE);
    if !managed_metadata(io, &package)?.is_some_and(|meta| meta.is_dir())
        || !managed_metadata(io, &package.join(MANIFEST))?.is_some_and(|meta| meta.is_file())
    {
        return Ok(None);
    }
    let Some(opened) = verify_backup_package(&package, codecs, io)? else {
        return Ok(None);
    };
    if opened.manifest.vault_id != Some(source.vault_id)
        || opened.manifest.scope != source.scope
        || read_hash(io, &package.join(MANIFEST))? != info.manifest_hash
    {
        return Ok(None);
    }
    let journal = journal_state(&path, &info, io)?;
    Ok(Some(Verified {
        journal,
        path,
        info,
        trusted: false,
        covered_seq: opened.manifest.snapshot_commit_seq,
        manifest: opened.manifest,
    }))
}

fn managed_metadata(io: StagingIo<'_>, path: &Path) -> Result<Option<fs::Metadata>, AppError> {
    io.run(|| match path.symlink_metadata() {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            // Xác nhận tên thực sự thiếu trong thư mục còn đọc được.
            let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
                return Err(error);
            };
            for entry in fs::read_dir(parent)? {
                if entry?.file_name() == name {
                    return Err(error);
                }
            }
            Ok(None)
        }
        Err(error) => Err(error),
    })
}

fn read_json<T: serde::de::DeserializeOwned>(
    io: StagingIo<'_>,
    path: &Path,
) -> Result<Option<T>, AppError> {
    if !managed_metadata(io, path)?.is_some_and(|metadata| metadata.is_file()) {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    read_blocks(io, path, |block| bytes.extend_from_slice(block))?;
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

pub(super) fn recorded_publication_time(
    vault: &Vault,
    source: Source,
    generation_id: Uuid,
) -> Result<i64, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        tx.query_row(
            "SELECT published_utc_ms FROM backup_publications
             WHERE generation_id=?1 AND scope_id=?2 AND source_vault_id=?3",
            params![
                generation_id.as_bytes(),
                source.scope_id.as_bytes(),
                source.vault_id.as_bytes(),
            ],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Missing backup publication"))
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
        && !recorded(tx, source, verified)?
    {
        return Err(AppError::new("db.integrity").with_detail("Conflicting backup generation"));
    }
    Ok(())
}

fn recorded(conn: &Connection, source: Source, verified: &Verified) -> Result<bool, AppError> {
    let info = &verified.info;
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM backup_publications
         WHERE generation_id=?1 AND scope_id=?2 AND source_vault_id=?3
           AND snapshot_commit_seq=?4 AND shared_deps_stamp IS ?5 AND manifest_hash=?6
           AND policy_code=?7 AND journal_included=?8 AND published_utc_ms=?9)",
        params![
            info.generation.id.as_bytes(),
            source.scope_id.as_bytes(),
            source.vault_id.as_bytes(),
            verified.manifest.snapshot_commit_seq,
            info.shared_deps_stamp,
            info.manifest_hash,
            info.policy.code(),
            info.journal_hash.is_some(),
            info.published_utc_ms,
        ],
        |row| row.get(0),
    )?)
}

/// Giờ công bố của thế hệ mà chỉ dấu đang trỏ tới, không đọc kiểm gói. Thiếu tệp nào thì coi như chưa có.
pub(super) fn current_publication_time(
    io: StagingIo<'_>,
    root: &Path,
) -> Result<Option<i64>, AppError> {
    Ok(current_publication(io, root)?.map(|(_, info)| info.published_utc_ms))
}

/// Thư mục và kê khai của thế hệ mà chỉ dấu đang trỏ tới, không đọc kiểm gói.
pub(super) fn current_publication(
    io: StagingIo<'_>,
    root: &Path,
) -> Result<Option<(PathBuf, Publication)>, AppError> {
    if !directory_exists(io, root)? {
        return Ok(None);
    }
    let Some(current) = read_json::<Generation>(io, &root.join(CURRENT))? else {
        return Ok(None);
    };
    let directory = root.join(current.name());
    if !directory_exists(io, &directory)? {
        return Ok(None);
    }
    let info = read_json::<Publication>(io, &directory.join(PUBLICATION))?;
    Ok(info
        .filter(|info| info.generation == current)
        .map(|info| (directory, info)))
}

/// Giờ công bố của thế hệ chứa gói. Gói chép rời khỏi thư mục thế hệ thì không có.
pub(in crate::foundation::n1_vault) fn published_with(
    package: &Path,
    io: StagingIo<'_>,
) -> Result<Option<i64>, AppError> {
    let Some(generation) = package.parent() else {
        return Ok(None);
    };
    Ok(read_json::<Publication>(io, &generation.join(PUBLICATION))?
        .map(|info| info.published_utc_ms))
}

/// Nhật ký viết đi kèm gói, đọc từ thư mục thế hệ chứa gói (P-G65).
pub(in crate::foundation::n1_vault) enum BackupJournal {
    NotIncluded,
    Missing,
    /// Không còn căn cứ để tin tệp nhật ký: kê khai của thế hệ hỏng hoặc thuộc gói khác.
    Damaged,
    /// Chưa đọc được nơi lưu, nên chưa biết nhật ký còn tốt hay không.
    Unreadable,
    Present {
        path: PathBuf,
        sha256: String,
    },
}

/// Không trả lỗi: nhật ký không đọc được thì truyện vẫn phục hồi.
pub(in crate::foundation::n1_vault) fn backup_journal(
    package: &Path,
    manifest_sha256: [u8; 32],
    io: StagingIo<'_>,
) -> BackupJournal {
    let Some(generation) = package.parent() else {
        return BackupJournal::NotIncluded;
    };
    let publication = generation.join(PUBLICATION);
    let path = generation.join(JOURNAL);
    let info = match read_json::<Publication>(io, &publication) {
        Ok(Some(info)) => info,
        // Gói chép rời không có kê khai của thế hệ, nên không có nhật ký đi kèm.
        Ok(None) if matches!(managed_metadata(io, &publication), Ok(None)) => {
            return BackupJournal::NotIncluded;
        }
        Ok(None) => return BackupJournal::Damaged,
        Err(_) => return BackupJournal::Unreadable,
    };
    let Some(sha256) = info.journal_hash else {
        return BackupJournal::NotIncluded;
    };
    let manifest: String = manifest_sha256
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if info.manifest_hash != manifest {
        return BackupJournal::Damaged;
    }
    match managed_metadata(io, &path) {
        Ok(None) => BackupJournal::Missing,
        Ok(Some(metadata)) if metadata.is_file() => BackupJournal::Present { path, sha256 },
        Ok(Some(_)) => BackupJournal::Damaged,
        Err(_) => BackupJournal::Unreadable,
    }
}

/// Các thế hệ vượt hạn mức. Gói Toàn Thư viện đếm riêng phần tự động và phần tác giả tự tạo, để gói tự
/// động không đẩy gói tạo tay ra. Phạm vi khác dùng chung một hạn mức và giữ bản cuối của từng ngày.
pub(super) fn stale(
    io: StagingIo<'_>,
    root: &Path,
    source: Source,
    inventory: &Inventory,
) -> Result<Vec<Generation>, AppError> {
    let limits = support::limits()?;
    if source.scope != PackageScope::Library {
        return Ok(retention::beyond_daily(inventory, limits.retain));
    }
    let mut stale = inventory.replaced();
    let mut automatic = Vec::new();
    let mut manual = Vec::new();
    for &generation in &inventory.managed {
        if stale.contains(&generation) {
            continue;
        }
        let verified = inventory
            .verified
            .iter()
            .find(|item| item.info.generation == generation);
        let policy = match verified {
            Some(item) => Some(item.info.policy),
            None => read_json::<Publication>(io, &root.join(generation.name()).join(PUBLICATION))?
                .map(|info| info.policy),
        };
        // Gói hỏng không đọc được chính sách tính vào phần tự động.
        if policy.is_none_or(BackupPolicy::automatic) {
            automatic.push(generation);
        } else {
            manual.push(generation);
        }
    }
    stale.extend(beyond(
        inventory,
        &automatic,
        limits.retain_automatic_library,
    ));
    stale.extend(beyond(inventory, &manual, limits.retain));
    Ok(stale)
}

/// Phần của `group` nằm ngoài `retain` chỗ. Giữ theo thứ tự: gói mới nhất có truyện đọc được, gói lành,
/// gói chỉ hỏng nhật ký, gói hỏng. Gói hỏng vẫn chiếm chỗ trong hạn mức, nhưng không đẩy gói lành ra ngoài.
fn beyond(inventory: &Inventory, group: &[Generation], retain: usize) -> Vec<Generation> {
    let rank = |generation: &Generation| {
        let verified = inventory
            .verified
            .iter()
            .rposition(|item| item.info.generation == *generation);
        match verified {
            Some(index) if index + 1 == inventory.verified.len() => 0,
            Some(index) if inventory.verified[index].journal.is_intact() => 1,
            Some(_) => 2,
            None => 3,
        }
    };
    let mut kept_first: Vec<_> = group.iter().rev().copied().collect();
    kept_first.sort_by_key(rank);
    kept_first.split_off(retain.min(kept_first.len()))
}

/// Dọn sau khi chỉ dấu mới đã đọc kiểm. Bản đang bị giữ thì để lại cho lượt sau và không trả lỗi, vì bản
/// mới đã công bố. Chỉ trả lỗi khi chỉ dấu không còn trỏ vào bản mới nhất.
pub(super) fn prune(
    io: StagingIo<'_>,
    root: &Path,
    inventory: &mut Inventory,
    stale: &[Generation],
) -> Result<(), AppError> {
    let Some(newest) = inventory.verified.last() else {
        return Ok(());
    };
    if read_json::<Generation>(io, &root.join(CURRENT))? != Some(newest.info.generation) {
        return Err(
            AppError::new("io.unreadable").with_detail("Backup pointer changed before pruning")
        );
    }
    let mut pruned = Vec::new();
    for &generation in stale {
        let leftover = root.join(retention::leftover_name(generation));
        // Đổi tên trước, để thư mục xóa dở không bị đếm là gói hỏng.
        if io
            .rename(
                "backup.rename_pruned",
                &root.join(generation.name()),
                &leftover,
            )
            .is_ok()
        {
            retention::discard(&leftover);
            pruned.push(generation);
        }
    }
    inventory.managed.retain(|item| !pruned.contains(item));
    inventory
        .verified
        .retain(|item| !pruned.contains(&item.info.generation));
    // Mất điện trước khi thư mục kịp đồng bộ thì bản cũ hiện lại và được dọn ở lượt sau.
    let _ = sync_directory(io, root);
    Ok(())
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

pub(in crate::foundation::n1_vault) fn sync_directory(
    io: StagingIo<'_>,
    path: &Path,
) -> Result<(), AppError> {
    // NTFS xác nhận đổi tên sau khi tệp đã flush. Unix còn đồng bộ mục thư mục.
    #[cfg(unix)]
    io.run(|| File::open(path)?.sync_all())?;
    #[cfg(not(unix))]
    let _ = (io, path);
    Ok(())
}
