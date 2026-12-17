//! Dấu nguồn của đối tượng do N1 ghi trong giao dịch nghiệp vụ của bên gọi.

use rusqlite::{Transaction, params};
use uuid::Uuid;

use super::object_registry::{optional_uuid_at, uuid_at};
use crate::common::{UtcMs, error::AppError, id::OpId};

/// Thao tác đã tạo dấu nguồn theo bảng `provenance`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProvenanceOperation {
    Copy,
    Move,
    Import,
    Branch,
    Merge,
}

impl ProvenanceOperation {
    fn code(self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Move => "move",
            Self::Import => "import",
            Self::Branch => "branch",
            Self::Merge => "merge",
        }
    }
}

/// Dữ liệu bên gọi cung cấp sau khi tạo hoặc cập nhật đích.
pub struct NewProvenance<'a> {
    pub dest_object_id: Uuid,
    pub source_object_id: Option<Uuid>,
    pub source_kind: Option<&'a str>,
    pub source_vault_id: Option<Uuid>,
    pub source_revision_id: Option<Uuid>,
    pub operation_kind: ProvenanceOperation,
    pub operation_id: OpId,
    pub recorded_utc_ms: UtcMs,
}

/// Một dấu nguồn đã ghi, kể cả bản ghi cũ không có mã thao tác.
#[derive(Debug, PartialEq, Eq)]
pub struct Provenance {
    pub provenance_id: Uuid,
    pub dest_object_id: Uuid,
    pub source_object_id: Option<Uuid>,
    pub source_kind: Option<String>,
    pub source_vault_id: Option<Uuid>,
    pub source_revision_id: Option<Uuid>,
    pub operation_kind: String,
    pub operation_id: Option<OpId>,
    pub recorded_utc_ms: UtcMs,
}

/// Ghi dấu nguồn trong giao dịch của bên gọi; cùng đích và mã thao tác giữ nguyên dấu đầu.
/// Nguồn có thể thuộc kho khác. Đích chưa đăng ký trả `db.integrity`.
pub fn record_provenance(tx: &Transaction<'_>, entry: &NewProvenance<'_>) -> Result<(), AppError> {
    // Kiểm gửi lại trong cùng câu ghi vì DDL cho phép nhiều dấu nguồn trên một đích.
    tx.execute(
        "INSERT INTO provenance (
            provenance_id, dest_object_id, source_object_id, source_kind, source_vault_id,
            source_revision_id, operation_kind, operation_id, recorded_utc_ms
         ) SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9
         WHERE NOT EXISTS (
             SELECT 1 FROM provenance WHERE dest_object_id = ?2 AND operation_id = ?8
         )",
        params![
            Uuid::new_v4().as_bytes(),
            entry.dest_object_id.as_bytes(),
            entry.source_object_id.as_ref().map(Uuid::as_bytes),
            entry.source_kind,
            entry.source_vault_id.as_ref().map(Uuid::as_bytes),
            entry.source_revision_id.as_ref().map(Uuid::as_bytes),
            entry.operation_kind.code(),
            entry.operation_id.to_bytes(),
            entry.recorded_utc_ms,
        ],
    )?;
    Ok(())
}

/// Đọc toàn bộ dấu nguồn của một đích theo thời điểm ghi rồi ID.
/// Trả danh sách rỗng nếu chưa có dấu. Lỗi SQLite đi qua `AppError`.
pub fn list_provenance(
    tx: &Transaction<'_>,
    dest_object_id: Uuid,
) -> Result<Vec<Provenance>, AppError> {
    let mut stmt = tx.prepare(
        "SELECT provenance_id, dest_object_id, source_object_id, source_kind, source_vault_id,
                source_revision_id, operation_kind, operation_id, recorded_utc_ms
         FROM provenance WHERE dest_object_id = ?1 ORDER BY recorded_utc_ms, provenance_id",
    )?;
    let entries = stmt
        .query_map([dest_object_id.as_bytes()], |row| {
            Ok(Provenance {
                provenance_id: uuid_at(row, 0)?,
                dest_object_id: uuid_at(row, 1)?,
                source_object_id: optional_uuid_at(row, 2)?,
                source_kind: row.get(3)?,
                source_vault_id: optional_uuid_at(row, 4)?,
                source_revision_id: optional_uuid_at(row, 5)?,
                operation_kind: row.get(6)?,
                operation_id: optional_uuid_at(row, 7)?.map(OpId),
                recorded_utc_ms: row.get(8)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(entries)
}
