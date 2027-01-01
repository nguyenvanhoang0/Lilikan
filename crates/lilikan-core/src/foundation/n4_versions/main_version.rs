//! Chọn bản chính của Doc theo tác giả hoặc lần ghi nội dung gần nhất, và chọn phiên bản đang viết.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    Revision, find_revision, history_contexts,
    storage::{Head, publish_doc_event, read_head, read_tip, uuid_at},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::retarget_resume_points,
    },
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

/// Đặt bản chính. Chỗ đang viết, điểm Viết tiếp và chữ của mọi phiên bản giữ nguyên.
/// Đích hoặc phiên bản không dùng được trả `notfound.*`. Đầu làm việc cũ trả `conflict.stale`,
/// trừ khi bản chính đã đúng như yêu cầu.
pub fn ver_set_main(
    vault: &Vault,
    req: VerSetMainReq,
    now: UtcMs,
) -> Result<VerSetMainRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = read_head(tx, req.context_id, req.doc_id)?;
        let main_version_id = match req.version_id {
            Some(version) => version,
            None if head.main_auto => head.main_version_id,
            None => latest_content_version(tx, &head)?.unwrap_or(head.main_version_id),
        };
        let tip = read_tip(tx, req.context_id, req.doc_id, main_version_id)?;
        let main_auto = req.version_id.is_none();
        let result = VerSetMainRes {
            main_version_id,
            main_auto,
        };
        // Gửi lại sau khi đã đặt chỉ đọc kết quả, dù chỗ viết đã đi tiếp.
        if main_version_id == head.main_version_id && main_auto == head.main_auto {
            return Ok(result);
        }
        if head.working_revision_id != req.expected_rev {
            return Err(AppError::new("conflict.stale"));
        }
        tx.execute(
            "UPDATE doc_heads SET main_version_id = ?3, main_auto = ?4
             WHERE context_id = ?1 AND doc_id = ?2",
            params![
                req.context_id.to_bytes(),
                req.doc_id.to_bytes(),
                main_version_id.as_bytes(),
                main_auto,
            ],
        )?;
        publish_doc_event(tx, &head, "doc.main_changed", tip, req.op_id, now)?;
        Ok(result)
    })
}

/// Chuyển chỗ viết sang một phiên bản khác của Doc.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerSetWorkingReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub expected_rev: Uuid,
    pub version_id: Uuid,
}

/// Phiên bản đang viết và mốc của nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerSetWorkingRes {
    pub version_id: Uuid,
    pub working_revision_id: Uuid,
}

/// Dời đầu làm việc và điểm Viết tiếp sang tip của phiên bản, bản chính giữ nguyên.
/// Đích hoặc phiên bản không dùng được trả `notfound.*`. Đầu làm việc cũ trả `conflict.stale`,
/// trừ khi chỗ viết đã ở đúng phiên bản đó.
pub fn ver_set_working(
    vault: &Vault,
    req: VerSetWorkingReq,
    now: UtcMs,
) -> Result<VerSetWorkingRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = read_head(tx, req.context_id, req.doc_id)?;
        let tip = read_tip(tx, req.context_id, req.doc_id, req.version_id)?;
        let result = VerSetWorkingRes {
            version_id: req.version_id,
            working_revision_id: tip,
        };
        if head.working_revision_id != req.expected_rev {
            return if head.working_revision_id == tip {
                Ok(result)
            } else {
                Err(AppError::new("conflict.stale"))
            };
        }
        if head.working_revision_id != tip {
            tx.execute(
                "UPDATE doc_heads SET working_revision_id = ?3
                 WHERE context_id = ?1 AND doc_id = ?2",
                params![
                    req.context_id.to_bytes(),
                    req.doc_id.to_bytes(),
                    tip.as_bytes(),
                ],
            )?;
        }
        let destination = read_tip_revision(tx, req.context_id, tip)?;
        retarget_resume_points(tx, &destination, now)?;
        Ok(result)
    })
}

fn read_tip_revision(
    conn: &Connection,
    context_id: ContextId,
    tip: Uuid,
) -> Result<Revision, AppError> {
    let mut revision = find_revision(conn, tip)?
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Missing version tip"))?;
    // Tip nhánh có thể giữ revision được ghi ở ngữ cảnh cha.
    revision.context_id = context_id;
    Ok(revision)
}

/// Đọc tip bản chính hiệu lực của Doc và nhánh. Đích mất trả `notfound.*`.
pub(in crate::foundation) fn read_main_tip(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Revision, AppError> {
    let head = read_head(conn, context_id, doc_id)?;
    // N4 cập nhật bản chính tự động cùng lần ghi nội dung. Chế độ tay giữ ID đã chọn.
    let tip = read_tip(conn, context_id, doc_id, head.main_version_id)?;
    read_tip_revision(conn, context_id, tip)
}

/// Tip còn hoạt động của đúng Doc và nhánh. Revision kế thừa được ghi tiếp ở nhánh hiện tại.
pub(in crate::foundation) fn read_version_tip(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
    version_id: Uuid,
) -> Result<Revision, AppError> {
    let tip = read_tip(conn, context_id, doc_id, version_id)?;
    read_tip_revision(conn, context_id, tip)
}

/// Chỉ dùng để dò thứ tự đoạn cho Viết tiếp. Sau lần ghi đầu ở nhánh con,
/// mốc kế thừa không còn là tip và có thể nằm ngoài lịch sử đọc thông thường.
/// Đi ngược từ đúng tip, dừng khi thiếu mắt xích hoặc đổi Doc hay phiên bản.
pub(in crate::foundation) fn inherited_resume_key(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
    version_id: Uuid,
    revision_id: Uuid,
) -> Result<Option<String>, AppError> {
    Ok(conn
        .query_row(
            "WITH RECURSIVE lineage(id) AS (
             SELECT revision_id FROM doc_version_tips
             WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3
             UNION
             SELECT r.parent_revision_id FROM lineage l
             JOIN doc_revisions r ON r.revision_id = l.id
             WHERE r.doc_id = ?2 AND r.version_id = ?3 AND r.parent_revision_id IS NOT NULL
         )
         SELECT r.content_key FROM lineage l
         JOIN doc_revisions r ON r.revision_id = l.id
         WHERE r.doc_id = ?2 AND r.version_id = ?3 AND r.revision_id = ?4",
            params![
                context_id.to_bytes(),
                doc_id.to_bytes(),
                version_id.as_bytes(),
                revision_id.as_bytes()
            ],
            |row| row.get(0),
        )
        .optional()?)
}

/// Chỉ chấp nhận tip đang hiện diện trên đích ghi. Revision của nhánh cha
/// chỉ hợp lệ nếu nhánh này vẫn giữ chính revision đó làm tip.
pub(in crate::foundation) fn read_expected_tip(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
    expected: Uuid,
) -> Result<Revision, AppError> {
    conn.query_row(
        "SELECT t.context_id, r.doc_id, r.version_id, r.revision_id,
                r.parent_revision_id, r.content_key, r.save_kind
         FROM doc_version_tips t
         JOIN objects o ON o.object_id = t.version_id
         JOIN doc_revisions r ON r.revision_id = t.revision_id
         WHERE t.context_id = ?1 AND t.doc_id = ?2 AND t.revision_id = ?3
           AND o.lifecycle = 'active' AND o.presence = 'present'",
        params![
            context_id.to_bytes(),
            doc_id.to_bytes(),
            expected.as_bytes()
        ],
        super::revision_from_row,
    )
    .optional()?
    .ok_or_else(|| AppError::new("conflict.stale"))
}

fn latest_content_version(conn: &Connection, head: &Head) -> Result<Option<Uuid>, AppError> {
    let [_, earlier] = history_contexts(conn, head.context_id, head.doc_id)?;
    // Lần ghi sau có thể trùng giờ hoặc lùi đồng hồ. Đầu Doc giữ mốc UTC của lần ghi cuối.
    // Với các mốc cùng giờ, thứ tự chèn phân biệt hai lần ghi trong Kho.
    Ok(conn
        .query_row(
            &format!(
                "SELECT r.version_id
             FROM doc_revisions r
             JOIN doc_version_tips t ON t.context_id = ?1
                AND t.doc_id = r.doc_id AND t.version_id = r.version_id
             JOIN objects o ON o.object_id = r.version_id
             WHERE r.context_id IN (?1, ?4) AND r.doc_id = ?2 AND r.is_content_write = 1
               AND o.lifecycle = 'active' AND o.presence = 'present'
             ORDER BY (r.saved_utc_ms IS ?3) DESC, r.saved_utc_ms DESC, r.{} DESC LIMIT 1",
                super::revision_write_order(conn)?
            ),
            params![
                head.context_id.to_bytes(),
                head.doc_id.to_bytes(),
                head.last_content_write_utc_ms,
                earlier.to_bytes()
            ],
            |row| uuid_at(row, 0),
        )
        .optional()?)
}
