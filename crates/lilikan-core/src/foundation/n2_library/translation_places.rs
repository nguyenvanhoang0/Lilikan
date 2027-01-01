//! N2 giữ chỗ của bản dịch trong Chương (P-G25). Mô-đun giữ liên kết nguồn quyết bản dịch thuộc Chương nào
//! rồi gọi vào đây trong cùng giao dịch, vì `chapter_docs` và `doc_placements` chỉ N2 ghi.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::Serialize;
use serde_json::json;

use super::{
    draft_placement::{place_draft, read_placement},
    empty_items::is_active,
    storage::require_active,
    volume_lifecycle::invalidate_volume_undo_placement,
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::core_events::{NewCoreEvent, append_core_event},
};

/// Bản thảo vừa thành Doc chính của một Chương, báo trong cùng giao dịch.
pub struct DraftBecameChapter {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub doc_id: DocId,
    pub now: UtcMs,
}

/// Bản dịch đã theo bản gốc vào Chương, kèm chỗ cũ ở Bản thảo để lượt hoàn tác trả về đúng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct JoinedTranslation {
    pub doc_id: DocId,
    pub volume_id: Option<VolumeId>,
    pub sort_key: Option<String>,
}

/// Mô-đun biết Doc nào là bản dịch. N2 hỏi trước khi biến Bản thảo thành Chương và báo sau khi đã ghi.
pub trait DraftChapterHook {
    /// Bản thảo này đang là bản dịch của một Doc khác nên không được thành Doc chính của Chương.
    fn is_translation(
        &self,
        tx: &Transaction<'_>,
        context_id: ContextId,
        doc_id: DocId,
    ) -> Result<bool, AppError>;

    /// Đưa các bản dịch của Doc vào Chương. Lỗi làm quay lui cả lượt.
    fn apply(
        &self,
        tx: &Transaction<'_>,
        change: &DraftBecameChapter,
    ) -> Result<Vec<JoinedTranslation>, AppError>;
}

/// Lỗi khi một lượt của Bản thảo gặp bản dịch: `conflict.state`, lý do `translation` ở `field`.
pub(super) fn translation_conflict(field: String) -> AppError {
    let mut error = AppError::new("conflict.state").with_detail("Document is a translation");
    error.fields = Some(vec![FieldError {
        field,
        reason_key: "translation".into(),
    }]);
    error
}

/// Chương đang chứa Doc, và Doc có giữ vai bản dịch ở đó không. Trống khi Doc không thuộc Chương nào.
pub fn chapter_of_doc(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Option<(ChapterId, bool)>, AppError> {
    Ok(conn
        .prepare_cached(
            "SELECT chapter_id, role_code = 'translation' FROM chapter_docs
             WHERE context_id = ?1 AND doc_id = ?2",
        )?
        .query_row(params![context_id.to_bytes(), doc_id.to_bytes()], |row| {
            Ok((ChapterId::from_bytes(row.get(0)?), row.get(1)?))
        })
        .optional()?)
}

/// Đưa Doc vào Chương với vai bản dịch, rời danh sách Bản thảo hoặc Chương cũ, giữ tên riêng của nó. Trả
/// chỗ cũ ở Bản thảo. Đã ở đúng Chương thì không ghi. Chương ở Lưu trữ trả `notfound.archived`; Doc chính
/// hoặc phần của một Chương trả `conflict.state`.
pub fn attach_translation(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    chapter_id: ChapterId,
    doc_id: DocId,
    now: UtcMs,
) -> Result<Option<JoinedTranslation>, AppError> {
    let current = chapter_of_doc(tx, context_id, doc_id)?;
    match current {
        Some((chapter, true)) if chapter == chapter_id => return Ok(None),
        Some((_, false)) => {
            return Err(AppError::new("conflict.state")
                .with_detail("Document is the manuscript of a chapter"));
        }
        _ => {}
    }
    require_active(tx, chapter_id.0, "chapter")?;
    let ids = params![context_id.to_bytes(), doc_id.to_bytes()];
    let place = read_placement(tx, context_id, doc_id)?.unzip();
    // Hai loại vị trí loại trừ nhau ngay khi INSERT, không chỉ lúc commit.
    tx.execute(
        "DELETE FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2",
        ids,
    )?;
    tx.execute(
        "DELETE FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2",
        ids,
    )?;
    invalidate_volume_undo_placement(tx, context_id, doc_id.0)?;
    tx.execute(
        "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code, position)
         SELECT ?1, ?2, ?3, 'translation', COALESCE(MAX(position), 0) + 1
         FROM chapter_docs WHERE context_id = ?1 AND chapter_id = ?2",
        params![
            context_id.to_bytes(),
            chapter_id.to_bytes(),
            doc_id.to_bytes()
        ],
    )?;
    publish(tx, op_id, context_id, doc_id, Some(chapter_id), None, now)?;
    Ok(Some(JoinedTranslation {
        doc_id,
        volume_id: place.0.flatten(),
        sort_key: place.1,
    }))
}

/// Bỏ chỗ Bản thảo của Doc ngay trước khi lượt nhập gói ghi vai bản dịch trong Chương cho nó: hai loại vị trí
/// loại trừ nhau. Bên gọi ghi chỗ mới trong cùng giao dịch.
pub(in crate::foundation) fn leave_drafts(
    tx: &Transaction<'_>,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2",
        params![context_id.to_bytes(), doc_id.to_bytes()],
    )?;
    invalidate_volume_undo_placement(tx, context_id, doc_id.0)
}

/// Đặt bản dịch của gói làm Bản thảo ngoài Quyển khi Chương của nó không còn trong kho. Doc đã có chỗ thì
/// không ghi và trả `false`.
pub(in crate::foundation) fn place_without_chapter(
    tx: &Transaction<'_>,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<bool, AppError> {
    if chapter_of_doc(tx, context_id, doc_id)?.is_some()
        || read_placement(tx, context_id, doc_id)?.is_some()
    {
        return Ok(false);
    }
    let story = tx.query_row(
        "SELECT scope_id FROM contexts WHERE context_id = ?1",
        [context_id.to_bytes()],
        |row| row.get(0).map(StoryId::from_bytes),
    )?;
    place_draft(tx, context_id, doc_id, story, None)?;
    Ok(true)
}

/// Đưa bản dịch về cuối Bản thảo ở Quyển của Chương nó vừa rời. Quyển đã cất thì về ngoài Quyển. Doc
/// không giữ vai bản dịch thì không ghi. Chương ở Lưu trữ trả `notfound.archived`.
pub fn detach_translation(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    doc_id: DocId,
    now: UtcMs,
) -> Result<(), AppError> {
    let Some((chapter_id, true)) = chapter_of_doc(tx, context_id, doc_id)? else {
        return Ok(());
    };
    require_active(tx, chapter_id.0, "chapter")?;
    let (story, volume) = tx.query_row(
        "SELECT c.scope_id, p.volume_id FROM contexts c
         JOIN chapter_placements p ON p.context_id = c.context_id AND p.chapter_id = ?2
         WHERE c.context_id = ?1",
        params![context_id.to_bytes(), chapter_id.to_bytes()],
        |row| {
            Ok((
                StoryId::from_bytes(row.get(0)?),
                row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
            ))
        },
    )?;
    let volume = match volume {
        Some(id) if is_active(tx, id.0, "volume")? => Some(id),
        _ => None,
    };
    tx.execute(
        "DELETE FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2",
        params![context_id.to_bytes(), doc_id.to_bytes()],
    )?;
    place_draft(tx, context_id, doc_id, story, volume)?;
    publish(tx, op_id, context_id, doc_id, None, volume, now)
}

// Dạng `structure.moved` của Doc, để Tìm kiếm chiếu lại như khi Bản thảo dời chỗ.
fn publish(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    doc_id: DocId,
    chapter_id: Option<ChapterId>,
    volume_id: Option<VolumeId>,
    now: UtcMs,
) -> Result<(), AppError> {
    let scope = tx.query_row(
        "SELECT scope_id FROM contexts WHERE context_id = ?1",
        [context_id.to_bytes()],
        |row| row.get(0).map(uuid::Uuid::from_bytes),
    )?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "structure.moved",
            scope_id: Some(scope),
            context_id: Some(context_id.0),
            object_id: Some(doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({
                "op_id": op_id,
                "from_context_id": context_id,
                "to_context_id": context_id,
                "chapter_id": chapter_id,
                "volume_id": volume_id,
            })),
        },
        now,
    )?;
    Ok(())
}
