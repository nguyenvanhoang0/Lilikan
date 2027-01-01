//! Một luật «cần rà» cho danh sách của Truyện và khung đọc (P-K33): cùng phép nối, cùng hàm.

use rusqlite::Row;

use super::TrTranslationStatus;

/// Nối nguồn, lượt rà và phiên bản đem ra so cho mỗi dòng `translated_tip` (`doc_version_tips` của Doc dịch).
///
/// `compared` là mốc nguồn mà bản dịch đang đúng với: mốc của lượt rà mới nhất, chưa rà thì mốc đã gắn.
/// `main` chỉ có khi bản chính của nguồn mới hơn phiên bản đã gắn; khi đó so với bản chính, không thì so với
/// chính phiên bản đã gắn. Nhờ vậy v2 còn viết thử không bắt rà lại, và bản dịch theo v2 không bị đem so với v1.
pub(super) const BINDING_JOINS: &str = "JOIN doc_versions dv ON dv.doc_id = translated_tip.doc_id AND dv.version_id = translated_tip.version_id
    LEFT JOIN tr_sources s ON s.context_id = translated_tip.context_id AND s.translated_doc_id = dv.doc_id
        AND s.translated_version_id = dv.version_id AND s.active = 1
    LEFT JOIN objects o ON o.object_id = s.source_doc_id
    LEFT JOIN doc_revisions r ON r.doc_id = s.source_doc_id AND r.revision_id = s.source_revision_id
    LEFT JOIN doc_versions sv ON sv.doc_id = r.doc_id AND sv.version_id = r.version_id
    LEFT JOIN objects version_object ON version_object.object_id = sv.version_id
    LEFT JOIN doc_version_tips tip ON tip.context_id = s.context_id AND tip.doc_id = r.doc_id
        AND tip.version_id = r.version_id
    LEFT JOIN doc_heads source_head ON source_head.context_id = s.context_id AND source_head.doc_id = s.source_doc_id
    LEFT JOIN doc_versions main ON main.version_id = source_head.main_version_id
        AND main.version_no > sv.version_no
    LEFT JOIN doc_version_tips main_tip ON main_tip.context_id = s.context_id
        AND main_tip.doc_id = s.source_doc_id AND main_tip.version_id = main.version_id
    LEFT JOIN tr_reviews v ON v.review_id = (
        SELECT review_id FROM tr_reviews WHERE source_binding_id = s.source_binding_id
        ORDER BY write_order DESC, review_id DESC LIMIT 1)
    LEFT JOIN doc_revisions compared ON compared.doc_id = s.source_doc_id
        AND compared.revision_id = COALESCE(v.source_revision_id, s.source_revision_id)
    LEFT JOIN doc_revisions source_now ON source_now.revision_id = COALESCE(main_tip.revision_id, tip.revision_id)
    LEFT JOIN doc_revisions translated_then ON translated_then.revision_id = v.translated_revision_id
    LEFT JOIN doc_revisions translated_now ON translated_now.revision_id = translated_tip.revision_id";

/// Sáu cột cho [`StatusFacts::read`], trên các phép nối của [`BINDING_JOINS`].
///
/// So chữ chứ không so mã mốc: gõ rồi xóa có mốc mới nhưng không có gì phải rà. Mốc đã mất thì coi là khác.
/// Bản dịch còn chữ khi đầu của nó khác nội dung của mốc trắng lúc tạo Doc.
pub(super) const STATUS_COLUMNS: &str = "s.source_binding_id IS NOT NULL,
    s.source_doc_id IS NOT NULL,
    COALESCE(o.lifecycle = 'active' AND o.presence = 'present'
        AND version_object.lifecycle = 'active' AND version_object.presence = 'present', 0)
        AND tip.revision_id IS NOT NULL,
    v.review_id IS NOT NULL,
    compared.content_key IS NOT source_now.content_key,
    NOT EXISTS (SELECT 1 FROM doc_revisions blank
                WHERE blank.doc_id = translated_tip.doc_id AND blank.parent_revision_id IS NULL
                  AND blank.is_content_write = 0 AND blank.content_key = translated_now.content_key)";

/// Số cột của [`STATUS_COLUMNS`].
pub(super) const STATUS_COLUMN_COUNT: usize = 6;

/// Điều cần biết về một phiên bản dịch để ra trạng thái của nó.
pub(super) struct StatusFacts {
    is_sourced: bool,
    is_internal: bool,
    is_available: bool,
    is_reviewed: bool,
    pub(super) is_changed: bool,
    pub(super) has_text: bool,
}

impl StatusFacts {
    /// Đọc [`STATUS_COLUMNS`] bắt đầu ở cột `start`.
    pub(super) fn read(row: &Row<'_>, start: usize) -> rusqlite::Result<Self> {
        Ok(Self {
            is_sourced: row.get(start)?,
            is_internal: row.get(start + 1)?,
            is_available: row.get(start + 2)?,
            is_reviewed: row.get(start + 3)?,
            is_changed: row.get(start + 4)?,
            has_text: row.get(start + 5)?,
        })
    }

    pub(super) fn status(&self) -> TrTranslationStatus {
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
