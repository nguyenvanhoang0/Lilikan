//! Tệp dùng ngoặc kép thẳng hay cong, để đề sẵn kiểu ngoặc của Truyện mới.

use super::model::{Block, Inline, Manuscript};

/// Cùng hai kiểu với thiết lập `ed.quote_style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteStyle {
    Curly,
    Straight,
}

/// Kiểu ngoặc kép có nhiều hơn, tính chung cho mọi tệp của lượt. `None` khi không có ngoặc kép nào,
/// hoặc hai kiểu bằng nhau. Chỉ xét ngoặc kép: ngoặc đơn còn là dấu nháy trong tiếng.
pub fn main_quote_style(files: &[Manuscript]) -> Option<QuoteStyle> {
    let (mut curly, mut straight) = (0_u64, 0_u64);
    for character in files.iter().flat_map(blocks).flat_map(characters) {
        match character {
            '"' => straight += 1,
            '“' | '”' | '„' | '‟' => curly += 1,
            _ => {}
        }
    }
    match curly.cmp(&straight) {
        std::cmp::Ordering::Greater => Some(QuoteStyle::Curly),
        std::cmp::Ordering::Less => Some(QuoteStyle::Straight),
        std::cmp::Ordering::Equal => None,
    }
}

fn blocks(file: &Manuscript) -> impl Iterator<Item = &Block> {
    file.blocks.iter().chain(file.notes.iter().flatten())
}

fn characters(block: &Block) -> impl Iterator<Item = char> + '_ {
    block
        .content
        .iter()
        .filter_map(|inline| match inline {
            Inline::Text { text, .. } => Some(text.as_str()),
            Inline::Break | Inline::Note(_) => None,
        })
        .flat_map(str::chars)
}
