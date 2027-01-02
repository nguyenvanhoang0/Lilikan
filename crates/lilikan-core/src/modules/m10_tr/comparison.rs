//! Đọc quan hệ hiệu lực và đầu của đúng phiên bản nguồn trong cùng ảnh chụp.

use rusqlite::{Connection, Row, params};
use uuid::Uuid;

use super::{
    ActiveSource, SourceReference, SourceReview, SourceStatus, SourceVersion, TrTranslationListRes,
    TrTranslationStatus, Translation, UnlinkedDraft, VersionSource, require_translation,
    review::require_open,
    status::{BINDING_JOINS, STATUS_COLUMN_COUNT, STATUS_COLUMNS, StatusFacts},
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

// Cột 0 là phiên bản dịch, cột 1–15 cho `read_binding`, `STATUS_COLUMNS` nối tiếp từ `STATUS_AT`.
const BINDING_COLUMNS: &str =
    "dv.version_id, s.source_binding_id, s.source_doc_id, s.source_revision_id,
    s.external_source_ref, sv.version_id, sv.version_no, sv.label,
    v.review_id, v.source_revision_id, v.translated_revision_id, v.reviewed_utc_ms,
    translated_then.content_key IS NOT translated_now.content_key,
    CASE WHEN main.version_id IS NULL THEN sv.version_id ELSE main.version_id END,
    CASE WHEN main.version_id IS NULL THEN sv.version_no ELSE main.version_no END,
    CASE WHEN main.version_id IS NULL THEN sv.label ELSE main.label END";
const STATUS_AT: usize = 16;
const AFTER_STATUS: usize = STATUS_AT + STATUS_COLUMN_COUNT;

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
            "SELECT {BINDING_COLUMNS}, {STATUS_COLUMNS}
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
            "SELECT {BINDING_COLUMNS}, {STATUS_COLUMNS}, d.doc_id, d.title, d.language_tag, dv.version_no, dv.label,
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
            doc_id: DocId::from_bytes(row.get(AFTER_STATUS)?),
            title: row.get(AFTER_STATUS + 1)?,
            first_line: String::new(),
            language_tag: row.get(AFTER_STATUS + 2)?,
            version: SourceVersion {
                version_id: Uuid::from_bytes(row.get(0)?),
                version_no: row.get(AFTER_STATUS + 3)?,
                label: row.get(AFTER_STATUS + 4)?,
            },
            revision_id: Uuid::from_bytes(row.get(AFTER_STATUS + 5)?),
            source: read_binding(row, Uuid::from_bytes(row.get(1)?))?,
            source_saved_utc_ms: row.get(AFTER_STATUS + 6)?,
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
    let facts = StatusFacts::read(row, STATUS_AT)?;
    let status = match (&reference, facts.status()) {
        (SourceReference::External(_), _) => None,
        (_, TrTranslationStatus::NeedsReview) => Some(SourceStatus::NeedsReview),
        (_, TrTranslationStatus::SourceMissing) => Some(SourceStatus::SourceMissing),
        (_, TrTranslationStatus::Unreviewed) if facts.is_changed => Some(SourceStatus::Unreviewed),
        _ => Some(SourceStatus::Current),
    };
    let compared_version = match status {
        None | Some(SourceStatus::SourceMissing) => None,
        _ => read_version(row, 13)?,
    };
    // Lượt rà chỉ dời mốc so. `reference` vẫn là mốc bản này được dịch từ đó.
    let review = match row.get(8)? {
        Some(review_id) => Some(SourceReview {
            review_id: Uuid::from_bytes(review_id),
            source_revision_id: Uuid::from_bytes(row.get(9)?),
            translated_revision_id: Uuid::from_bytes(row.get(10)?),
            reviewed_utc_ms: row.get(11)?,
            translation_changed: row.get(12)?,
        }),
        None => None,
    };
    Ok(ActiveSource {
        source_binding_id,
        reference,
        version: read_version(row, 5)?,
        compared_version,
        status,
        review,
    })
}

fn read_version(row: &Row<'_>, start: usize) -> Result<Option<SourceVersion>, AppError> {
    Ok(match row.get(start)? {
        Some(version_id) => Some(SourceVersion {
            version_id: Uuid::from_bytes(version_id),
            version_no: row.get(start + 1)?,
            label: row.get(start + 2)?,
        }),
        None => None,
    })
}
