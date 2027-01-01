//! Các bất biến dùng chung khi đọc và ghi cấu trúc N2.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::common::{
    UtcMs,
    error::AppError,
    id::{ContextId, LibraryId, OpId, StoryId, VolumeId},
};
use crate::foundation::n1_vault::{archive::story_archived, object_registry::create_object};

pub(super) fn has_library_scope(conn: &Connection) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM scopes WHERE scope_kind = 'library')",
        [],
        |row| row.get(0),
    )?)
}

/// Cấp phạm vi và ngữ cảnh gốc cho kho trong giao dịch của bên gọi.
pub(in crate::foundation) fn ensure_library_scope(
    tx: &Transaction<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    // Kho cũ có thể chưa có phạm vi để N6 đọc bộ mặc định Thư viện.
    if !has_library_scope(tx)? {
        let library_id = LibraryId::new();
        create_object(tx, library_id.0, "library", None, now)?;
        tx.execute(
            "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms)
             VALUES (?1, 'library', ?2)",
            params![library_id.to_bytes(), now],
        )?;
        let context_id = ContextId::new();
        create_object(tx, context_id.0, "context", Some(library_id.0), now)?;
        tx.execute(
            "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
             VALUES (?1, ?2, 'library', ?3)",
            params![context_id.to_bytes(), library_id.to_bytes(), now],
        )?;
    }
    Ok(())
}

pub(super) fn require_active(conn: &Connection, id: Uuid, kind: &str) -> Result<(), AppError> {
    let lifecycle = conn
        .query_row(
            "SELECT lifecycle FROM objects
             WHERE object_id = ?1 AND kind = ?2 AND presence = 'present'",
            params![id.as_bytes(), kind],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    match lifecycle.as_deref() {
        Some("active") => Ok(()),
        Some("archived") if kind == "story" => Err(story_archived(id)),
        Some("archived") => Err(AppError::new("notfound.archived")),
        _ => Err(AppError::new("notfound.object")),
    }
}

/// Phạm vi chứa mục còn dùng được. Truyện ở Lưu trữ trả `notfound.archived` kèm ID Truyện: cất Truyện không đổi
/// trạng thái từng mục, nên chỉ xem mục là chưa đủ (P-G31).
pub(super) fn require_scope_in_use(conn: &Connection, scope: Uuid) -> Result<(), AppError> {
    let archived: bool = conn
        .query_row(
            "SELECT lifecycle = 'archived' FROM objects WHERE object_id = ?1",
            [scope.as_bytes()],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if archived {
        return Err(story_archived(scope));
    }
    Ok(())
}

pub(super) fn story_context(
    conn: &Connection,
    story_id: StoryId,
    context_id: Option<ContextId>,
) -> Result<ContextId, AppError> {
    require_active(conn, story_id.0, "story")?;
    if let Some(id) = context_id {
        require_active(conn, id.0, "context")?;
    }
    let context: Option<[u8; 16]> = conn
        .query_row(
            "SELECT c.context_id FROM contexts c JOIN objects o ON o.object_id = c.context_id
             WHERE c.scope_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present'
               AND CASE WHEN ?2 IS NULL THEN c.context_kind = 'main' ELSE c.context_id = ?2 END",
            params![story_id.to_bytes(), context_id.map(|id| id.to_bytes())],
            |row| row.get(0),
        )
        .optional()?;
    context.map(ContextId::from_bytes).ok_or_else(|| {
        if context_id.is_some() {
            AppError::new("input.invalid").with_detail("Context belongs to another story")
        } else {
            AppError::new("db.integrity").with_detail("Story has no active main context")
        }
    })
}

pub(super) fn require_volume(
    conn: &Connection,
    story_id: StoryId,
    volume_id: VolumeId,
) -> Result<(), AppError> {
    require_active(conn, volume_id.0, "volume")?;
    let owner = conn
        .query_row(
            "SELECT story_id FROM volumes WHERE volume_id = ?1 AND detached = 0",
            [volume_id.to_bytes()],
            |row| row.get::<_, [u8; 16]>(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if owner != story_id.to_bytes() {
        return Err(AppError::new("input.invalid").with_detail("Volume belongs to another story"));
    }
    Ok(())
}

// ID đối tượng do N2 cấp từ op_id, còn lại trong sổ cả sau khi xóa.
pub(super) fn creation_recorded(
    tx: &Transaction<'_>,
    op_id: OpId,
    kind: &str,
    story_id: StoryId,
) -> Result<bool, AppError> {
    let previous = tx
        .query_row(
            "SELECT kind = ?2 AND owner_scope_id IS ?3 FROM objects WHERE object_id = ?1",
            params![op_id.to_bytes(), kind, story_id.to_bytes()],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    match previous {
        Some(true) => Ok(true),
        Some(false) => Err(AppError::new("conflict.state").with_detail("op_id already used")),
        None => Ok(false),
    }
}

// Hợp đồng giao tiếp §3 dùng khóa phân số, so theo cùng thứ tự byte với SQLite.
pub(super) fn sort_key_between(
    lower: Option<&str>,
    mut upper: Option<&str>,
) -> Result<String, AppError> {
    const FIRST: u8 = b'!';
    const LAST: u8 = b'~';
    let lower = lower.unwrap_or_default();
    if upper.is_some_and(|upper| lower >= upper || upper.ends_with(char::from(FIRST)))
        || !lower
            .bytes()
            .chain(upper.into_iter().flat_map(str::bytes))
            .all(|byte| (FIRST..=LAST).contains(&byte))
    {
        return Err(AppError::new("db.integrity").with_detail("Invalid fractional sort keys"));
    }

    let mut key = String::new();
    let width = lower.len().max(upper.map_or(0, str::len));
    for index in 0..=width {
        let left = lower.as_bytes().get(index).copied().unwrap_or(FIRST);
        let right = upper
            .and_then(|upper| upper.as_bytes().get(index))
            .copied()
            .unwrap_or(LAST);
        if right > left + 1 {
            key.push(char::from(left + (right - left) / 2));
            return Ok(key);
        }
        key.push(char::from(left));
        if right > left {
            upper = None;
        }
    }
    Err(AppError::new("internal.bug").with_detail("Fractional sort key exhausted"))
}

/// Đọc Thư viện của kho đang mở. Kho trống chưa có Thư viện trả None, lỗi đọc theo Vault.
pub fn library_scope_id(
    vault: &crate::foundation::n1_vault::storage::Vault,
) -> Result<Option<LibraryId>, AppError> {
    use crate::foundation::n1_vault::storage::DbFile;
    vault.read(DbFile::Workspace, |conn| {
        conn.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get(0).map(LibraryId::from_bytes),
        )
        .optional()
        .map_err(Into::into)
    })
}
