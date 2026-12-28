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

/// Cặp vị trí tính từ 0 của đoạn không đổi, không kèm bản sao nội dung.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagraphPair {
    pub before_position: usize,
    pub after_position: usize,
}

/// Các nhóm theo vị trí mới hoặc vị trí cũ nếu bị bỏ. Đoạn dời có thể đồng thời được sửa.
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
            // Cùng blob thì vị trí khớp trực tiếp, kể cả khi ID trống hoặc trùng.
            let mut nodes = Vec::new();
            paragraphs(&before_content, &mut nodes);
            return Ok(VerCompareRes {
                unchanged: (0..nodes.len())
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

fn paragraphs<'a>(node: &'a Value, output: &mut Vec<&'a Value>) {
    if matches!(node["type"].as_str(), Some("paragraph" | "heading")) {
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

// P-A76: chỉ bỏ ID ngay trên đoạn. So nguyên cây con theo Value để giữ cả ID bên trong.
fn same_paragraph(before: &Value, after: &Value) -> bool {
    fn same_except(left: &Value, right: &Value, skip: &str) -> bool {
        let empty = serde_json::Map::new();
        let left = left.as_object().unwrap_or(&empty);
        let right = right.as_object().unwrap_or(&empty);
        left.keys().filter(|key| *key != skip).count()
            == right.keys().filter(|key| *key != skip).count()
            && left
                .iter()
                .all(|(key, value)| key == skip || right.get(key) == Some(value))
    }

    same_except(before, after, "attrs") && same_except(&before["attrs"], &after["attrs"], "id")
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

fn compare_paragraphs(before_content: &Value, after_content: &Value) -> VerCompareRes {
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
        if moved {
            result.moved.push(paragraph_change(before, after));
        }
        if !same_paragraph(previous, paragraph) {
            result.changed.push(paragraph_change(before, after));
        } else if !moved {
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

#[cfg(test)]
mod tests;
