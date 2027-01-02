//! Đọc bản lưu mới nhất của phiên bản, cho mọi Doc trong một ngữ cảnh bằng một câu lệnh.
//!
//! Một luật cho nhãn tiến độ, lượt đặt nhãn nhiều Chương và ô chọn bản ở Tiến độ (P-K43).

use std::collections::HashMap;

use rusqlite::Connection;
use uuid::Uuid;

use super::{revision_write_order, storage::uuid_at};
use crate::common::{
    UtcMs,
    error::AppError,
    id::{ContextId, DocId},
};

/// Các phiên bản cần đọc.
#[derive(Clone, Copy)]
pub(crate) enum LatestOf {
    Main,
    EveryVersion,
}

/// Bảng tạm `latest_saves(doc_id, version_id, revision_id)` để ghép sau `WITH RECURSIVE`, `?1` là ngữ cảnh: với mỗi
/// phiên bản còn dùng được, bản lưu mới nhất mang đúng chữ của đầu phiên bản đó, tối đa một hàng.
///
/// - Đầu không ghi nội dung (khôi phục không đổi gì) lấy lần ghi cùng chữ mà nó nối tiếp. Lần ghi của nhánh
///   khác trên cùng phiên bản không chen vào; lượt dọn đã bỏ lần ghi đó thì trả chính đầu, không lùi về chữ cũ.
/// - Phiên bản vừa tạo, chưa viết gì, lấy bản lưu mà nó tách ra, nên hàng có thể thuộc phiên bản khác.
/// - Bản trắng, kể cả qua nhiều lần tách, không có hàng.
pub(crate) fn latest_saves_sql(conn: &Connection, of: LatestOf) -> Result<String, AppError> {
    let only = match of {
        LatestOf::Main => {
            "AND t.version_id = (SELECT h.main_version_id FROM doc_heads h
                                 WHERE h.context_id = t.context_id AND h.doc_id = t.doc_id)"
        }
        LatestOf::EveryVersion => "",
    };
    // Mỗi phiên bản bắt đầu ở đầu của nó, rồi lần theo nguồn khi điểm đang xét chưa có lần ghi nào đứng trước.
    // Chỉ điểm cuối của đường lần cho ra bản lưu. Nguồn luôn còn vì có khóa ngoại và ghim `version_source`;
    // `UNION` để đường lần luôn dừng dù kho hỏng có vòng.
    Ok(format!(
        "traced AS (
            SELECT t.doc_id, t.version_id, t.revision_id AS point_id
            FROM doc_version_tips t
            JOIN objects o ON o.object_id = t.version_id AND o.lifecycle = 'active' AND o.presence = 'present'
            WHERE t.context_id = ?1 {only}
            UNION
            SELECT traced.doc_id, traced.version_id, v.source_revision_id
            FROM traced JOIN doc_revisions point ON point.revision_id = traced.point_id
            JOIN doc_versions v ON v.version_id = point.version_id
            WHERE v.source_revision_id IS NOT NULL AND point.is_content_write = 0 AND point.save_kind <> 'restore'
              AND NOT EXISTS (SELECT 1 FROM doc_revisions w
                              WHERE w.doc_id = point.doc_id AND w.version_id = point.version_id
                                AND w.is_content_write = 1 AND w.{order} < point.{order})
         ), latest_saves AS (
            SELECT traced.doc_id, traced.version_id, r.revision_id
            FROM traced JOIN doc_revisions point ON point.revision_id = traced.point_id
            JOIN doc_revisions r ON r.doc_id = point.doc_id AND r.{order} = CASE
               WHEN point.is_content_write = 1 THEN point.{order}
               ELSE (SELECT COALESCE(
                                MAX(w.{order}) FILTER (WHERE w.content_key = point.content_key),
                                CASE WHEN COUNT(*) > 0 OR point.save_kind = 'restore'
                                     THEN point.{order} END)
                     FROM doc_revisions w
                     WHERE w.doc_id = point.doc_id AND w.version_id = point.version_id
                       AND w.is_content_write = 1 AND w.{order} < point.{order})
               END
         )",
        order = revision_write_order(conn)?
    ))
}

/// Bản lưu mới nhất của bản chính.
pub(crate) struct LatestSave {
    pub(crate) revision_id: Uuid,
    pub(crate) saved_utc_ms: UtcMs,
}

/// Trả bản lưu mới nhất của bản chính ở từng Doc trong ngữ cảnh, luôn cùng nội dung với đầu bản chính. Doc
/// không có mặt khi bản chính còn trắng hoặc không còn dùng được (Lưu trữ).
pub(crate) fn latest_main_saves(
    conn: &Connection,
    context_id: ContextId,
) -> Result<HashMap<DocId, LatestSave>, AppError> {
    // Không lọc ngữ cảnh của bản lưu: Doc dời từ Thư viện giữ revision ở ngữ cảnh cũ.
    let mut statement = conn.prepare(&format!(
        "WITH RECURSIVE {}
         SELECT l.doc_id, l.revision_id, r.saved_utc_ms
         FROM latest_saves l JOIN doc_revisions r USING (revision_id)",
        latest_saves_sql(conn, LatestOf::Main)?
    ))?;
    Ok(statement
        .query_map([context_id.to_bytes()], |row| {
            Ok((
                DocId::from_bytes(row.get(0)?),
                LatestSave {
                    revision_id: uuid_at(row, 1)?,
                    saved_utc_ms: row.get(2)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?)
}
