//! So sánh nội dung hai revision qua ID đoạn của editor.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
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
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct VerCompareReq {
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub before_revision_id: Uuid,
    pub after_revision_id: Uuid,
}

/// Hai trạng thái của cùng một đoạn theo schema nội dung.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct ParagraphChange {
    pub before: Value,
    pub after: Value,
}

/// Đoạn thêm, bỏ và sửa, theo thứ tự xuất hiện ở phía tương ứng.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VerCompareRes {
    pub added: Vec<Value>,
    pub removed: Vec<Value>,
    pub changed: Vec<ParagraphChange>,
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
            return Ok(VerCompareRes::default());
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
            used_before[index] = true;
            Some(index)
        })
        .collect();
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
    for (paragraph, matched) in after.into_iter().zip(matches) {
        match matched.map(|index| before[index]) {
            Some(previous) if previous != paragraph => result.changed.push(ParagraphChange {
                before: previous.clone(),
                after: paragraph.clone(),
            }),
            Some(_) => {}
            None => result.added.push(paragraph.clone()),
        }
    }
    result.removed = before
        .into_iter()
        .zip(used_before)
        .filter(|(_, used)| !used)
        .map(|(paragraph, _)| paragraph.clone())
        .collect();
    result
}
