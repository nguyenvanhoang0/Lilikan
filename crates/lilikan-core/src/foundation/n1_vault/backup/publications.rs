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
    UnreadableGeneration, UnreadableReason,
    discovery::{FoundGeneration, damaged},
    owner::Check,
    support,
};

mod checks;
mod coverage;
mod retention;
pub(super) use checks::{CHECKS, CheckRecord, recorded_checks};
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
    /// Đã đọc kiểm đủ nội dung: ở lượt này, hoặc ở lượt sao lưu gần nhất khi chỉ đọc kê khai.
    pub checked: bool,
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
            checked: self.checked,
        }
    }
}

/// Bản có thư mục mà không dùng được, kể cả để so trùng.
pub(super) struct Rejected {
    pub generation: Generation,
    pub published_utc_ms: Option<i64>,
    pub policy: Option<BackupPolicy>,
    pub reason: UnreadableReason,
}

impl Rejected {
    fn new(generation: Generation, reason: UnreadableReason, info: Option<&Publication>) -> Self {
        Self {
            generation,
            published_utc_ms: info.map(|info| info.published_utc_ms),
            policy: info.map(|info| info.policy),
            reason,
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
    let mut file = io.open("backup.read_file", path)?;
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
    /// Xếp theo thế hệ, mới nhất ở cuối.
    pub verified: Vec<Verified>,
    pub rejected: Vec<Rejected>,
    /// Tính cả bản không dùng được, để số thế hệ không bao giờ trùng.
    pub max_number: u64,
}

impl Inventory {
    // Bản tốt liền trước có thể phục hồi, nhưng không thay cho bản mới nhất bị hỏng.
    pub fn current(&self) -> Option<&Verified> {
        self.verified.last().filter(|newest| {
            self.rejected
                .iter()
                .all(|item| item.generation < newest.info.generation)
        })
    }

    /// Các bản chiếm chỗ trong hạn mức, cũ trước. Bản không đọc được đứng ngoài, nên không bao giờ bị dọn.
    fn countable(&self) -> Vec<Generation> {
        let invalid = self
            .rejected
            .iter()
            .filter(|item| item.reason == UnreadableReason::Invalid)
            .map(|item| item.generation);
        let mut countable: Vec<_> = self
            .verified
            .iter()
            .map(|item| item.info.generation)
            .chain(invalid)
            .collect();
        countable.sort_unstable();
        countable
    }

    /// Gói đã có gói sau thay chỗ, khi gói sau đó còn nguyên cả truyện lẫn nhật ký.
    fn replaced(&self, countable: &[Generation]) -> Vec<Generation> {
        self.verified
            .iter()
            .filter(|item| item.journal.is_intact())
            .filter_map(|item| {
                item.info
                    .replaces
                    .filter(|older| *older < item.info.generation)
            })
            .filter(|older| countable.contains(older))
            .collect()
    }

    /// Giờ công bố và chính sách chỉ để báo và để xếp nhóm khi dọn, nên đọc được thì lấy.
    fn reject(
        &mut self,
        generation: Generation,
        reason: UnreadableReason,
        path: &Path,
        io: StagingIo<'_>,
    ) {
        let info = read_json::<Publication>(io, &path.join(PUBLICATION))
            .ok()
            .flatten()
            .filter(|info| info.generation == generation);
        self.rejected
            .push(Rejected::new(generation, reason, info.as_ref()));
    }

    pub fn status(&self, source: Source, state: BackupState) -> BackupStatus {
        BackupStatus {
            state,
            generations: self.verified.iter().map(Verified::label).collect(),
            unreadable: self
                .rejected
                .iter()
                .map(|item| UnreadableGeneration {
                    number: item.generation.number,
                    published_utc_ms: item.published_utc_ms,
                    reason: item.reason,
                })
                .collect(),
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

pub(super) fn latest_full_library(
    root: &Path,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
) -> Result<Option<Verified>, AppError> {
    let inventory = scan(root, source, codecs, io, false, &mut || Ok(()))?;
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
                Err(fault) => Some(fault.into_error()?),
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
                checked: false,
            },
            story_count: info.story_count,
            later: None,
        })),
        Err(fault) => Ok(Peeked::Unreadable(fault.into_error()?)),
    }
}

/// Vì sao không đọc được kê khai của một bản.
pub(super) enum PeekFault {
    /// Đọc được mà nội dung sai.
    Invalid(AppError),
    /// Chưa đọc được nên chưa biết bản đó còn tốt hay không.
    Failed(AppError),
}

impl PeekFault {
    /// Lỗi của chính bản đó; lỗi lập trình thì trả ngoài.
    fn into_error(self) -> Result<AppError, AppError> {
        match self {
            Self::Invalid(error) | Self::Failed(error) if error.code == "internal.bug" => {
                Err(error)
            }
            Self::Invalid(error) | Self::Failed(error) => Ok(error),
        }
    }
}

impl From<AppError> for PeekFault {
    fn from(error: AppError) -> Self {
        Self::Failed(error)
    }
}

/// Phần của `peek_generation` không mở tệp nhật ký, cho nơi chỉ cần số mốc.
pub(super) fn peek_manifest(
    path: &Path,
    generation: Generation,
    vault_id: Uuid,
    scope: PackageScope,
    io: StagingIo<'_>,
) -> Result<(Publication, PackageManifest), PeekFault> {
    let invalid = |detail: &str| PeekFault::Invalid(damaged(detail));
    let info = read_json::<Publication>(io, &path.join(PUBLICATION))?
        .ok_or_else(|| invalid("Backup publication is missing or invalid"))?;
    let manifest_path = path.join(BACKUP_PACKAGE).join(MANIFEST);
    if !managed_metadata(io, &manifest_path)?.is_some_and(|meta| meta.is_file()) {
        return Err(invalid("Backup manifest is missing"));
    }
    let mut bytes = Vec::new();
    read_blocks(io, &manifest_path, |block| bytes.extend_from_slice(block))?;
    if info.generation != generation
        || format!("{:x}", Sha256::digest(&bytes)) != info.manifest_hash
    {
        return Err(invalid("Backup manifest does not match its publication"));
    }
    // Xét phiên bản trước hình dạng: gói của bản app mới hơn có thể không đọc được theo kiểu hiện tại.
    check_reader_version(&bytes).map_err(PeekFault::Invalid)?;
    let manifest: PackageManifest = serde_json::from_slice(&bytes)
        .map_err(|error| PeekFault::Invalid(damaged(&error.to_string())))?;
    if manifest.vault_id != Some(vault_id) || manifest.scope != scope {
        return Err(invalid("Backup manifest belongs to another vault or scope"));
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

/// Danh sách của phạm vi, chỉ từ kê khai và kết quả kiểm của lượt sao lưu gần nhất. Không mở nội dung gói hay
/// nhật ký, không ghi, không dọn. `running`: lượt đang chạy chưa chốt xong, nên chỉ lấy bản đã chốt.
pub(super) fn list_generations(
    vault: &Vault,
    root: &Path,
    source: Source,
    io: StagingIo<'_>,
    running: bool,
) -> Result<Inventory, AppError> {
    let mut inventory = Inventory::default();
    if !directory_exists(io, root)? {
        return Ok(inventory);
    }
    let newest = if running {
        let Some(current) = read_json::<Generation>(io, &root.join(CURRENT))? else {
            return Ok(inventory);
        };
        Some(current)
    } else {
        None
    };
    let checks = recorded_checks(vault, source, root)?;
    let mut complete = generation_folders(root, io)?.complete;
    complete.retain(|(generation, _)| newest.is_none_or(|newest| *generation <= newest));
    complete.sort_unstable_by_key(|(generation, _)| *generation);
    for (generation, path) in complete {
        inventory.max_number = inventory.max_number.max(generation.number);
        let check = checks.iter().find(|check| check.generation == generation);
        let peeked = peek_manifest(&path, generation, source.vault_id, source.scope, io);
        let (info, manifest) = match peeked {
            Ok(read) => read,
            Err(fault) => {
                let reason = match &fault {
                    PeekFault::Invalid(_) => UnreadableReason::Invalid,
                    PeekFault::Failed(_) => UnreadableReason::ReadFailed,
                };
                fault.into_error()?;
                if reason == UnreadableReason::ReadFailed {
                    still_listed(io, root)?;
                }
                inventory.reject(generation, reason, &path, io);
                continue;
            }
        };
        if let Some(reason) = check.and_then(|check| check.result.problem()) {
            let rejected = Rejected::new(generation, reason, Some(&info));
            inventory.rejected.push(rejected);
            continue;
        }
        let damaged = check.is_some_and(|check| check.journal_damaged);
        inventory.verified.push(Verified {
            covered_seq: manifest.snapshot_commit_seq,
            trusted: false,
            checked: check.is_some(),
            journal: listed_journal(&path, &info, damaged, io),
            path,
            info,
            manifest,
        });
    }
    if running {
        inventory.verified = vault.read(DbFile::Workspace, |conn| {
            let mut confirmed = Vec::new();
            for item in inventory.verified.drain(..) {
                if recorded(conn, source, &item)? {
                    confirmed.push(item);
                }
            }
            Ok(confirmed)
        })?;
    }
    if let Some(newest) = inventory.verified.last_mut() {
        newest.load_marker(vault, io, root)?;
    }
    Ok(inventory)
}

/// Nhật ký của bản theo lần kiểm gần nhất; lúc này chỉ xem tệp còn hay mất, vì tệp có thể hàng chục MB.
fn listed_journal(
    generation: &Path,
    info: &Publication,
    damaged: bool,
    io: StagingIo<'_>,
) -> GenerationJournal {
    if info.journal_hash.is_none() {
        return info.intact_journal();
    }
    match managed_metadata(io, &generation.join(JOURNAL)) {
        Ok(None) => GenerationJournal::Missing,
        Ok(Some(metadata)) if metadata.is_file() && !damaged => info.intact_journal(),
        _ => GenerationJournal::Damaged,
    }
}

/// Sau một lỗi đọc ở bản cũ: thư mục của phạm vi còn liệt kê được thì chỉ bản đó có vấn đề, không thì trả lỗi
/// của nơi lưu. Không suy từ mã lỗi, vì ổ hỏng một chỗ và ổ vừa rút có thể cho cùng một mã.
fn still_listed(io: StagingIo<'_>, root: &Path) -> Result<(), AppError> {
    io.run(|| fs::read_dir(root)?.try_for_each(|entry| entry.map(drop)))
}

/// Phạm vi chưa có gói nào thì cả cây thư mục của nó còn thiếu, không chỉ thư mục cuối.
fn directory_exists(io: StagingIo<'_>, path: &Path) -> Result<bool, AppError> {
    io.run(|| match path.symlink_metadata() {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    })
}

/// Đọc kiểm đủ mọi bản của phạm vi, cũ trước. Một bản không đọc được không dừng lượt; nơi lưu hỏng thì dừng.
/// `cleanup`: xóa vùng tạm của lượt bị ngắt sau khi đã kiểm hết.
pub(super) fn scan(
    root: &Path,
    source: Source,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
    cleanup: bool,
    before_verify: &mut dyn FnMut() -> Result<(), AppError>,
) -> Result<Inventory, AppError> {
    let mut opened = io.run(|| match root.read_dir() {
        Ok(entries) => Ok(Some(entries)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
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
    let mut generations = Vec::new();
    let mut temporary = Vec::new();
    let mut leftovers = Vec::new();
    for entry in entries {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if let Some(generation) = Generation::from_name(name) {
            if io.run(|| entry.file_type())?.is_dir() {
                generations.push((generation, entry.path()));
            }
        } else if cleanup
            && (name == TEMP_CURRENT
                || name == TEMP_COVERAGE
                || name.strip_prefix(".tmp-").is_some_and(|id| {
                    Uuid::parse_str(id).is_ok_and(|id| id.to_string() == name[5..])
                }))
        {
            temporary.push((entry.path(), io.run(|| entry.file_type())?));
        } else if cleanup
            && retention::is_leftover(name)
            && entry.file_type().is_ok_and(|kind| kind.is_dir())
        {
            leftovers.push(entry.path());
        }
    }
    generations.sort_unstable_by_key(|(generation, _)| *generation);
    for (generation, path) in generations {
        inventory.max_number = inventory.max_number.max(generation.number);
        before_verify()?;
        match verify(path.clone(), generation, source, codecs, io) {
            Ok(Some(verified)) => inventory.verified.push(verified),
            Ok(None) => inventory.reject(generation, UnreadableReason::Invalid, &path, io),
            Err(error) if error.code == "internal.bug" => return Err(error),
            Err(_) => {
                still_listed(io, root)?;
                inventory.reject(generation, UnreadableReason::ReadFailed, &path, io);
            }
        }
    }
    // Đợi xét hết các bản trước khi dọn: nơi lưu mất giữa chừng thì chưa xóa gì.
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
    // Nơi lưu vừa mất thì nhật ký cũng không đọc được; lúc đó là lỗi của nơi lưu, không phải nhật ký hỏng.
    let journal = match journal_state(&path, &info, io) {
        Err(error) if error.code == "internal.bug" => return Err(error),
        Err(_) => {
            still_listed(io, path.parent().unwrap_or(&path))?;
            GenerationJournal::Damaged
        }
        Ok(journal) => journal,
    };
    Ok(Some(Verified {
        journal,
        path,
        info,
        trusted: false,
        checked: true,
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
    let info = match read_json::<Publication>(io, &directory.join(PUBLICATION)) {
        Ok(info) => info,
        // Bản mới nhất không đọc được thì không tính là đã có bản (P-G59).
        Err(_) => {
            still_listed(io, root)?;
            None
        }
    };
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
pub(super) fn stale(source: Source, inventory: &Inventory) -> Result<Vec<Generation>, AppError> {
    let limits = support::limits()?;
    let countable = inventory.countable();
    if source.scope != PackageScope::Library {
        return Ok(retention::beyond_daily(
            inventory,
            &countable,
            limits.retain,
        ));
    }
    let mut stale = inventory.replaced(&countable);
    let mut automatic = Vec::new();
    let mut manual = Vec::new();
    for generation in countable {
        if stale.contains(&generation) {
            continue;
        }
        let verified = inventory
            .verified
            .iter()
            .map(|item| (item.info.generation, Some(item.info.policy)));
        let rejected = inventory
            .rejected
            .iter()
            .map(|item| (item.generation, item.policy));
        let policy = verified
            .chain(rejected)
            .find(|(item, _)| *item == generation)
            .and_then(|(_, policy)| policy);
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
    inventory
        .rejected
        .retain(|item| !pruned.contains(&item.generation));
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
