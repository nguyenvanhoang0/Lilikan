//! Lịch sử và sự kiện cấu trúc dùng chung cho Truyện, Quyển và Chương.

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::core_events::{NewCoreEvent, append_core_event},
};

pub(super) struct Change {
    pub object_id: Uuid,
    pub kind: &'static str,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub neighbors: Option<Value>,
}

pub(super) fn move_recorded(
    tx: &Transaction<'_>,
    op_id: OpId,
    chapter_id: Uuid,
) -> Result<bool, AppError> {
    let previous = tx
        .query_row(
            "SELECT s.op_kind = 'move' AND i.object_id = ?2
             FROM structure_ops s JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
             WHERE s.operation_id = ?1",
            params![op_id.to_bytes(), chapter_id.as_bytes()],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    match previous {
        Some(true) => Ok(true),
        Some(false) => Err(AppError::new("conflict.state").with_detail("op_id already used")),
        None => Ok(false),
    }
}

pub(super) fn record_changes(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    kind: &str,
    changes: &[Change],
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO structure_ops (op_id, operation_id, context_id, op_kind, recorded_utc_ms)
         VALUES (?1, ?1, ?2, ?3, ?4)",
        params![op_id.to_bytes(), context_id.to_bytes(), kind, now],
    )?;
    let mut insert = tx.prepare(
        "INSERT INTO structure_op_items (op_id, item_no, object_id, object_kind, before, after, neighbors)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    for (item_no, change) in changes.iter().enumerate() {
        let item_no = i64::try_from(item_no).map_err(|_| {
            AppError::new("db.integrity").with_detail("Structure item number overflow")
        })?;
        insert.execute(params![
            op_id.to_bytes(),
            item_no,
            change.object_id.as_bytes(),
            change.kind,
            change.before.as_ref().map(Value::to_string),
            change.after.as_ref().map(Value::to_string),
            change.neighbors.as_ref().map(Value::to_string),
        ])?;
    }
    Ok(())
}

pub(super) fn publish_creation(
    tx: &Transaction<'_>,
    op_id: OpId,
    story_id: StoryId,
    context_id: ContextId,
    object_kind: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    // Các ca tạo dùng op_id làm ID đối tượng. Ghi sự kiện chỉ khi đã cấp đối tượng mới.
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "structure.created",
            scope_id: Some(story_id.0),
            context_id: Some(context_id.0),
            object_id: Some(op_id.0),
            object_kind: Some(object_kind),
            payload: Some(&json!({ "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}

pub(super) fn publish_move(
    tx: &Transaction<'_>,
    op_id: OpId,
    story_id: StoryId,
    context_id: Option<ContextId>,
    target: &Change,
    now: UtcMs,
) -> Result<(), AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "structure.moved",
            scope_id: Some(story_id.0),
            context_id: context_id.map(|id| id.0),
            object_id: Some(target.object_id),
            object_kind: Some(target.kind),
            payload: Some(&json!({ "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}

/// Báo Bản thảo đổi ngữ cảnh. Bên chiếu cần cả hai ngữ cảnh để bỏ bản cũ và lập bản mới.
pub(super) fn publish_draft_move(
    tx: &Transaction<'_>,
    op_id: OpId,
    story_id: StoryId,
    doc_id: DocId,
    (from, to): (ContextId, ContextId),
    volume_id: Option<VolumeId>,
    now: UtcMs,
) -> Result<(), AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "structure.moved",
            scope_id: Some(story_id.0),
            context_id: Some(to.0),
            object_id: Some(doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({
                "op_id": op_id,
                "from_context_id": from,
                "to_context_id": to,
                "volume_id": volume_id,
            })),
        },
        now,
    )?;
    Ok(())
}
