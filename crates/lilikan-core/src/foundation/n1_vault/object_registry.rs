//! Sổ đối tượng do N1 ghi. Bản ghi chi tiết vẫn do phần sở hữu ghi trong cùng giao dịch.

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use uuid::Uuid;

use super::storage::{DbFile, Vault};
use crate::common::{UtcMs, error::AppError};

// Đối chiếu mục [kind] của danh_muc_ma.toml trong bộ thử.
const OBJECT_OWNERS: &[(&str, &str)] = &[
    ("library", "n2"),
    ("story", "n2"),
    ("context", "n2"),
    ("volume", "n2"),
    ("chapter", "n2"),
    ("asset", "n2"),
    ("doc", "n3"),
    ("doc_version", "n4"),
    ("idea", "m01_idea"),
    ("wiki_profile", "m02_wiki"),
    ("rel_type", "m03_rel"),
    ("rel_relation", "m03_rel"),
    ("rel_rank_system", "m03_rel"),
    ("rel_skill_tree", "m03_rel"),
    ("tl_scene", "m04_tl"),
    ("cal_calendar", "m05_cal"),
    ("cal_event", "m05_cal"),
    ("prop_proposition", "m06_prop"),
    ("pub_target", "m09_pub"),
];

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

pub(super) fn read_object(conn: &Connection, object_id: Uuid) -> Result<Option<Object>, AppError> {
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
