//! Vị trí khớp FTS5 trên khóa v1, đổi về biên UTF-16 của đoạn gốc.

use std::ops::Range;

use rusqlite::{Statement, params};
use unicode_segmentation::UnicodeSegmentation;

use crate::common::error::AppError;

use super::analyzer::{fold_accents, keep_accents};

/// Tìm vùng đầu tiên do FTS5 đánh dấu. Khóa đã cũ trả None, vị trí sai trả `db.integrity`.
pub(super) fn match_range(
    highlight: &mut Statement<'_>,
    pattern: &str,
    row_id: i64,
    key: &str,
    source: &str,
    folded: bool,
) -> Result<Option<Range<usize>>, AppError> {
    let analyze = if folded { fold_accents } else { keep_accents };
    if analyze(source) != key {
        // Tiêu đề hiện hành có thể đã đổi trong khi FTS còn giữ dòng cũ.
        return Ok(None);
    }

    // Dấu mở và đóng dùng chung một chuỗi không thể có trong khóa, kể cả với tiêu đề
    // chứa ký tự điều khiển. U+0001 chỉ đứng đầu để hai dấu không chồng nhau.
    let tails = key.split('\u{1}').skip(1);
    let longest = tails
        .map(|tail| tail.len() - tail.trim_start_matches('\u{2}').len())
        .max()
        .unwrap_or_default();
    let marker = format!("\u{1}{}", "\u{2}".repeat(longest + 1));
    let marked: String =
        highlight.query_row(params![pattern, row_id, folded, marker], |row| row.get(0))?;
    let Some((prefix, matched)) = marked.split_once(&marker).and_then(|(prefix, rest)| {
        rest.split_once(&marker)
            .map(|(matched, _)| (prefix, matched))
    }) else {
        return Err(AppError::new("db.integrity").with_detail("Missing FTS match offsets"));
    };
    let bytes = prefix.len()..prefix.len() + matched.len();
    let range = source_range(source, bytes, analyze)
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid FTS match offsets"))?;
    Ok(Some(range))
}

fn source_range(
    source: &str,
    bytes: Range<usize>,
    analyze: fn(&str) -> String,
) -> Option<Range<usize>> {
    let mut byte_start = 0;
    let mut utf16_start = 0;
    let mut range: Option<Range<usize>> = None;
    // Dùng biên cụm gốc để biên khớp luôn bao trọn dấu kết hợp và cụm emoji.
    for grapheme in source.graphemes(true) {
        let byte_end = byte_start + analyze(grapheme).len();
        let utf16_end = utf16_start + grapheme.encode_utf16().count();
        if byte_start < byte_end && byte_start < bytes.end && bytes.start < byte_end {
            range.get_or_insert(utf16_start..utf16_end).end = utf16_end;
        }
        if byte_end >= bytes.end {
            return range;
        }
        byte_start = byte_end;
        utf16_start = utf16_end;
    }
    None
}
