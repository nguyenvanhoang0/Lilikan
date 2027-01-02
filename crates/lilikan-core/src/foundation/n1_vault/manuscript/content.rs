//! Cây nội dung của editor cho một Chương, đúng `app/src/lib/editor/content-schema.json`.

use serde::Serialize;
use uuid::Uuid;

use super::{
    model::{Block, BlockKind, Inline, Manuscript, Marks, is_blank},
    split::{Split, SplitChapter},
};

/// Gốc của cây nội dung; ghi ra JSON là nội dung một Doc.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename = "doc")]
pub struct DocContent {
    pub content: Vec<Node>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Node {
    Paragraph {
        attrs: BlockAttrs,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        content: Vec<InlineNode>,
    },
    Heading {
        attrs: BlockAttrs,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        content: Vec<InlineNode>,
    },
    SceneBreak,
}

#[derive(Debug, Serialize)]
pub struct BlockAttrs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    pub id: Uuid,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum InlineNode {
    Text {
        text: String,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        marks: Vec<MarkNode>,
    },
    HardBreak,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum MarkNode {
    Link { attrs: LinkAttrs },
    Bold,
    Italic,
    Underline,
    Strike,
}

/// Dấu liên kết chỉ lưu `href`; `target`, `rel` do giao diện thêm lúc vẽ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LinkAttrs {
    pub href: String,
}

impl Manuscript {
    /// Dựng nội dung của một Chương do [`split`](super::split) trả về từ chính tệp này.
    /// Mỗi lần gọi cấp ID đoạn mới. Chú thích đánh số lại từ 1 và gom ở cuối Chương.
    ///
    /// `drop_blank` bỏ dòng trống giữa các đoạn: một dòng thì bỏ, từ hai dòng liền nhau thì còn một.
    pub fn chapter_content(&self, chapter: &SplitChapter, drop_blank: bool) -> DocContent {
        merged_content(&[(self, chapter)], drop_blank)
    }

    /// Khối trong thân Chương, bỏ đoạn rỗng và ngắt trang ở hai đầu.
    pub(super) fn chapter_blocks(&self, chapter: &SplitChapter) -> &[Block] {
        let mut blocks = self.blocks.get(chapter.blocks.clone()).unwrap_or_default();
        while let [first, rest @ ..] = blocks
            && is_edge(first)
        {
            blocks = rest;
        }
        while let [rest @ .., last] = blocks
            && is_edge(last)
        {
            blocks = rest;
        }
        blocks
    }

    fn append_note(&self, number: usize, note: usize, content: &mut Vec<Node>) {
        let mut first = true;
        for block in self.notes.get(note).into_iter().flatten() {
            if block.is_blank() || block.kind == BlockKind::PageBreak {
                continue;
            }
            // Chú thích của chú thích không có trong Word, nên không cần gom tiếp.
            let mut inline = labelled(block, &mut Vec::new());
            if std::mem::take(&mut first) {
                trim_start(&mut inline);
                prefix(&mut inline, &format!("[{number}] "));
            }
            content.push(paragraph(inline));
        }
    }
}

/// Nội dung của các Chương gộp làm một, theo thứ tự. Dòng tên của các Chương từ thứ hai thành đoạn
/// chữ, để gộp không mất chữ nào. Còn lại như [`Manuscript::chapter_content`].
pub fn merged_content(parts: &[(&Manuscript, &SplitChapter)], drop_blank: bool) -> DocContent {
    let mut notes = Vec::new();
    // Tệp của từng chú thích: các Chương gộp có thể đến từ nhiều tệp.
    let mut note_files: Vec<&Manuscript> = Vec::new();
    let mut content = Vec::new();
    for (index, (file, chapter)) in parts.iter().enumerate() {
        for title in &chapter.titles {
            let Some(block) = file.blocks.get(title.block) else {
                continue;
            };
            if title.keep_text || index > 0 {
                content.push(node(block, BlockKind::Paragraph, &mut notes));
            } else {
                // Tên không chứa được số chú thích, nhưng chữ của chú thích vẫn phải còn.
                inline_nodes(&block.content, &mut notes);
            }
        }
        let mut blanks = 0;
        for block in file.chapter_blocks(chapter) {
            if block.kind == BlockKind::PageBreak {
                continue;
            }
            blanks = if is_blank_line(block) { blanks + 1 } else { 0 };
            if !drop_blank || blanks == 0 || blanks == 2 {
                content.push(node(block, block.kind, &mut notes));
            }
        }
        note_files.resize(notes.len(), file);
    }
    for (index, (note, file)) in notes.iter().zip(note_files).enumerate() {
        file.append_note(index + 1, *note, &mut content);
    }
    if content.is_empty() {
        content.push(paragraph(Vec::new()));
    }
    DocContent { content }
}

impl DocContent {
    /// Chữ đầu Chương để xem trước, tối đa `limit` ký tự; mỗi khối một dòng, dòng trống giữ nguyên.
    pub fn excerpt(&self, limit: usize) -> String {
        let mut text = String::new();
        let mut left = limit;
        for (index, node) in self.content.iter().enumerate() {
            let inline = match node {
                Node::Paragraph { content, .. } | Node::Heading { content, .. } => content,
                Node::SceneBreak => &Vec::new(),
            };
            let parts = inline.iter().map(|node| match node {
                InlineNode::Text { text, .. } => text.as_str(),
                InlineNode::HardBreak => "\n",
            });
            let line = (index > 0).then_some("\n");
            for character in line.into_iter().chain(parts).flat_map(str::chars) {
                if left == 0 {
                    return text;
                }
                text.push(character);
                left -= 1;
            }
        }
        text
    }
}

fn is_blank_line(block: &Block) -> bool {
    block.kind == BlockKind::Paragraph && block.is_blank()
}

/// Dòng trống giữa các đoạn của cả lượt nhập, để màn có mời bỏ hay không.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlankParagraphs {
    /// Có dòng trống mà lựa chọn bỏ sẽ bỏ được.
    pub present: bool,
    /// Quá nửa số chỗ giữa hai đoạn là dòng trống, nên chọn bỏ sẵn.
    pub suggest_drop: bool,
}

/// Đếm trên đúng thân các Chương của `split`, tính chung cho mọi tệp.
pub fn blank_paragraphs(files: &[Manuscript], split: &Split) -> BlankParagraphs {
    let (mut present, mut gaps, mut blank_gaps) = (false, 0_u64, 0_u64);
    for chapter in &split.chapters {
        let Some(file) = files.get(chapter.file) else {
            continue;
        };
        let (mut after_paragraph, mut blanks) = (false, 0_u64);
        for block in file.chapter_blocks(chapter) {
            if block.kind == BlockKind::PageBreak {
                continue;
            }
            if is_blank_line(block) {
                present = true;
                blanks += 1;
                continue;
            }
            let is_paragraph = block.kind == BlockKind::Paragraph;
            if after_paragraph && is_paragraph {
                gaps += 1;
                blank_gaps += u64::from(blanks > 0);
            }
            (after_paragraph, blanks) = (is_paragraph, 0);
        }
    }
    BlankParagraphs {
        present,
        suggest_drop: blank_gaps * 2 > gaps,
    }
}

fn is_edge(block: &Block) -> bool {
    match block.kind {
        BlockKind::PageBreak => true,
        BlockKind::Paragraph => block.is_blank(),
        _ => false,
    }
}

fn node(block: &Block, kind: BlockKind, notes: &mut Vec<usize>) -> Node {
    match kind {
        BlockKind::SceneBreak => Node::SceneBreak,
        BlockKind::Heading(level) => Node::Heading {
            // App có hai cấp đề mục trong Chương: 2 và 3.
            attrs: BlockAttrs {
                level: Some(if level <= 2 { 2 } else { 3 }),
                id: Uuid::new_v4(),
            },
            content: labelled(block, notes),
        },
        BlockKind::Paragraph | BlockKind::PageBreak => paragraph(labelled(block, notes)),
    }
}

fn paragraph(content: Vec<InlineNode>) -> Node {
    Node::Paragraph {
        attrs: BlockAttrs {
            level: None,
            id: Uuid::new_v4(),
        },
        content,
    }
}

fn labelled(block: &Block, notes: &mut Vec<usize>) -> Vec<InlineNode> {
    let mut nodes = if is_blank(&block.content) && block.label.is_some() {
        Vec::new()
    } else {
        inline_nodes(&block.content, notes)
    };
    if let Some(label) = &block.label {
        prefix(&mut nodes, label);
    }
    nodes
}

// Khoảng trắng đầu có thể trải qua nhiều nút khác dạng; nút hết chữ thì bỏ, vì schema
// không nhận nút chữ rỗng.
fn trim_start(nodes: &mut Vec<InlineNode>) {
    let blank = nodes
        .iter()
        .take_while(|node| matches!(node, InlineNode::Text { text, .. } if text.trim().is_empty()))
        .count();
    nodes.drain(..blank);
    if let Some(InlineNode::Text { text, .. }) = nodes.first_mut() {
        *text = text.trim_start().to_owned();
    }
}

fn prefix(nodes: &mut Vec<InlineNode>, label: &str) {
    if let Some(InlineNode::Text { text, marks }) = nodes.first_mut()
        && marks.is_empty()
    {
        text.insert_str(0, label);
        return;
    }
    nodes.insert(0, plain(label.to_owned()));
}

fn plain(text: String) -> InlineNode {
    InlineNode::Text {
        text,
        marks: Vec::new(),
    }
}

fn inline_nodes(content: &[Inline], notes: &mut Vec<usize>) -> Vec<InlineNode> {
    let mut nodes = Vec::with_capacity(content.len());
    for inline in content {
        match inline {
            Inline::Text { text, marks } if !text.is_empty() => nodes.push(InlineNode::Text {
                text: text.clone(),
                marks: mark_nodes(marks),
            }),
            Inline::Text { .. } => {}
            Inline::Break => nodes.push(InlineNode::HardBreak),
            Inline::Note(note) => {
                notes.push(*note);
                nodes.push(plain(format!("[{}]", notes.len())));
            }
        }
    }
    nodes
}

// Thứ tự như editor ghi, để nhập xong mở ra không đổi nội dung.
fn mark_nodes(marks: &Marks) -> Vec<MarkNode> {
    let mut nodes = Vec::new();
    if let Some(address) = &marks.link {
        nodes.push(MarkNode::Link {
            attrs: LinkAttrs {
                href: address.as_ref().to_owned(),
            },
        });
    }
    if marks.bold {
        nodes.push(MarkNode::Bold);
    }
    if marks.italic {
        nodes.push(MarkNode::Italic);
    }
    if marks.underline {
        nodes.push(MarkNode::Underline);
    }
    if marks.strike {
        nodes.push(MarkNode::Strike);
    }
    nodes
}
