//! Đọc văn bản thuần: nhận bảng mã theo BOM, tự nhận cách chia đoạn.

use std::io::Read;

use super::{
    label::{is_east_asian, is_scene_break},
    legacy::{has_legacy_bytes, has_legacy_text, legacy_error},
    limits::{Budget, Limits},
    model::{Block, BlockKind, Manuscript, ManuscriptFormat, Marks, Report, finish, push_text},
    read_failure, rejected,
};
use crate::{common::error::AppError, foundation::n1_vault::import::limits::limit_error};

/// Bề ngang của tệp ngắt dòng cứng. Dòng thơ, câu thoại ngắn hơn khoảng này; đoạn viết liền
/// một dòng thì dài hơn nhiều.
const MIN_WRAP: usize = 40;
const MAX_WRAP: usize = 120;

/// Một dòng dài quá bề ngang (tác giả gõ thêm vào) phải có từng này cặp dòng đầy đi kèm.
const FULL_PER_LONG: usize = 4;

/// Đọc cả tệp thành chữ, xuống dòng về `\n`. Dùng chung cho `.txt` và `.md`.
pub(super) fn read_text(
    reader: impl Read,
    magic: &[u8],
    limits: Limits,
) -> Result<String, AppError> {
    // Tệp loại khác đổi đuôi: ZIP, OLE, PDF, RTF.
    if [
        b"PK\x03\x04".as_slice(),
        b"\xD0\xCF\x11\xE0",
        b"%PDF-",
        b"{\\rtf",
    ]
    .iter()
    .any(|other| magic.starts_with(other))
    {
        return Err(rejected(
            "wrong_format",
            "File content does not match its extension",
        ));
    }
    let mut bytes = Vec::new();
    reader
        .take(limits.bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(read_failure)?;
    if bytes.len() as u64 > limits.bytes {
        return Err(limit_error("text"));
    }
    let text = decode(bytes)?;
    if text.contains('\0') {
        return Err(rejected("wrong_format", "Binary content in a text file"));
    }
    if has_legacy_text(&text) {
        return Err(legacy_error());
    }
    Ok(if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text
    })
}

fn decode(mut bytes: Vec<u8>) -> Result<String, AppError> {
    let wide: Option<fn([u8; 2]) -> u16> = match bytes.as_slice() {
        [0xFF, 0xFE, ..] => Some(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => Some(u16::from_be_bytes),
        _ => None,
    };
    if let Some(unit) = wide {
        let (pairs, rest) = bytes[2..].as_chunks::<2>();
        if !rest.is_empty() {
            return Err(rejected("wrong_format", "Truncated UTF-16 text"));
        }
        return char::decode_utf16(pairs.iter().map(|pair| unit(*pair)))
            .collect::<Result<_, _>>()
            .map_err(|error| rejected("wrong_format", error));
    }
    if bytes.starts_with(b"\xEF\xBB\xBF") {
        bytes.drain(..3);
    }
    String::from_utf8(bytes).map_err(|error| {
        if has_legacy_bytes(error.as_bytes()) {
            legacy_error()
        } else {
            rejected("wrong_format", "Text is neither UTF-8 nor UTF-16")
        }
    })
}

pub(super) fn read(text: &str, stem: &str, limits: Limits) -> Result<Manuscript, AppError> {
    let mut budget = Budget::new(limits);
    let mut blocks = Vec::new();
    for (index, page) in text.split('\u{c}').enumerate() {
        if index > 0 {
            blocks.push(finish(Block::bare(BlockKind::PageBreak), &mut budget)?);
        }
        read_page(page, &mut blocks, &mut budget)?;
    }
    Ok(Manuscript {
        stem: stem.to_owned(),
        format: ManuscriptFormat::Text,
        report: Report::default(),
        blocks,
        notes: Vec::new(),
    })
}

fn read_page(page: &str, blocks: &mut Vec<Block>, budget: &mut Budget) -> Result<(), AppError> {
    let layout = Layout::of(page);
    let mut paragraph = String::new();
    let mut previous: Option<&str> = None;
    let mut blank = false;
    for line in page.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush(&mut paragraph, blocks, budget)?;
            blank = previous.take().is_some() || blank;
            continue;
        }
        // Mỗi dòng một đoạn thì dòng trống là khoảng nghỉ tác giả để, giữ lại một đoạn rỗng.
        if std::mem::take(&mut blank) && layout == Layout::Lines {
            blocks.push(finish(Block::bare(BlockKind::Paragraph), budget)?);
        }
        let joined = match (layout, previous) {
            (Layout::Wrapped { width }, Some(last)) => {
                !is_indented(line) && !is_scene_break(trimmed) && is_full(last, trimmed, width)
            }
            _ => false,
        };
        if joined {
            append_line(&mut paragraph, trimmed);
        } else {
            flush(&mut paragraph, blocks, budget)?;
            paragraph.push_str(trimmed);
        }
        previous = Some(line.trim_end());
    }
    flush(&mut paragraph, blocks, budget)
}

/// Nối dòng kế vào đoạn; chữ Hán, Kana không có khoảng trắng giữa hai dòng.
pub(super) fn append_line(paragraph: &mut String, line: &str) {
    let tight = paragraph.chars().next_back().is_some_and(joins_tightly)
        && line.chars().next().is_some_and(joins_tightly);
    if !tight && !paragraph.is_empty() {
        paragraph.push(' ');
    }
    paragraph.push_str(line);
}

fn joins_tightly(character: char) -> bool {
    let hangul = matches!(character, '\u{ac00}'..='\u{d7af}');
    (is_east_asian(character) && !hangul)
        || matches!(character, '\u{3000}'..='\u{303f}' | '\u{ff00}'..='\u{ffef}')
}

fn flush(
    paragraph: &mut String,
    blocks: &mut Vec<Block>,
    budget: &mut Budget,
) -> Result<(), AppError> {
    if paragraph.is_empty() {
        return Ok(());
    }
    let mut block = Block::bare(BlockKind::Paragraph);
    if is_scene_break(paragraph) {
        block = Block::scene_break(paragraph);
    } else {
        push_text(&mut block.content, paragraph, Marks::default());
    }
    paragraph.clear();
    blocks.push(finish(block, budget)?);
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    /// Đoạn cách nhau một dòng trống.
    Spaced,
    /// Mỗi dòng một đoạn.
    Lines,
    /// Đoạn bị ngắt dòng cứng ở `width` cột.
    Wrapped { width: usize },
}

impl Layout {
    fn of(page: &str) -> Self {
        let mut widths = Widths::default();
        // Cặp dòng liền nhau trong một đoạn: không cách dòng trống, dòng dưới không thụt vào.
        let mut pairs = 0;
        let (mut groups, mut long_groups) = (0, 0);
        let mut previous: Option<&str> = None;
        let mut group = 0;
        for line in page.lines().map(str::trim_end).chain([""]) {
            if line.trim().is_empty() {
                groups += usize::from(group > 0);
                long_groups += usize::from(group > 1);
                (previous, group) = (None, 0);
                continue;
            }
            widths.add_line(line);
            if let Some(last) = previous
                && !is_indented(line)
            {
                pairs += 1;
                widths.add_pair(last, line);
            }
            (previous, group) = (Some(line), group + 1);
        }
        if let Some(width) = widths.agreed(pairs) {
            Self::Wrapped { width }
        } else if long_groups * 2 > groups {
            Self::Lines
        } else {
            Self::Spaced
        }
    }
}

/// Bằng chứng về bề ngang, tính cho từng bề ngang có thể có. Trình ngắt dòng để lại dấu ở mỗi
/// cặp dòng: dòng trên vừa bề ngang, nhưng thêm tiếng đầu của dòng dưới thì quá. Bề ngang thật
/// là chỗ nhiều cặp cùng nói tới nhất, nên một dòng tác giả gõ dài ra không đổi được nó.
struct Widths {
    /// Số cặp dòng đầy ở bề ngang này.
    full: [usize; MAX_WRAP + 1],
    /// Trong đó, số cặp mà dòng trên dở câu.
    open: [usize; MAX_WRAP + 1],
    /// Số dòng dài hơn bề ngang này.
    long: [usize; MAX_WRAP + 1],
}

impl Default for Widths {
    fn default() -> Self {
        Self {
            full: [0; MAX_WRAP + 1],
            open: [0; MAX_WRAP + 1],
            long: [0; MAX_WRAP + 1],
        }
    }
}

impl Widths {
    fn add_line(&mut self, line: &str) {
        // Địa chỉ mạng, dãy gạch dài không có chỗ ngắt nên dài mấy cũng không nói gì.
        if line.contains(' ') || line.chars().any(is_east_asian) {
            let length = columns(line.trim_start()).min(MAX_WRAP + 1);
            self.long[..length].iter_mut().for_each(|count| *count += 1);
        }
    }

    fn add_pair(&mut self, line: &str, next: &str) {
        // Có trình ngắt dòng tính phần thụt đầu dòng vào bề ngang, có trình không: nhận cả hai.
        let start = columns(line.trim_start());
        let end = (columns(line) + first_word(next)).min(MAX_WRAP + 1);
        let open = usize::from(!ends_sentence(line));
        for width in start..end {
            self.full[width] += 1;
            self.open[width] += open;
        }
    }

    /// Bề ngang được đủ cặp dòng ủng hộ; `None` khi tệp không bị ngắt cứng.
    fn agreed(&self, pairs: usize) -> Option<usize> {
        let width = (MIN_WRAP..=MAX_WRAP).max_by_key(|width| {
            self.full[*width] as i64 - (FULL_PER_LONG * self.long[*width]) as i64
        })?;
        let (full, open) = (self.full[width], self.open[width]);
        // Đoạn viết một dòng thì dòng nào cũng hết câu; dòng bị ngắt cứng phần lớn dở câu.
        (full * 2 > pairs && open * 2 > full && full > FULL_PER_LONG * self.long[width])
            .then_some(width)
    }
}

fn is_indented(line: &str) -> bool {
    line.starts_with([' ', '\t', '\u{3000}'])
}

fn is_full(line: &str, next: &str, width: usize) -> bool {
    columns(line) + first_word(next) > width
}

// Số cột mà tiếng đầu của dòng dưới cần thêm ở cuối dòng trên.
fn first_word(next: &str) -> usize {
    match next.chars().next() {
        Some(character) if joins_tightly(character) => columns(&next[..character.len_utf8()]),
        _ => 1 + next.split_whitespace().next().map_or(0, columns),
    }
}

fn ends_sentence(line: &str) -> bool {
    line.ends_with([
        '.', '!', '?', '…', ':', ';', '"', '”', '»', '’', '。', '！', '？', '」', '』',
    ])
}

fn columns(line: &str) -> usize {
    line.chars()
        .map(|character| if joins_tightly(character) { 2 } else { 1 })
        .sum()
}
