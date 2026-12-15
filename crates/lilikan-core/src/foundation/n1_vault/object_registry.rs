//! Sổ đối tượng do N1 ghi. Bản ghi chi tiết vẫn do phần sở hữu ghi trong cùng giao dịch.

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use uuid::Uuid;

use super::catalog::OBJECT_OWNERS;
use super::storage::{DbFile, Vault};
use crate::common::{UtcMs, error::AppError};

/// Dòng trong sổ đối tượng, kể cả dấu tham chiếu sau khi xóa vĩnh viễn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub object_id: Uuid,
    pub kind: String,
    pub owner_part: String,
    pub owner_scope_id: Option<Uuid>,
    pub lifecycle: String,
    pub archive_op_id: Option<Uuid>,
    pub presence: String,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
}

/// Đăng ký ID do phần sở hữu cấp trong giao dịch ghi kho. Chủ được lấy theo loại.
/// Loại lạ trả `input.invalid`; ID trùng hoặc tham chiếu phạm vi sai trả `db.integrity`.
pub fn create_object(
    tx: &Transaction<'_>,
    object_id: Uuid,
    kind: &str,
    owner_scope_id: Option<Uuid>,
    now: UtcMs,
) -> Result<(), AppError> {
    let owner = OBJECT_OWNERS
        .iter()
        .find_map(|(code, owner)| (*code == kind).then_some(*owner))
        .ok_or_else(|| {
            AppError::new("input.invalid").with_detail(format!("Unknown kind: {kind}"))
        })?;
    tx.execute(
        "INSERT INTO objects
            (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![
            object_id.as_bytes(),
            kind,
            owner,
            owner_scope_id.as_ref().map(Uuid::as_bytes),
            now
        ],
    )?;
    Ok(())
}

impl Vault {
    /// Đọc sổ theo ID. Trả `None` nếu chưa đăng ký, và lỗi `db.*` nếu SQLite lỗi.
    pub fn read_object(&self, object_id: Uuid) -> Result<Option<Object>, AppError> {
        self.read(DbFile::Workspace, |conn| read_object(conn, object_id))
    }
}

/// Đọc một đăng ký đối tượng trong giao dịch của bên gọi, trả `None` nếu chưa đăng ký.
pub(in crate::foundation) fn read_object(
    conn: &Connection,
    object_id: Uuid,
) -> Result<Option<Object>, AppError> {
    Ok(conn
        .query_row(
            "SELECT object_id, kind, owner_part, owner_scope_id, lifecycle, archive_op_id,
                    presence, created_utc_ms, updated_utc_ms
             FROM objects WHERE object_id = ?1",
            [object_id.as_bytes()],
            |row| {
                Ok(Object {
                    object_id: uuid_at(row, 0)?,
                    kind: row.get(1)?,
                    owner_part: row.get(2)?,
                    owner_scope_id: optional_uuid_at(row, 3)?,
                    lifecycle: row.get(4)?,
                    archive_op_id: optional_uuid_at(row, 5)?,
                    presence: row.get(6)?,
                    created_utc_ms: row.get(7)?,
                    updated_utc_ms: row.get(8)?,
                })
            },
        )
        .optional()?)
}

/// Kiểm phạm vi Truyện có đối tượng nào ngoài Truyện và ngữ cảnh gốc hay không.
/// Cả đối tượng đã lưu trữ hoặc xóa đều cho biết phạm vi từng có nội dung.
pub(in crate::foundation) fn has_other_story_objects(
    conn: &Connection,
    story_id: Uuid,
    root_context_id: Uuid,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM objects WHERE owner_scope_id = ?1
                         AND object_id NOT IN (?1, ?2))",
        params![story_id.as_bytes(), root_context_id.as_bytes()],
        |row| row.get(0),
    )?)
}

/// Kiểm tác giả đã thêm ghi chú tại Chương trong giao dịch của bên gọi.
pub(in crate::foundation) fn has_chapter_notes(
    conn: &Connection,
    chapter_id: Uuid,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM chapter_notes WHERE chapter_id = ?1)",
        [chapter_id.as_bytes()],
        |row| row.get(0),
    )?)
}

pub(super) fn uuid_at(row: &Row<'_>, index: usize) -> rusqlite::Result<Uuid> {
    row.get(index).map(Uuid::from_bytes)
}

pub(super) fn optional_uuid_at(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<Uuid>> {
    let bytes = row.get::<_, Option<[u8; 16]>>(index)?;
    Ok(bytes.map(Uuid::from_bytes))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn object_owners_match_catalog() {
        let catalog: toml::Value = toml::from_str(include_str!(
            "../../../../../docs/phat-trien/sqlite/danh_muc_ma.toml"
        ))
        .unwrap();
        let owners: BTreeMap<_, _> = catalog["kind"]
            .as_table()
            .unwrap()
            .iter()
            .map(|(kind, entry)| (kind.as_str(), entry["chu"].as_str().unwrap()))
            .collect();
        assert_eq!(owners, OBJECT_OWNERS.iter().copied().collect());
    }
}
