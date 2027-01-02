//! Biên nhận của lượt nhập tệp rời. Ghi và đọc trong giao dịch của bên điều phối lượt nhập.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError, id::OpId};

/// Nguồn và kết quả của một lượt nhập. N1 giữ nguyên `result`, không đọc nghĩa bên trong.
pub(in crate::foundation) struct FileImportReceipt<'a> {
    /// Mã lượt nhập, cũng là mã việc nền.
    pub import_id: OpId,
    /// `docx`, `md` hoặc `txt`.
    pub source_kind: &'a str,
    pub source_name: &'a str,
    /// SHA-256 (hex) của các tệp nguồn.
    pub source_hash: &'a str,
    pub target_scope_id: Uuid,
    pub result: &'a Value,
}

/// Ghi biên nhận; việc nền `import_id` phải có từ trước.
pub(in crate::foundation) fn record_file_import(
    tx: &Transaction<'_>,
    receipt: &FileImportReceipt<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO import_receipts
         (receipt_id, job_id, source_kind, source_name, source_hash, target_scope_id, result, imported_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            Uuid::new_v4().as_bytes(),
            receipt.import_id.to_bytes(),
            receipt.source_kind,
            receipt.source_name,
            receipt.source_hash,
            receipt.target_scope_id.as_bytes(),
            receipt.result.to_string(),
            now,
        ],
    )?;
    Ok(())
}

/// `result` của lượt nhập tệp `import_id`; `None` khi không có lượt đó hoặc là lượt nhập gói.
/// Không đọc được JSON thì `db.integrity`.
pub(in crate::foundation) fn file_import_result(
    conn: &Connection,
    import_id: OpId,
) -> Result<Option<Value>, AppError> {
    let result: Option<String> = conn
        .query_row(
            "SELECT result FROM import_receipts
             WHERE job_id = ?1 AND source_kind IN ('docx', 'md', 'txt')",
            [import_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    result
        .map(|result| serde_json::from_str(&result))
        .transpose()
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}
