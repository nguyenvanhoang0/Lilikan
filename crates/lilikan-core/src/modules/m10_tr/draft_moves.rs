//! Bản dịch đi theo bản gốc khi N2 dời Bản thảo giữa Thư viện và Truyện, hay lấy lại từ Lưu trữ (P-G90).
//!
//! Không hỏi Đối chiếu bản dịch có đang bật không, vì tính năng tắt vẫn phải giữ đủ dữ liệu.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::placement::settle;
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId},
    },
    foundation::n2_library::{
        DraftMoveHook, DraftRelocation, DraftReturnBlocker, JoinedTranslation,
    },
};

/// Đăng ký M10 vào lượt dời, lưu trữ và lấy lại Bản thảo của N2.
pub struct TranslationDraftMoves;

impl DraftMoveHook for TranslationDraftMoves {
    fn module(&self) -> &'static str {
        "m10_tr"
    }

    fn followers(
        &self,
        conn: &Connection,
        context_id: ContextId,
        doc_id: DocId,
    ) -> Result<Vec<DocId>, AppError> {
        Ok(conn
            .prepare_cached(
                "SELECT DISTINCT s.translated_doc_id FROM tr_sources s
                 JOIN objects o ON o.object_id = s.translated_doc_id
                 WHERE s.context_id = ?1 AND s.source_doc_id = ?2 AND s.active = 1
                   AND o.lifecycle <> 'purged_stub' AND o.presence = 'present'
                 ORDER BY o.created_utc_ms, s.translated_doc_id",
            )?
            .query_map(params![context_id.to_bytes(), doc_id.to_bytes()], |row| {
                row.get(0).map(DocId::from_bytes)
            })?
            .collect::<Result<_, _>>()?)
    }

    fn leader(
        &self,
        conn: &Connection,
        context_id: ContextId,
        doc_id: DocId,
    ) -> Result<Option<DocId>, AppError> {
        // Bản gốc đã xóa hẳn hoặc không ở cùng nơi thì không giữ bản dịch lại.
        Ok(conn
            .prepare_cached(
                "SELECT s.source_doc_id FROM tr_sources s
                 JOIN doc_heads h ON h.context_id = s.context_id AND h.doc_id = s.source_doc_id
                 JOIN objects o ON o.object_id = s.source_doc_id
                 WHERE s.context_id = ?1 AND s.translated_doc_id = ?2 AND s.active = 1
                   AND o.lifecycle <> 'purged_stub' AND o.presence = 'present'
                 ORDER BY s.rowid DESC LIMIT 1",
            )?
            .query_row(params![context_id.to_bytes(), doc_id.to_bytes()], |row| {
                row.get(0).map(DocId::from_bytes)
            })
            .optional()?)
    }

    fn restored(
        &self,
        tx: &Transaction<'_>,
        op_id: OpId,
        context_id: ContextId,
        doc_id: DocId,
        now: UtcMs,
    ) -> Result<Vec<JoinedTranslation>, AppError> {
        settle(tx, op_id, context_id, vec![doc_id], now)
    }

    fn enter_story(
        &self,
        tx: &Transaction<'_>,
        draft: &DraftRelocation,
    ) -> Result<Vec<Uuid>, AppError> {
        relocate(tx, draft)?;
        Ok(Vec::new())
    }

    // N2 đã giữ lại khi bản dịch tạo trong Truyện, hay khi bài có mốc viết trong Truyện.
    fn return_blockers(
        &self,
        _tx: &Transaction<'_>,
        _draft: &DraftRelocation,
    ) -> Result<Vec<DraftReturnBlocker>, AppError> {
        Ok(Vec::new())
    }

    fn leave_story(&self, tx: &Transaction<'_>, draft: &DraftRelocation) -> Result<(), AppError> {
        relocate(tx, draft)
    }

    fn release_shared(
        &self,
        _tx: &Transaction<'_>,
        _story_id: StoryId,
        _shared: &[Uuid],
        _moved_utc_ms: UtcMs,
    ) -> Result<(), AppError> {
        Ok(())
    }
}

/// Mọi lần gắn nguồn của bài, cả lần đã thay hay đã bỏ đánh dấu, và các gói ngữ cảnh xuất từ bài. Lượt rà trỏ
/// lần gắn nên không phải chuyển.
fn relocate(tx: &Transaction<'_>, draft: &DraftRelocation) -> Result<(), AppError> {
    tx.execute(
        "UPDATE tr_sources SET context_id = ?2 WHERE context_id = ?1 AND translated_doc_id = ?3",
        params![
            draft.from.to_bytes(),
            draft.to.to_bytes(),
            draft.doc_id.to_bytes()
        ],
    )?;
    tx.execute(
        "UPDATE tr_context_packages SET context_id = ?2
         WHERE context_id = ?1 AND json_extract(reveal_limit, '$.doc_id') = ?3",
        params![
            draft.from.to_bytes(),
            draft.to.to_bytes(),
            draft.doc_id.0.to_string()
        ],
    )?;
    Ok(())
}
