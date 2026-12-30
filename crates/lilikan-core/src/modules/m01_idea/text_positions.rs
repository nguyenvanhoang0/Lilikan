//! Đổi vị trí ký tự màn gửi lên sang biên đoạn của N3 và ngược lại, trên cùng chuỗi mà `idea_get`
//! trả. Lệnh đưa ý vào Wiki dùng để lấy Doc của ý, vì Wiki không đọc bảng của M1 (phiếu P-E45).

use std::ops::Range;

use rusqlite::Connection;
use serde_json::Value;
use uuid::Uuid;

use super::{idea_target, ideas::paragraph_text, invalid, root_context};
use crate::{
    common::{error::AppError, id::DocId},
    foundation::{
        n3_editor::{DocTarget, anchor::Boundary, body},
        n4_versions::revision_content,
    },
};

/// Nội dung của ý ở một mốc, chia theo đoạn.
pub struct IdeaText {
    pub doc_id: DocId,
    pub revision_id: Uuid,
    paragraphs: Vec<Paragraph>,
}

struct Paragraph {
    id: String,
    text: String,
}

/// Đọc nội dung hiện hành, kể cả khi ý ở Lưu trữ hoặc tính năng tắt. Trống khi ý không có Doc.
/// Không có ý trả `notfound.object`.
pub fn read_idea_text(conn: &Connection, idea_id: Uuid) -> Result<Option<IdeaText>, AppError> {
    let Some(target) = body_target(conn, idea_id)? else {
        return Ok(None);
    };
    let current = body::read(conn, target)?;
    Ok(Some(IdeaText::new(
        target.doc_id,
        current.revision_id,
        &current.content,
    )))
}

/// Đọc nội dung ở đúng mốc màn đã xem, kể cả khi ý đã sang mốc khác, để lượt gửi lại đổi vị trí ra
/// cùng một chỗ. Bên ghi tự so mốc này với mốc hiện hành.
///
/// Ý có Doc mà thiếu mốc, hoặc ý không có Doc mà có mốc, trả `input.invalid`. Mốc không còn hay
/// không thuộc ý trả `conflict.stale`: màn phải đọc lại ý.
pub fn read_seen_idea_text(
    conn: &Connection,
    idea_id: Uuid,
    seen_rev: Option<Uuid>,
) -> Result<Option<IdeaText>, AppError> {
    let (target, revision_id) = match (body_target(conn, idea_id)?, seen_rev) {
        (Some(target), Some(revision_id)) => (target, revision_id),
        (None, None) => return Ok(None),
        (Some(_), None) => return Err(invalid("expected_rev", "required")),
        (None, Some(_)) => return Err(invalid("expected_rev", "invalid")),
    };
    let content =
        revision_content(conn, target.context_id, target.doc_id, revision_id).map_err(|error| {
            if error.code == "notfound.object" {
                AppError::new("conflict.stale").with_detail("Idea revision is not available")
            } else {
                error
            }
        })?;
    Ok(Some(IdeaText::new(target.doc_id, revision_id, &content)))
}

fn body_target(conn: &Connection, idea_id: Uuid) -> Result<Option<DocTarget>, AppError> {
    let idea = idea_target(conn, idea_id)?;
    let Some(doc_id) = idea.doc_id else {
        return Ok(None);
    };
    let context_id =
        root_context(conn, idea.scope_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
    Ok(Some(DocTarget { context_id, doc_id }))
}

impl IdeaText {
    fn new(doc_id: DocId, revision_id: Uuid, content: &Value) -> Self {
        let paragraphs = content["content"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|paragraph| Paragraph {
                id: paragraph["attrs"]["id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                text: paragraph_text(paragraph),
            })
            .collect();
        Self {
            doc_id,
            revision_id,
            paragraphs,
        }
    }

    /// Đổi vùng tính theo đơn vị UTF-16 sang hai biên. Vùng trống, ngược, ra ngoài nội dung hoặc cắt
    /// đôi một ký tự trả `input.invalid`.
    pub fn boundaries(&self, selection: Range<u32>) -> Result<(Boundary, Boundary), AppError> {
        if selection.is_empty() {
            return Err(invalid("selection", "invalid"));
        }
        self.boundary_at(selection.start)
            .zip(self.boundary_at(selection.end))
            .ok_or_else(|| invalid("selection", "invalid"))
    }

    fn boundary_at(&self, position: u32) -> Option<Boundary> {
        let mut left = position as usize;
        for paragraph in &self.paragraphs {
            let mut offset = 0;
            for character in paragraph.text.chars() {
                if left == 0 {
                    break;
                }
                left = left.checked_sub(character.len_utf16())?;
                offset += 1;
            }
            if left == 0 {
                return Some(Boundary {
                    paragraph_id: paragraph.id.clone(),
                    offset,
                });
            }
            // Dấu xuống dòng nối hai đoạn trong chuỗi của `idea_get`.
            left -= 1;
        }
        None
    }

    /// Đổi hai biên về vùng UTF-16 và chữ trong vùng. Trống khi đoạn không còn hoặc biên ra ngoài đoạn.
    pub fn locate(&self, start: &Boundary, end: &Boundary) -> Option<(Range<u32>, String)> {
        let (start, end) = (self.position_of(start)?, self.position_of(end)?);
        let body = self
            .paragraphs
            .iter()
            .map(|paragraph| paragraph.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let text = body.get(start.bytes..end.bytes)?.to_owned();
        Some((start.utf16..end.utf16, text))
    }

    fn position_of(&self, boundary: &Boundary) -> Option<Position> {
        let mut at = Position { utf16: 0, bytes: 0 };
        for paragraph in &self.paragraphs {
            if paragraph.id == boundary.paragraph_id {
                let offset = usize::try_from(boundary.offset).ok()?;
                if offset > paragraph.text.chars().count() {
                    return None;
                }
                paragraph
                    .text
                    .chars()
                    .take(offset)
                    .for_each(|character| at.pass(character));
                return Some(at);
            }
            paragraph
                .text
                .chars()
                .for_each(|character| at.pass(character));
            at.pass('\n');
        }
        None
    }
}

/// Cùng một chỗ, đếm theo UTF-16 cho màn và theo byte để cắt chuỗi.
struct Position {
    utf16: u32,
    bytes: usize,
}

impl Position {
    fn pass(&mut self, character: char) {
        self.utf16 += if character.len_utf16() == 2 { 2 } else { 1 };
        self.bytes += character.len_utf8();
    }
}
