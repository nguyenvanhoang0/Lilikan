//! Điểm nối N3 cho phần sở hữu cần thay chữ trong bản văn ở giao dịch nghiệp vụ của phần đó (P-F21).

use std::collections::BTreeMap;

use rusqlite::{Connection, Transaction};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    DocTarget, DocWrite, Editor, SaveKind,
    anchor::{
        AnchorRange, AnchorSaveHook, Boundary, collect_paragraphs, excerpt_in, paragraph_text,
    },
    n4_versions, require_doc_kind,
};
use crate::common::{UtcMs, error::AppError, id::OpId};

/// Một chỗ thay chữ trong một đoạn. Biên tính trên bản trước khi thay, loại trừ biên cuối.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub paragraph_id: String,
    pub start: i64,
    pub end: i64,
    pub text: String,
}

/// Bản đang viết của một Doc văn xuôi, tra chữ được theo biên của neo.
pub struct Prose {
    pub revision_id: Uuid,
    content: Value,
    /// Thứ tự và chữ của từng đoạn theo ID.
    paragraphs: BTreeMap<String, (usize, Vec<char>)>,
}

impl Prose {
    /// Đọc bản đang viết. Thiếu Doc hoặc Doc không phải văn xuôi trả `notfound.object`.
    pub fn read(conn: &Connection, target: DocTarget) -> Result<Self, AppError> {
        require_doc_kind(conn, target.doc_id, "prose")?;
        let revision = n4_versions::read_working_revision(conn, target.context_id, target.doc_id)?;
        let content = n4_versions::read_content(conn, &revision.content_key)?;
        let paragraphs = index(&content);
        Ok(Self {
            revision_id: revision.revision_id,
            content,
            paragraphs,
        })
    }

    /// Vùng, kể cả qua nhiều đoạn, có đúng chữ trích này hay không.
    pub fn reads(&self, start: &Boundary, end: &Boundary, excerpt: &str) -> bool {
        if start.paragraph_id == end.paragraph_id {
            return self.between(start, end).as_deref() == Some(excerpt);
        }
        let range = AnchorRange {
            revision_id: self.revision_id,
            start: start.clone(),
            end: end.clone(),
        };
        let mut nodes = Vec::new();
        collect_paragraphs(&self.content, &mut nodes);
        excerpt_in(&nodes, &range).is_ok_and(|text| text == excerpt)
    }

    /// Chữ giữa hai biên của cùng một đoạn; `None` khi biên không có trong bản này.
    pub fn between(&self, start: &Boundary, end: &Boundary) -> Option<String> {
        if start.paragraph_id != end.paragraph_id {
            return None;
        }
        let (_, text) = self.paragraphs.get(&start.paragraph_id)?;
        let range = usize::try_from(start.offset).ok()?..usize::try_from(end.offset).ok()?;
        text.get(range).map(|text| text.iter().collect())
    }

    /// Tối đa `limit` ký tự đứng ngay trước và ngay sau vùng chữ, cùng đoạn.
    pub fn around(&self, start: &Boundary, end: &Boundary, limit: usize) -> (String, String) {
        let Some((_, text)) = self.paragraphs.get(&start.paragraph_id) else {
            return Default::default();
        };
        let at = |offset: i64| usize::try_from(offset).unwrap_or(0).min(text.len());
        let (from, to) = (at(start.offset), at(end.offset));
        (
            text[from.saturating_sub(limit)..from].iter().collect(),
            text[to..text.len().min(to + limit)].iter().collect(),
        )
    }

    /// Thứ tự của đoạn trong bài, từ 0.
    pub fn paragraph_index(&self, paragraph_id: &str) -> Option<usize> {
        self.paragraphs.get(paragraph_id).map(|(index, _)| *index)
    }

    /// Chữ mới lấy định dạng của chữ đầu tiên bị thay; chữ ngoài các vùng giữ nguyên định dạng.
    /// Vùng chồng nhau hoặc không có trong bài trả `input.invalid`, không đổi gì.
    pub fn replace(&mut self, edits: &[TextEdit]) -> Result<(), AppError> {
        let mut by_paragraph: BTreeMap<&str, Vec<&TextEdit>> = BTreeMap::new();
        for edit in edits {
            by_paragraph
                .entry(&edit.paragraph_id)
                .or_default()
                .push(edit);
        }
        for (id, edits) in &mut by_paragraph {
            edits.sort_by_key(|edit| edit.start);
            let length = self
                .paragraphs
                .get(*id)
                .map_or(-1, |(_, text)| text.len() as i64);
            let fits = edits
                .iter()
                .all(|edit| 0 <= edit.start && edit.start < edit.end && edit.end <= length);
            if !fits || edits.windows(2).any(|pair| pair[0].end > pair[1].start) {
                return Err(AppError::new("input.invalid").with_detail("Invalid text edit range"));
            }
        }
        replace_in(&mut self.content, &mut by_paragraph);
        self.paragraphs = index(&self.content);
        Ok(())
    }

    /// Lưu nội dung đang giữ thành revision mới trong giao dịch của bên gọi, qua đúng đường lưu N3.
    ///
    /// Không cần quyền sửa của khung: bên gọi phải để khung đang mở lưu và khép phiên trước. Đầu làm
    /// việc đã đổi trả `conflict.stale`. Neo của các phần trong `hooks` được dò như một lượt tự lưu.
    pub fn save(
        self,
        tx: &Transaction<'_>,
        target: DocTarget,
        op_id: OpId,
        hooks: &[&dyn AnchorSaveHook],
        now: UtcMs,
    ) -> Result<Uuid, AppError> {
        let result = Editor::write_doc(
            tx,
            DocWrite {
                op_id,
                target,
                expected_rev: self.revision_id,
                save_kind: SaveKind::Manual,
                content: self.content,
            },
            false,
            hooks,
            || Ok(now),
        )?;
        Ok(result.revision_id)
    }
}

/// Chữ của từng đoạn theo thứ tự.
pub fn paragraph_texts(content: &Value) -> Vec<String> {
    let mut nodes = Vec::new();
    collect_paragraphs(content, &mut nodes);
    nodes.into_iter().map(paragraph_text).collect()
}

fn index(content: &Value) -> BTreeMap<String, (usize, Vec<char>)> {
    let mut nodes = Vec::new();
    collect_paragraphs(content, &mut nodes);
    let mut paragraphs = BTreeMap::new();
    for (index, node) in nodes.into_iter().enumerate() {
        if let Some(id) = node["attrs"]["id"].as_str() {
            paragraphs
                .entry(id.to_owned())
                .or_insert_with(|| (index, paragraph_text(node).chars().collect()));
        }
    }
    paragraphs
}

/// Mỗi ID chỉ thay ở đoạn đầu tiên mang nó, như cách neo tìm đoạn.
fn replace_in(node: &mut Value, edits: &mut BTreeMap<&str, Vec<&TextEdit>>) {
    if matches!(node["type"].as_str(), Some("paragraph" | "heading"))
        && let Some(found) = node["attrs"]["id"].as_str().and_then(|id| edits.remove(id))
        && let Some(inline) = node.get_mut("content").and_then(Value::as_array_mut)
    {
        // Từ cuối về đầu để biên của các chỗ trước còn đúng.
        for edit in found.iter().rev() {
            splice(inline, edit.start as usize..edit.end as usize, &edit.text);
        }
        join_equal_marks(inline);
    }
    if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
        for child in children {
            replace_in(child, edits);
        }
    }
}

fn splice(inline: &mut Vec<Value>, range: std::ops::Range<usize>, text: &str) {
    let mut position = 0;
    let mut inserted = false;
    let mut result = Vec::with_capacity(inline.len() + 1);
    for mut node in inline.drain(..) {
        let chars: Option<Vec<char>> = node["text"]
            .as_str()
            .filter(|_| node["type"] == "text")
            .map(|text| text.chars().collect());
        let length = match &chars {
            Some(chars) => chars.len(),
            None => usize::from(node["type"] == "hardBreak"),
        };
        let (from, to) = (position, position + length);
        position = to;
        if to <= range.start || from >= range.end {
            result.push(node);
            continue;
        }
        let Some(chars) = chars else {
            // Ngắt dòng nằm giữa tên: bỏ, tên mới đứng liền một dòng.
            continue;
        };
        let mut kept: String = chars[..range.start.saturating_sub(from)].iter().collect();
        if !inserted {
            kept.push_str(text);
            inserted = true;
        }
        kept.extend(&chars[(range.end - from).min(length)..]);
        if !kept.is_empty() {
            node["text"] = json!(kept);
            result.push(node);
        }
    }
    *inline = result;
}

/// Trình soạn không để hai khúc chữ cùng định dạng đứng liền nhau.
fn join_equal_marks(inline: &mut Vec<Value>) {
    inline.dedup_by(|next, kept| {
        let joins = next["type"] == "text"
            && kept["type"] == "text"
            && next.get("marks").filter(|marks| !is_empty(marks))
                == kept.get("marks").filter(|marks| !is_empty(marks));
        if joins && let (Some(head), Some(tail)) = (kept["text"].as_str(), next["text"].as_str()) {
            kept["text"] = json!(format!("{head}{tail}"));
        }
        joins
    });
}

fn is_empty(marks: &Value) -> bool {
    marks.as_array().is_some_and(Vec::is_empty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paragraph(id: &str, inline: Value) -> Value {
        json!({"type": "paragraph", "attrs": {"id": id}, "content": inline})
    }

    fn prose(content: Value) -> Prose {
        Prose {
            revision_id: Uuid::nil(),
            paragraphs: index(&content),
            content,
        }
    }

    fn edit(start: i64, end: i64, text: &str) -> TextEdit {
        TextEdit {
            paragraph_id: "p".into(),
            start,
            end,
            text: text.into(),
        }
    }

    #[test]
    fn replaced_words_take_the_first_style_and_leave_the_rest_alone() {
        let bold = json!([{"type": "bold"}]);
        let mut body = prose(json!({"type": "doc", "content": [paragraph("p", json!([
            {"type": "text", "text": "Gặp Ông "},
            {"type": "text", "text": "Sáu", "marks": bold},
            {"type": "text", "text": " ở bến."},
            {"type": "hardBreak"},
            {"type": "text", "text": "Ông Sáu cười.", "marks": bold},
        ]))]}));
        body.replace(&[edit(19, 26, "Ông Tám Đò"), edit(4, 11, "Ông Tám")])
            .unwrap();
        assert_eq!(
            body.content["content"][0]["content"],
            json!([
                {"type": "text", "text": "Gặp Ông Tám ở bến."},
                {"type": "hardBreak"},
                {"type": "text", "text": "Ông Tám Đò cười.", "marks": bold},
            ])
        );
    }

    #[test]
    fn overlapping_or_missing_ranges_change_nothing() {
        let content = json!({"type": "doc", "content": [
            paragraph("p", json!([{"type": "text", "text": "Ông Sáu"}]))]});
        for edits in [
            vec![edit(0, 7, "A"), edit(4, 7, "B")],
            vec![edit(0, 8, "A")],
            vec![edit(3, 3, "A")],
            vec![TextEdit {
                paragraph_id: "q".into(),
                ..edit(0, 1, "A")
            }],
        ] {
            let mut body = prose(content.clone());
            assert_eq!(body.replace(&edits).unwrap_err().code, "input.invalid");
            assert_eq!(body.content, content);
        }
    }

    #[test]
    fn a_name_across_a_line_break_becomes_one_line() {
        let mut body = prose(json!({"type": "doc", "content": [paragraph("p", json!([
            {"type": "text", "text": "Ông"}, {"type": "hardBreak"}, {"type": "text", "text": "Sáu đi"},
        ]))]}));
        body.replace(&[edit(0, 7, "Ông Tám")]).unwrap();
        assert_eq!(
            body.content["content"][0]["content"],
            json!([{"type": "text", "text": "Ông Tám đi"}])
        );
    }
}
