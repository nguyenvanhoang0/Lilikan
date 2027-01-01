//! Dòng tóm tắt của hồ sơ, và dòng đầu của bài Tổng quan để hiện thay khi chưa có tóm tắt.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

use super::{edit::edit, invalid, profile::PROFILE_CHANGED, read_model::id_list};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::storage::Vault,
        n4_versions::{first_written_line, revision_content},
    },
};

// P-K18 ca 1. Đếm ký tự nhìn thấy (cụm grapheme), nên chữ có dấu tách rời vẫn tính một.
pub(super) const SUMMARY_LENGTH: usize = 200;

/// Chỉ có khoảng trắng thì coi như chưa có tóm tắt.
pub(super) fn written(summary: Option<&str>) -> Option<&str> {
    summary.filter(|text| !text.trim().is_empty())
}

/// Ghi tóm tắt một dòng, hoặc xóa khi `summary` trống. Đã bằng nội dung gửi lên thì không ghi.
/// Quá dài hoặc có xuống dòng trả `input.invalid`; `expected` khác tóm tắt đang có, hoặc lượt
/// `op_id` này đã ghi rồi mà tóm tắt nay khác, trả `conflict.stale`.
/// Hồ sơ ở Lưu trữ trả `notfound.archived`, Wiki tắt trả `module.off`.
pub(super) fn set_summary(
    vault: &Vault,
    op_id: OpId,
    profile_id: Uuid,
    summary: Option<&str>,
    expected: Option<&str>,
    now: UtcMs,
) -> Result<(), AppError> {
    let summary = written(summary);
    edit(vault, op_id, profile_id, now, |tx, head| {
        let current: Option<String> = tx.query_row(
            "SELECT summary FROM wiki_profiles WHERE profile_id = ?1",
            [head.id.as_bytes()],
            |row| row.get(0),
        )?;
        let current = written(current.as_deref());
        if current == summary {
            return Ok(false);
        }
        if summary.is_some_and(|text| !fits(text)) {
            return Err(invalid("summary"));
        }
        // Tóm tắt có thể đã đổi đi rồi về đúng `expected`, nên lượt gửi lại phải nhận ra bằng sự kiện.
        let recorded = || {
            tx.prepare(
                "SELECT 1 FROM core_events WHERE event_kind = ?1 AND object_id = ?2
                   AND json_extract(payload, '$.op_id') = ?3",
            )?
            .exists(params![
                PROFILE_CHANGED,
                head.id.as_bytes(),
                op_id.0.to_string()
            ])
        };
        if current != written(expected) || recorded()? {
            return Err(AppError::new("conflict.stale").with_detail(head.id.to_string()));
        }
        tx.execute(
            "UPDATE wiki_profiles SET summary = ?2 WHERE profile_id = ?1",
            params![head.id.as_bytes(), summary],
        )?;
        Ok(true)
    })
}

fn fits(text: &str) -> bool {
    let line_break = |ch| {
        matches!(
            ch,
            '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    };
    !text.contains(line_break) && text.graphemes(true).nth(SUMMARY_LENGTH).is_none()
}

/// Dòng đầu có chữ của bài ở mục Tổng quan, cho từng hồ sơ trong lô. Hồ sơ chưa viết bài, đã bỏ
/// mục khỏi trang, có bài trống hoặc bài không đọc được thì không có trong kết quả.
/// Mỗi bài phải giải nén cả khối, nên bên gọi chỉ đưa hồ sơ chưa có tóm tắt.
pub(super) fn read_body_lines(
    conn: &Connection,
    ids: &[Uuid],
) -> Result<BTreeMap<Uuid, String>, AppError> {
    let mut query = conn.prepare(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1))
         SELECT s.profile_id, h.context_id, h.doc_id, h.working_revision_id
         FROM ids JOIN wiki_sections s ON s.profile_id = ids.id
         JOIN objects o ON o.object_id = s.profile_id
         JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('library', 'main')
         JOIN doc_heads h ON h.context_id = c.context_id AND h.doc_id = s.body_doc_id
         WHERE s.section_code = 'overview' AND s.hidden = 0",
    )?;
    let mut rows = query.query([id_list(ids)])?;
    let mut lines = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let content = match revision_content(
            conn,
            ContextId::from_bytes(row.get(1)?),
            DocId::from_bytes(row.get(2)?),
            Uuid::from_bytes(row.get(3)?),
        ) {
            Ok(content) => content,
            // Bài hỏng chỉ mất dòng thay thế của hồ sơ đó. Mở chính bài đó vẫn báo lỗi.
            Err(error) if matches!(error.code.as_str(), "db.integrity" | "notfound.object") => {
                continue;
            }
            Err(error) => return Err(error),
        };
        if let Some(line) = first_written_line(&content) {
            lines.insert(Uuid::from_bytes(row.get(0)?), line);
        }
    }
    Ok(lines)
}
