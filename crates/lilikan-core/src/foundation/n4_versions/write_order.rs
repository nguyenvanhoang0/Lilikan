//! Thứ tự ghi bền của các revision trong Workspace.

use rusqlite::{Connection, Transaction};

use crate::common::error::AppError;

/// Chọn khóa thứ tự trong lược đồ hiện hành. Kho chỉ đọc có thể chưa chạy
/// migration, nên tiếp tục đọc theo thứ tự cũ cho đến khi nâng được kho.
pub(crate) fn revision_write_order(conn: &Connection) -> Result<&'static str, AppError> {
    let installed = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('doc_revisions') WHERE name = 'write_seq')",
        [],
        |row| row.get(0),
    )?;
    Ok(if installed { "write_seq" } else { "rowid" })
}

/// Cấp khóa trong giao dịch ghi revision. Dùng cùng dãy trong Workspace để
/// ngân sách lịch sử vẫn xét thứ tự ghi giữa các Doc của kho.
pub(in crate::foundation) fn next_write_seq(tx: &Transaction<'_>) -> Result<i64, AppError> {
    let last: i64 = tx.query_row(
        "SELECT COALESCE(MAX(write_seq), 0) FROM doc_revisions",
        [],
        |row| row.get(0),
    )?;
    last.checked_add(1).ok_or_else(|| {
        AppError::new("db.integrity").with_detail("Revision write sequence overflow")
    })
}
