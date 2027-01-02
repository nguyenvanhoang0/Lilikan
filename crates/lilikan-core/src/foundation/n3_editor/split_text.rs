//! Cắt nội dung một Doc thành hai mà không mất chữ, và ghi hai nửa vào hai Doc (P-A99).

use super::{anchor::Boundary, anchor::MovedText, *};
use crate::foundation::n1_vault::object_registry::purge_unused_object;

/// Hai nửa của nội dung. Ghép lại đúng bằng nội dung trước khi cắt.
pub(in crate::foundation) struct SplitText {
    pub first: Value,
    pub second: Value,
    /// Mọi đoạn có chữ sang nửa sau, theo thứ tự.
    pub moved: Vec<MovedText>,
    /// Đoạn bị cắt đôi, trống khi điểm cắt đúng đầu đoạn.
    pub split_paragraph: Option<String>,
}

/// Cắt tại `at`. Nửa trước giữ ID đoạn bị cắt, nửa sau nhận `new_paragraph_id`. Cắt ở cuối một đoạn là cắt
/// ở đầu đoạn kế. Điểm cắt không có trong bài, hoặc để một nửa không có chữ, trả `input.invalid`.
pub(in crate::foundation) fn split_text(
    content: &Value,
    at: &Boundary,
    new_paragraph_id: &str,
) -> Result<SplitText, AppError> {
    let blocks = content["content"]
        .as_array()
        .ok_or_else(|| invalid_split("paragraph_id"))?;
    let mut index = blocks
        .iter()
        .position(|block| block["attrs"]["id"].as_str() == Some(&at.paragraph_id))
        .ok_or_else(|| invalid_split("paragraph_id"))?;
    let length = block_length(&blocks[index]);
    if !(0..=length).contains(&at.offset) {
        return Err(invalid_split("offset"));
    }
    let mut offset = at.offset;
    if offset == length && offset > 0 {
        index += 1;
        offset = 0;
    }
    let mut first = blocks.get(..index).unwrap_or_default().to_vec();
    let mut second = Vec::new();
    let mut moved = Vec::new();
    let mut split_paragraph = None;
    let mut rest = blocks.get(index..).unwrap_or_default();
    if offset > 0
        && let Some((block, after)) = rest.split_first()
    {
        let (head, mut tail) = split_block(block, offset);
        tail["attrs"]["id"] = json!(new_paragraph_id);
        first.push(head);
        second.push(tail);
        moved.push(MovedText {
            source_paragraph_id: at.paragraph_id.clone(),
            from: offset,
            to: length,
            paragraph_id: new_paragraph_id.to_owned(),
            at: 0,
        });
        split_paragraph = Some(at.paragraph_id.clone());
        rest = after;
    }
    for block in rest {
        if let Some(id) = block["attrs"]["id"].as_str() {
            moved.push(MovedText {
                source_paragraph_id: id.to_owned(),
                from: 0,
                to: block_length(block),
                paragraph_id: id.to_owned(),
                at: 0,
            });
        }
        second.push(block.clone());
    }
    let rebuild = |blocks: Vec<Value>| {
        let mut half = content.clone();
        half["content"] = Value::Array(blocks);
        half
    };
    let (first, second) = (rebuild(first), rebuild(second));
    if !has_text(&first) || !has_text(&second) {
        return Err(invalid_split("offset"));
    }
    Ok(SplitText {
        first,
        second,
        moved,
        split_paragraph,
    })
}

/// Ngắt cảnh và dấu cách không phải chữ, nên một nửa chỉ có chúng vẫn là nửa trống.
fn has_text(node: &Value) -> bool {
    node["text"]
        .as_str()
        .is_some_and(|text| !text.chars().all(char::is_whitespace))
        || node["content"]
            .as_array()
            .is_some_and(|nodes| nodes.iter().any(has_text))
}

fn inline_length(node: &Value) -> i64 {
    match node["type"].as_str() {
        Some("text") => node["text"]
            .as_str()
            .and_then(|text| i64::try_from(text.chars().count()).ok())
            .unwrap_or_default(),
        // N3 đếm ngắt mềm là một ký tự xuống dòng.
        Some("hardBreak") => 1,
        _ => 0,
    }
}

fn block_length(block: &Value) -> i64 {
    block["content"]
        .as_array()
        .into_iter()
        .flatten()
        .map(inline_length)
        .sum()
}

/// Cắt một đoạn bên trong, giữ dấu định dạng ở cả hai phía.
fn split_block(block: &Value, offset: i64) -> (Value, Value) {
    let (mut head, mut tail) = (Vec::new(), Vec::new());
    let mut left = offset;
    for node in block["content"].as_array().into_iter().flatten() {
        let length = inline_length(node);
        if left >= length && left > 0 {
            head.push(node.clone());
        } else if left <= 0 {
            tail.push(node.clone());
        } else if let Some(text) = node["text"].as_str() {
            let at = text
                .char_indices()
                .nth(usize::try_from(left).unwrap_or_default())
                .map_or(text.len(), |(at, _)| at);
            let (before, after) = text.split_at(at);
            for (part, half) in [(before, &mut head), (after, &mut tail)] {
                let mut piece = node.clone();
                piece["text"] = json!(part);
                half.push(piece);
            }
        }
        left -= length;
    }
    let rebuild = |nodes| {
        let mut half = block.clone();
        half["content"] = Value::Array(nodes);
        half
    };
    (rebuild(head), rebuild(tail))
}

fn invalid_split(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid").with_detail("Not a place to split the text");
    error.fields = Some(vec![FieldError {
        field: field.to_owned(),
        reason_key: "invalid".to_owned(),
    }]);
    error
}

/// Ghi nội dung mới của Doc mà không dò neo: bên gọi tự chuyển neo trong cùng giao dịch. Mốc gốc cũ trả
/// `conflict.stale`. Lượt ghi này không phải chữ gõ nên không đụng bộ ghi phiên.
pub(in crate::foundation) fn write_moved_text(
    tx: &Transaction<'_>,
    target: DocTarget,
    expected_rev: Uuid,
    content: Value,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let written = Editor::write_doc(
        tx,
        DocWrite {
            op_id: OpId::new(),
            target,
            expected_rev,
            save_kind: SaveKind::Manual,
            content,
        },
        false,
        &[],
        || Ok(now),
    )?;
    Ok(written.revision_id)
}

/// Xóa hẳn Doc do lượt chia tạo cùng lịch sử của nó. Khóa ngoại từ chối khi còn phần nào trỏ tới. Điểm Viết
/// tiếp và lần mở của Doc là dữ liệu theo máy nên đi cùng.
pub(in crate::foundation) fn remove_split_doc(
    tx: &Transaction<'_>,
    target: DocTarget,
    now: UtcMs,
) -> Result<(), AppError> {
    let doc = target.doc_id.to_bytes();
    for table in ["local_resume_points", "local_doc_opens"] {
        tx.execute(&format!("DELETE FROM {table} WHERE doc_id = ?1"), [doc])?;
    }
    n4_versions::remove_doc_history(tx, target.doc_id, now)?;
    tx.execute("DELETE FROM docs WHERE doc_id = ?1", [doc])?;
    purge_unused_object(tx, target.doc_id.0, now)
}

#[cfg(test)]
mod tests;
