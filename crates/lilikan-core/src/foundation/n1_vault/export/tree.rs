//! Đọc cây nội dung thành khối và chữ để xuất. Dấu, khối, nút mà bản app này chưa biết vẫn ra
//! đủ chữ (phiếu P-F07, Bất biến 4).

use serde_json::{Map, Value};

use crate::{common::error::AppError, foundation::n1_vault::link_address::link_address};

pub(super) enum Block {
    Paragraph(Vec<Inline>),
    Heading { level: usize, content: Vec<Inline> },
    SceneBreak,
}

pub(super) enum Inline {
    Text { text: String, marks: Marks },
    HardBreak,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Marks {
    /// Địa chỉ đã qua [`link_address`]; địa chỉ không được phép thì không có ở đây.
    pub link: Option<String>,
    pub underline: bool,
    pub strike: bool,
    pub bold: bool,
    pub italic: bool,
}

/// Các khối theo thứ tự đọc. Cây sai cấu trúc trả `input.invalid`, để không xuất thiếu chữ.
pub(super) fn read_blocks(content: Value) -> Result<Vec<Block>, AppError> {
    let root = match content {
        Value::Object(root)
            if root.get("type").and_then(Value::as_str) == Some("doc")
                && root.contains_key("content") =>
        {
            Node::read(Value::Object(root))?
        }
        _ => return Err(invalid("Expected a document tree")),
    };
    let mut blocks = Vec::with_capacity(root.children.len());
    for child in root.children {
        append_block(Node::read(child)?, &mut blocks)?;
    }
    Ok(blocks)
}

struct Node {
    kind: String,
    text: Option<String>,
    marks: Marks,
    level: Option<u64>,
    children: Vec<Value>,
}

impl Node {
    fn read(value: Value) -> Result<Self, AppError> {
        let Value::Object(mut fields) = value else {
            return Err(invalid("Expected a content node"));
        };
        let Some(Value::String(kind)) = fields.remove("type") else {
            return Err(invalid("Content node has no type"));
        };
        let children = match fields.remove("content") {
            None => Vec::new(),
            Some(Value::Array(children)) => children,
            Some(_) => return Err(invalid("Node content is not a list")),
        };
        let text = match fields.remove("text") {
            Some(Value::String(text)) => Some(text),
            _ if kind == "text" => return Err(invalid("Text node has no text")),
            _ => None,
        };
        Ok(Self {
            kind,
            text,
            marks: Marks::read(&fields),
            level: fields
                .get("attrs")
                .and_then(|attrs| attrs["level"].as_u64()),
            children,
        })
    }
}

impl Marks {
    fn read(fields: &Map<String, Value>) -> Self {
        let mut marks = Self::default();
        for mark in fields
            .get("marks")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            match mark["type"].as_str() {
                Some("bold") => marks.bold = true,
                Some("italic") => marks.italic = true,
                Some("underline") => marks.underline = true,
                Some("strike") => marks.strike = true,
                Some("link") => {
                    marks.link = mark["attrs"]["href"]
                        .as_str()
                        .and_then(link_address)
                        .map(Into::into);
                }
                _ => {}
            }
        }
        marks
    }
}

fn append_block(node: Node, blocks: &mut Vec<Block>) -> Result<(), AppError> {
    let block = match (node.kind.as_str(), node.level) {
        ("paragraph", _) => Block::Paragraph(read_line(node.children)?),
        ("heading", Some(level @ (2 | 3))) => Block::Heading {
            level: level as usize,
            content: read_line(node.children)?,
        },
        ("sceneBreak", _) => Block::SceneBreak,
        _ => return append_unknown_block(node, blocks),
    };
    blocks.push(block);
    Ok(())
}

fn read_line(children: Vec<Value>) -> Result<Vec<Inline>, AppError> {
    let mut line = Vec::with_capacity(children.len());
    for child in children {
        append_inline(Node::read(child)?, &mut line)?;
    }
    Ok(line)
}

fn append_inline(node: Node, line: &mut Vec<Inline>) -> Result<(), AppError> {
    match (node.kind.as_str(), node.text) {
        ("text", Some(text)) => line.push(Inline::Text {
            text,
            marks: node.marks,
        }),
        ("hardBreak", _) => line.push(Inline::HardBreak),
        (_, text) => {
            let mut blocks = Vec::new();
            append_unknown_block(Node { text, ..node }, &mut blocks)?;
            let mut first = true;
            for block in blocks {
                let (Block::Paragraph(content) | Block::Heading { content, .. }) = block else {
                    continue;
                };
                // Các đoạn nằm trong một nút của dòng không được dính chữ vào nhau.
                if !std::mem::take(&mut first) {
                    line.push(Inline::HardBreak);
                }
                line.extend(content);
            }
        }
    }
    Ok(())
}

// Khối con đã biết giữ nguyên dạng; chữ nằm ngay trong khối lạ thành đoạn thường.
fn append_unknown_block(node: Node, blocks: &mut Vec<Block>) -> Result<(), AppError> {
    let mut line = Vec::new();
    if let Some(text) = node.text {
        line.push(Inline::Text {
            text,
            marks: node.marks,
        });
    }
    let children = node
        .children
        .into_iter()
        .map(Node::read)
        .collect::<Result<Vec<_>, _>>()?;
    let is_inline = |node: &Node| matches!(node.kind.as_str(), "text" | "hardBreak");
    // Nút lạ đứng cạnh chữ là một phần của dòng; đứng cạnh khối thì là khối.
    let in_line = children.iter().any(is_inline);
    for child in children {
        let known_block = matches!(child.kind.as_str(), "paragraph" | "heading" | "sceneBreak");
        if in_line && !known_block {
            append_inline(child, &mut line)?;
        } else {
            if !line.is_empty() {
                blocks.push(Block::Paragraph(std::mem::take(&mut line)));
            }
            append_block(child, blocks)?;
        }
    }
    if !line.is_empty() {
        blocks.push(Block::Paragraph(line));
    }
    Ok(())
}

fn invalid(detail: &str) -> AppError {
    AppError::new("input.invalid").with_detail(detail)
}
