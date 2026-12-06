//! Chọn bản chính của Doc theo tác giả hoặc lần ghi nội dung gần nhất.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::storage::{Head, publish_doc_event, read_head, read_tip, uuid_at};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Chọn một phiên bản làm bản chính. `version_id` rỗng bật lại chế độ tự động.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerSetMainReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub expected_rev: Uuid,
    pub version_id: Option<Uuid>,
}

/// Bản chính hiệu lực và chế độ đã lưu của Doc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerSetMainRes {
    pub main_version_id: Uuid,
    pub main_auto: bool,
}

/// Đặt bản chính và chế độ của Doc trong một giao dịch, giữ đầu làm việc.
/// Đích hoặc phiên bản không dùng được trả `notfound.*`, đầu làm việc cũ trả `conflict.stale`.
pub fn ver_set_main(
    vault: &Vault,
    req: VerSetMainReq,
    now: UtcMs,
) -> Result<VerSetMainRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = read_head(tx, req.context_id, req.doc_id)?;
        if head.working_revision_id != req.expected_rev {
            return Err(AppError::new("conflict.stale"));
        }
        let main_version_id = match req.version_id {
            Some(version) => version,
            None if head.main_auto => head.main_version_id,
            None => latest_content_version(tx, &head)?.unwrap_or(head.main_version_id),
        };
        let tip = read_tip(tx, req.context_id, req.doc_id, main_version_id)?;
        let main_auto = req.version_id.is_none();
        if main_version_id != head.main_version_id || main_auto != head.main_auto {
            tx.execute(
                "UPDATE doc_heads SET main_version_id = ?3, main_auto = ?4
                 WHERE context_id = ?1 AND doc_id = ?2",
                params![
                    req.context_id.to_bytes(),
                    req.doc_id.to_bytes(),
                    main_version_id.as_bytes(),
                    main_auto
                ],
            )?;
            publish_doc_event(tx, &head, "doc.main_changed", tip, req.op_id, now)?;
        }
        Ok(VerSetMainRes {
            main_version_id,
            main_auto,
        })
    })
}

fn latest_content_version(conn: &Connection, head: &Head) -> Result<Option<Uuid>, AppError> {
    // Lần ghi sau có thể trùng giờ hoặc lùi đồng hồ. Đầu Doc giữ mốc UTC của lần ghi cuối.
    // Với các mốc cùng giờ, thứ tự chèn phân biệt hai lần ghi trong Kho.
    Ok(conn
        .query_row(
            "SELECT r.version_id
             FROM doc_revisions r
             JOIN doc_version_tips t ON t.context_id = r.context_id
                AND t.doc_id = r.doc_id AND t.version_id = r.version_id
             JOIN objects o ON o.object_id = r.version_id
             WHERE r.context_id = ?1 AND r.doc_id = ?2 AND r.is_content_write = 1
               AND o.lifecycle = 'active' AND o.presence = 'present'
             ORDER BY (r.saved_utc_ms IS ?3) DESC, r.saved_utc_ms DESC, r.rowid DESC LIMIT 1",
            params![
                head.context_id.to_bytes(),
                head.doc_id.to_bytes(),
                head.last_content_write_utc_ms
            ],
            |row| uuid_at(row, 0),
        )
        .optional()?)
}
