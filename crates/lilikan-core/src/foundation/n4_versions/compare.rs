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

#[derive(PartialEq, Eq, Hash)]
enum ParagraphKey<'a> {
    Id(&'a str),
    Position(usize),
}

fn paragraph_keys(content: &Value) -> impl Iterator<Item = (ParagraphKey<'_>, &Value)> {
    let mut nodes = Vec::new();
    paragraphs(content, &mut nodes);
    nodes.into_iter().enumerate().map(|(index, node)| {
        let key = match node["attrs"]["id"].as_str() {
            Some(id) if !id.is_empty() => ParagraphKey::Id(id),
            // Cây khung chấp nhận đoạn chưa được editor cấp ID.
            _ => ParagraphKey::Position(index),
        };
        (key, node)
    })
}

fn compare_paragraphs(before: &Value, after: &Value) -> VerCompareRes {
    let mut before_index: HashMap<_, _> = paragraph_keys(before).collect();
    let mut result = VerCompareRes::default();
    for (key, paragraph) in paragraph_keys(after) {
        match before_index.remove(&key) {
            Some(previous) if previous != paragraph => result.changed.push(ParagraphChange {
                before: previous.clone(),
                after: paragraph.clone(),
            }),
            Some(_) => {}
            None => result.added.push(paragraph.clone()),
        }
    }
    result.removed = paragraph_keys(before)
        .filter(|(key, _)| before_index.contains_key(key))
        .map(|(_, paragraph)| paragraph.clone())
        .collect();
    result
}
