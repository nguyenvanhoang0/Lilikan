//! Đọc quan hệ hiệu lực và đầu của đúng phiên bản nguồn trong cùng ảnh chụp.

use rusqlite::{Connection, Row, params};
use uuid::Uuid;

use super::{
    ActiveSource, SourceReference, SourceReview, SourceStatus, SourceVersion, TrTranslationListRes,
    Translation, UnlinkedDraft, VersionSource, require_translation, review::require_open,
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n4_versions::first_lines,
    },
};

// Cột 0 là phiên bản dịch, cột 1–14 cho `read_binding`. Hai danh sách đọc chung để trạng thái không lệch nhau.
// So chữ chứ không so mã mốc: gõ rồi xóa có mốc mới nhưng không có gì phải rà. Mốc đã mất thì coi là khác.
// Cột 8 trống khi phiên bản nguồn không còn đầu.
const BINDING_COLUMNS: &str =
    "dv.version_id, s.source_binding_id, s.source_doc_id, s.source_revision_id,
    s.external_source_ref, sv.version_id, sv.version_no, sv.label,
    CASE WHEN tip.revision_id IS NOT NULL THEN compared.content_key IS NOT source_now.content_key END,
    COALESCE(o.lifecycle = 'active' AND o.presence = 'present'
        AND version_object.lifecycle = 'active' AND version_object.presence = 'present', 0),
    v.review_id, v.source_revision_id, v.translated_revision_id, v.reviewed_utc_ms,
    translated_then.content_key IS NOT translated_now.content_key";
const BINDING_JOINS: &str = "JOIN doc_versions dv ON dv.doc_id = translated_tip.doc_id AND dv.version_id = translated_tip.version_id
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
    LEFT JOIN doc_revisions compared ON compared.doc_id = s.source_doc_id
        AND compared.revision_id = COALESCE(v.source_revision_id, s.source_revision_id)
    LEFT JOIN doc_revisions source_now ON source_now.revision_id = tip.revision_id
    LEFT JOIN doc_revisions translated_then ON translated_then.revision_id = v.translated_revision_id
    LEFT JOIN doc_revisions translated_now ON translated_now.revision_id = translated_tip.revision_id";

/// Liệt kê phiên bản theo thứ tự tăng dần, kể cả bản chưa gắn nguồn và khi tính năng tắt.
/// Doc dịch thiếu hoặc đã lưu trữ trả `notfound.*`; nguồn thiếu được báo trong từng phiên bản.
pub fn list_sources(
    vault: &Vault,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Vec<VersionSource>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        require_translation(conn, context_id, doc_id)?;
        let mut statement = conn.prepare(&format!(
            "SELECT {BINDING_COLUMNS}
             FROM doc_version_tips translated_tip
             {BINDING_JOINS}
             WHERE translated_tip.context_id = ?1 AND translated_tip.doc_id = ?2
             ORDER BY dv.version_no"
        ))?;
        let mut rows = statement.query(params![context_id.to_bytes(), doc_id.to_bytes()])?;
        let mut versions = Vec::new();
        while let Some(row) = rows.next()? {
            let source = match row.get(1)? {
                Some(binding_id) => Some(read_binding(row, Uuid::from_bytes(binding_id))?),
                None => None,
            };
            versions.push(VersionSource {
                translated_version_id: Uuid::from_bytes(row.get(0)?),
                source,
            });
        }
        Ok(versions)
    })
}

/// Ngôn ngữ và các bản dịch của một Doc gốc: mỗi Doc dịch một dòng, lấy phiên bản đang viết. Xếp theo ngôn ngữ, tên, ID;
/// bỏ Doc ở Lưu trữ. Đọc được cả khi tính năng tắt. Doc gốc thiếu hoặc đã lưu trữ trả `notfound.*`.
pub fn list_translations(
    vault: &Vault,
    context_id: ContextId,
    source_doc_id: DocId,
) -> Result<TrTranslationListRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_translations(conn, context_id, source_doc_id)
    })
}

pub(super) fn read_translations(
    conn: &Connection,
    context_id: ContextId,
    source_doc_id: DocId,
) -> Result<TrTranslationListRes, AppError> {
    require_translation(conn, context_id, source_doc_id)?;
    let source_language_tag = conn.query_row(
        "SELECT language_tag FROM docs WHERE doc_id = ?1",
        [source_doc_id.to_bytes()],
        |row| row.get(0),
    )?;
    let mut statement = conn.prepare(&format!(
            "SELECT {BINDING_COLUMNS}, d.doc_id, d.title, d.language_tag, dv.version_no, dv.label,
                    translated_tip.revision_id, compared.saved_utc_ms
             FROM doc_heads h
             JOIN doc_revisions working ON working.revision_id = h.working_revision_id
             JOIN doc_version_tips translated_tip ON translated_tip.context_id = h.context_id
                 AND translated_tip.doc_id = h.doc_id AND translated_tip.version_id = working.version_id
             JOIN docs d ON d.doc_id = h.doc_id
             JOIN objects translated ON translated.object_id = d.doc_id
             {BINDING_JOINS}
             WHERE h.context_id = ?1 AND s.source_doc_id = ?2
               AND translated.lifecycle = 'active' AND translated.presence = 'present'
             ORDER BY d.language_tag, d.title, d.doc_id"
        ))?;
    let mut rows = statement.query(params![context_id.to_bytes(), source_doc_id.to_bytes()])?;
    let mut translations = Vec::new();
    while let Some(row) = rows.next()? {
        translations.push(Translation {
            doc_id: DocId::from_bytes(row.get(15)?),
            title: row.get(16)?,
            first_line: String::new(),
            language_tag: row.get(17)?,
            version: SourceVersion {
                version_id: Uuid::from_bytes(row.get(0)?),
                version_no: row.get(18)?,
                label: row.get(19)?,
            },
            revision_id: Uuid::from_bytes(row.get(20)?),
            source: read_binding(row, Uuid::from_bytes(row.get(1)?))?,
            source_saved_utc_ms: row.get(21)?,
        });
    }
    let revisions: Vec<Uuid> = translations.iter().map(|item| item.revision_id).collect();
    let mut lines = first_lines(conn, &revisions)?;
    for item in &mut translations {
        item.first_line = lines.remove(&item.revision_id).unwrap_or_default();
    }
    Ok(TrTranslationListRes {
        source_language_tag,
        translations,
    })
}

/// Bản thảo đang dùng của ngữ cảnh, ở mọi Quyển, mà phiên bản đang viết chưa có nguồn hiệu lực. Sửa gần
/// nhất đứng trước. Ngữ cảnh thiếu hoặc đã lưu trữ trả `notfound.*`.
pub fn list_unlinked_drafts(
    vault: &Vault,
    context_id: ContextId,
) -> Result<Vec<UnlinkedDraft>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_unlinked_drafts(conn, context_id)
    })
}

pub(super) fn read_unlinked_drafts(
    conn: &Connection,
    context_id: ContextId,
) -> Result<Vec<UnlinkedDraft>, AppError> {
    require_open(conn, context_id.0)?;
    let mut statement = conn.prepare(
            "SELECT d.doc_id, d.title, d.language_tag, h.working_revision_id
             FROM doc_heads h
             JOIN docs d ON d.doc_id = h.doc_id
             JOIN objects o ON o.object_id = d.doc_id
             JOIN doc_revisions working ON working.revision_id = h.working_revision_id
             WHERE h.context_id = ?1 AND d.doc_kind = 'prose'
               AND o.lifecycle = 'active' AND o.presence = 'present'
               AND NOT EXISTS (SELECT 1 FROM chapter_docs c
                   WHERE c.context_id = h.context_id AND c.doc_id = h.doc_id)
               AND NOT EXISTS (SELECT 1 FROM tr_sources s
                   WHERE s.context_id = h.context_id AND s.translated_version_id = working.version_id
                     AND s.active = 1)
             ORDER BY d.updated_utc_ms DESC, d.doc_id",
        )?;
    let mut rows = statement.query([context_id.to_bytes()])?;
    let mut drafts = Vec::new();
    let mut revisions = Vec::new();
    while let Some(row) = rows.next()? {
        revisions.push(Uuid::from_bytes(row.get(3)?));
        drafts.push(UnlinkedDraft {
            doc_id: DocId::from_bytes(row.get(0)?),
            title: row.get(1)?,
            first_line: String::new(),
            language_tag: row.get(2)?,
        });
    }
    let mut lines = first_lines(conn, &revisions)?;
    for (draft, revision) in drafts.iter_mut().zip(&revisions) {
        draft.first_line = lines.remove(revision).unwrap_or_default();
    }
    Ok(drafts)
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
    // Lượt rà chỉ dời mốc so. `reference` vẫn là mốc bản này được dịch từ đó.
    let source_changed: Option<bool> = row.get(8)?;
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
    let status = match (&reference, source_changed, available) {
        (SourceReference::External(_), _, _) => None,
        (SourceReference::Revision { .. }, Some(false), true) => Some(SourceStatus::Current),
        (SourceReference::Revision { .. }, Some(true), true) => Some(SourceStatus::NeedsReview),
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
