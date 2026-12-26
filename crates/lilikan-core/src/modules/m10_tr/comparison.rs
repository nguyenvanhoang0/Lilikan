//! Đọc quan hệ hiệu lực và đầu của đúng phiên bản nguồn trong cùng ảnh chụp.

use rusqlite::{Row, params};
use uuid::Uuid;

use super::{
    ActiveSource, SourceReference, SourceReview, SourceStatus, SourceVersion, VersionSource,
    require_translation,
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Liệt kê phiên bản theo thứ tự tăng dần, kể cả bản chưa gắn nguồn và khi tính năng tắt.
/// Doc dịch thiếu hoặc đã lưu trữ trả `notfound.*`; nguồn thiếu được báo trong từng phiên bản.
pub fn list_sources(
    vault: &Vault,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Vec<VersionSource>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        require_translation(conn, context_id, doc_id)?;
        let mut statement = conn.prepare(
            "SELECT dv.version_id, s.source_binding_id, s.source_doc_id, s.source_revision_id,
                    s.external_source_ref, sv.version_id, sv.version_no, sv.label, tip.revision_id,
                    COALESCE(o.lifecycle = 'active' AND o.presence = 'present'
                        AND version_object.lifecycle = 'active' AND version_object.presence = 'present', 0),
                    v.review_id, v.source_revision_id, v.translated_revision_id, v.reviewed_utc_ms,
                    v.translated_revision_id <> translated_tip.revision_id
             FROM doc_version_tips translated_tip
             JOIN doc_versions dv ON dv.doc_id = translated_tip.doc_id AND dv.version_id = translated_tip.version_id
             LEFT JOIN tr_sources s ON s.context_id = translated_tip.context_id AND s.translated_doc_id = dv.doc_id
                 AND s.translated_version_id = dv.version_id AND s.active = 1
             LEFT JOIN objects o ON o.object_id = s.source_doc_id
             LEFT JOIN doc_revisions r ON r.doc_id = s.source_doc_id AND r.revision_id = s.source_revision_id
             LEFT JOIN doc_versions sv ON sv.doc_id = r.doc_id AND sv.version_id = r.version_id
             LEFT JOIN objects version_object ON version_object.object_id = sv.version_id
             LEFT JOIN doc_version_tips tip ON tip.context_id = s.context_id AND tip.doc_id = r.doc_id
                 AND tip.version_id = r.version_id
             LEFT JOIN tr_reviews v ON v.review_id = (
                 SELECT review_id FROM tr_reviews WHERE source_binding_id = s.source_binding_id
                 ORDER BY write_order DESC, review_id DESC LIMIT 1)
             WHERE translated_tip.context_id = ?1 AND translated_tip.doc_id = ?2
             ORDER BY dv.version_no",
        )?;
        let mut rows = statement.query(params![context_id.to_bytes(), doc_id.to_bytes()])?;
        let mut versions = Vec::new();
        while let Some(row) = rows.next()? {
            let source = match row.get(1)? {
                Some(binding_id) => Some(read_binding(row, Uuid::from_bytes(binding_id))?),
                None => None,
            };
            versions.push(VersionSource { translated_version_id: Uuid::from_bytes(row.get(0)?), source });
        }
        Ok(versions)
    })
}

fn read_binding(row: &Row<'_>, source_binding_id: Uuid) -> Result<ActiveSource, AppError> {
    let reference = SourceReference::read(row, 2)?;
    let version = match row.get(5)? {
        Some(version_id) => Some(SourceVersion {
            version_id: Uuid::from_bytes(version_id),
            version_no: row.get(6)?,
            label: row.get(7)?,
        }),
        None => None,
    };
    let tip: Option<[u8; 16]> = row.get(8)?;
    let available: bool = row.get(9)?;
    let review = match row.get(10)? {
        Some(review_id) => Some(SourceReview {
            review_id: Uuid::from_bytes(review_id),
            source_revision_id: Uuid::from_bytes(row.get(11)?),
            translated_revision_id: Uuid::from_bytes(row.get(12)?),
            reviewed_utc_ms: row.get(13)?,
            translation_changed: row.get(14)?,
        }),
        None => None,
    };
    let status = match (&reference, tip, available) {
        (SourceReference::External(_), _, _) => None,
        (SourceReference::Revision { revision_id, .. }, Some(tip), true) => {
            // Lượt rà chỉ dời mốc so. `reference` vẫn là mốc bản này được dịch từ đó.
            let compared = review
                .as_ref()
                .map_or(revision_id, |review| &review.source_revision_id);
            Some(if compared.as_bytes() == &tip {
                SourceStatus::Current
            } else {
                SourceStatus::NeedsReview
            })
        }
        _ => Some(SourceStatus::SourceMissing),
    };
    Ok(ActiveSource {
        source_binding_id,
        reference,
        version,
        status,
        review,
    })
}
