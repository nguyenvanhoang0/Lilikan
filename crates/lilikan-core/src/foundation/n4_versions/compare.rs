//! So sánh nội dung hai revision qua ID đoạn của editor.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    read_content,
    storage::{read_head, read_source},
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Hai mốc trong cùng Doc và ngữ cảnh, theo chiều trước → sau.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCompareReq {
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub before_revision_id: Uuid,
    pub after_revision_id: Uuid,
}

/// Trạng thái của một đoạn theo schema nội dung và vị trí tính từ 0 ở mỗi mốc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagraphChange {
    pub paragraph_id: Option<String>,
    pub before_position: Option<usize>,
    pub after_position: Option<usize>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// Cặp vị trí tính từ 0 của một đoạn không đổi giữa hai mốc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagraphPair {
    pub before_position: usize,
    pub after_position: usize,
}

/// Đoạn thêm, bỏ, sửa, đổi chỗ và không đổi, theo vị trí mới hoặc vị trí cũ nếu bị bỏ.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCompareRes {
    pub added: Vec<ParagraphChange>,
    pub removed: Vec<ParagraphChange>,
    pub changed: Vec<ParagraphChange>,
    pub moved: Vec<ParagraphChange>,
    pub unchanged: Vec<ParagraphPair>,
}

/// So sánh các đoạn của hai revision trong cùng ảnh chụp của Kho.
/// Mốc hoặc đích không dùng được trả `notfound.*`, blob hỏng trả `db.integrity`.
pub fn ver_compare(vault: &Vault, req: VerCompareReq) -> Result<VerCompareRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_head(conn, req.context_id, req.doc_id)?;
        let before = read_source(conn, req.context_id, req.doc_id, req.before_revision_id)?;
        let after = read_source(conn, req.context_id, req.doc_id, req.after_revision_id)?;
        let before_content = read_content(conn, &before.content_key)?;
        if before.content_key == after.content_key {
            let mut count = 0;
            count_paragraphs(&before_content, &mut count);
            return Ok(VerCompareRes {
                unchanged: (0..count)
                    .map(|position| ParagraphPair {
                        before_position: position,
                        after_position: position,
                    })
                    .collect(),
                ..VerCompareRes::default()
            });
        }
        let after_content = read_content(conn, &after.content_key)?;
        Ok(compare_paragraphs(&before_content, &after_content))
    })
}

fn is_paragraph(node: &Value) -> bool {
    matches!(node["type"].as_str(), Some("paragraph" | "heading"))
}

fn count_paragraphs(node: &Value, count: &mut usize) {
    if is_paragraph(node) {
        *count += 1;
    }
    if let Some(children) = node["content"].as_array() {
        for child in children {
            count_paragraphs(child, count);
        }
    }
}

fn paragraphs<'a>(node: &'a Value, output: &mut Vec<&'a Value>) {
    if is_paragraph(node) {
        output.push(node);
    }
    if let Some(children) = node["content"].as_array() {
        for child in children {
            paragraphs(child, output);
        }
    }
}

fn paragraph_id(node: &Value) -> Option<&str> {
    node["attrs"]["id"].as_str().filter(|id| !id.is_empty())
}

fn same_map_without(
    left: &serde_json::Map<String, Value>,
    right: &serde_json::Map<String, Value>,
    ignored: &str,
) -> bool {
    left.iter()
        .filter(|(key, _)| key.as_str() != ignored)
        .all(|(key, value)| right.get(key) == Some(value))
        && right
            .keys()
            .filter(|key| key.as_str() != ignored)
            .all(|key| left.contains_key(key))
}

fn same_attrs_without_id(before: Option<&Value>, after: Option<&Value>) -> bool {
    match (before, after) {
        (None, None) => true,
        (Some(Value::Object(left)), Some(Value::Object(right))) => {
            same_map_without(left, right, "id")
        }
        (Some(Value::Object(map)), None) | (None, Some(Value::Object(map))) => {
            map.keys().all(|key| key == "id")
        }
        _ => before == after,
    }
}

/// So hai đoạn theo mọi trường trừ `attrs.id` của chính đoạn, không chép cây nội dung.
fn same_without_id(before: &Value, after: &Value) -> bool {
    let (Some(before_obj), Some(after_obj)) = (before.as_object(), after.as_object()) else {
        return before == after;
    };
    same_map_without(before_obj, after_obj, "attrs")
        && same_attrs_without_id(before_obj.get("attrs"), after_obj.get("attrs"))
}

fn paragraph_change(
    before: Option<(usize, &Value)>,
    after: Option<(usize, &Value)>,
) -> ParagraphChange {
    ParagraphChange {
        paragraph_id: after
            .and_then(|(_, node)| paragraph_id(node))
            .or_else(|| before.and_then(|(_, node)| paragraph_id(node)))
            .map(str::to_owned),
        before_position: before.map(|(position, _)| position),
        after_position: after.map(|(position, _)| position),
        before: before.map(|(_, node)| node.clone()),
        after: after.map(|(_, node)| node.clone()),
    }
}

fn longest_increasing_subsequence(matches: &[Option<usize>]) -> Vec<bool> {
    // Mỗi đuôi lưu vị trí cũ nhỏ nhất của một dãy có độ dài tương ứng
    // và vị trí mới để lần ngược các phần tử của dãy dài nhất.
    let mut tails: Vec<(usize, usize)> = Vec::new();
    let mut previous = vec![None; matches.len()];
    for (after, &before) in matches.iter().enumerate() {
        let Some(before) = before else { continue };
        let length = tails.partition_point(|&(tail, _)| tail < before);
        previous[after] = length.checked_sub(1).map(|index| tails[index].1);
        if let Some(tail) = tails.get_mut(length) {
            *tail = (before, after);
        } else {
            tails.push((before, after));
        }
    }
    let mut in_order = vec![false; matches.len()];
    let mut position = tails.last().map(|&(_, after)| after);
    while let Some(index) = position {
        in_order[index] = true;
        position = previous[index];
    }
    in_order
}

pub(super) fn compare_paragraphs(before_content: &Value, after_content: &Value) -> VerCompareRes {
    let mut before = Vec::new();
    let mut after = Vec::new();
    paragraphs(before_content, &mut before);
    paragraphs(after_content, &mut after);
    let before_by_id: HashMap<_, _> = before
        .iter()
        .enumerate()
        .filter_map(|(index, paragraph)| Some((paragraph_id(paragraph)?, index)))
        .collect();
    let mut used_before = vec![false; before.len()];
    let mut matches: Vec<_> = after
        .iter()
        .map(|paragraph| {
            let index = *before_by_id.get(paragraph_id(paragraph)?)?;
            if used_before[index] {
                return None;
            }
            used_before[index] = true;
            Some(index)
        })
        .collect();
    let in_order = longest_increasing_subsequence(&matches);
    // Đoạn cũ có thể vừa được cấp ID khi mở. Chỉ khớp vị trí sau khi đã dành
    // các đoạn có ID trùng, để việc đổi thứ tự không lấy mất đoạn đã nhận diện.
    for (index, matched) in matches.iter_mut().enumerate() {
        if matched.is_none()
            && let Some(previous) = before.get(index)
            && !used_before[index]
            && (paragraph_id(previous).is_none() || paragraph_id(after[index]).is_none())
        {
            *matched = Some(index);
            used_before[index] = true;
        }
    }
    let mut result = VerCompareRes::default();
    for (position, (paragraph, matched)) in after.into_iter().zip(matches).enumerate() {
        let after = Some((position, paragraph));
        let Some(before_position) = matched else {
            result.added.push(paragraph_change(None, after));
            continue;
        };
        let previous = before[before_position];
        let before = Some((before_position, previous));
        let shared_id =
            paragraph_id(previous).is_some_and(|id| paragraph_id(paragraph) == Some(id));
        let moved = shared_id && !in_order[position];
        let changed = !same_without_id(previous, paragraph);
        if moved {
            result.moved.push(paragraph_change(before, after));
        }
        if changed {
            result.changed.push(paragraph_change(before, after));
        }
        if !moved && !changed {
            result.unchanged.push(ParagraphPair {
                before_position,
                after_position: position,
            });
        }
    }
    result.removed = before
        .into_iter()
        .enumerate()
        .filter(|(position, _)| !used_before[*position])
        .map(|before| paragraph_change(Some(before), None))
        .collect();
    result
}
