//! N1 · Điều phối sao lưu cuối phiên, tạo bù và công bố thế hệ (17 §7.3).

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, PoisonError, Weak, atomic::AtomicBool},
};

use rusqlite::{Connection, Transaction};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::common::{
    clock::Clock,
    error::{AppError, FieldError},
};
use crate::foundation::n1_vault::{
    package::{BACKUP_PACKAGE, CodecRegistry, PackageManifest, PackageScope, Phase, StagingIo},
    storage::{DbFile, Vault, workspace_commit_seq},
};

pub(super) use discovery::newest_packages;
pub use discovery::{
    FoundBackup, FoundGeneration, FoundLibrary, discover_backup, discover_backup_of,
    package_directory,
};
pub use later::{LaterWriting, later_writing, newer_packages};
pub(in crate::foundation::n1_vault) use later::{destination_of, highest_commit_seq};
pub(super) use owner::holds_only_other_vaults;
use owner::{Check, FolderOwner, folder_owner};
pub(super) use publications::publish_rebuilt_library;
pub(in crate::foundation::n1_vault) use publications::{
    BackupJournal, JOURNAL, backup_journal, published_with, sync_directory,
};
use publications::{CheckRecord, Inventory, Source, Verified};
use queue::{Queue, lock};
pub use support::check_location;

mod candidates;
mod discovery;
mod later;
mod library;
mod owner;
mod publications;
mod queue;
mod readable;
mod runner;
mod support;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(in crate::foundation::n1_vault) fn hash_for_test(path: &Path) -> String {
    publications::hash_file(path).unwrap()
}

/// Chính sách đã chốt của một lượt sao lưu.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupPolicy {
    SessionEnd,
    CatchUp,
    Manual,
    FullLibrary,
}

impl BackupPolicy {
    fn code(self) -> &'static str {
        match self {
            Self::SessionEnd => "session_end",
            Self::CatchUp => "catch_up",
            Self::Manual => "manual",
            Self::FullLibrary => "full_library",
        }
    }

    fn automatic(self) -> bool {
        matches!(self, Self::SessionEnd | Self::CatchUp)
    }
}

/// Đọc dấu phụ thuộc tại giao dịch chứa dữ liệu cần chụp (17 §7.3).
pub type DependencyStamp<'a> =
    dyn Fn(&Transaction<'_>) -> Result<Option<String>, AppError> + Sync + 'a;

/// Điều N1 cần biết về một tệp nhật ký (P-G65).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JournalMark {
    /// Giờ của lượt ghi cuối, trống khi nhật ký chưa có gì.
    pub through_utc_ms: Option<i64>,
    /// Đổi khi và chỉ khi có điều đáng sao lưu đã đổi.
    pub stamp: String,
}

/// Đọc dấu của nhật ký, trên chính ảnh chụp của gói hoặc trên nhật ký đang dùng. Nhật ký có bảng của N6 lẫn
/// M8 nên bên gọi ghép; N1 không biết Hành trình viết.
pub type JournalMarkReader<'a> = dyn Fn(&Connection) -> Result<JournalMark, AppError> + Sync + 'a;

/// Nguồn, đích và phiên bản chính sách dùng cho cả kiểm độ phủ lẫn công bố.
pub struct BackupRequest<'a> {
    /// Thư mục bộ tệp cục bộ do tác giả chọn.
    pub destination: &'a Path,
    /// Truyện, mục cấp Thư viện hoặc toàn kho.
    pub scope: PackageScope,
    /// Dùng lại thế hệ đã phủ đủ khi chạy tự động.
    pub policy: BackupPolicy,
    /// Phiên bản quy tắc chọn nội dung gói.
    pub policy_version: u32,
    /// Phiên bản cấu hình mà bên gọi đã áp.
    pub config_version: u32,
    /// Độ lệch múi giờ của máy lúc chụp, tính bằng phút. Lõi không tự đọc múi giờ.
    pub tz_offset_min: i32,
    /// Đích có phụ thuộc dùng chung truyền bộ đọc; đích độc lập có thể để trống.
    pub shared_dependencies: Option<&'a DependencyStamp<'a>>,
    /// Trống thì gói không ghi giờ và dấu của nhật ký: bên đọc dùng giờ công bố, và nhật ký đổi không làm
    /// gói hết phủ.
    pub journal_mark: Option<&'a JournalMarkReader<'a>>,
}

/// Tình trạng tệp nhật ký trong thư mục thế hệ lúc đọc. Nhật ký hỏng không làm hỏng gói truyện (P-G65).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum GenerationJournal {
    NotIncluded,
    /// `through_utc_ms` là giờ ghi cuối của nhật ký; gói cũ không ghi thì là giờ công bố.
    Present {
        through_utc_ms: i64,
    },
    /// Kê khai có nhật ký nhưng tệp không còn.
    Missing,
    /// Sai băm.
    Damaged,
}

impl GenerationJournal {
    /// Đủ như lúc tạo gói, nên gói còn phủ được nhật ký.
    fn is_intact(self) -> bool {
        matches!(self, Self::NotIncluded | Self::Present { .. })
    }
}

/// Bốn trạng thái theo danh mục `backup_state`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupState {
    UpToDate,
    Pending,
    Running,
    Failed,
}

/// Một thế hệ đọc được kê khai, dùng đúng mốc trong manifest để báo độ phủ.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BackupGeneration {
    /// ID thế hệ, giữ nguyên khi hòa giải hoặc gửi lại việc.
    pub id: Uuid,
    /// Thư mục đã công bố chứa gói và nhật ký riêng nếu bật.
    pub directory: PathBuf,
    /// Mốc duy nhất của giao dịch chụp Workspace.
    pub commit_seq: i64,
    /// Giờ công bố đã ghi bền, tính bằng mili giây UTC.
    pub published_utc_ms: i64,
    /// Ảnh chụp SQLite của nhật ký đi kèm, theo tệp đang có trong thư mục.
    pub journal: GenerationJournal,
    /// Đã có lượt đọc kiểm đủ nội dung. Chỉ đọc kê khai thì chưa (P-G59). Không ghi vào biên nhận: biên nhận
    /// chỉ có ở bản vừa kiểm.
    #[serde(skip_serializing, default = "checked_by_its_job")]
    pub checked: bool,
}

fn checked_by_its_job() -> bool {
    true
}

impl BackupGeneration {
    /// Thư mục con có manifest, dùng với bộ đọc P-A15.
    pub fn package_directory(&self) -> PathBuf {
        self.directory.join(BACKUP_PACKAGE)
    }
}

/// Độ phủ lấy cùng thế hệ hợp lệ hiện hành và dùng để hiển thị khi lượt mới đang chạy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackupCoverage {
    pub generation_id: Uuid,
    pub source_vault_id: Uuid,
    pub scope: PackageScope,
    /// Mốc đã so trùng có thể mới hơn mốc chụp bất biến của thế hệ.
    pub commit_seq: i64,
    pub shared_deps_stamp: Option<String>,
    pub policy_version: u32,
}

/// Vì sao một bản không dùng được.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnreadableReason {
    /// Chưa đọc được tệp của bản đó, nên chưa biết nó còn tốt hay không. Không bao giờ dọn.
    ReadFailed,
    /// Đọc được mà nội dung sai.
    Invalid,
}

/// Bản có thư mục ở nơi lưu mà không dùng được, theo kê khai hoặc theo lần kiểm gần nhất (P-G59).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnreadableGeneration {
    /// Số thế hệ, lấy từ tên thư mục nên luôn có.
    pub number: u64,
    /// Trống khi cả kê khai của bản cũng không đọc được.
    pub published_utc_ms: Option<i64>,
    pub reason: UnreadableReason,
}

/// Các thế hệ dùng được theo thứ tự công bố. Phần tử cuối là thế hệ hiện hành.
#[derive(Clone, Debug)]
pub struct BackupStatus {
    pub state: BackupState,
    pub generations: Vec<BackupGeneration>,
    pub unreadable: Vec<UnreadableGeneration>,
    pub coverage: Option<BackupCoverage>,
}

/// Kết quả một lượt, để bên gọi biết có gì mới mà báo giao diện.
#[derive(Debug)]
pub struct BackupOutcome {
    pub generation: BackupGeneration,
    /// Có bản mới, không phải dùng lại bản cũ.
    pub created: bool,
    /// Các bản hỏng, không đọc được hay hỏng nhật ký khác với lượt trước.
    pub problems_changed: bool,
}

/// Bộ điều phối của kho. Giữ đối tượng này cùng `Vault` trong suốt lần mở.
pub struct Backup<'a> {
    vault: &'a Vault,
    clock: &'a dyn Clock,
    queue: Arc<Queue>,
}

impl<'a> Backup<'a> {
    /// Dùng chung hàng đợi với các handle trỏ đến cùng kho đã chuẩn hóa.
    pub fn new(vault: &'a Vault, clock: &'a dyn Clock) -> Self {
        static QUEUES: LazyLock<Mutex<BTreeMap<PathBuf, Weak<Queue>>>> =
            LazyLock::new(Mutex::default);
        let mut queues = lock(&QUEUES);
        queues.retain(|_, entry| entry.strong_count() != 0);
        let entry = queues.entry(vault.directory().to_path_buf()).or_default();
        let queue = entry.upgrade().unwrap_or_else(|| {
            let queue = Arc::new(Queue::default());
            *entry = Arc::downgrade(&queue);
            queue
        });
        Self {
            vault,
            clock,
            queue,
        }
    }

    /// Trạng thái và danh sách của phạm vi, chỉ từ kê khai và kết quả kiểm của lượt sao lưu gần nhất (P-G59).
    /// Không ghi, không dọn, không đổi chỉ dấu: việc đó của lượt sao lưu, sau khi đã kiểm đủ.
    /// Một lượt chụp đang chạy, của phạm vi này hay phạm vi khác, thì đọc kết quả đã chốt và không chờ lượt đó.
    pub fn status(&self, req: &BackupRequest<'_>) -> Result<BackupStatus, AppError> {
        let source = support::source(self.vault, req.scope)?;
        let io = StagingIo(Some(self.clock));
        let root = support::root(io, &support::destination(io, req.destination)?, source)?;
        let turn = self.queue.wait_to_read(req.scope);
        // Giữ cho tới khi đọc xong, để lượt chụp không dọn bản đang đọc.
        let publication = self.queue.publication(&root);
        let _listing = publication.read().unwrap_or_else(PoisonError::into_inner);
        let running = turn.is_none() && lock(&self.queue.state).active == Some((req.scope, true));
        let inventory = publications::list_generations(self.vault, &root, source, io, running)?;
        let state = if running {
            BackupState::Running
        } else {
            self.settled_state(req, &inventory)?
        };
        Ok(inventory.status(source, state))
    }

    /// Tên hiện tại của Truyện hoặc bản thảo độc lập; Toàn Thư viện không có tên nên trả rỗng.
    /// Trả `notfound.object` khi phạm vi đã xóa vĩnh viễn hoặc bản thảo đã dời vào Truyện.
    pub fn scope_title(&self, scope: PackageScope) -> Result<String, AppError> {
        support::scope_title(self.vault, scope)
    }

    fn settled_state(
        &self,
        req: &BackupRequest<'_>,
        inventory: &Inventory,
    ) -> Result<BackupState, AppError> {
        let failed = lock(&self.queue.state).failed.contains(&req.scope);
        Ok(if failed {
            BackupState::Failed
        } else if self.is_covered(req, inventory.current())? {
            BackupState::UpToDate
        } else {
            BackupState::Pending
        })
    }

    /// Đọc kê khai thế hệ Toàn Thư viện mới nhất của kho ở đích đã chọn.
    /// Dùng biên công bố trên đĩa, không ghi chỉ dấu, độ phủ hoặc dọn vùng tạm.
    pub fn published_library_manifest(
        &self,
        destination: &Path,
        codecs: &CodecRegistry<'_>,
    ) -> Result<Option<PackageManifest>, AppError> {
        let io = StagingIo(Some(self.clock));
        let base = support::destination(io, destination)?;
        let source = support::source(self.vault, PackageScope::Library)?;
        let root = support::root(io, &base, source)?;
        Ok(
            publications::latest_full_library(&root, source, codecs, io)?
                .map(|generation| generation.manifest),
        )
    }

    /// ID của kho có bộ tệp ở `folder`, sau khi kiểm đủ ít nhất một thế hệ của phạm vi bất kỳ. Thư mục có
    /// gói của kho này thì trả ID của kho này. Trả `io.unreadable` khi gói hỏng, kèm lý do `no_backup` khi
    /// thư mục chưa có bản sao lưu nào.
    pub fn folder_vault_id(
        &self,
        folder: &Path,
        codecs: &CodecRegistry<'_>,
    ) -> Result<Uuid, AppError> {
        let io = StagingIo(Some(self.clock));
        let base = support::destination(io, folder)?;
        let vault_id = support::source(self.vault, PackageScope::Library)?.vault_id;
        match folder_owner(&base, vault_id, Check::Package(codecs), io)? {
            FolderOwner::Own => Ok(vault_id),
            FolderOwner::Other(id) => Ok(id),
            FolderOwner::Unclaimed => {
                let mut error =
                    AppError::new("io.unreadable").with_detail("No published backup in folder");
                error.fields = Some(vec![FieldError {
                    field: "vault_folder".into(),
                    reason_key: "no_backup".into(),
                }]);
                Err(error)
            }
        }
    }

    /// Chạy một lượt. Chính sách tự động dùng lại gói còn phủ đúng mốc.
    /// Trả lỗi P-A23 cho I/O đích và `db.*` cho Workspace.
    /// Ngắt sau đổi tên thì lượt kiểm kế xác nhận đúng ID thế hệ đã công bố.
    pub fn run(
        &self,
        job_id: Uuid,
        req: &BackupRequest<'_>,
        codecs: &CodecRegistry<'_>,
        cancel: &AtomicBool,
    ) -> Result<BackupGeneration, AppError> {
        self.run_observed(job_id, req, codecs, cancel, &mut |_| Ok(()), |path| {
            fs2::available_space(path)
        })
    }

    /// Như [`Backup::run`], kèm việc danh sách của phạm vi có khác lượt trước không.
    pub fn run_with_outcome(
        &self,
        job_id: Uuid,
        req: &BackupRequest<'_>,
        codecs: &CodecRegistry<'_>,
        cancel: &AtomicBool,
    ) -> Result<BackupOutcome, AppError> {
        // Nơi lưu không đọc được thì lượt chạy trả đúng lỗi đó.
        let before = self.recorded_problems(req).unwrap_or_default();
        let generation = self.run(job_id, req, codecs, cancel)?;
        Ok(BackupOutcome {
            created: generation.id == job_id,
            problems_changed: before != self.recorded_problems(req)?,
            generation,
        })
    }

    fn recorded_problems(&self, req: &BackupRequest<'_>) -> Result<Vec<CheckRecord>, AppError> {
        let source = support::source(self.vault, req.scope)?;
        let io = StagingIo(Some(self.clock));
        let root = support::root(io, &support::destination(io, req.destination)?, source)?;
        let mut checks = publications::recorded_checks(self.vault, source, &root)?;
        checks.retain(|check| !check.is_clean());
        Ok(checks)
    }

    /// Sau khi ca dùng lưu đã trả thành công mới chuyển việc cuối phiên qua hàng đợi của bên gọi.
    /// Lỗi lưu, gồm `db.disk_full`, giữ nguyên và không gọi lịch sao lưu.
    pub fn after_save<T>(
        &self,
        saved: Result<T, AppError>,
        schedule: impl FnOnce(),
    ) -> Result<T, AppError> {
        let saved = saved?;
        schedule();
        Ok(saved)
    }

    /// Mở Viết tiếp, rồi chỉ đưa việc `CatchUp` vào hàng đợi nền do bên gọi cung cấp.
    /// Worker gọi `run` để kiểm gói và bỏ qua lượt khi đã phủ đủ.
    pub fn after_resume<T>(
        &self,
        resume: impl FnOnce() -> Result<T, AppError>,
        schedule: impl FnOnce(),
    ) -> Result<T, AppError> {
        let opened = resume()?;
        schedule();
        Ok(opened)
    }

    /// Kiểm đủ các bản đã công bố rồi hòa giải chỉ dấu, độ phủ và dọn phần vượt hạn mức.
    fn recover(
        &self,
        root: &Path,
        source: Source,
        codecs: &CodecRegistry<'_>,
        io: StagingIo<'_>,
        mut observe: impl FnMut(Boundary<'_>) -> Result<(), AppError>,
    ) -> Result<Inventory, AppError> {
        let mut inventory = publications::scan(root, source, codecs, io, true, &mut || {
            observe(Boundary::BeforeVerify)
        })?;
        if let Some(current) = inventory.verified.last_mut() {
            current.load_marker(self.vault, io, root)?;
        }
        support::discard_journal_snapshot(self.vault.directory())?;
        self.finalize(root, source, &mut inventory, io, &mut observe)?;
        Ok(inventory)
    }

    fn finalize(
        &self,
        root: &Path,
        source: Source,
        inventory: &mut Inventory,
        io: StagingIo<'_>,
        observe: &mut Observe<'_>,
    ) -> Result<(), AppError> {
        // Chờ lượt hỏi trạng thái đang đọc dở, và giữ lượt mới cho tới khi dọn xong.
        let publication = self.queue.publication(root);
        let _publishing = publication.write().unwrap_or_else(PoisonError::into_inner);
        if let Some(newest) = inventory.verified.last() {
            publications::update_pointer(root, io, newest.info.generation)?;
            publications::reconcile(self.vault, source, &inventory.verified)?;
            let stale = publications::stale(source, inventory)?;
            if !stale.is_empty() {
                observe(Boundary::BeforePrune)?;
                publications::prune(io, root, inventory, &stale)?;
            }
        }
        Ok(())
    }

    fn is_covered(
        &self,
        req: &BackupRequest<'_>,
        current: Option<&Verified>,
    ) -> Result<bool, AppError> {
        let Some(current) = current else {
            return Ok(false);
        };
        if !current.trusted || !current.journal.is_intact() {
            return Ok(false);
        }
        let journal = support::include_journal(self.vault, req.scope)?;
        let covered = self.vault.read_transaction(DbFile::Workspace, |tx| {
            Ok(current.covered_seq == workspace_commit_seq(tx)?
                && current.manifest.policy_version == req.policy_version
                && current.manifest.config_version == req.config_version
                && current.info.journal_hash.is_some() == journal
                && current.info.shared_deps_stamp == dependency_stamp(req, tx)?)
        })?;
        // Nhật ký không đọc được thì chưa thể nói là đã phủ; lượt chụp sẽ trả đúng lỗi của nó.
        Ok(covered
            && self
                .journal_stamp(req)
                .is_ok_and(|stamp| stamp.is_none() || stamp == current.info.journal_stamp))
    }

    /// Dấu của nhật ký đang dùng. Trống khi gói của phạm vi không kèm nhật ký.
    pub fn journal_stamp(&self, req: &BackupRequest<'_>) -> Result<Option<String>, AppError> {
        let Some(read) = req.journal_mark else {
            return Ok(None);
        };
        if !support::include_journal(self.vault, req.scope)? {
            return Ok(None);
        }
        let mark = self.vault.read(DbFile::Journal, |conn| read(conn))?;
        Ok(Some(mark.stamp))
    }
}

fn dependency_stamp(
    req: &BackupRequest<'_>,
    tx: &Transaction<'_>,
) -> Result<Option<String>, AppError> {
    req.shared_dependencies.map_or(Ok(None), |read| read(tx))
}

#[cfg_attr(not(test), allow(dead_code))]
enum Boundary<'a> {
    BeforeVerify,
    Capture(Phase<'a>),
    Comparing,
    BeforeCoverage,
    AfterRename,
    BeforePrune,
}

type Observe<'a> = dyn FnMut(Boundary<'_>) -> Result<(), AppError> + 'a;
