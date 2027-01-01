//! Tạo Doc dịch và gắn nguồn trong một giao dịch của kho.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{
    CreateTranslationReq, SetSourceReq, SourceReference, TrTranslationCreateRes,
    require_translation,
    source::{bind_source, invalid, require_pair_enabled},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{DocId, VolumeId},
        language::same_language,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::{DocKind, EdDocCreateReq, create_doc},
    },
};

/// Tạo bản dịch trống đã gắn đúng mốc nguồn: bản gốc ở Chương thì bản dịch vào chính Chương đó, bản gốc là
/// Bản thảo thì bản dịch là Bản thảo cùng Quyển. `op_id` là ID Doc: gửi lại trả
/// kết quả cũ, không gắn lại dù nguồn nay đã đổi; dùng cho ngữ cảnh, ngôn ngữ khác hoặc cho Doc không
/// phải bản dịch trả `conflict.state`. Bản gốc thiếu trả `notfound.*`, trùng ngôn ngữ hoặc sai mốc trả
/// `input.invalid`, tắt tính năng trả `module.off`. Lỗi ở bước nào cũng không để lại Doc.
pub fn create_translation(
    vault: &Vault,
    req: &CreateTranslationReq,
    now: UtcMs,
) -> Result<TrTranslationCreateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        if let Some(recorded) = recorded(tx, req)? {
            return Ok(recorded);
        }
        let context = req.context_id;
        require_translation(tx, context, req.source_doc_id)?;
        require_pair_enabled(tx, context, req.source_doc_id)?;
        let (source_language, volume): (String, Option<[u8; 16]>) = tx.query_row(
            "SELECT d.language_tag, COALESCE(cp.volume_id, dp.volume_id)
             FROM docs d
             LEFT JOIN doc_placements dp ON dp.context_id = ?1 AND dp.doc_id = d.doc_id
             LEFT JOIN chapter_docs cd ON cd.context_id = ?1 AND cd.doc_id = d.doc_id
             LEFT JOIN chapter_placements cp ON cp.context_id = cd.context_id AND cp.chapter_id = cd.chapter_id
             WHERE d.doc_id = ?2",
            params![context.to_bytes(), req.source_doc_id.to_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        // N3 hiểu thẻ trống là «ngôn ngữ của chỗ chứa», không phải ngôn ngữ tác giả đã chọn.
        if req.language_tag.is_empty() || same_language(&source_language, &req.language_tag) {
            return Err(invalid("language_tag"));
        }
        let doc_id = create_doc(
            tx,
            EdDocCreateReq {
                op_id: req.op_id,
                context_id: context,
                volume_id: volume.map(VolumeId::from_bytes),
                title: req.title.clone(),
                doc_kind: DocKind::Prose,
                language_tag: req.language_tag.clone(),
            },
        )?
        .doc_id;
        let version_id = tx.query_row(
            "SELECT main_version_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
            params![context.to_bytes(), doc_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )?;
        let source_binding_id = bind_source(
            tx,
            &SetSourceReq {
                op_id: req.op_id,
                context_id: context,
                translated_doc_id: doc_id,
                translated_version_id: version_id,
                source: SourceReference::Revision {
                    doc_id: req.source_doc_id,
                    revision_id: req.source_revision_id,
                },
                confirmed: false,
            },
            now,
        )?;
        Ok(TrTranslationCreateRes {
            doc_id,
            version_id,
            source_binding_id,
        })
    })
}

/// Kết quả của lượt đã ghi. Liên kết đầu tiên của Doc là liên kết lượt đó tạo, dù nay còn hiệu lực hay không.
/// Đầu tiên theo thứ tự ghi, không theo giờ: đồng hồ máy có thể lùi giữa hai lần gắn.
fn recorded(
    conn: &Connection,
    req: &CreateTranslationReq,
) -> Result<Option<TrTranslationCreateRes>, AppError> {
    let doc_id = DocId(req.op_id.0);
    let language: Option<String> = conn
        .query_row(
            "SELECT language_tag FROM docs WHERE doc_id = ?1",
            [doc_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    let Some(language) = language else {
        return Ok(None);
    };
    let bound: Option<(Uuid, Uuid)> = conn
        .query_row(
            "SELECT s.translated_version_id, s.source_binding_id
             FROM tr_sources s JOIN doc_heads h ON h.context_id = s.context_id AND h.doc_id = s.translated_doc_id
             WHERE s.context_id = ?1 AND s.translated_doc_id = ?2
             ORDER BY s.rowid LIMIT 1",
            params![req.context_id.to_bytes(), doc_id.to_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?))),
        )
        .optional()?;
    match bound {
        Some((version_id, source_binding_id)) if language == req.language_tag => {
            Ok(Some(TrTranslationCreateRes {
                doc_id,
                version_id,
                source_binding_id,
            }))
        }
        _ => Err(AppError::new("conflict.state").with_detail("Translation op_id already used")),
    }
}
