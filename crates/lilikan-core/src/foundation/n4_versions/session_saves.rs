//! Bản lưu cuối của mỗi buổi viết, đọc cho mọi Doc của một ngữ cảnh bằng một câu lệnh.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{revision_write_order, storage::uuid_at};
use crate::common::{
    UtcMs,
    error::AppError,
    id::{ContextId, DocId},
    language::primary_sql,
};

/// `phien.tach_phien_viet`: hai lần ghi cách nhau quá mức này là hai buổi.
const SESSION_GAP_MS: i64 = 4 * 60 * 60 * 1_000;
/// `lich_su.ban_luu_moi_chuong`: số bản tối đa trả cho mỗi Doc.
const SAVES_PER_DOC: i64 = 100;

/// Lần ghi nội dung cuối cùng của một buổi.
pub(crate) struct SessionSave {
    pub(crate) revision_id: Uuid,
    pub(crate) version_no: i64,
    pub(crate) saved_utc_ms: UtcMs,
    /// Mốc ghi lúc nhập tệp.
    pub(crate) is_import: bool,
}

/// Trả bản lưu cuối mỗi buổi của từng Doc đúng ngôn ngữ, gần nhất trước. Buổi là cụm lần ghi nội dung
/// kề nhau theo thứ tự ghi, tính chung mọi phiên bản; cộng thêm mọi bản mang mốc cuối phiên, kể cả ở giữa
/// cụm. Buổi sập không có mốc vẫn có bản cuối cụm. Bản đã dọn không có mặt. Mốc nhập luôn có mặt, không
/// tính vào trần số bản: buổi viết ngay sau lúc nhập không được che bản gốc (P-G61).
/// Chỉ gồm lần ghi mà `find_visible_revision` thấy, kể cả của phiên bản đang ở Lưu trữ.
pub(crate) fn session_saves(
    conn: &Connection,
    context_id: ContextId,
    language_tag: &str,
) -> Result<HashMap<DocId, Vec<SessionSave>>, AppError> {
    // Khoảng cách lấy trị tuyệt đối: đồng hồ lùi quá mức cũng tách buổi, lùi ít thì không.
    let in_language = format!("{} = {}", primary_sql("d.language_tag"), primary_sql("?2"));
    let mut statement = conn.prepare(&format!(
        "WITH library AS (
            SELECT library.context_id FROM contexts main
            JOIN scopes story ON story.scope_id = main.scope_id AND story.scope_kind = 'story'
            JOIN contexts library ON library.context_kind = 'library'
            WHERE main.context_id = ?1 AND main.context_kind = 'main'
         ), writes AS (
            SELECT r.doc_id, r.revision_id, r.version_id, r.saved_utc_ms, r.save_kind, r.{order} AS seq,
                   lead(r.saved_utc_ms) OVER (PARTITION BY r.doc_id ORDER BY r.{order}) AS next_utc_ms
            FROM doc_heads h JOIN docs d USING (doc_id) JOIN doc_revisions r USING (doc_id)
            JOIN objects o ON o.object_id = r.version_id AND o.presence = 'present'
            WHERE h.context_id = ?1 AND {in_language} AND r.is_content_write = 1
              AND (r.context_id = ?1 OR (r.context_id IN (SELECT context_id FROM library)
                   AND NOT EXISTS (SELECT 1 FROM doc_heads old
                                   WHERE old.context_id = r.context_id AND old.doc_id = r.doc_id)))
         ), saves AS (
            SELECT doc_id, revision_id, version_id, saved_utc_ms, save_kind = 'import' AS is_import,
                   row_number() OVER (PARTITION BY doc_id ORDER BY seq DESC) AS recency
            FROM writes w WHERE next_utc_ms IS NULL OR abs(next_utc_ms - saved_utc_ms) > ?3
               OR save_kind IN ('session_end', 'import')
               OR EXISTS (SELECT 1 FROM doc_checkpoints c WHERE c.doc_id = w.doc_id
                          AND c.revision_id = w.revision_id AND c.checkpoint_kind = 'session_end')
         )
         SELECT s.doc_id, s.revision_id, v.version_no, s.saved_utc_ms, s.is_import
         FROM saves s JOIN doc_versions v USING (version_id)
         WHERE s.recency <= ?4 OR s.is_import ORDER BY s.doc_id, s.recency",
        order = revision_write_order(conn)?
    ))?;
    let mut rows = statement.query(params![
        context_id.to_bytes(),
        language_tag,
        SESSION_GAP_MS,
        SAVES_PER_DOC
    ])?;
    let mut saves = HashMap::<DocId, Vec<SessionSave>>::new();
    while let Some(row) = rows.next()? {
        saves
            .entry(DocId::from_bytes(row.get(0)?))
            .or_default()
            .push(SessionSave {
                revision_id: uuid_at(row, 1)?,
                version_no: row.get(2)?,
                saved_utc_ms: row.get(3)?,
                is_import: row.get(4)?,
            });
    }
    Ok(saves)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-G22: hai số của lượt đọc lấy từ danh mục tham số.
    #[test]
    fn parameters_match_the_catalog() {
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
        ));
        let parameters: toml::Table = source.parse().unwrap();
        let value = |group: &str, key: &str| parameters[group][key]["gia_tri"].as_integer();
        assert_eq!(
            value("phien", "tach_phien_viet").map(|hours| hours * 3_600_000),
            Some(SESSION_GAP_MS)
        );
        assert_eq!(value("lich_su", "ban_luu_moi_chuong"), Some(SAVES_PER_DOC));
    }
}
