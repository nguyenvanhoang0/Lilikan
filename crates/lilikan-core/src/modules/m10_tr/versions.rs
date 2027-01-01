//! Phiên bản mới của một bản dịch giữ nguồn của phiên bản mà nó sao (P-G25).

use rusqlite::{Transaction, params};
use uuid::Uuid;

use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n4_versions::{VersionCreated, VersionHook},
};

/// Phần của M10 trong lượt tạo phiên bản và hoàn tác lượt đó.
pub struct TranslationVersions;

impl VersionHook for TranslationVersions {
    // Bản mới gắn mốc nguồn mà bản cũ đang đúng với: mốc của lượt rà mới nhất, chưa rà thì mốc đã gắn.
    // Lượt rà không đi theo, nên bản mới là «chưa rà».
    fn created(&self, tx: &Transaction<'_>, version: &VersionCreated) -> Result<(), AppError> {
        tx.execute(
            "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id, translated_version_id,
                 source_doc_id, source_revision_id, external_source_ref, confirmed_utc_ms)
             SELECT ?1, s.context_id, s.translated_doc_id, ?2, s.source_doc_id,
                    COALESCE((SELECT v.source_revision_id FROM tr_reviews v
                              WHERE v.source_binding_id = s.source_binding_id
                              ORDER BY v.write_order DESC, v.review_id DESC LIMIT 1), s.source_revision_id),
                    s.external_source_ref, ?3
             FROM tr_sources s
             WHERE s.context_id = ?4 AND s.translated_doc_id = ?5 AND s.translated_version_id = ?6
               AND s.active = 1",
            params![
                Uuid::new_v4().as_bytes(),
                version.version_id.as_bytes(),
                version.now,
                version.context_id.to_bytes(),
                version.doc_id.to_bytes(),
                version.source_version_id.as_bytes(),
            ],
        )?;
        Ok(())
    }

    // Chỉ gỡ khi đó là liên kết duy nhất và chưa có gì dựa vào. Đã rà hay đã đổi nguồn là việc của tác giả.
    fn undo_created(
        &self,
        tx: &Transaction<'_>,
        context_id: ContextId,
        doc_id: DocId,
        version_id: Uuid,
    ) -> Result<(), AppError> {
        tx.execute(
            "DELETE FROM tr_sources
             WHERE context_id = ?1 AND translated_doc_id = ?2 AND translated_version_id = ?3
               AND (SELECT COUNT(*) FROM tr_sources all_rows WHERE all_rows.translated_version_id = ?3) = 1
               AND NOT EXISTS (SELECT 1 FROM tr_reviews v
                               WHERE v.source_binding_id = tr_sources.source_binding_id)
               AND NOT EXISTS (SELECT 1 FROM tr_alignment_groups g
                               WHERE g.source_binding_id = tr_sources.source_binding_id)",
            params![
                context_id.to_bytes(),
                doc_id.to_bytes(),
                version_id.as_bytes()
            ],
        )?;
        Ok(())
    }
}
