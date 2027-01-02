//! Chỗ của bản dịch theo bản gốc (P-G25): bản gốc ở Chương nào thì bản dịch giữ vai `translation` ở Chương đó,
//! bản gốc còn là Bản thảo thì bản dịch cũng là Bản thảo. N2 ghi chỗ, ở đây chỉ quyết đích.

use std::collections::{HashSet, VecDeque};

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId},
    },
    foundation::n2_library::{
        DraftBecameChapter, DraftChapterHook, JoinedTranslation, attach_translation,
        chapter_of_doc, detach_translation,
    },
};

/// Phần của M10 trong lượt đưa Bản thảo vào Truyện.
pub struct TranslationPlaces;

impl DraftChapterHook for TranslationPlaces {
    fn is_translation(
        &self,
        tx: &Transaction<'_>,
        context_id: ContextId,
        doc_id: DocId,
    ) -> Result<bool, AppError> {
        Ok(source_chapter(tx, context_id, doc_id)?.is_some())
    }

    fn apply(
        &self,
        tx: &Transaction<'_>,
        change: &DraftBecameChapter,
    ) -> Result<Vec<JoinedTranslation>, AppError> {
        settle(
            tx,
            change.op_id,
            change.context_id,
            translations_of(tx, change.context_id, change.doc_id)?,
            change.now,
        )
    }
}

/// Đưa bản dịch về đúng chỗ theo nguồn đang hiệu lực, rồi tới bản dịch của chính nó. Nguồn ngoài và bản
/// chưa có nguồn thì giữ chỗ đang đứng. Chạy lại khi đã đúng chỗ thì không ghi.
pub(super) fn follow_source(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    doc_id: DocId,
    now: UtcMs,
) -> Result<(), AppError> {
    settle(tx, op_id, context_id, vec![doc_id], now).map(drop)
}

/// Đưa về Bản thảo sau khi đã gỡ mọi nguồn, kèm các bản dịch lại từ nó.
pub(super) fn return_to_drafts(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    doc_id: DocId,
    now: UtcMs,
) -> Result<(), AppError> {
    detach_translation(tx, op_id, context_id, doc_id, now)?;
    let followers = translations_of(tx, context_id, doc_id)?;
    settle(tx, op_id, context_id, followers, now).map(drop)
}

pub(super) fn settle(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    docs: Vec<DocId>,
    now: UtcMs,
) -> Result<Vec<JoinedTranslation>, AppError> {
    let mut joined = Vec::new();
    // Hai bản có thể dịch qua lại lẫn nhau, nên mỗi Doc chỉ xét một lần.
    let mut seen: HashSet<DocId> = docs.iter().copied().collect();
    let mut queue = VecDeque::from(docs);
    while let Some(doc) = queue.pop_front() {
        // Doc chính của Chương không bao giờ là bản dịch, kể cả khi kho cũ còn liên kết nguồn của nó.
        if matches!(chapter_of_doc(tx, context_id, doc)?, Some((_, false))) {
            continue;
        }
        match source_chapter(tx, context_id, doc)? {
            Some(Some(chapter)) => {
                joined.extend(attach_translation(
                    tx, op_id, context_id, chapter, doc, now,
                )?);
            }
            Some(None) => detach_translation(tx, op_id, context_id, doc, now)?,
            None => continue,
        }
        for follower in translations_of(tx, context_id, doc)? {
            if seen.insert(follower) {
                queue.push_back(follower);
            }
        }
    }
    Ok(joined)
}

/// Chương của Doc gốc. Trống ở lớp ngoài khi Doc không dịch từ Doc nào trong kho, trống ở lớp trong khi
/// Doc gốc còn là Bản thảo. Mọi phiên bản của một bản dịch cùng một Doc gốc nên lấy liên kết nào cũng được.
fn source_chapter(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Option<Option<ChapterId>>, AppError> {
    Ok(conn
        .prepare_cached(
            "SELECT cd.chapter_id FROM tr_sources s
             LEFT JOIN chapter_docs cd ON cd.context_id = s.context_id AND cd.doc_id = s.source_doc_id
             WHERE s.context_id = ?1 AND s.translated_doc_id = ?2 AND s.active = 1
               AND s.source_doc_id IS NOT NULL
             ORDER BY s.rowid DESC LIMIT 1",
        )?
        .query_row(params![context_id.to_bytes(), doc_id.to_bytes()], |row| {
            Ok(row.get::<_, Option<[u8; 16]>>(0)?.map(ChapterId::from_bytes))
        })
        .optional()?)
}

// Bỏ bản dịch ở Lưu trữ: nó là một mục riêng ở đó và khôi phục theo chỗ Bản thảo cũ.
fn translations_of(
    conn: &Connection,
    context_id: ContextId,
    source: DocId,
) -> Result<Vec<DocId>, AppError> {
    Ok(conn
        .prepare_cached(
            "SELECT DISTINCT s.translated_doc_id FROM tr_sources s
             JOIN objects o ON o.object_id = s.translated_doc_id
             WHERE s.context_id = ?1 AND s.source_doc_id = ?2 AND s.active = 1
               AND o.lifecycle = 'active' AND o.presence = 'present'
             ORDER BY o.created_utc_ms, s.translated_doc_id",
        )?
        .query_map(params![context_id.to_bytes(), source.to_bytes()], |row| {
            row.get(0).map(DocId::from_bytes)
        })?
        .collect::<Result<_, _>>()?)
}
