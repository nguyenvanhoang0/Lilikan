//! Gắn và thay nguồn trong hàng ghi của kho, giữ nguyên các liên kết đã thay.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{SetSourceReq, SourceReference, placement::follow_source, require_translation};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{DocId, LibraryId, StoryId, VolumeId},
        language::same_language,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::chapter_of_doc,
        n6_framework::configuration::{ScopeTarget, read_scope_features},
    },
};

const PAIR_FEATURE: &str = "lang.pair";

/// Gắn nguồn cho phiên bản dịch, hoặc giữ lịch sử khi đổi nguồn có xác nhận.
/// Gửi lại nguồn đang hiệu lực trả cùng ID liên kết và giữ thời điểm xác nhận.
/// Bản dịch theo bản gốc vào Chương của nó trong cùng giao dịch, bản gốc là Bản thảo thì về Bản thảo.
/// Phiên bản khác của Doc còn dịch từ Doc gốc khác trả `conflict.state`, nêu từng phiên bản ở `fields`.
/// Đích thiếu trả `notfound.*`, đầu vào sai trả `input.invalid`, tắt tính năng trả `module.off`.
pub fn set_source(vault: &Vault, req: &SetSourceReq, now: UtcMs) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| bind_source(tx, req, now))
}

/// Phần ghi của [`set_source`] trong giao dịch của bên gọi. Lỗi thì bên gọi bỏ cả giao dịch.
pub(super) fn bind_source(
    tx: &Transaction<'_>,
    req: &SetSourceReq,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    require_translation(tx, req.context_id, req.translated_doc_id)?;
    let version_exists = tx.prepare(
        "SELECT 1 FROM doc_version_tips WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3",
    )?.exists(params![req.context_id.to_bytes(), req.translated_doc_id.to_bytes(), req.translated_version_id.as_bytes()])?;
    if !version_exists {
        return Err(AppError::new("notfound.object"));
    }
    require_pair_enabled(tx, req.context_id, req.translated_doc_id)?;
    // Doc chính và phần của Chương là bản gốc của Truyện, không đánh dấu thành bản dịch được.
    if matches!(
        chapter_of_doc(tx, req.context_id, req.translated_doc_id)?,
        Some((_, false))
    ) {
        return Err(invalid("translated_doc_id"));
    }

    let current = active_binding(tx, req)?;
    if let Some((id, source)) = &current {
        if source == &req.source {
            // Liên kết có từ trước P-G25 chưa đưa bản dịch vào Chương, gắn lại thì sửa luôn chỗ của nó.
            follow_source(tx, req.op_id, req.context_id, req.translated_doc_id, now)?;
            return Ok(*id);
        }
        if !req.confirmed {
            return Err(invalid("confirmed"));
        }
    }
    let (source_doc, source_revision, external) = match &req.source {
        SourceReference::Revision {
            doc_id,
            revision_id,
        } => {
            validate_revision(tx, req, *doc_id, *revision_id)?;
            require_same_origin(tx, req, *doc_id)?;
            (Some(doc_id.to_bytes()), Some(*revision_id.as_bytes()), None)
        }
        SourceReference::External(reference) => {
            let json = serde_json::to_string(reference)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            (None, None, Some(json))
        }
    };

    // Tắt và thêm trong cùng giao dịch để lỗi của lượt thêm không làm mất nguồn hiệu lực.
    if let Some((id, _)) = current {
        tx.execute(
            "UPDATE tr_sources SET active = 0 WHERE source_binding_id = ?1",
            [id.as_bytes()],
        )?;
    }
    let id = Uuid::new_v4();
    tx.execute(
        "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id, translated_version_id,
             source_doc_id, source_revision_id, external_source_ref, confirmed_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![id.as_bytes(), req.context_id.to_bytes(), req.translated_doc_id.to_bytes(),
            req.translated_version_id.as_bytes(), source_doc, source_revision, external, now],
    )?;
    follow_source(tx, req.op_id, req.context_id, req.translated_doc_id, now)?;
    Ok(id)
}

// Mọi phiên bản của một bản dịch cùng một Doc gốc, vì cả Doc chỉ đứng ở một Chương. Phiên bản vướng nêu ở `fields`.
fn require_same_origin(
    conn: &Connection,
    req: &SetSourceReq,
    source: DocId,
) -> Result<(), AppError> {
    let others = conn
        .prepare(
            "SELECT s.translated_version_id, v.version_no FROM tr_sources s
             JOIN doc_versions v ON v.version_id = s.translated_version_id
             WHERE s.context_id = ?1 AND s.translated_doc_id = ?2 AND s.active = 1
               AND s.translated_version_id <> ?3 AND s.source_doc_id <> ?4
             ORDER BY v.version_no",
        )?
        .query_map(
            params![
                req.context_id.to_bytes(),
                req.translated_doc_id.to_bytes(),
                req.translated_version_id.as_bytes(),
                source.to_bytes()
            ],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, i64>(1)?)),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    if others.is_empty() {
        return Ok(());
    }
    let numbers: Vec<_> = others.iter().map(|(_, no)| format!("v{no}")).collect();
    let mut error = AppError::new("conflict.state").with_detail(format!(
        "Translated from another document: {}",
        numbers.join(", ")
    ));
    error.fields = Some(
        others
            .iter()
            .map(|(version, _)| FieldError {
                field: version.to_string(),
                reason_key: "other_source".into(),
            })
            .collect(),
    );
    Err(error)
}

fn active_binding(
    conn: &Connection,
    req: &SetSourceReq,
) -> Result<Option<(Uuid, SourceReference)>, AppError> {
    let mut statement = conn.prepare(
        "SELECT source_binding_id, source_doc_id, source_revision_id, external_source_ref FROM tr_sources
         WHERE context_id = ?1 AND translated_version_id = ?2 AND active = 1",
    )?;
    let mut rows = statement.query(params![
        req.context_id.to_bytes(),
        req.translated_version_id.as_bytes()
    ])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    Ok(Some((
        Uuid::from_bytes(row.get(0)?),
        SourceReference::read(row, 1)?,
    )))
}

pub(super) fn require_pair_enabled(
    conn: &Connection,
    context_id: super::ContextId,
    doc_id: DocId,
) -> Result<(), AppError> {
    // Hai bảng vị trí loại trừ nhau cho một Doc trong cùng ngữ cảnh. Đọc cùng giao dịch ghi liên kết.
    let (scope, is_library, volume): ([u8; 16], bool, Option<[u8; 16]>) = conn.query_row(
        "SELECT s.scope_id, s.scope_kind = 'library', COALESCE(cp.volume_id, dp.volume_id)
         FROM contexts c JOIN scopes s ON s.scope_id = c.scope_id
         LEFT JOIN doc_placements dp ON dp.context_id = c.context_id AND dp.doc_id = ?2
         LEFT JOIN chapter_docs cd ON cd.context_id = c.context_id AND cd.doc_id = ?2
         LEFT JOIN chapter_placements cp ON cp.context_id = cd.context_id AND cp.chapter_id = cd.chapter_id
         WHERE c.context_id = ?1",
        params![context_id.to_bytes(), doc_id.to_bytes()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let target = if let Some(volume) = volume {
        ScopeTarget::Volume(VolumeId::from_bytes(volume))
    } else if is_library {
        ScopeTarget::Library(LibraryId::from_bytes(scope))
    } else {
        ScopeTarget::Story(StoryId::from_bytes(scope))
    };
    let features = read_scope_features(conn, target)?;
    if !features
        .get(PAIR_FEATURE)
        .is_some_and(|feature| feature.value)
    {
        return Err(AppError::new("module.off").with_detail(PAIR_FEATURE));
    }
    Ok(())
}

fn validate_revision(
    conn: &Connection,
    req: &SetSourceReq,
    doc_id: DocId,
    revision_id: Uuid,
) -> Result<(), AppError> {
    if doc_id == req.translated_doc_id {
        return Err(invalid("source_doc_id"));
    }
    let (source_tag, lifecycle, translated_tag): (String, String, String) = conn.query_row(
        "SELECT d.language_tag, o.lifecycle, destination.language_tag
         FROM docs d JOIN objects o ON o.object_id = d.doc_id JOIN docs destination ON destination.doc_id = ?2
         WHERE d.doc_id = ?1 AND o.lifecycle <> 'purged_stub' AND o.presence = 'present'",
        params![doc_id.to_bytes(), req.translated_doc_id.to_bytes()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).optional()?.ok_or_else(|| AppError::new("notfound.object"))?;
    if lifecycle == "archived" {
        return Err(AppError::new("notfound.archived"));
    }
    if same_language(&source_tag, &translated_tag) {
        return Err(invalid("source_doc_id"));
    }
    let revision_exists = conn.prepare(
        "SELECT 1 FROM doc_revisions r
         JOIN doc_version_tips tip ON tip.doc_id = r.doc_id AND tip.version_id = r.version_id AND tip.context_id = ?1
         WHERE r.doc_id = ?2 AND r.revision_id = ?3",
    )?.exists(params![req.context_id.to_bytes(), doc_id.to_bytes(), revision_id.as_bytes()])?;
    if !revision_exists {
        return Err(invalid("source_revision_id"));
    }
    Ok(())
}

pub(super) fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}
