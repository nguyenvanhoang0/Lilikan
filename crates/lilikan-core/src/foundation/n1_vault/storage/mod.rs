//! Năm tệp SQLite của kho.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use std::{fs, io};

use rusqlite::{Connection, ErrorCode, OpenFlags, Transaction, TransactionBehavior, ffi};

use crate::common::error::AppError;

mod migration;

#[cfg(test)]
mod tests;

thread_local! {
    // Chỉ dùng khi chuyển lỗi SQLite của thao tác đồng bộ hiện tại sang AppError.
    static QUERY_ONLY: Cell<bool> = const { Cell::new(false) };
}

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
    fn name(self) -> &'static str {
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

/// Kho mở đúng một kết nối cho mỗi tệp.
pub struct Vault {
    workspace: Mutex<Connection>,
    journal: Mutex<Connection>,
    index: Mutex<Connection>,
    usage: Mutex<Connection>,
    diagnostics: Mutex<Connection>,
}

impl Vault {
    /// Tạo thư mục bản làm việc khi cần, rồi mở hoặc dựng năm tệp SQLite.
    /// Nếu migration lỗi, giữ các tệp đã dựng và trả lỗi của tệp đang mở.
    pub fn open(directory: impl AsRef<Path>) -> Result<Self, AppError> {
        let directory = directory.as_ref();
        fs::create_dir_all(directory).map_err(|error| {
            let detail = format!(
                "Failed to create workspace directory {}: {error}",
                directory.display()
            );
            AppError::from(error).with_detail(detail)
        })?;
        let open = |file| open_file(directory, file).map(Mutex::new);
        Ok(Self {
            workspace: open(DbFile::Workspace)?,
            journal: open(DbFile::Journal)?,
            index: open(DbFile::Index)?,
            usage: open(DbFile::Usage)?,
            diagnostics: open(DbFile::Diagnostics)?,
        })
    }

    /// Ghi trong một giao dịch. Bỏ mọi thay đổi khi hàm trả lỗi hoặc panic.
    pub fn write<T>(
        &self,
        file: DbFile,
        write: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.with_connection(file, false, |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let result = write(&tx)?;
            tx.commit()?;
            Ok(result)
        })
    }

    /// Đọc trong lúc giữ kết nối của tệp.
    /// Thao tác ghi bị `query_only` chặn và trả `internal.bug`.
    pub fn read<T>(
        &self,
        file: DbFile,
        read: impl FnOnce(&Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.with_connection(file, true, |conn| read(conn))
    }

    fn with_connection<T>(
        &self,
        file: DbFile,
        query_only: bool,
        operation: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let mutex = match file {
            DbFile::Workspace => &self.workspace,
            DbFile::Journal => &self.journal,
            DbFile::Index => &self.index,
            DbFile::Usage => &self.usage,
            DbFile::Diagnostics => &self.diagnostics,
        };
        let mut conn = mutex.lock().map_err(|error| {
            AppError::new("internal.bug").with_detail(format!("{}: {error}", file.name()))
        })?;
        // Transaction đã rollback khi unwind. Mở khóa trước khi tiếp tục panic
        // để các lần đọc và ghi kế tiếp vẫn dùng được kết nối này.
        let previous_query_only = QUERY_ONLY.replace(query_only);
        let result = catch_unwind(AssertUnwindSafe(|| {
            conn.pragma_update(None, "query_only", query_only)?;
            operation(&mut conn)
        }));
        QUERY_ONLY.set(previous_query_only);
        drop(conn);
        match result {
            Ok(result) => result,
            Err(panic) => resume_unwind(panic),
        }
    }
}

fn open_file(directory: &Path, file: DbFile) -> Result<Connection, AppError> {
    let path = directory.join(file.name());
    // Kiểm tệp có sẵn ở chế độ chỉ đọc trước khi SQLite có thể ghi hoặc phục hồi journal.
    if path.try_exists()? {
        let conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        validate_file(&conn, file)?;
    }
    let mut conn = Connection::open(path)?;
    validate_file(&conn, file)?;
    // Thiết kế SQLite §3 quy định thời gian chờ cho workspace và journal.
    if matches!(file, DbFile::Workspace | DbFile::Journal) {
        conn.busy_timeout(Duration::from_millis(5000))?;
        conn.pragma_update(None, "trusted_schema", false)?;
    }
    // journal_mode trả về chế độ thực tế, có thể khác chế độ yêu cầu.
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(AppError::new("db.integrity")
            .with_detail(format!("{}: journal_mode={mode}", file.name())));
    }
    // Thiết kế SQLite §3 cho phép mất lô cuối ở bốn tệp phụ nếu mất điện.
    let synchronous = match file {
        DbFile::Workspace => "FULL",
        _ => "NORMAL",
    };
    conn.pragma_update(None, "synchronous", synchronous)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    migration::apply(&mut conn, file)?;
    Ok(conn)
}

fn validate_file(conn: &Connection, file: DbFile) -> Result<(), AppError> {
    let application_id: i32 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
    if application_id == file.application_id() {
        return Ok(());
    }
    // Thiết kế SQLite §3: nếu migration đầu rollback thì cả ID lẫn schema đều rỗng.
    if application_id == 0 {
        let empty = conn.query_row(
            "SELECT NOT EXISTS (SELECT 1 FROM sqlite_schema)",
            [],
            |row| row.get(0),
        )?;
        if empty {
            return Ok(());
        }
    }
    Err(AppError::new("io.unreadable")
        .with_detail(format!("{}: application_id={application_id}", file.name())))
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
        let code = match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => "db.busy",
            Some(ErrorCode::DiskFull) => "db.disk_full",
            Some(ErrorCode::PermissionDenied) => "io.permission",
            Some(ErrorCode::ReadOnly)
                if QUERY_ONLY.get()
                    && error
                        .sqlite_error()
                        .is_some_and(|error| error.extended_code == ffi::SQLITE_READONLY) =>
            {
                "internal.bug"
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
