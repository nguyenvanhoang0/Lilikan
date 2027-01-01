//! Trạng thái dịch của mọi Chương trong một lượt đọc (P-G25). Số câu SQL không theo số Chương.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use super::{
    TrChapterTranslations, TrStoryStatusReq, TrStoryStatusRes, TrStoryTranslation,
    status::{BINDING_JOINS, STATUS_COLUMNS, StatusFacts},
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, DocId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::read_chapters,
    },
};

// Bản dịch lấy theo vai ở Chương, kèm bản có từ trước P-G25: còn đứng ở Bản thảo mà nguồn là Doc của Chương.
// Cột 0–5 là bản dịch, `STATUS_COLUMNS` nối tiếp từ `STATUS_AT`. Dấu «nguồn đã có v2» theo phiên bản đang
// viết của bản gốc, độc lập với phiên bản đem ra so.
const PLACED: &str = "
WITH placed AS (
    SELECT chapter_id, doc_id FROM chapter_docs
    WHERE context_id = ?1 AND role_code = 'translation'
    UNION
    SELECT cd.chapter_id, s.translated_doc_id
    FROM tr_sources s
    JOIN chapter_docs cd ON cd.context_id = s.context_id AND cd.doc_id = s.source_doc_id
    WHERE s.context_id = ?1 AND s.active = 1
      AND NOT EXISTS (SELECT 1 FROM chapter_docs own
                      WHERE own.context_id = s.context_id AND own.doc_id = s.translated_doc_id)
)";
const STATUS_AT: usize = 6;

/// Mỗi Chương đang dùng của Truyện kèm mọi bản dịch, mọi ngôn ngữ, theo thứ tự kể; Chương chưa dịch có danh
/// sách trống. Bỏ bản dịch ở Lưu trữ. Đọc được cả khi tắt tính năng. Ngữ cảnh không thuộc Truyện, thiếu trả
/// `notfound.object`, ở Lưu trữ trả `notfound.archived`.
pub fn story_status(vault: &Vault, req: &TrStoryStatusReq) -> Result<TrStoryStatusRes, AppError> {
    vault.read(DbFile::Workspace, |conn| read_story_status(conn, req))
}

pub(super) fn read_story_status(
    conn: &Connection,
    req: &TrStoryStatusReq,
) -> Result<TrStoryStatusRes, AppError> {
    let is_active: bool = conn
        .query_row(
            "SELECT o.lifecycle = 'active' AND so.lifecycle = 'active'
             FROM contexts c JOIN objects o ON o.object_id = c.context_id
             JOIN stories s ON s.story_id = c.scope_id JOIN objects so ON so.object_id = s.story_id
             WHERE c.context_id = ?1 AND s.story_id = ?2
               AND o.presence = 'present' AND so.presence = 'present'
               AND o.lifecycle <> 'purged_stub' AND so.lifecycle <> 'purged_stub'",
            params![req.context_id.to_bytes(), req.story_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if !is_active {
        return Err(AppError::new("notfound.archived"));
    }
    let mut by_chapter: HashMap<ChapterId, Vec<TrStoryTranslation>> = HashMap::new();
    let mut statement = conn.prepare(&format!(
        "{PLACED}
         SELECT placed.chapter_id, d.doc_id, d.language_tag, d.title,
                COALESCE(newest.version_no > sv.version_no, 0),
                v.review_id IS NOT NULL
                    AND translated_then.content_key IS NOT translated_now.content_key,
                {STATUS_COLUMNS}
         FROM placed
         JOIN docs d ON d.doc_id = placed.doc_id
         JOIN objects translated ON translated.object_id = d.doc_id
             AND translated.lifecycle = 'active' AND translated.presence = 'present'
         JOIN doc_heads h ON h.context_id = ?1 AND h.doc_id = d.doc_id
         JOIN doc_revisions working ON working.revision_id = h.working_revision_id
         JOIN doc_version_tips translated_tip ON translated_tip.context_id = h.context_id
             AND translated_tip.doc_id = h.doc_id AND translated_tip.version_id = working.version_id
         {BINDING_JOINS}
         LEFT JOIN doc_revisions newest_tip ON newest_tip.revision_id = source_head.working_revision_id
         LEFT JOIN doc_versions newest ON newest.version_id = newest_tip.version_id
         ORDER BY translated.created_utc_ms, d.doc_id"
    ))?;
    let mut rows = statement.query([req.context_id.to_bytes()])?;
    while let Some(row) = rows.next()? {
        let facts = StatusFacts::read(row, STATUS_AT)?;
        by_chapter
            .entry(ChapterId::from_bytes(row.get(0)?))
            .or_default()
            .push(TrStoryTranslation {
                doc_id: DocId::from_bytes(row.get(1)?),
                language_tag: row.get(2)?,
                title: row.get(3)?,
                status: facts.status(),
                has_text: facts.has_text,
                source_has_newer_version: row.get(4)?,
                translation_changed: row.get(5)?,
            });
    }
    let chapters = read_chapters(conn, req.context_id)?
        .into_iter()
        .map(|chapter| TrChapterTranslations {
            chapter_id: chapter.chapter_id,
            translations: by_chapter.remove(&chapter.chapter_id).unwrap_or_default(),
        })
        .collect();
    Ok(TrStoryStatusRes { chapters })
}
