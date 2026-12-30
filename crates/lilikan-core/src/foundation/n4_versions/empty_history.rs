//! Bằng chứng lịch sử Doc còn trống theo 17 §6.10.

use rusqlite::Connection;
use serde_json::Value;

use super::read_content;
use crate::common::{error::AppError, id::DocId};

/// Đọc toàn bộ lịch sử còn lại trong giao dịch của bên gọi.
/// Phiên bản tạo nhầm đã hoàn tác không tính là phiên bản khác.
/// Thiếu dấu cha, có phiên bản khác hoặc có ghim thì không chứng minh được Doc trống.
pub(in crate::foundation) fn has_empty_history(
    conn: &Connection,
    doc: DocId,
) -> Result<bool, AppError> {
    let id = doc.to_bytes();
    let single_unpinned_version = conn.query_row(
        "SELECT (SELECT COUNT(*) FROM doc_versions WHERE doc_id = ?1 AND version_no = 1) = 1
            AND NOT EXISTS (SELECT 1 FROM doc_versions v JOIN objects o ON o.object_id = v.version_id
                            WHERE v.doc_id = ?1 AND v.version_no <> 1 AND o.lifecycle <> 'purged_stub')
            AND NOT EXISTS (SELECT 1 FROM doc_pins p JOIN doc_revisions r USING (revision_id)
                            WHERE r.doc_id = ?1)",
        [id],
        |row| row.get::<_, bool>(0),
    )?;
    if !single_unpinned_version {
        return Ok(false);
    }

    let mut revisions = conn.prepare(
        "SELECT DISTINCT r.content_key, r.parent_revision_id IS NOT NULL AND p.revision_id IS NULL
         FROM doc_revisions r LEFT JOIN doc_revisions p
            ON p.doc_id = r.doc_id AND p.revision_id = r.parent_revision_id
         WHERE r.doc_id = ?1",
    )?;
    let mut rows = revisions.query([id])?;
    let mut has_revision = false;
    while let Some(row) = rows.next()? {
        has_revision = true;
        let missing_parent = row.get::<_, bool>(1)?;
        if missing_parent || !blank_document(&read_content(conn, &row.get::<_, String>(0)?)?) {
            return Ok(false);
        }
    }
    Ok(has_revision)
}

fn blank_document(content: &Value) -> bool {
    content["type"] == "doc"
        && content["content"].as_array().is_some_and(|paragraphs| {
            paragraphs.iter().all(|paragraph| {
                paragraph["type"] == "paragraph"
                    && paragraph.get("content").is_none_or(|children| {
                        children.as_array().is_some_and(|nodes| {
                            nodes.iter().all(|node| match node["type"].as_str() {
                                // N3 đọc ngắt mềm thành một ký tự xuống dòng khi chiếu vị trí.
                                Some("hardBreak") => true,
                                Some("text") => node["text"]
                                    .as_str()
                                    .is_some_and(|text| text.chars().all(char::is_whitespace)),
                                _ => false,
                            })
                        })
                    })
            })
        })
}
