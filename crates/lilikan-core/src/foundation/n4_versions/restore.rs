//! Khôi phục blob của một mốc sang revision mới trong phiên bản đang viết.

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    Revision, advance_revision, find_revision, read_content, read_working_revision,
    storage::{read_head, read_source, read_tip, uuid_at},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::n3_editor::{DocTarget, Editor, RestoreWrite, record_content_write},
};

/// Khôi phục mốc nguồn của cùng Doc và ngữ cảnh, với đầu làm việc đã đối chiếu.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerRestoreReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub expected_rev: Uuid,
    pub source_revision_id: Uuid,
}

/// Mốc khôi phục đã ghi bền và phiên bản chứa mốc mới.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerRestoreRes {
    pub revision_id: Uuid,
    pub version_id: Uuid,
}

/// Ghi một revision mới vào bản làm việc. Giữ nguyên nội dung và lịch sử của mốc nguồn.
/// Đích hoặc nguồn không dùng được trả `notfound.*`, mốc đích cũ trả `conflict.stale`.
/// Dùng cùng Editor với các khung để thu quyền cũ khi commit thành công.
/// Lượt gửi lại giữ revision đã ghi. Mã lượt xung đột trả `conflict.state`.
pub fn ver_restore(
    editor: &Editor,
    req: VerRestoreReq,
    now: UtcMs,
) -> Result<VerRestoreRes, AppError> {
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    editor.with_restore(target, now, |tx| {
        let head = read_head(tx, req.context_id, req.doc_id)?;
        let prior = find_revision(tx, req.op_id.0)?;
        if prior.is_none() && head.working_revision_id != req.expected_rev {
            return Err(AppError::new("conflict.stale"));
        }
        if let Some(prior) = prior {
            if prior.context_id != req.context_id
                || prior.doc_id != req.doc_id
                || prior.save_kind != "restore"
                || prior.parent_revision_id != Some(req.expected_rev)
            {
                return Err(AppError::new("conflict.state")
                    .with_detail("op_id already belongs to a different restore request"));
            }
            let source_id = tx
                .query_row(
                    "SELECT revision_id FROM doc_pins
                     WHERE reason_part = 'n4' AND reason_code = 'version_source' AND reason_ref = ?1",
                    [prior.revision_id.as_bytes()],
                    |row| uuid_at(row, 0),
                )
                .optional()?;
            let same_source = match source_id {
                Some(id) => id == req.source_revision_id,
                // Mốc cũ có thể chỉ lưu dấu cha và blob, chưa có dòng ghim nguồn.
                None => {
                    read_source(tx, req.context_id, req.doc_id, req.source_revision_id)?
                        .content_key == prior.content_key
                }
            };
            if !same_source {
                return Err(AppError::new("conflict.state")
                    .with_detail("op_id already belongs to a different restore source"));
            }
            return Ok((
                VerRestoreRes {
                    revision_id: prior.revision_id,
                    version_id: prior.version_id,
                },
                RestoreWrite::Replay,
            ));
        }
        let source = read_source(tx, req.context_id, req.doc_id, req.source_revision_id)?;
        let current = read_working_revision(tx, req.context_id, req.doc_id)?;
        read_tip(tx, req.context_id, req.doc_id, current.version_id)?;
        read_content(tx, &source.content_key)?;
        let is_content_write = current.content_key != source.content_key;
        let revision = Revision {
            context_id: req.context_id,
            doc_id: req.doc_id,
            version_id: current.version_id,
            revision_id: req.op_id.0,
            parent_revision_id: Some(current.revision_id),
            content_key: source.content_key,
            save_kind: "restore".to_owned(),
        };
        // Mốc mới dùng lại đúng blob đã kiểm. Bản sao giống hệt vẫn có lịch sử khôi phục.
        advance_revision(tx, &head, &revision, is_content_write, now)?;
        // Ghim đúng nguồn của lần khôi phục để đối chiếu op_id đến khi đầu làm việc đổi.
        tx.execute(
            "INSERT INTO doc_pins (revision_id, reason_code, reason_part, reason_ref, pinned_utc_ms)
             VALUES (?1, 'version_source', 'n4', ?2, ?3)",
            params![req.source_revision_id.as_bytes(), revision.revision_id.as_bytes(), now],
        )?;
        if is_content_write {
            record_content_write(
                tx,
                target,
                head.scope_id,
                revision.revision_id,
                req.op_id,
                now,
            )?;
        }
        let result = VerRestoreRes {
            revision_id: revision.revision_id,
            version_id: revision.version_id,
        };
        let write = if is_content_write {
            RestoreWrite::ContentChanged(revision)
        } else {
            RestoreWrite::SameContent
        };
        Ok((result, write))
    })
}
