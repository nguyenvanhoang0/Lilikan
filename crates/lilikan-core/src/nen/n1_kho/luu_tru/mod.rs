//! Năm tệp SQLite của kho.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, Transaction, TransactionBehavior};

use crate::chung::loi::AppError;

mod migration;

#[cfg(test)]
mod thu;

/// Tệp SQLite được chọn cho một thao tác.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tep {
    Workspace,
    Journal,
    Index,
    Usage,
    Diagnostics,
}

impl Tep {
    fn ten(self) -> &'static str {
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
pub struct Kho {
    workspace: Mutex<Connection>,
    journal: Mutex<Connection>,
    index: Mutex<Connection>,
    usage: Mutex<Connection>,
    diagnostics: Mutex<Connection>,
}

impl Kho {
    /// Mở hoặc dựng năm tệp SQLite trong thư mục kho đã có.
    pub fn mo(thu_muc: impl AsRef<Path>) -> Result<Self, AppError> {
        let thu_muc = thu_muc.as_ref();
        let mo = |tep| mo_tep(thu_muc, tep).map(Mutex::new);
        Ok(Self {
            workspace: mo(Tep::Workspace)?,
            journal: mo(Tep::Journal)?,
            index: mo(Tep::Index)?,
            usage: mo(Tep::Usage)?,
            diagnostics: mo(Tep::Diagnostics)?,
        })
    }

    /// Ghi trong một giao dịch. Bỏ mọi thay đổi khi hàm trả lỗi hoặc panic.
    pub fn ghi<T>(
        &self,
        tep: Tep,
        ghi: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.voi_ket_noi(tep, |conn| {
            conn.pragma_update(None, "query_only", false)?;
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let ket_qua = ghi(&tx)?;
            tx.commit()?;
            Ok(ket_qua)
        })
    }

    /// Đọc trong lúc giữ kết nối của tệp. Closure dùng kết nối được truyền vào.
    pub fn doc<T>(
        &self,
        tep: Tep,
        doc: impl FnOnce(&Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.voi_ket_noi(tep, |conn| {
            conn.pragma_update(None, "query_only", true)?;
            doc(conn)
        })
    }

    fn voi_ket_noi<T>(
        &self,
        tep: Tep,
        thao_tac: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let mutex = match tep {
            Tep::Workspace => &self.workspace,
            Tep::Journal => &self.journal,
            Tep::Index => &self.index,
            Tep::Usage => &self.usage,
            Tep::Diagnostics => &self.diagnostics,
        };
        let mut conn = mutex.lock().map_err(|loi| {
            AppError::new("internal.bug").voi_chi_tiet(format!("{}: {loi}", tep.ten()))
        })?;
        // Transaction đã rollback khi unwind. Mở khóa trước khi tiếp tục panic
        // để các lần đọc và ghi kế tiếp vẫn dùng được kết nối này.
        let ket_qua = catch_unwind(AssertUnwindSafe(|| thao_tac(&mut conn)));
        drop(conn);
        match ket_qua {
            Ok(ket_qua) => ket_qua,
            Err(panic) => resume_unwind(panic),
        }
    }
}

fn mo_tep(thu_muc: &Path, tep: Tep) -> Result<Connection, AppError> {
    let mut conn = Connection::open(thu_muc.join(tep.ten()))?;
    // Thiết kế SQLite §3 quy định thời gian chờ cho workspace và journal.
    if matches!(tep, Tep::Workspace | Tep::Journal) {
        conn.busy_timeout(Duration::from_millis(5000))?;
        conn.pragma_update(None, "trusted_schema", false)?;
    }
    kiem_tep(&conn, tep)?;
    // journal_mode trả về chế độ thực tế, có thể khác chế độ yêu cầu.
    let che_do: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !che_do.eq_ignore_ascii_case("wal") {
        return Err(AppError::new("db.integrity")
            .voi_chi_tiet(format!("{}: journal_mode={che_do}", tep.ten())));
    }
    conn.pragma_update(None, "synchronous", "FULL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    migration::chay(&mut conn, tep)?;
    Ok(conn)
}

fn kiem_tep(conn: &Connection, tep: Tep) -> Result<(), AppError> {
    let application_id: i32 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
    if application_id == tep.application_id() {
        return Ok(());
    }
    if application_id == 0 {
        let rong = conn.query_row(
            "SELECT NOT EXISTS (SELECT 1 FROM sqlite_schema)",
            [],
            |row| row.get(0),
        )?;
        if rong {
            return Ok(());
        }
    }
    Err(AppError::new("io.unreadable")
        .voi_chi_tiet(format!("{}: application_id={application_id}", tep.ten())))
}

impl From<rusqlite::Error> for AppError {
    fn from(loi: rusqlite::Error) -> Self {
        let ma = match loi.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => "db.busy",
            Some(ErrorCode::DiskFull) => "db.disk_full",
            Some(ErrorCode::PermissionDenied) => "io.permission",
            Some(ErrorCode::ReadOnly) => "vault.read_only",
            Some(ErrorCode::CannotOpen | ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => {
                "io.unreadable"
            }
            _ => "db.integrity",
        };
        Self::new(ma).voi_chi_tiet(loi.to_string())
    }
}
