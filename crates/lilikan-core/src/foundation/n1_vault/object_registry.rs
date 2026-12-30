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
    let owner = owner_for_kind(kind).ok_or_else(|| {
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

/// Đổi phạm vi sở hữu của đối tượng đang có trong giao dịch của bên gọi.
/// Trả `conflict.state` nếu đối tượng không còn thuộc phạm vi nguồn.
pub(in crate::foundation) fn reassign_owner_scope(
    tx: &Transaction<'_>,
    object_id: Uuid,
    from_scope_id: Uuid,
    to_scope_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    if tx.execute(
        "UPDATE objects SET owner_scope_id = ?3, updated_utc_ms = ?4
         WHERE object_id = ?1 AND owner_scope_id = ?2",
        params![
            object_id.as_bytes(),
            from_scope_id.as_bytes(),
            to_scope_id.as_bytes(),
            now
        ],
    )? != 1
    {
        return Err(AppError::new("conflict.state")
            .with_detail(format!("Object {object_id} belongs to another scope")));
    }
    Ok(())
}

/// Ghi giờ sửa của đối tượng đang dùng. Giờ mới luôn khác giờ tạo, kể cả khi sửa trong cùng mili giây,
/// để bên gọi phân biệt được đối tượng đã sửa với đối tượng vừa tạo.
pub(in crate::foundation) fn touch_object(
    tx: &Transaction<'_>,
    object_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    let count = tx.execute(
        "UPDATE objects SET updated_utc_ms = ?2 + (?2 = created_utc_ms)
         WHERE object_id = ?1 AND lifecycle = 'active' AND presence = 'present'",
        params![object_id.as_bytes(), now],
    )?;
    require_active_change(count, object_id)
}

/// Bỏ một đối tượng đang dùng mà không qua Lưu trữ, giữ dòng sổ làm dấu cho tham chiếu cũ.
/// Bên gọi phải tự kiểm không còn gì trỏ tới. Đối tượng không còn dùng được trả `conflict.state`.
pub(in crate::foundation) fn purge_unused_object(
    tx: &Transaction<'_>,
    object_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    let count = tx.execute(
        "UPDATE objects SET lifecycle = 'purged_stub', updated_utc_ms = ?2
         WHERE object_id = ?1 AND lifecycle = 'active' AND presence = 'present'",
        params![object_id.as_bytes(), now],
    )?;
    require_active_change(count, object_id)
}

fn require_active_change(count: usize, object_id: Uuid) -> Result<(), AppError> {
    if count != 1 {
        return Err(AppError::new("conflict.state")
            .with_detail(format!("Object {object_id} is not active")));
    }
    Ok(())
}

/// Trạng thái cục bộ của bản ghi khớp ID khi xem trước.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportLocalState {
    Present,
    Placeholder,
    Purged,
}

impl Object {
    pub(super) fn import_state(&self) -> Option<ImportLocalState> {
        match (self.lifecycle.as_str(), self.presence.as_str()) {
            ("purged_stub", _) => Some(ImportLocalState::Purged),
            ("active", "outside_package") => Some(ImportLocalState::Placeholder),
            (_, "present") => Some(ImportLocalState::Present),
            _ => None,
        }
    }

    pub(super) fn check_identity(&self, kind: &str, owner_part: &str) -> Result<(), AppError> {
        if self.kind != kind || self.owner_part != owner_part {
            return Err(AppError::new("db.integrity").with_detail(format!(
                "Conflicting kind or owner for object {}",
                self.object_id
            )));
        }
        Ok(())
    }
}

pub(super) fn owner_for_kind(kind: &str) -> Option<&'static str> {
    OBJECT_OWNERS
        .iter()
        .find_map(|(code, owner)| (*code == kind).then_some(*owner))
}

pub(super) fn ensure_external_object(
    tx: &Transaction<'_>,
    endpoint: &super::package::ExternalObject,
    now: UtcMs,
) -> Result<bool, AppError> {
    let owner = owner_for_kind(&endpoint.kind).ok_or_else(|| {
        AppError::new("input.invalid").with_detail(format!("Unknown kind: {}", endpoint.kind))
    })?;
    let scope = if let Some(scope) = endpoint.owner_scope_id {
        tx.query_row(
            "SELECT scope_id FROM scopes WHERE scope_id = ?1",
            [scope.as_bytes()],
            |row| uuid_at(row, 0),
        )
        .optional()?
    } else {
        None
    };
    let lifecycle = if endpoint.purged {
        "purged_stub"
    } else {
        "active"
    };
    let count = if let Some(local) = read_object(tx, endpoint.id)? {
        local.check_identity(&endpoint.kind, owner)?;
        if local.import_state() == Some(ImportLocalState::Placeholder) {
            tx.execute(
                "UPDATE objects SET owner_scope_id = coalesce(owner_scope_id, ?2), lifecycle = ?3
                 WHERE object_id = ?1 AND (lifecycle <> ?3 OR (owner_scope_id IS NULL AND ?2 IS NOT NULL))",
                params![endpoint.id.as_bytes(), scope.as_ref().map(Uuid::as_bytes), lifecycle],
            )?
        } else {
            0
        }
    } else {
        tx.execute(
            "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, lifecycle,
                                  presence, created_utc_ms, updated_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, 'outside_package', ?6, ?6)",
            params![
                endpoint.id.as_bytes(),
                endpoint.kind,
                owner,
                scope.as_ref().map(Uuid::as_bytes),
                lifecycle,
                now
            ],
        )?
    };
    Ok(count != 0)
}

pub(super) fn reconnect_object(
    tx: &Transaction<'_>,
    local: &Object,
    incoming: &Object,
    now: UtcMs,
) -> Result<(), AppError> {
    local.check_identity(&incoming.kind, &incoming.owner_part)?;
    if local.owner_scope_id.is_some() && local.owner_scope_id != incoming.owner_scope_id {
        return Err(AppError::new("db.integrity")
            .with_detail(format!("Conflicting scope for object {}", local.object_id)));
    }
    let changed = tx.execute(
        "UPDATE objects SET presence = 'present', owner_scope_id = ?2,
             created_utc_ms = ?3, updated_utc_ms = ?4, lifecycle = ?5, archive_op_id = ?6
         WHERE object_id = ?1 AND presence = 'outside_package' AND lifecycle = 'active'",
        params![
            local.object_id.as_bytes(),
            incoming.owner_scope_id.as_ref().map(Uuid::as_bytes),
            incoming.created_utc_ms,
            incoming.updated_utc_ms,
            incoming.lifecycle,
            incoming.archive_op_id.as_ref().map(Uuid::as_bytes),
        ],
    )?;
    if changed != 1 {
        return Err(AppError::new("db.integrity").with_detail(format!(
            "Object {} is no longer reconnectable",
            local.object_id
        )));
    }
    if incoming.lifecycle != "purged_stub" {
        crate::foundation::n2_library::review::resolve_shared_ref_missing(
            tx,
            local.object_id,
            now,
        )?;
    }
    Ok(())
}

pub(super) fn library_scope(conn: &Connection) -> Result<Option<Uuid>, AppError> {
    Ok(conn
        .query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| uuid_at(row, 0),
        )
        .optional()?)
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
