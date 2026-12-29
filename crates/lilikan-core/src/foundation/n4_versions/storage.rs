//! Đọc đầu và quyền khả dụng của Doc cho các ca dùng N4 trong cùng giao dịch.

use rusqlite::{Connection, Error, OptionalExtension, Row, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use crate::common::{
    UtcMs,
    error::AppError,
    id::{ContextId, DocId, LibraryId, OpId, StoryId, VolumeId},
};

use super::{Revision, find_visible_revision};
use crate::foundation::{
    n1_vault::core_events::{NewCoreEvent, append_core_event},
    n6_framework::configuration::{ScopeTarget, read_scope_setting_including_archived},
};

pub(super) struct Head {
    pub(super) context_id: ContextId,
    pub(super) doc_id: DocId,
    pub(super) scope_id: Option<Uuid>,
    pub(super) main_version_id: Uuid,
    pub(super) main_auto: bool,
    pub(super) working_revision_id: Uuid,
    pub(super) last_content_write_utc_ms: Option<UtcMs>,
}

/// Kiểm Doc có đầu làm việc trong ngữ cảnh đã chọn, kể cả nếu đã lưu trữ.
pub(in crate::foundation) fn has_doc_head(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2)",
        params![context_id.to_bytes(), doc_id.to_bytes()],
        |row| row.get(0),
    )?)
}

pub(super) fn read_head(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Head, AppError> {
    let (state, head) = conn
        .query_row(
            "SELECT CASE
                WHEN doc.lifecycle = 'archived' OR context.lifecycle = 'archived' THEN 'archived'
                WHEN doc.lifecycle = 'active' AND doc.presence = 'present'
                 AND context.lifecycle = 'active' AND context.presence = 'present' THEN 'active'
                ELSE 'missing'
             END, doc.owner_scope_id, h.main_version_id, h.main_auto, h.working_revision_id,
                 h.last_content_write_utc_ms
             FROM doc_heads AS h
             JOIN objects AS doc ON doc.object_id = h.doc_id
             JOIN objects AS context ON context.object_id = h.context_id
             WHERE h.context_id = ?1 AND h.doc_id = ?2",
            params![context_id.to_bytes(), doc_id.to_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    Head {
                        context_id,
                        doc_id,
                        scope_id: optional_uuid_at(row, 1)?,
                        main_version_id: uuid_at(row, 2)?,
                        main_auto: row.get(3)?,
                        working_revision_id: uuid_at(row, 4)?,
                        last_content_write_utc_ms: row.get(5)?,
                    },
                ))
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    match state.as_str() {
        "active" => Ok(head),
        "archived" => Err(AppError::new("notfound.archived")),
        _ => Err(AppError::new("notfound.object")),
    }
}

pub(super) fn read_tip(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
    version_id: Uuid,
) -> Result<Uuid, AppError> {
    let (revision_id, lifecycle, presence) = conn
        .query_row(
            "SELECT t.revision_id, o.lifecycle, o.presence
             FROM doc_version_tips AS t JOIN objects AS o ON o.object_id = t.version_id
             WHERE t.context_id = ?1 AND t.doc_id = ?2 AND t.version_id = ?3",
            params![
                context_id.to_bytes(),
                doc_id.to_bytes(),
                version_id.as_bytes()
            ],
            |row| {
                Ok((
                    uuid_at(row, 0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    match (lifecycle.as_str(), presence.as_str()) {
        ("active", "present") => Ok(revision_id),
        ("archived", _) => Err(AppError::new("notfound.archived")),
        _ => Err(AppError::new("notfound.object")),
    }
}

pub(super) fn read_source(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
    revision_id: Uuid,
) -> Result<Revision, AppError> {
    let source = find_visible_revision(conn, context_id, doc_id, revision_id)?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    read_tip(conn, context_id, doc_id, source.version_id)?;
    Ok(source)
}

/// Đọc chế độ tự động hiệu lực theo vị trí Doc trong giao dịch đang ghi.
/// Quyển ở Lưu trữ vẫn đọc được, vì Doc của Chương trong đó còn nhận chữ.
/// Giá trị đã lưu sai kiểu trả `db.integrity`.
pub(super) fn read_main_auto(tx: &Transaction<'_>, head: &Head) -> Result<bool, AppError> {
    let (scope, is_library, volume, has_library) = tx.query_row(
        "SELECT c.scope_id, s.scope_kind = 'library',
                coalesce(p.volume_id, cp.volume_id),
                EXISTS(SELECT 1 FROM scopes WHERE scope_kind = 'library')
         FROM contexts c JOIN scopes s USING (scope_id)
         LEFT JOIN doc_placements p ON p.context_id = c.context_id AND p.doc_id = ?2
         LEFT JOIN chapter_docs cd ON cd.context_id = c.context_id AND cd.doc_id = ?2
         LEFT JOIN chapter_placements cp ON (cp.context_id, cp.chapter_id) = (cd.context_id, cd.chapter_id)
         WHERE c.context_id = ?1",
        params![head.context_id.to_bytes(), head.doc_id.to_bytes()],
        |row| Ok((uuid_at(row, 0)?, row.get::<_, bool>(1)?, optional_uuid_at(row, 2)?, row.get::<_, bool>(3)?)),
    )?;
    let target = has_library.then_some(match volume {
        Some(id) => ScopeTarget::Volume(VolumeId(id)),
        None if is_library => ScopeTarget::Library(LibraryId(scope)),
        None => ScopeTarget::Story(StoryId(scope)),
    });
    read_scope_setting_including_archived(tx, target, "ver.main_auto")?
        .as_bool()
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid ver.main_auto setting"))
}

pub(super) fn uuid_at(row: &Row<'_>, column: usize) -> Result<Uuid, Error> {
    row.get(column).map(Uuid::from_bytes)
}

pub(super) fn optional_uuid_at(row: &Row<'_>, column: usize) -> Result<Option<Uuid>, Error> {
    row.get::<_, Option<[u8; 16]>>(column)
        .map(|id| id.map(Uuid::from_bytes))
}

pub(super) fn publish_doc_event(
    tx: &Transaction<'_>,
    head: &Head,
    event_kind: &str,
    revision_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind,
            scope_id: head.scope_id,
            context_id: Some(head.context_id.0),
            object_id: Some(head.doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({ "revision_id": revision_id, "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}
