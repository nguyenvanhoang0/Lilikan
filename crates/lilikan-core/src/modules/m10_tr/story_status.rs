//! Trạng thái dịch của mọi Chương trong một lượt đọc (P-G25). Số câu SQL không theo số Chương.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use super::{
    TrChapterTranslations, TrStoryStatusReq, TrStoryStatusRes, TrStoryTranslation,
    TrTranslationStatus,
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
// `compared` là mốc nguồn mà trạng thái so với: mốc của lượt rà mới nhất, chưa rà thì mốc đã gắn. Bản gốc
// đang viết ở phiên bản mới hơn thì so với phiên bản đó, để v2 vừa tạo mà chưa sửa chưa bắt rà lại.
// Mọi phép so đều so chữ, như khung Dịch ở `comparison.rs`: gõ rồi xóa không đổi trạng thái.
// Bản dịch còn chữ khi mốc đang viết khác nội dung của mốc trắng lúc tạo Doc.
const TRANSLATIONS: &str = "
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
), latest AS (
    SELECT source_binding_id, source_revision_id, translated_revision_id,
           ROW_NUMBER() OVER (PARTITION BY source_binding_id
                              ORDER BY write_order DESC, review_id DESC) AS place
    FROM tr_reviews
)
SELECT placed.chapter_id, d.doc_id, d.language_tag, d.title,
       s.source_binding_id IS NOT NULL,
       s.source_doc_id IS NOT NULL,
       COALESCE(so.lifecycle = 'active' AND so.presence = 'present'
                AND svo.lifecycle = 'active' AND svo.presence = 'present', 0)
           AND tip.revision_id IS NOT NULL,
       v.source_binding_id IS NOT NULL,
       source_now.content_key IS NOT compared.content_key,
       COALESCE(newest.version_no > sv.version_no, 0),
       newest_tip.content_key IS NOT compared.content_key,
       NOT EXISTS (SELECT 1 FROM doc_revisions blank
                   WHERE blank.doc_id = d.doc_id AND blank.parent_revision_id IS NULL
                     AND blank.is_content_write = 0 AND blank.content_key = written.content_key),
       v.source_binding_id IS NOT NULL AND translated_then.content_key IS NOT written.content_key
FROM placed
JOIN docs d ON d.doc_id = placed.doc_id
JOIN objects o ON o.object_id = d.doc_id AND o.lifecycle = 'active' AND o.presence = 'present'
JOIN doc_heads h ON h.context_id = ?1 AND h.doc_id = d.doc_id
JOIN doc_revisions working ON working.revision_id = h.working_revision_id
JOIN doc_version_tips written_tip ON written_tip.context_id = ?1 AND written_tip.doc_id = d.doc_id
    AND written_tip.version_id = working.version_id
JOIN doc_revisions written ON written.revision_id = written_tip.revision_id
LEFT JOIN tr_sources s ON s.context_id = ?1 AND s.translated_version_id = working.version_id AND s.active = 1
LEFT JOIN latest v ON v.source_binding_id = s.source_binding_id AND v.place = 1
LEFT JOIN objects so ON so.object_id = s.source_doc_id
LEFT JOIN doc_revisions bound ON bound.revision_id = s.source_revision_id
LEFT JOIN doc_versions sv ON sv.version_id = bound.version_id
LEFT JOIN objects svo ON svo.object_id = sv.version_id
LEFT JOIN doc_version_tips tip ON tip.context_id = ?1 AND tip.doc_id = s.source_doc_id
    AND tip.version_id = bound.version_id
LEFT JOIN doc_revisions compared
    ON compared.revision_id = COALESCE(v.source_revision_id, s.source_revision_id)
LEFT JOIN doc_revisions source_now ON source_now.revision_id = tip.revision_id
LEFT JOIN doc_revisions translated_then ON translated_then.revision_id = v.translated_revision_id
LEFT JOIN doc_heads sh ON sh.context_id = ?1 AND sh.doc_id = s.source_doc_id
LEFT JOIN doc_revisions newest_tip ON newest_tip.revision_id = sh.working_revision_id
LEFT JOIN doc_versions newest ON newest.version_id = newest_tip.version_id
ORDER BY o.created_utc_ms, d.doc_id";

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
    let mut statement = conn.prepare(TRANSLATIONS)?;
    let mut rows = statement.query([req.context_id.to_bytes()])?;
    while let Some(row) = rows.next()? {
        let has_text: bool = row.get(11)?;
        let source_has_newer_version = row.get(9)?;
        let changed = if source_has_newer_version {
            row.get(10)?
        } else {
            row.get(8)?
        };
        let status = Facts {
            is_sourced: row.get(4)?,
            is_internal: row.get(5)?,
            is_available: row.get(6)?,
            is_reviewed: row.get(7)?,
            is_changed: changed,
            has_text,
        }
        .status();
        by_chapter
            .entry(ChapterId::from_bytes(row.get(0)?))
            .or_default()
            .push(TrStoryTranslation {
                doc_id: DocId::from_bytes(row.get(1)?),
                language_tag: row.get(2)?,
                title: row.get(3)?,
                status,
                has_text,
                source_has_newer_version,
                translation_changed: row.get(12)?,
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

struct Facts {
    is_sourced: bool,
    is_internal: bool,
    is_available: bool,
    is_reviewed: bool,
    is_changed: bool,
    has_text: bool,
}

impl Facts {
    fn status(&self) -> TrTranslationStatus {
        if !self.is_sourced {
            TrTranslationStatus::Unsourced
        } else if !self.is_internal {
            TrTranslationStatus::Unreviewed
        } else if !self.is_available {
            TrTranslationStatus::SourceMissing
        } else if self.is_changed && self.has_text {
            // Bản trống chưa có gì để rà lại.
            TrTranslationStatus::NeedsReview
        } else if self.is_reviewed && !self.is_changed {
            TrTranslationStatus::Reviewed
        } else {
            TrTranslationStatus::Unreviewed
        }
    }
}
