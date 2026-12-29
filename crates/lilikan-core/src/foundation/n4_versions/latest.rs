//! Đọc bản lưu mới nhất của mọi Doc trong một ngữ cảnh bằng một câu lệnh.

use std::collections::HashMap;

use rusqlite::Connection;
use uuid::Uuid;

use super::{revision_write_order, storage::uuid_at};
use crate::common::{
    UtcMs,
    error::AppError,
    id::{ContextId, DocId},
};

/// Lần ghi nội dung gần nhất của bản chính.
pub(crate) struct LatestWrite {
    pub(crate) revision_id: Uuid,
    pub(crate) saved_utc_ms: UtcMs,
}

/// Trả lần ghi nội dung gần nhất theo đầu bản chính của từng Doc trong ngữ cảnh. Kết quả luôn có
/// cùng nội dung với đầu. Doc không có mặt khi bản chính chưa được viết, chưa được khôi phục,
/// hoặc không còn dùng được (Lưu trữ).
pub(crate) fn latest_main_writes(
    conn: &Connection,
    context_id: ContextId,
) -> Result<HashMap<DocId, LatestWrite>, AppError> {
    // Đầu không ghi nội dung (khôi phục không đổi gì) có cùng nội dung với lần ghi nó nối tiếp.
    // Chỉ nhận lần ghi cùng nội dung: lần ghi của nhánh khác trên cùng phiên bản không chen vào,
    // và khi lượt dọn đã bỏ lần ghi đó thì trả chính đầu, không lùi về chữ cũ hơn.
    // Không còn lần ghi nào thì chỉ đầu do khôi phục mới tính; bản trắng và bản mới tạo để trống.
    // Không lọc r.context_id: Doc dời từ Thư viện giữ revision ở ngữ cảnh cũ.
    let mut statement = conn.prepare(&format!(
        "SELECT h.doc_id, r.revision_id, r.saved_utc_ms
         FROM doc_heads h
         JOIN doc_version_tips t ON t.context_id = h.context_id
            AND t.doc_id = h.doc_id AND t.version_id = h.main_version_id
         JOIN doc_revisions tip ON tip.revision_id = t.revision_id
         JOIN objects o ON o.object_id = h.main_version_id
            AND o.lifecycle = 'active' AND o.presence = 'present'
         JOIN doc_revisions r ON r.doc_id = tip.doc_id AND r.{order} = CASE
            WHEN tip.is_content_write = 1 THEN tip.{order}
            ELSE (SELECT COALESCE(
                             MAX(w.{order}) FILTER (WHERE w.content_key = tip.content_key),
                             CASE WHEN COUNT(*) > 0 OR tip.save_kind = 'restore'
                                  THEN tip.{order} END)
                  FROM doc_revisions w
                  WHERE w.doc_id = tip.doc_id AND w.version_id = tip.version_id
                    AND w.is_content_write = 1 AND w.{order} < tip.{order})
            END
         WHERE h.context_id = ?1",
        order = revision_write_order(conn)?
    ))?;
    Ok(statement
        .query_map([context_id.to_bytes()], |row| {
            Ok((
                DocId::from_bytes(row.get(0)?),
                LatestWrite {
                    revision_id: uuid_at(row, 1)?,
                    saved_utc_ms: row.get(2)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?)
}
