//! Mở tệp SQLite của bản làm việc và tệp dữ liệu theo máy.

use std::any::Any;
use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf, absolute};
use std::sync::{
    Arc, Mutex, OnceLock, RwLock, RwLockReadGuard, Weak,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use std::{
    fs::{self, File, OpenOptions},
    io,
};

use rusqlite::{
    Connection, ErrorCode, MAIN_DB, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
    TransactionState, ffi,
};
use uuid::Uuid;

use super::{assets::remove_interrupted_staging, opening::read_open_policy};
use crate::common::{
    UtcMs,
    clock::{Clock, SystemClock},
    error::AppError,
};

mod batch_commit;
mod last_modified;
mod migration;
mod probe;
mod workspace_marks;
mod writer;

pub use probe::WorkspaceHealth;
#[cfg(test)]
pub(in crate::foundation) use tests::index_check::on_index_check_step;
use workspace_marks::{Changed, WorkspaceChanges};
pub(in crate::foundation) use writer::StagedIndex;
#[cfg(test)]
pub(in crate::foundation) use writer::notify_on_next_enqueue;
use writer::{IndexAccess, Writer};

#[cfg(test)]
mod defaults;
#[cfg(test)]
mod template;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use migration::open_with_workspace_migrations_through;

// Slot giữ một tham chiếu để lần đóng cuối và lần mở kế tiếp cùng đi qua mutex.
type VaultSlot = Mutex<Option<Arc<VaultStorage>>>;

#[derive(Clone)]
struct VaultLease(Arc<VaultSlot>);

impl Drop for VaultLease {
    fn drop(&mut self) {
        let mut slot = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Vault đã thả storage trước lease. Khi chỉ còn slot, không còn bên
        // gọi nào có thể tạo bản sao mà không đi qua khóa này.
        if slot
            .as_ref()
            .is_some_and(|storage| Arc::strong_count(storage) == 1)
            && let Some(storage) = slot.take().and_then(Arc::into_inner)
        {
            // Luồng Writer chỉ nhận/trả kết nối, không chạy mã của bên gọi.
            // Không hủy trạng thái gắn ngoài (có thể mở lại kho) dưới mutex.
            let external = storage.detach_external();
            drop(slot);
            drop(external);
        }
    }
}

struct ProcessLock(File);

impl Drop for ProcessLock {
    fn drop(&mut self) {
        // Nhả tường minh cả khi tiến trình con còn kế thừa mô tả tệp trên Unix.
        // Đóng File vẫn là đường dọn cuối nếu hệ điều hành báo lỗi.
        let _ = fs2::FileExt::unlock(&self.0);
    }
}

static OPEN_VAULTS: Mutex<BTreeMap<PathBuf, Weak<VaultSlot>>> = Mutex::new(BTreeMap::new());

// DDL v0 đặt user_version = 1 ở migration đầu của cả năm tệp.
const SUPPORTED_FORMAT_VERSION: i32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SqliteAccess {
    Other,
    QueryOnly,
    IndexWrite,
}

thread_local! {
    // Chỉ dùng khi chuyển lỗi SQLite của thao tác đồng bộ hiện tại sang AppError.
    static SQLITE_ACCESS: Cell<SqliteAccess> = const { Cell::new(SqliteAccess::Other) };
    // Mã mở rộng của lỗi hỏng tệp gần nhất. `io.unreadable` còn gồm cả lỗi không mở được tệp.
    static SQLITE_CORRUPTION: Cell<Option<i32>> = const { Cell::new(None) };
}

/// Số bước máy ảo SQLite giữa hai lần xem cờ hủy của phép kiểm đủ.
const INDEX_CHECK_STEPS: i32 = 1000;

/// Tệp SQLite được chọn cho một thao tác.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbFile {
    Workspace,
    Journal,
    Index,
    Usage,
    Diagnostics,
}

impl DbFile {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Workspace => "workspace.sqlite3",
            Self::Journal => "journal.sqlite3",
            Self::Index => "index.sqlite3",
            Self::Usage => "usage.sqlite3",
            Self::Diagnostics => "diagnostics.sqlite3",
        }
    }

    fn application_id(self) -> i32 {
        i32::from_be_bytes(*match self {
            Self::Workspace => b"LLKW",
            Self::Journal => b"LLKJ",
            Self::Index => b"LLKI",
            Self::Usage => b"LLKU",
            Self::Diagnostics => b"LLKD",
        })
    }
}

/// Kho có một hàng ghi cho mỗi tệp và một kết nối riêng cho mỗi lượt đọc.
#[derive(Clone)]
pub struct Vault {
    // Thứ tự hủy là một phần của giao thức đóng (xem VaultLease).
    storage: Arc<VaultStorage>,
    _lease: VaultLease,
}

type SearchState = OnceLock<Box<dyn Any + Send + Sync>>;

type CommitObserver = dyn Fn(&Vault) + Send + Sync;

/// Một nơi nghe lượt ghi của kho.
struct Listener {
    observer: Weak<CommitObserver>,
    /// Bỏ qua lượt chỉ đổi các bảng `local_*` (P-C47).
    content_only: bool,
}

struct VaultStorage {
    listeners: RwLock<Vec<Listener>>,
    directory: PathBuf,
    clock: Arc<dyn Clock + Send + Sync>,
    active_jobs: Mutex<HashSet<Uuid>>,
    writers: Option<VaultWriters>,
    index: RwLock<IndexAccess>,
    folder_origin: Mutex<Option<PathBuf>>,
    search_state: SearchState,
    unknown_capabilities: Vec<String>,
    // Giữ khóa đến sau khi đóng kết nối ghi. Hệ điều hành nhả khóa nếu tiến trình bị ngắt.
    #[cfg(test)]
    _before_unlock: tests::reopen::BeforeUnlock,
    _process_lock: ProcessLock,
    #[cfg(test)]
    _after_unlock: tests::reopen::AfterUnlock,
}

impl VaultStorage {
    // Khi trả về, Rust đã hủy các trường còn lại theo thứ tự khai báo:
    // các hàng ghi, kết nối chỉ mục rồi mới tới khóa tiến trình.
    fn detach_external(self) -> (Arc<dyn Clock + Send + Sync>, SearchState) {
        (self.clock, self.search_state)
    }
}

struct VaultWriters {
    workspace: Writer,
    journal: Writer,
}

pub(super) struct JobClaim<'a> {
    active_jobs: &'a Mutex<HashSet<Uuid>>,
    job_id: Uuid,
}

impl Drop for JobClaim<'_> {
    fn drop(&mut self) {
        self.active_jobs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.job_id);
    }
}

impl Vault {
    /// Tạo thư mục bản làm việc khi cần, rồi mở hoặc dựng workspace, journal và index.
    /// Các lượt mở cùng đường dẫn trong tiến trình dùng chung kho và hàng ghi.
    /// Giữ các tệp đã dựng nếu migration lỗi. Trả `internal.bug` nếu sai
    /// checksum, `vault.format_newer` nếu định dạng mới hơn hoặc có migration lạ trong sổ,
    /// và `io.unreadable` nếu tệp không thuộc định dạng kho.
    pub fn open(directory: impl AsRef<Path>) -> Result<Self, AppError> {
        Self::open_with_clock(directory, Arc::new(SystemClock::default()))
    }

    /// Cấp đồng hồ khi mở kho lần đầu. Kho đang mở tiếp tục dùng đồng hồ đã cấp.
    pub(in crate::foundation) fn open_with_clock(
        directory: impl AsRef<Path>,
        clock: Arc<dyn Clock + Send + Sync>,
    ) -> Result<Self, AppError> {
        let directory = absolute(directory.as_ref())?;
        fs::create_dir_all(&directory).map_err(|error| {
            let detail = format!(
                "Failed to create workspace directory {}: {error}",
                directory.display()
            );
            AppError::from(error).with_detail(detail)
        })?;

        let directory = directory.canonicalize()?;
        let slot = vault_slot(&directory)?;
        #[cfg(test)]
        tests::reopen::observe_open(&slot);
        let mut opened = slot.lock().map_err(|error| {
            AppError::new("internal.bug").with_detail(format!("Vault initialization lock: {error}"))
        })?;
        if let Some(storage) = opened.as_ref().cloned() {
            return Ok(Self {
                storage,
                _lease: VaultLease(Arc::clone(&slot)),
            });
        }
        #[cfg(test)]
        let empty = directory.read_dir()?.next().is_none();
        let process_lock = ProcessLock(lock_workspace(&directory)?);
        #[cfg(test)]
        if empty {
            template::seed(&directory)?;
        }
        let workspace = directory.join(DbFile::Workspace.name());
        let policy = if workspace.try_exists()? {
            let conn = open_checked_connection(
                &workspace,
                DbFile::Workspace,
                OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?;
            read_open_policy(&conn)?
        } else {
            Default::default()
        };
        let writers = if policy.read_only {
            for file in [DbFile::Workspace, DbFile::Journal] {
                let path = directory.join(file.name());
                if path.try_exists()? {
                    let mut conn =
                        open_checked_connection(&path, file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                    migration::check(&mut conn, file)?;
                }
            }
            None
        } else {
            let open = |file| Writer::start(file, open_file(&directory, file)?);
            let writers = VaultWriters {
                workspace: open(DbFile::Workspace)?,
                journal: open(DbFile::Journal)?,
            };
            remove_interrupted_staging(&directory)?;
            Some(writers)
        };
        let index_available = open_vault_index(&directory, policy.read_only)?;
        if !policy.read_only {
            writer::discard_index_staging(&directory)?;
        }
        let storage = Arc::new(VaultStorage {
            listeners: RwLock::default(),
            clock,
            writers,
            index: RwLock::new(IndexAccess::new(index_available)),
            folder_origin: Mutex::default(),
            search_state: OnceLock::new(),
            unknown_capabilities: policy.unknown_capabilities,
            _process_lock: process_lock,
            #[cfg(test)]
            _before_unlock: tests::reopen::BeforeUnlock,
            #[cfg(test)]
            _after_unlock: tests::reopen::AfterUnlock,
            directory,
            active_jobs: Mutex::default(),
        });
        *opened = Some(Arc::clone(&storage));
        Ok(Self {
            storage,
            _lease: VaultLease(Arc::clone(&slot)),
        })
    }

    /// Chỗ gắn trạng thái của N5, dùng chung tới khi handle Vault cuối cùng đóng.
    pub(in crate::foundation) fn search_state(&self) -> &SearchState {
        &self.storage.search_state
    }

    /// Lấy mốc lịch từ đồng hồ của lần mở kho. Trả lỗi từ đồng hồ nếu mốc không biểu diễn được.
    pub(super) fn utc_now_ms(&self) -> Result<UtcMs, AppError> {
        self.storage.clock.utc_now_ms()
    }

    /// Đường dẫn kho đã chuẩn hóa tại lúc mở.
    pub(super) fn directory(&self) -> &Path {
        &self.storage.directory
    }

    /// Kho chỉ đọc khi thông tin kho hoặc khả năng lạ yêu cầu.
    pub fn is_read_only(&self) -> bool {
        self.storage.writers.is_none()
    }

    /// Giữ đích chuẩn hóa quan sát được để nhận ra liên kết đổi đích trong cùng lượt mở.
    pub(super) fn matches_folder_origin(&self, path: &Path) -> bool {
        let mut origin = self
            .storage
            .folder_origin
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        origin.get_or_insert_with(|| path.to_path_buf()) == path
    }

    /// Nhận đích vừa nối, để cùng lượt mở dùng được ngay (P-E90). Chỉ gọi sau khi đã ghi đích vào Workspace.
    pub(super) fn set_folder_origin(&self, path: PathBuf) {
        *self
            .storage
            .folder_origin
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(path);
    }

    /// Khả năng đã ghi mà bản lõi này chưa nhận biết.
    pub(super) fn unknown_capabilities(&self) -> &[String] {
        &self.storage.unknown_capabilities
    }

    /// Chặn giao dịch sai đích bằng `conflict.state` trước khi công bố tệp cho Workspace.
    pub(super) fn require_workspace_write(&self, tx: &Transaction<'_>) -> Result<(), AppError> {
        let workspace = self.directory().join(DbFile::Workspace.name());
        // Giữ nguyên byte tên tệp trên Unix. Khi cách viết đường dẫn khác nhau,
        // chuẩn hóa đường dẫn của SQLite như lúc mở kho, kể cả tiền tố trên Windows.
        let filename: Vec<u8> = tx.query_row(
            "SELECT CAST(file AS BLOB) FROM pragma_database_list WHERE name = 'main'",
            [],
            |row| row.get(0),
        )?;
        let same_file = filename == workspace.as_os_str().as_encoded_bytes()
            || std::str::from_utf8(&filename)
                .ok()
                .and_then(|path| Path::new(path).canonicalize().ok())
                .is_some_and(|path| path == workspace);
        if !same_file || tx.transaction_state(Some(MAIN_DB))? != TransactionState::Write {
            return Err(AppError::new("conflict.state")
                .with_detail("Asset publication requires a write transaction for this workspace"));
        }
        Ok(())
    }

    /// Giữ một lượt chạy cho mỗi việc trong tiến trình (MHT-05).
    /// Trả `conflict.state` nếu việc đang có lượt chạy.
    pub(super) fn claim_job(&self, job_id: Uuid) -> Result<JobClaim<'_>, AppError> {
        let active_jobs = &self.storage.active_jobs;
        let mut jobs = active_jobs.lock().map_err(|error| {
            AppError::new("internal.bug").with_detail(format!("Active job lock: {error}"))
        })?;
        if !jobs.insert(job_id) {
            return Err(AppError::new("conflict.state").with_detail("Job already running"));
        }
        Ok(JobClaim {
            active_jobs,
            job_id,
        })
    }

    /// Thêm nơi nhận tín hiệu sau commit đổi dữ liệu Workspace, cho cả các bản sao.
    /// Phiên giữ quyền sở hữu, thả Arc để ngừng nhận. Hàm chỉ được phát tín hiệu
    /// không chờ, không gọi lại đường ghi.
    pub fn observe_workspace_commits(&self, observer: &Arc<CommitObserver>) {
        self.listen(observer, false);
    }

    /// Như `observe_workspace_commits`, nhưng bỏ qua lượt chỉ đổi trạng thái của máy (các bảng `local_*`):
    /// mở xem, đổi tab, đổi cài đặt. Không nói phần nào vừa đổi.
    pub fn observe_content_commits(&self, observer: &Arc<CommitObserver>) {
        self.listen(observer, true);
    }

    fn listen(&self, observer: &Arc<CommitObserver>, content_only: bool) {
        let mut listeners = self
            .storage
            .listeners
            .write()
            .unwrap_or_else(|e| e.into_inner());
        listeners.retain(|listener| listener.observer.strong_count() > 0);
        listeners.push(Listener {
            observer: Arc::downgrade(observer),
            content_only,
        });
    }

    /// Nơi nghe còn sống của một lượt ghi. Khóa đã nhả trước khi gọi chúng.
    fn listeners_of(&self, changed: Changed) -> Vec<Arc<CommitObserver>> {
        self.storage
            .listeners
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|listener| changed.content || !listener.content_only)
            .filter_map(|listener| listener.observer.upgrade())
            .collect()
    }

    /// Ghi trong một giao dịch. Bỏ mọi thay đổi khi hàm trả lỗi hoặc panic.
    /// Trả `internal.bug` nếu chọn tệp theo máy.
    pub fn write<T>(
        &self,
        file: DbFile,
        write: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.write_and_commit(file, write, |tx| Ok(tx.commit()?))
    }

    /// Ghi một lô của việc nền vào Workspace, như `write`. Lô để lại tham chiếu treo bị bỏ cả và trả
    /// `io.unreadable` kèm tên bảng; thời gian kiểm theo cỡ lô, không theo cỡ kho.
    pub(super) fn write_batch<T>(
        &self,
        write: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.write_and_commit(DbFile::Workspace, write, batch_commit::commit_batch)
    }

    fn write_and_commit<T>(
        &self,
        file: DbFile,
        write: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
        commit: impl FnOnce(Transaction<'_>) -> Result<(), AppError>,
    ) -> Result<T, AppError> {
        self.with_connection(file, false, |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let changes = (file == DbFile::Workspace)
                .then(|| WorkspaceChanges::start(&tx))
                .transpose()?;
            let result = write(&tx)?;
            let changed = changes.map(WorkspaceChanges::changed).unwrap_or_default();
            if changed.data {
                let next = workspace_commit_seq(&tx)?.checked_add(1).ok_or_else(|| {
                    AppError::new("db.integrity").with_detail("Workspace commit sequence overflow")
                })?;
                tx.execute(
                    "UPDATE workspace_marks SET commit_seq = ?1 WHERE singleton = 1",
                    [next],
                )?;
            }
            #[cfg(test)]
            if file == DbFile::Workspace {
                tests::before_workspace_commit(&tx)?;
            }
            commit(tx)?;
            if changed.data {
                for notify in self.listeners_of(changed) {
                    // Giao dịch đã bền vững, lỗi bên nhận không được đổi kết quả ghi.
                    let _ = catch_unwind(AssertUnwindSafe(|| notify(self)));
                }
            }
            #[cfg(test)]
            if file == DbFile::Workspace {
                tests::after_workspace_commit()?;
            }
            Ok(result)
        })
    }

    /// Đọc cùng một mốc nhất quán trong suốt closure, kể cả khi có commit xen giữa.
    /// Trả `internal.bug` nếu chọn tệp theo máy hoặc cố ghi qua kết nối đọc.
    pub fn read<T>(
        &self,
        file: DbFile,
        read: impl FnOnce(&Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.read_transaction(file, |tx| read(tx))
    }

    /// Dùng giao dịch đọc của kho cho thao tác nội bộ cần kiểu `Transaction`.
    pub(crate) fn read_transaction<T>(
        &self,
        file: DbFile,
        read: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.with_connection(file, true, |conn| {
            let tx = conn.transaction()?;
            let result = read(&tx)?;
            tx.commit()?;
            Ok(result)
        })
    }

    /// Nạp duy nhất một lần vào Workspace tạm trống. Gắn mốc nguồn trong
    /// cùng giao dịch, trước khi công bố, nên lần ghi nghiệp vụ sau mới tăng mốc.
    pub(super) fn initialize_restored_workspace<T>(
        &self,
        source_seq: i64,
        load: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.with_connection(DbFile::Workspace, false, |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let nonempty: bool = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM vault_info) OR EXISTS (SELECT 1 FROM objects)",
                [],
                |row| row.get(0),
            )?;
            if nonempty || workspace_commit_seq(&tx)? != 0 {
                return Err(AppError::new("conflict.state")
                    .with_detail("Restore requires an empty workspace"));
            }
            tx.pragma_update(None, "defer_foreign_keys", true)?;
            let result = load(&tx)?;
            let bad_key: Option<String> = tx
                .query_row(
                    r#"SELECT "table" FROM pragma_foreign_key_check LIMIT 1"#,
                    [],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(table) = bad_key {
                return Err(AppError::new("io.unreadable")
                    .with_detail(format!("Invalid foreign key after restore in {table}")));
            }
            tx.execute(
                "UPDATE workspace_marks SET commit_seq = ?1 WHERE singleton = 1",
                [source_seq],
            )?;
            tx.commit()?;
            Ok(result)
        })
    }

    /// Đọc thế hệ đã công bố. Index thiếu, hoặc đã biết là hỏng, trả None.
    /// Tệp chưa kiểm đủ mà lượt đọc gặp chỗ hỏng thì tính như phép kiểm báo hỏng; riêng kho chỉ
    /// đọc không dựng lại được nên lượt đó trả `io.unreadable`.
    pub(in crate::foundation) fn read_index<T>(
        &self,
        read: impl FnOnce(&Connection) -> Result<T, AppError>,
    ) -> Result<Option<T>, AppError> {
        with_sqlite_access(SqliteAccess::QueryOnly, || {
            self.read_index_file(&self.index_access(), |conn| {
                let tx = conn.transaction()?;
                let result = read(&tx)?;
                tx.commit()?;
                Ok(result)
            })
        })
    }

    fn index_access(&self) -> RwLockReadGuard<'_, IndexAccess> {
        self.storage
            .index
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn read_index_file<T>(
        &self,
        access: &IndexAccess,
        read: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<Option<T>, AppError> {
        if !access.is_available() {
            return Ok(None);
        }
        SQLITE_CORRUPTION.set(None);
        let error = match self
            .open_index_reader()
            .and_then(|mut conn| read(&mut conn))
        {
            Ok(result) => return Ok(Some(result)),
            Err(error) => error,
        };
        let Some(code) = SQLITE_CORRUPTION.take().filter(|_| !access.is_checked()) else {
            return Err(error);
        };
        // Lượt đọc có thể xen câu đọc Workspace. Chỉ Index có bảng ảo; còn lại phải hỏi chính tệp Index.
        let index_is_corrupt = code == ffi::SQLITE_CORRUPT_VTAB
            || is_corrupt(|| index_structure_is_corrupt(&self.open_index_reader()?))
                .unwrap_or(false);
        if !index_is_corrupt {
            return Err(error);
        }
        access.mark_corrupt();
        if self.is_read_only() {
            Err(error)
        } else {
            Ok(None)
        }
    }

    /// Tệp chỉ mục đang dùng nhưng chưa qua phép kiểm đủ của lượt mở này.
    /// Kho chỉ đọc không có việc nền để kiểm nên luôn trả false.
    pub(in crate::foundation) fn index_needs_check(&self) -> bool {
        let access = self.index_access();
        !self.is_read_only() && access.is_available() && !access.is_checked()
    }

    /// Kiểm đủ tệp chỉ mục một lần cho mỗi lượt mở, gồm phần FTS5 tự kiểm mà lúc mở kho bỏ qua.
    /// Hỏng thì chỉ mục thành chưa có, để lượt sau dựng lại. Trả `op.cancelled` khi cờ hủy bật,
    /// kể cả bật trước khi câu kiểm bắt đầu; lượt mở đó vẫn tính là chưa kiểm.
    pub(in crate::foundation) fn check_index(
        &self,
        cancel: &Arc<AtomicBool>,
    ) -> Result<(), AppError> {
        if !self.index_needs_check() {
            return Ok(());
        }
        with_sqlite_access(SqliteAccess::QueryOnly, || {
            let access = self.index_access();
            let corrupt = is_corrupt(|| {
                let conn = self.open_index_reader()?;
                let stop = Arc::clone(cancel);
                conn.progress_handler(
                    INDEX_CHECK_STEPS,
                    Some(move || {
                        #[cfg(test)]
                        tests::index_check::observe_step();
                        stop.load(Ordering::Relaxed)
                    }),
                )?;
                quick_check(&conn, None)
            });
            // Câu kiểm bị cắt ngang trả lỗi hoặc một dòng không phải «ok», đều không nói tệp hỏng.
            if cancel.load(Ordering::Relaxed) {
                return Err(AppError::new("op.cancelled"));
            }
            if corrupt? {
                access.mark_corrupt();
            } else {
                access.mark_checked();
            }
            Ok(())
        })
    }

    /// Dựng và flush ứng viên cùng thư mục. Lỗi SQLite và tệp giữ mã theo tầng phát sinh.
    pub(in crate::foundation) fn stage_index<T>(
        &self,
        build: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<(StagedIndex, T), AppError> {
        if self.is_read_only() {
            return Err(AppError::new("vault.read_only"));
        }
        with_sqlite_access(SqliteAccess::IndexWrite, || {
            writer::stage_index(self.directory(), self.storage.clock.as_ref(), build)
        })
    }

    /// Kiểm thế hệ dưới quyền Index độc quyền rồi thay tệp nguyên tử.
    pub(in crate::foundation) fn publish_index(
        &self,
        staged: StagedIndex,
        confirm: impl FnOnce(Option<&Connection>) -> Result<(), AppError>,
    ) -> Result<(), AppError> {
        if self.is_read_only() {
            return Err(AppError::new("vault.read_only"));
        }
        with_sqlite_access(SqliteAccess::IndexWrite, || {
            self.storage
                .index
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .publish(
                    self.directory(),
                    self.storage.clock.as_ref(),
                    staged,
                    confirm,
                )
        })
    }

    fn open_index_reader(&self) -> Result<Connection, AppError> {
        let conn = Connection::open_with_flags(
            self.directory().join(DbFile::Index.name()),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        configure_connection(&conn, DbFile::Index)?;
        conn.pragma_update(None, "query_only", true)?;
        Ok(conn)
    }

    fn with_index_connection<T>(
        &self,
        query_only: bool,
        operation: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let access = self.index_access();
        let unavailable = || AppError::new("io.unreadable").with_detail("Index not available");
        if query_only {
            return self
                .read_index_file(&access, operation)?
                .ok_or_else(unavailable);
        }
        if !access.is_available() {
            return Err(unavailable());
        }
        if self.is_read_only() {
            return Err(AppError::new("vault.read_only"));
        }
        access.write(self.directory(), self.storage.clock.as_ref(), operation)
    }

    fn with_connection<T>(
        &self,
        file: DbFile,
        query_only: bool,
        operation: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        if matches!(file, DbFile::Usage | DbFile::Diagnostics) {
            return Err(AppError::new("internal.bug")
                .with_detail(format!("{}: not a workspace database", file.name())));
        }
        let access = match (query_only, file) {
            (true, _) => SqliteAccess::QueryOnly,
            (false, DbFile::Index) => SqliteAccess::IndexWrite,
            (false, _) => SqliteAccess::Other,
        };
        with_sqlite_access(access, || {
            if file == DbFile::Index {
                return self.with_index_connection(query_only, operation);
            }
            if query_only {
                let mut conn = Connection::open_with_flags(
                    self.storage.directory.join(file.name()),
                    OpenFlags::SQLITE_OPEN_READ_ONLY,
                )?;
                configure_connection(&conn, file)?;
                conn.pragma_update(None, "query_only", true)?;
                return operation(&mut conn);
            }
            let writers = self
                .storage
                .writers
                .as_ref()
                .ok_or_else(|| AppError::new("vault.read_only"))?;
            let writer = match file {
                DbFile::Workspace => &writers.workspace,
                DbFile::Journal => &writers.journal,
                DbFile::Index | DbFile::Usage | DbFile::Diagnostics => {
                    return Err(AppError::new("internal.bug"));
                }
            };
            writer.run(|conn| {
                conn.pragma_update(None, "query_only", false)?;
                operation(conn)
            })
        })
    }
}

/// Đọc mốc cùng ảnh chụp Workspace qua giao dịch của bên gọi.
/// Kho chưa áp dụng 0009 dùng giá trị gieo. Thiếu dấu sau 0009 trả `db.integrity`.
pub(super) fn workspace_commit_seq(tx: &Transaction<'_>) -> Result<i64, AppError> {
    let has_mark_migration: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE owner = 'nen' AND seq = 9)",
        [],
        |row| row.get(0),
    )?;
    let sql = if has_mark_migration {
        "SELECT commit_seq FROM workspace_marks WHERE singleton = 1"
    } else {
        // Kho cũ chỉ đọc bỏ qua migration. Dùng cùng công thức gieo của 0009.
        "SELECT MAX(
            0,
            COALESCE((SELECT MAX(commit_seq) FROM scope_heads), 0),
            COALESCE((SELECT MAX(snapshot_commit_seq) FROM backup_publications), 0)
        )"
    };
    Ok(tx.query_row(sql, [], |row| row.get(0))?)
}

fn lock_workspace(directory: &Path) -> Result<File, AppError> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join(format!("{}.lock", DbFile::Workspace.name())))?;
    // Không xóa tệp khóa khi đóng, để hai tiến trình luôn khóa cùng một tệp.
    fs2::FileExt::try_lock_exclusive(&file).map_err(|error| {
        if error.raw_os_error() == fs2::lock_contended_error().raw_os_error() {
            AppError::new("vault.locked")
        } else {
            AppError::from(error)
        }
    })?;
    Ok(file)
}

fn vault_slot(directory: &Path) -> Result<Arc<VaultSlot>, AppError> {
    let mut vaults = OPEN_VAULTS.lock().map_err(|error| {
        AppError::new("internal.bug").with_detail(format!("Vault registry lock: {error}"))
    })?;
    if let Some(slot) = vaults.get(directory).and_then(Weak::upgrade) {
        return Ok(slot);
    }
    vaults.retain(|_, slot| slot.strong_count() != 0);
    let slot = Arc::new(Mutex::new(None));
    vaults.insert(directory.to_path_buf(), Arc::downgrade(&slot));
    Ok(slot)
}

fn with_sqlite_access<T>(access: SqliteAccess, operation: impl FnOnce() -> T) -> T {
    let previous = SQLITE_ACCESS.replace(access);
    let result = catch_unwind(AssertUnwindSafe(operation));
    SQLITE_ACCESS.set(previous);
    match result {
        Ok(result) => result,
        Err(panic) => resume_unwind(panic),
    }
}

/// Mở kết nối ghi riêng cho tệp theo máy trong vùng dữ liệu ứng dụng.
/// Bên gọi sở hữu kết nối để ghi theo lô trên luồng riêng.
/// Trả `internal.bug` nếu chọn tệp của bản làm việc hoặc checksum sai,
/// `io.unreadable` nếu tệp không thuộc định dạng kho, `vault.format_newer` nếu định dạng
/// mới hơn hoặc có migration lạ trong sổ, và `db.busy` nếu hết thời gian chờ khóa.
pub fn open_machine_file(
    directory: impl AsRef<Path>,
    file: DbFile,
) -> Result<Connection, AppError> {
    if !matches!(file, DbFile::Diagnostics | DbFile::Usage) {
        return Err(AppError::new("internal.bug")
            .with_detail(format!("{}: expected a machine database", file.name())));
    }
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;
    open_file(directory, file)
}

fn open_vault_index(directory: &Path, read_only: bool) -> Result<bool, AppError> {
    let path = directory.join(DbFile::Index.name());
    if read_only && !path.try_exists()? {
        return Ok(false);
    }
    let open = || {
        let conn = if read_only {
            let mut conn =
                open_checked_connection(&path, DbFile::Index, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            migration::check(&mut conn, DbFile::Index)?;
            conn
        } else {
            with_sqlite_access(SqliteAccess::IndexWrite, || {
                open_file(directory, DbFile::Index)
            })?
        };
        is_corrupt(|| index_structure_is_corrupt(&conn))
    };
    match open() {
        Ok(corrupt) => Ok(!corrupt),
        Err(error)
            if error.code == "io.unreadable" && has_managed_header(&path, DbFile::Index)? =>
        {
            // CANTOPEN và lỗi quyền/khóa không chứng minh tệp hỏng.
            let conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            if is_corrupt(|| index_structure_is_corrupt(&conn))? {
                Ok(false)
            } else {
                Err(error)
            }
        }
        Err(error) => Err(error),
    }
}

/// Kiểm cấu trúc từng bảng thường, kể cả các bảng phụ của FTS5, rồi trả true khi có bảng hỏng.
/// Bỏ bảng ảo: gọi tên nó thì FTS5 tự kiểm cả chỉ mục từ, chiếm gần trọn thời gian mở kho lớn.
fn index_structure_is_corrupt(conn: &Connection) -> Result<bool, AppError> {
    let tables = conn
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND rootpage > 0")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    for table in &tables {
        if quick_check(conn, Some(table))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Chạy `quick_check` cho một bảng hoặc cả tệp. Trả true khi SQLite báo hỏng.
fn quick_check(conn: &Connection, table: Option<&str>) -> Result<bool, AppError> {
    let first: String = match table {
        Some(table) => conn.query_row(
            "SELECT quick_check FROM pragma_quick_check(?1)",
            [table],
            |row| row.get(0),
        )?,
        None => conn.pragma_query_value(None, "quick_check", |row| row.get(0))?,
    };
    Ok(first != "ok")
}

/// Câu kiểm dừng vì chính tệp hỏng cũng là hỏng. Lỗi khác (bận, quyền) không chứng minh điều đó.
fn is_corrupt(check: impl FnOnce() -> Result<bool, AppError>) -> Result<bool, AppError> {
    SQLITE_CORRUPTION.set(None);
    match check() {
        Err(_) if SQLITE_CORRUPTION.take().is_some() => Ok(true),
        other => other,
    }
}

fn has_managed_header(path: &Path, database: DbFile) -> Result<bool, AppError> {
    use std::io::Read;

    let mut header = [0; 72];
    match File::open(path)?.read_exact(&mut header) {
        Ok(()) => Ok(&header[..16] == b"SQLite format 3\0"
            && header[18..20] == [2, 2]
            && header[68..72] == database.application_id().to_be_bytes()),
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn open_file(directory: &Path, file: DbFile) -> Result<Connection, AppError> {
    open_database(&directory.join(file.name()), file)
}

fn open_database(path: &Path, file: DbFile) -> Result<Connection, AppError> {
    // Kiểm tệp có sẵn ở chế độ chỉ đọc trước khi SQLite có thể ghi hoặc phục hồi journal.
    if path.try_exists()? {
        open_checked_connection(path, file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    }
    let mut conn = open_checked_connection(path, file, OpenFlags::default())?;
    configure_connection(&conn, file)?;
    // journal_mode trả về chế độ thực tế, có thể khác chế độ yêu cầu.
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(AppError::new("db.integrity")
            .with_detail(format!("{}: journal_mode={mode}", file.name())));
    }
    migration::apply(&mut conn, file)?;
    Ok(conn)
}

/// Nhận nhật ký của bản sao lưu trên tệp tạm chưa công bố: nâng định dạng, đổi mã kho, đóng.
/// `created_utc_ms` giữ nguyên; tệp chưa có hàng danh tính thì lấy giờ dựng của chính tệp.
/// Tệp do app mới hơn tạo trả `vault.format_newer`.
pub(super) fn adopt_journal(path: &Path, vault_id: Uuid) -> Result<(), AppError> {
    {
        // VACUUM INTO không giữ WAL, còn phép kiểm lúc mở chỉ nhận tệp đang ở WAL.
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
    }
    let mut conn = open_database(path, DbFile::Journal)?;
    if quick_check(&conn, None)? {
        return Err(AppError::new("io.unreadable").with_detail("Invalid journal in backup"));
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let stored = tx.execute(
        "INSERT INTO journal_info (singleton, vault_id, format_version, created_utc_ms)
         SELECT 1, ?1, ?2, min(applied_utc_ms) FROM schema_migrations WHERE owner = 'nen' AND seq = 1
         ON CONFLICT (singleton) DO UPDATE SET vault_id = excluded.vault_id",
        rusqlite::params![vault_id.as_bytes(), SUPPORTED_FORMAT_VERSION],
    )?;
    if stored != 1 {
        return Err(AppError::new("io.unreadable").with_detail("Journal has no identity"));
    }
    tx.commit()?;
    // Gộp WAL về một tệp để chỉ cần đổi tên một lần.
    let busy: bool = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
    if busy {
        return Err(AppError::new("db.busy").with_detail("Journal checkpoint"));
    }
    conn.close().map_err(|(_, error)| error)?;
    OpenOptions::new().write(true).open(path)?.sync_all()?;
    Ok(())
}

fn open_checked_connection(
    path: &Path,
    file: DbFile,
    flags: OpenFlags,
) -> Result<Connection, AppError> {
    let conn = Connection::open_with_flags(path, flags)?;
    // A10-Q1: báo thiếu khi chẩn đoán bận, kể cả lúc kiểm chỉ đọc.
    if file == DbFile::Diagnostics {
        conn.busy_timeout(Duration::ZERO)?;
    }
    validate_file(&conn, file)?;
    Ok(conn)
}

fn configure_connection(conn: &Connection, file: DbFile) -> Result<(), AppError> {
    // Thiết kế SQLite §3 quy định thời gian chờ cho workspace và journal.
    if matches!(file, DbFile::Workspace | DbFile::Journal) {
        conn.busy_timeout(Duration::from_millis(5000))?;
        conn.pragma_update(None, "trusted_schema", false)?;
    }
    // Thiết kế SQLite §3 cho phép mất lô cuối ở bốn tệp phụ nếu mất điện.
    let synchronous = match file {
        DbFile::Workspace => "FULL",
        _ => "NORMAL",
    };
    conn.pragma_update(None, "synchronous", synchronous)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    Ok(())
}

fn validate_file(conn: &Connection, file: DbFile) -> Result<(), AppError> {
    let application_id: i32 = conn
        .pragma_query_value(None, "application_id", |row| row.get(0))
        .map_err(|error| {
            // MHT-02: journal rollback còn dở thuộc tệp ngoài miền.
            if error
                .sqlite_error()
                .is_some_and(|error| error.extended_code == ffi::SQLITE_READONLY_ROLLBACK)
            {
                return AppError::new("io.unreadable")
                    .with_detail(format!("{}: {error}", file.name()));
            }
            AppError::from(error)
        })?;
    let invalid_id = || {
        AppError::new("io.unreadable")
            .with_detail(format!("{}: application_id={application_id}", file.name()))
    };
    if application_id != 0 && application_id != file.application_id() {
        return Err(invalid_id());
    }
    let user_version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    // Migration đầu đặt ID, phiên bản và schema trong cùng giao dịch.
    if application_id == 0 {
        if user_version != 0 {
            return Err(AppError::new("io.unreadable").with_detail(format!(
                "{}: application_id=0, user_version={user_version}",
                file.name()
            )));
        }
        let empty = conn.query_row(
            "SELECT NOT EXISTS (SELECT 1 FROM sqlite_schema)",
            [],
            |row| row.get(0),
        )?;
        if empty {
            return Ok(());
        }
        return Err(invalid_id());
    }
    // Thiết kế SQLite §3: ID đúng chưa đủ để cho phép đổi chế độ journal.
    let mode: String = conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(AppError::new("io.unreadable")
            .with_detail(format!("{}: journal_mode={mode}", file.name())));
    }
    // A10-Q2: phiên bản định dạng có thể mới hơn dù sổ migration khớp.
    if user_version > SUPPORTED_FORMAT_VERSION {
        return Err(AppError::new("vault.format_newer")
            .with_detail(format!("{}: user_version={user_version}", file.name())));
    }
    Ok(())
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        let code = match error.kind() {
            io::ErrorKind::PermissionDenied => "io.permission",
            io::ErrorKind::StorageFull => "db.disk_full",
            _ => "io.unreadable",
        };
        Self::new(code).with_detail(error.to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        if let Some(sqlite) = error.sqlite_error()
            && matches!(
                sqlite.code,
                ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase
            )
        {
            SQLITE_CORRUPTION.set(Some(sqlite.extended_code));
        }
        let code = match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => "db.busy",
            Some(ErrorCode::DiskFull) => "db.disk_full",
            Some(ErrorCode::PermissionDenied) => "io.permission",
            Some(ErrorCode::ReadOnly)
                if SQLITE_ACCESS.get() == SqliteAccess::QueryOnly
                    && error
                        .sqlite_error()
                        .is_some_and(|error| error.extended_code == ffi::SQLITE_READONLY) =>
            {
                "internal.bug"
            }
            Some(ErrorCode::ReadOnly) if SQLITE_ACCESS.get() == SqliteAccess::IndexWrite => {
                "io.permission"
            }
            Some(ErrorCode::ReadOnly) => "vault.read_only",
            Some(ErrorCode::CannotOpen | ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => {
                "io.unreadable"
            }
            _ => "db.integrity",
        };
        Self::new(code).with_detail(error.to_string())
    }
}
