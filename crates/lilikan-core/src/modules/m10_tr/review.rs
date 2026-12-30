//! Ghi và hoàn tác lượt rà. Lượt rà chỉ thêm mốc so, không đổi liên kết nguồn.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{
    RecordReviewReq, require_translation,
    source::{invalid, require_pair_enabled},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Ghi lượt rà cho liên kết đang hiệu lực, trả `op_id` làm ID. Gửi lại cùng yêu cầu trả ID cũ,
/// cùng `op_id` với mốc khác trả `conflict.state`. Mốc không còn là đầu trả `conflict.stale`;
/// mốc của phiên bản khác hoặc nguồn ngoài trả `input.invalid`; đích thiếu trả `notfound.*`;
/// tắt tính năng trả `module.off`.
pub fn record_review(vault: &Vault, req: &RecordReviewReq, now: UtcMs) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        // Trước mọi phép kiểm khác: lượt đầu đã ghi thì lượt gửi lại vẫn đúng, dù đầu nay đã đổi.
        if let Some(same) = matches_recorded(tx, req)? {
            return if same {
                Ok(req.op_id.0)
            } else {
                Err(AppError::new("conflict.state").with_detail("Review op_id already used"))
            };
        }
        let context = req.context_id;
        let translated_doc = tx
            .query_row(
                "SELECT doc_id FROM doc_version_tips WHERE context_id = ?1 AND version_id = ?2",
                params![context.to_bytes(), req.translated_version_id.as_bytes()],
                |row| row.get(0).map(DocId::from_bytes),
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        require_translation(tx, context, translated_doc)?;
        require_pair_enabled(tx, context, translated_doc)?;

        type Bound = (Uuid, Option<(DocId, Uuid)>);
        let (binding, bound): Bound = tx
            .query_row(
                "SELECT source_binding_id, source_doc_id, source_revision_id FROM tr_sources
                 WHERE context_id = ?1 AND translated_version_id = ?2 AND active = 1",
                params![context.to_bytes(), req.translated_version_id.as_bytes()],
                |row| {
                    let doc = row.get::<_, Option<_>>(1)?.map(DocId::from_bytes);
                    let revision = row.get::<_, Option<_>>(2)?.map(Uuid::from_bytes);
                    Ok((Uuid::from_bytes(row.get(0)?), doc.zip(revision)))
                },
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        let (source_doc, bound_revision) = bound.ok_or_else(|| invalid("source_revision_id"))?;
        let source_version = version_of(tx, source_doc, bound_revision)?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        require_open(tx, source_doc.0)?;
        require_open(tx, source_version)?;

        let sides = [
            (source_doc, source_version, req.source_revision_id, "source_revision_id"),
            (
                translated_doc,
                req.translated_version_id,
                req.translated_revision_id,
                "translated_revision_id",
            ),
        ];
        for (doc, version, revision, field) in sides {
            if version_of(tx, doc, revision)? != Some(version) {
                return Err(invalid(field));
            }
        }
        for (doc, version, revision, field) in sides {
            if !is_tip(tx, context, doc, version, revision)? {
                return Err(AppError::new("conflict.stale").with_detail(field));
            }
        }
        tx.execute(
            "INSERT INTO tr_reviews (review_id, source_binding_id, source_doc_id, source_revision_id,
                 translated_doc_id, translated_revision_id, reviewed_utc_ms, write_order)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, COALESCE(MAX(write_order), 0) + 1
             FROM tr_reviews WHERE source_binding_id = ?2",
            params![
                req.op_id.to_bytes(),
                binding.as_bytes(),
                source_doc.to_bytes(),
                req.source_revision_id.as_bytes(),
                translated_doc.to_bytes(),
                req.translated_revision_id.as_bytes(),
                now,
            ],
        )?;
        Ok(req.op_id.0)
    })
}

/// Xóa lượt rà mới nhất của liên kết đang hiệu lực. Đã có lượt mới hơn hoặc nguồn đã đổi trả
/// `conflict.state`; lượt không có hoặc đã hoàn tác trả `notfound.object`; Doc dịch ở Lưu trữ
/// trả `notfound.archived`; tắt tính năng trả `module.off`.
pub fn undo_review(vault: &Vault, review_id: Uuid) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (context, doc, is_latest): (ContextId, DocId, bool) = tx
            .query_row(
                "SELECT s.context_id, s.translated_doc_id,
                        s.active = 1 AND NOT EXISTS (
                            SELECT 1 FROM tr_reviews newer
                            WHERE newer.source_binding_id = v.source_binding_id
                              AND (newer.write_order, newer.review_id) > (v.write_order, v.review_id))
                 FROM tr_reviews v JOIN tr_sources s USING (source_binding_id)
                 WHERE v.review_id = ?1",
                [review_id.as_bytes()],
                |row| {
                    Ok((
                        ContextId::from_bytes(row.get(0)?),
                        DocId::from_bytes(row.get(1)?),
                        row.get(2)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        require_translation(tx, context, doc)?;
        require_pair_enabled(tx, context, doc)?;
        if !is_latest {
            return Err(AppError::new("conflict.state").with_detail("Review is no longer the latest"));
        }
        tx.execute("DELETE FROM tr_reviews WHERE review_id = ?1", [review_id.as_bytes()])?;
        Ok(())
    })
}

/// `None` khi `op_id` chưa dùng; ngược lại cho biết lượt đã ghi có cùng yêu cầu không.
fn matches_recorded(conn: &Connection, req: &RecordReviewReq) -> Result<Option<bool>, AppError> {
    Ok(conn
        .query_row(
            "SELECT s.context_id = ?2 AND s.translated_version_id = ?3
                    AND v.source_revision_id = ?4 AND v.translated_revision_id = ?5
             FROM tr_reviews v JOIN tr_sources s USING (source_binding_id)
             WHERE v.review_id = ?1",
            params![
                req.op_id.to_bytes(),
                req.context_id.to_bytes(),
                req.translated_version_id.as_bytes(),
                req.source_revision_id.as_bytes(),
                req.translated_revision_id.as_bytes(),
            ],
            |row| row.get(0),
        )
        .optional()?)
}

pub(super) fn require_open(conn: &Connection, object_id: Uuid) -> Result<(), AppError> {
    let state: Option<String> = conn
        .query_row(
            "SELECT lifecycle FROM objects WHERE object_id = ?1 AND presence = 'present'",
            [object_id.as_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    match state.as_deref() {
        Some("active") => Ok(()),
        Some("archived") => Err(AppError::new("notfound.archived")),
        _ => Err(AppError::new("notfound.object")),
    }
}

fn version_of(conn: &Connection, doc: DocId, revision: Uuid) -> Result<Option<Uuid>, AppError> {
    Ok(conn
        .query_row(
            "SELECT version_id FROM doc_revisions WHERE doc_id = ?1 AND revision_id = ?2",
            params![doc.to_bytes(), revision.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?)
}

fn is_tip(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
    version: Uuid,
    revision: Uuid,
) -> Result<bool, AppError> {
    Ok(conn
        .prepare(
            "SELECT 1 FROM doc_version_tips
             WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3 AND revision_id = ?4",
        )?
        .exists(params![
            context.to_bytes(),
            doc.to_bytes(),
            version.as_bytes(),
            revision.as_bytes()
        ])?)
}
