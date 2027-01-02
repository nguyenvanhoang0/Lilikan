//! Bỏ đánh dấu bản dịch cho cả tài liệu, và hoàn tác lượt đó (P-G25).

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::{
    TrSourceClearReq, TrSourceClearRes, TrSourceClearUndoReq, TrSourceClearUndoRes,
    placement::{follow_source, return_to_drafts},
    require_translation,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::{
            core_events::{NewCoreEvent, append_core_event},
            storage::{DbFile, Vault},
        },
        n2_library::chapter_of_doc,
    },
};

/// Gỡ nguồn của mọi phiên bản và đưa Doc về Bản thảo ở Quyển của Chương. Lượt rà vẫn còn trong lịch sử.
/// Gửi lại cùng `op_id` không ghi thêm; `op_id` đã dùng cho tài liệu khác hoặc lượt đã hoàn tác trả
/// `conflict.state`. Doc không phải bản dịch hoặc thiếu trả `notfound.*`. Chạy được khi tắt tính năng.
pub fn clear_source(
    vault: &Vault,
    req: &TrSourceClearReq,
    now: UtcMs,
) -> Result<TrSourceClearRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let done = TrSourceClearRes { doc_id: req.doc_id };
        if let Some((context, doc)) = cleared_target(tx, req.op_id)? {
            return if (context, doc) == (req.context_id, req.doc_id) {
                Ok(done)
            } else {
                Err(conflict("Clear op_id already used"))
            };
        }
        if undo_of(tx, "undo_of", req.op_id)?.is_some() {
            return Err(conflict("Clear was already undone"));
        }
        require_translation(tx, req.context_id, req.doc_id)?;
        let cleared = tx.execute(
            "UPDATE tr_sources SET active = 0, cleared_op_id = ?3, cleared_utc_ms = ?4
             WHERE context_id = ?1 AND translated_doc_id = ?2 AND active = 1",
            params![
                req.context_id.to_bytes(),
                req.doc_id.to_bytes(),
                req.op_id.to_bytes(),
                now
            ],
        )?;
        let is_placed = matches!(
            chapter_of_doc(tx, req.context_id, req.doc_id)?,
            Some((_, true))
        );
        if cleared == 0 && !is_placed {
            return Err(AppError::new("notfound.object").with_detail("Document has no source"));
        }
        return_to_drafts(tx, req.op_id, req.context_id, req.doc_id, now)?;
        Ok(done)
    })
}

/// Bật lại đúng các liên kết mà lượt `target_op_id` đã gỡ, nên dấu «đã rà» còn nguyên, rồi đưa Doc về Chương
/// của bản gốc. Gửi lại cùng `op_id` không ghi thêm. Lượt không có, đã hoàn tác bằng lượt khác, hoặc giữa
/// chừng Doc đã gắn nguồn khác hay thành Chương trả `conflict.state`; Doc hay Chương ở Lưu trữ trả
/// `notfound.archived`. Kèm ngữ cảnh của Doc để adapter ghi nhận Doc vừa đổi.
pub fn undo_clear_source(
    vault: &Vault,
    req: &TrSourceClearUndoReq,
    now: UtcMs,
) -> Result<(ContextId, TrSourceClearUndoRes), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        if let Some((context, doc_id, target)) = undo_of(tx, "op_id", req.op_id)? {
            return if target == req.target_op_id {
                Ok((context, TrSourceClearUndoRes { doc_id }))
            } else {
                Err(conflict("Undo op_id already used"))
            };
        }
        if undo_of(tx, "undo_of", req.target_op_id)?.is_some() {
            return Err(conflict("Clear was already undone"));
        }
        let (context, doc_id) = cleared_target(tx, req.target_op_id)?
            .ok_or_else(|| conflict("Nothing left to undo"))?;
        require_translation(tx, context, doc_id)?;
        let key = params![context.to_bytes(), doc_id.to_bytes()];
        let is_bound = tx
            .prepare(
                "SELECT 1 FROM tr_sources
                 WHERE context_id = ?1 AND translated_doc_id = ?2 AND active = 1",
            )?
            .exists(key)?;
        // Bản gốc và bản dịch đã bỏ đánh dấu dời riêng được, nên có thể không còn ở cùng nơi.
        let is_apart = tx
            .prepare(
                "SELECT 1 FROM tr_sources s
                 WHERE s.context_id = ?1 AND s.translated_doc_id = ?2 AND s.cleared_op_id = ?3
                   AND s.source_doc_id IS NOT NULL
                   AND NOT EXISTS (SELECT 1 FROM doc_heads h
                                   WHERE h.context_id = s.context_id AND h.doc_id = s.source_doc_id)",
            )?
            .exists(params![
                context.to_bytes(),
                doc_id.to_bytes(),
                req.target_op_id.to_bytes()
            ])?;
        if is_bound || is_apart || chapter_of_doc(tx, context, doc_id)?.is_some() {
            return Err(conflict("Document changed since the clear"));
        }
        tx.execute(
            "UPDATE tr_sources SET active = 1, cleared_op_id = NULL, cleared_utc_ms = NULL
             WHERE context_id = ?1 AND translated_doc_id = ?2 AND cleared_op_id = ?3",
            params![
                context.to_bytes(),
                doc_id.to_bytes(),
                req.target_op_id.to_bytes()
            ],
        )?;
        follow_source(tx, req.op_id, context, doc_id, now)?;
        record_undo(tx, req, context, doc_id, now)?;
        Ok((context, TrSourceClearUndoRes { doc_id }))
    })
}

// Nhập gói bằng Sao chép mang nguyên `cleared_op_id` sang tài liệu của bản chép. Lượt này là của tài liệu gốc,
// có trong kho trước, nên lấy dòng ghi sớm nhất.
fn cleared_target(conn: &Connection, op_id: OpId) -> Result<Option<(ContextId, DocId)>, AppError> {
    Ok(conn
        .query_row(
            "SELECT context_id, translated_doc_id FROM tr_sources
             WHERE cleared_op_id = ?1 ORDER BY rowid LIMIT 1",
            [op_id.to_bytes()],
            |row| {
                Ok((
                    ContextId::from_bytes(row.get(0)?),
                    DocId::from_bytes(row.get(1)?),
                ))
            },
        )
        .optional()?)
}

// Hoàn tác xong thì hai cột `cleared_*` trống lại, nên dấu của lượt hoàn tác nằm ở `core_events`.
fn record_undo(
    tx: &Transaction<'_>,
    req: &TrSourceClearUndoReq,
    context: ContextId,
    doc_id: DocId,
    now: UtcMs,
) -> Result<(), AppError> {
    let scope: [u8; 16] = tx.query_row(
        "SELECT scope_id FROM contexts WHERE context_id = ?1",
        [context.to_bytes()],
        |row| row.get(0),
    )?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "structure.moved",
            scope_id: Some(Uuid::from_bytes(scope)),
            context_id: Some(context.0),
            object_id: Some(doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({
                "op_id": req.op_id,
                "undo_of": req.target_op_id,
                "from_context_id": context,
                "to_context_id": context,
            })),
        },
        now,
    )?;
    Ok(())
}

/// Lượt hoàn tác bỏ đánh dấu có `field` là `id`: ngữ cảnh, Doc và lượt đã được hoàn tác. `field` là hằng trong mã.
fn undo_of(
    conn: &Connection,
    field: &str,
    id: OpId,
) -> Result<Option<(ContextId, DocId, OpId)>, AppError> {
    let found: Option<([u8; 16], [u8; 16], String)> = conn
        .query_row(
            &format!(
                "SELECT context_id, object_id, json_extract(payload, '$.undo_of') FROM core_events
                 WHERE event_kind = 'structure.moved' AND object_kind = 'doc'
                   AND json_extract(payload, '$.undo_of') IS NOT NULL
                   AND json_extract(payload, '$.{field}') = ?1
                 LIMIT 1"
            ),
            [id.0.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    found
        .map(|(context, doc, target)| {
            let target = Uuid::parse_str(&target)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
            Ok((
                ContextId::from_bytes(context),
                DocId::from_bytes(doc),
                OpId(target),
            ))
        })
        .transpose()
}

fn conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}
