//! Cập nhật lần gắn tại chỗ khi lượt lưu chỉ dời đầu mút (P-G36), để viết tiếp nhiều giờ không sinh
//! thêm lần gắn và không giữ lại bản lưu nào của giữa buổi.

use rusqlite::{OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::super::{AnchorBinding, AnchorRange, Attachment};
use crate::common::{UtcMs, error::AppError};

/// Lần gắn do lượt lưu hay khôi phục ghi cùng lúc với bản lưu của nó, không phải do tác giả gắn sau đó.
pub(super) fn made_by_scan(
    tx: &Transaction<'_>,
    anchor_id: Uuid,
    binding_no: i64,
) -> Result<bool, AppError> {
    Ok(tx
        .prepare_cached(
            "SELECT b.attachment_code = 'relinked' AND b.bound_utc_ms = r.saved_utc_ms
             FROM anchor_revisions b
             JOIN doc_revisions r ON r.doc_id = b.doc_id AND r.revision_id = b.revision_id
             WHERE b.anchor_id = ?1 AND b.binding_no = ?2",
        )?
        .query_row(params![anchor_id.as_bytes(), binding_no], |row| row.get(0))
        .optional()?
        .unwrap_or(false))
}

/// Câu hỏi có bảng nào còn trỏ đúng lần gắn, trừ các bảng mà phần sở hữu tự theo.
pub(super) struct References(String);

impl References {
    /// Đọc khóa ngoại của lược đồ hiện hành để phần nền không cần biết tên bảng của mô-đun.
    pub(super) fn read(tx: &Transaction<'_>, followed: &[&str]) -> Result<Self, AppError> {
        let mut stmt = tx.prepare(
            "SELECT name, printf('SELECT 1 FROM \"%w\" WHERE \"%w\" = ?1 AND \"%w\" = ?2',
                                 name, anchor_column, number_column)
             FROM (SELECT s.name AS name,
                          max(CASE f.\"to\" WHEN 'anchor_id' THEN f.\"from\" END) AS anchor_column,
                          max(CASE f.\"to\" WHEN 'binding_no' THEN f.\"from\" END) AS number_column
                   FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
                   WHERE s.type = 'table' AND s.name <> 'text_anchors'
                     AND f.\"table\" = 'anchor_revisions'
                   GROUP BY s.name, f.id)
             WHERE anchor_column IS NOT NULL AND number_column IS NOT NULL",
        )?;
        let queries = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let queries: Vec<_> = queries
            .into_iter()
            .filter(|(table, _)| !followed.contains(&table.as_str()))
            .map(|(_, query)| query)
            .chain(["SELECT 1 WHERE ?1 IS NULL AND ?2 IS NULL".to_owned()])
            .collect();
        Ok(Self(queries.join(" UNION ALL ")))
    }

    fn exist(
        &self,
        tx: &Transaction<'_>,
        anchor_id: Uuid,
        binding_no: i64,
    ) -> Result<bool, AppError> {
        Ok(tx
            .prepare_cached(&self.0)?
            .exists(params![anchor_id.as_bytes(), binding_no])?)
    }
}

/// Ghi vị trí và nguyên văn mới vào chính lần gắn hiện hành. `false` khi phải tạo lần gắn mới: lần
/// này không do lượt lưu tạo, hoặc còn bảng khác trỏ tới.
pub(super) fn update_in_place(
    tx: &Transaction<'_>,
    references: &References,
    anchor_id: Uuid,
    current: &AnchorBinding,
    range: &AnchorRange,
    excerpt: &str,
    now: UtcMs,
) -> Result<bool, AppError> {
    let number = current.binding_no;
    if current.attachment != Attachment::Relinked
        || !made_by_scan(tx, anchor_id, number)?
        || references.exist(tx, anchor_id, number)?
    {
        return Ok(false);
    }
    tx.prepare_cached(
        "UPDATE anchor_revisions
         SET revision_id = ?3, start_paragraph_id = ?4, start_offset = ?5,
             end_paragraph_id = ?6, end_offset = ?7, boundary_excerpt = ?8, bound_utc_ms = ?9
         WHERE anchor_id = ?1 AND binding_no = ?2",
    )?
    .execute(params![
        anchor_id.as_bytes(),
        number,
        range.revision_id.as_bytes(),
        range.start.paragraph_id,
        range.start.offset,
        range.end.paragraph_id,
        range.end.offset,
        excerpt,
        now,
    ])?;
    Ok(true)
}
