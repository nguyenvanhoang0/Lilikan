//! Danh sách khối đọc được từ một tệp rời, chưa tách Chương.

use std::{collections::BTreeMap, sync::Arc};

use unicode_normalization::{UnicodeNormalization, char::canonical_combining_class, is_nfc};

use super::limits::Budget;
use crate::common::error::AppError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManuscriptFormat {
    Word,
    Markdown,
    Text,
}

/// Một tệp đã đọc: khối theo thứ tự trong tệp, chú thích và những gì không giữ được.
#[derive(Debug)]
pub struct Manuscript {
    /// Tên tệp bỏ đuôi.
    pub stem: String,
    pub format: ManuscriptFormat,
    pub report: Report,
    pub(super) blocks: Vec<Block>,
    pub(super) notes: Vec<Vec<Block>>,
}

/// Thứ không giữ được, hoặc giữ chữ mà đổi dạng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loss {
    /// Ảnh, biểu đồ, hình vẽ: bỏ.
    Image,
    /// Bình luận: bỏ.
    Comment,
    /// Đầu trang, chân trang: bỏ.
    HeaderFooter,
    /// Mục lục do Word tạo: bỏ.
    TableOfContents,
    /// Chữ ẩn: bỏ, vì tác giả không thấy nó trong Word.
    HiddenText,
    /// Theo dõi thay đổi: lấy bản sau khi nhận hết.
    TrackedChange,
    /// Phông, cỡ, màu, chỉ số trên dưới: bỏ dạng, giữ chữ. Số lượng là số đoạn chữ.
    TextStyle,
    /// Gạch chân ở tên Chương, Quyển: tên không mang dạng chữ.
    Underline,
    /// Gạch ngang ở tên Chương, Quyển.
    Strikethrough,
    /// Liên kết có địa chỉ không được phép, hoặc nằm ở tên: giữ chữ, bỏ địa chỉ.
    Link,
    /// Hộp chữ: chữ thành đoạn ngay sau đoạn neo.
    TextBox,
    /// Bảng: mỗi hàng một đoạn.
    Table,
    /// Mục danh sách: mỗi mục một đoạn, giữ số hay gạch đầu dòng.
    ListItem,
    /// Chú thích: gom ở cuối Chương.
    Footnote,
    /// Công thức: giữ chữ, bỏ cách trình bày.
    Equation,
    /// Ký hiệu của phông riêng như Wingdings: giữ mã, có thể không hiện đúng.
    Symbol,
    /// Nhãn số ở đầu tên Chương, Quyển: bỏ, vì app tự ghi số.
    NumberLabel,
    /// Tên dài quá giới hạn: cắt, chữ đủ nằm ở đoạn đầu của Chương.
    LongTitle,
    /// Tệp có dấu `KS-`, `LT-`: bỏ chọn sẵn.
    Unselected,
}

/// Số lượng của từng [`Loss`]; loại không gặp thì không có mặt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report(BTreeMap<Loss, u64>);

impl Report {
    pub fn count(&self, loss: Loss) -> u64 {
        self.0.get(&loss).copied().unwrap_or(0)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Loss, u64)> + '_ {
        self.0.iter().map(|(loss, count)| (*loss, *count))
    }

    pub(in crate::foundation) fn merge(&mut self, other: &Self) {
        for (loss, count) in other.iter() {
            self.add(loss, count);
        }
    }

    pub(super) fn add(&mut self, loss: Loss, count: u64) {
        if count > 0 {
            *self.0.entry(loss).or_default() += count;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Marks {
    /// Địa chỉ đã qua `link_address`.
    pub link: Option<Arc<str>>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Inline {
    Text {
        text: String,
        marks: Marks,
    },
    Break,
    /// Chỗ dẫn chú thích, theo vị trí trong [`Manuscript::notes`].
    Note(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BlockKind {
    Paragraph,
    /// Cấp đề mục như trong tệp nguồn, 1 là cao nhất.
    Heading(u8),
    SceneBreak,
    /// Ngắt trang: chỉ dùng để tách, không ra nội dung.
    PageBreak,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Block {
    pub kind: BlockKind,
    /// Số hay gạch đầu dòng do Word tự đánh, không nằm trong chữ của đoạn.
    pub label: Option<Box<str>>,
    /// Dấu tác giả gõ ở dòng ngăn cảnh, chỉ để tách theo chữ đầu dòng.
    pub mark: Option<Box<str>>,
    /// Đoạn Word căn giữa.
    pub centered: bool,
    pub content: Vec<Inline>,
}

impl Block {
    pub(super) fn bare(kind: BlockKind) -> Self {
        Self {
            kind,
            label: None,
            mark: None,
            centered: false,
            content: Vec::new(),
        }
    }

    pub(super) fn scene_break(mark: &str) -> Self {
        Self {
            mark: Some(mark.into()),
            ..Self::bare(BlockKind::SceneBreak)
        }
    }

    /// Đoạn không có chữ, không có chú thích.
    pub(super) fn is_blank(&self) -> bool {
        self.label.is_none() && is_blank(&self.content)
    }

    /// Chữ trần kể cả nhãn; xuống dòng mềm là `\n`.
    pub(super) fn text(&self) -> String {
        let mut text = String::new();
        if let Some(label) = &self.label {
            text.push_str(label);
        }
        for inline in &self.content {
            match inline {
                Inline::Text { text: part, .. } => text.push_str(part),
                Inline::Break => text.push('\n'),
                Inline::Note(_) => {}
            }
        }
        text
    }
}

pub(super) fn is_blank(content: &[Inline]) -> bool {
    content.iter().all(|inline| match inline {
        Inline::Text { text, .. } => text.trim().is_empty(),
        Inline::Break => true,
        Inline::Note(_) => false,
    })
}

/// Thêm chữ vào dòng đang dựng, gộp với phần trước khi cùng dạng.
pub(super) fn push_text(content: &mut Vec<Inline>, mut text: &str, marks: Marks) {
    if let Some(Inline::Text {
        text: last,
        marks: same,
    }) = content.last_mut()
    {
        if *same == marks {
            last.push_str(text);
            return;
        }
        // Dấu rời ở đầu phần sau thuộc chữ cuối phần trước; tách ra thì không ghép được.
        let split = text
            .char_indices()
            .find(|(_, character)| canonical_combining_class(*character) == 0)
            .map_or(text.len(), |(at, _)| at);
        last.push_str(&text[..split]);
        text = &text[split..];
    }
    if !text.is_empty() {
        content.push(Inline::Text {
            text: text.to_owned(),
            marks,
        });
    }
}

/// Khối đã xong: chữ về NFC như khi dán, bộ nhớ thừa trả lại, chi phí tính vào trần.
pub(super) fn finish(mut block: Block, budget: &mut Budget) -> Result<Block, AppError> {
    let mut bytes = size_of::<Block>() + block.label.as_deref().map_or(0, str::len);
    for inline in &mut block.content {
        bytes += size_of::<Inline>();
        if let Inline::Text { text, marks } = inline {
            // Cây nội dung chép địa chỉ vào từng nút chữ, nên một địa chỉ dài dùng nhiều lần tính đủ.
            bytes += marks.link.as_deref().map_or(0, str::len);
            if !text.is_ascii() && !is_nfc(text) {
                *text = text.nfc().collect();
            }
            text.shrink_to_fit();
            bytes += text.len();
        }
    }
    block.content.shrink_to_fit();
    budget.spend(bytes)?;
    Ok(block)
}
