//! Phép kiểm Bản thảo còn trống theo 17 §6.10.

use rusqlite::Connection;

use super::DocKind;
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, VolumeId},
    },
    contracts::doc_references::has_module_reference,
    foundation::{
        n1_vault::object_registry::read_object,
        n2_library::draft_sort_key,
        n4_versions::{has_doc_head, has_empty_history},
    },
};

/// Kiểm Doc trống trong giao dịch của bên gọi, kể cả khi đó là Doc chính của Chương.
pub(in crate::foundation) fn is_empty_doc(conn: &Connection, doc: DocId) -> Result<bool, AppError> {
    if !read_object(conn, doc.0)?.is_some_and(|object| {
        object.kind == "doc" && object.lifecycle == "active" && object.presence == "present"
    }) {
        return Ok(false);
    }
    Ok(is_empty_body_doc(conn, doc)? && !has_module_reference(conn, doc)?)
}

/// Doc chưa từng có chữ, ghi chú hay neo, không xét ai trỏ tới. Dùng khi mô-đun chủ của Doc tự
/// hỏi về bài của mình: liên kết của chính nó không làm bài hết rỗng. Neo của ghi chú đã xóa được để lại
/// cho lượt Hoàn tác nên không tính; ghi chú còn thì hàng của nó đã tính.
pub fn is_empty_body_doc(conn: &Connection, doc: DocId) -> Result<bool, AppError> {
    let no_notes_or_anchors = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM docs WHERE doc_id = ?1 AND title = '')
            AND NOT EXISTS (SELECT 1 FROM doc_notes WHERE doc_id = ?1)
            AND NOT EXISTS (SELECT 1 FROM text_anchors
                WHERE doc_id = ?1 AND NOT (owner_part = 'n3' AND anchor_role IN ('note_range', 'note_paragraph')))",
        [doc.to_bytes()],
        |row| row.get::<_, bool>(0),
    )?;
    Ok(no_notes_or_anchors && has_empty_history(conn, doc)?)
}

pub(super) fn empty_draft(
    conn: &Connection,
    context: ContextId,
    kind: DocKind,
    volume: Option<VolumeId>,
) -> Result<Option<DocId>, AppError> {
    let mut candidates = conn.prepare(
        "SELECT doc_id, created_utc_ms FROM docs
         WHERE doc_kind = ?1 AND title = ''
         ORDER BY created_utc_ms DESC, doc_id DESC",
    )?;
    let rows = candidates.query_map([kind.as_str()], |row| {
        Ok((DocId::from_bytes(row.get(0)?), row.get::<_, UtcMs>(1)?))
    })?;
    let mut newest: Option<(UtcMs, String, DocId)> = None;
    for row in rows {
        let (doc, created) = row?;
        if newest.as_ref().is_some_and(|(time, _, _)| created < *time) {
            break;
        }
        if has_doc_head(conn, context, doc)?
            && let Some(key) = draft_sort_key(conn, context, doc, volume)?
            && newest.as_ref().is_none_or(|(_, best, _)| key > *best)
            && is_empty_doc(conn, doc)?
        {
            newest = Some((created, key, doc));
        }
    }
    Ok(newest.map(|(_, _, doc)| doc))
}
