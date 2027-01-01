//! Số Chương tác giả đã ghi trong tệp: khoảng số của từng Quyển, chỗ trùng, chỗ nhảy.

use std::collections::HashSet;

use super::split::{ChapterKind, SplitChapter};

/// Số đứng ở nhãn Chương trong tệp, ví dụ «12», «12a», «12.5», «5-6».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceNumber {
    /// Số viết bằng chữ hay số La Mã đã đổi ra chữ số.
    pub text: String,
    /// Chỉ có khi `text` là số nguyên.
    pub value: Option<u64>,
}

impl SourceNumber {
    pub(super) fn new(text: String) -> Self {
        Self {
            value: text.parse().ok(),
            text,
        }
    }
}

/// Số gốc của các Chương trong một Quyển, theo thứ tự trong tệp. Không tính ngoại truyện,
/// phụ lục, Chương bỏ chọn sẵn và số không phải số nguyên.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeNumbers {
    /// Vị trí trong [`Split::volumes`](super::Split::volumes); `None` là ngoài Quyển.
    pub volume: Option<usize>,
    /// Số nhỏ nhất và lớn nhất.
    pub first: u64,
    pub last: u64,
    /// Các Chương mang số đã gặp ở một Chương trước.
    pub repeated: Vec<usize>,
    pub jumps: Vec<NumberJump>,
}

/// Chỗ số không nối tiếp số liền trước, ví dụ từ 2 sang 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberJump {
    /// Vị trí trong [`Split::chapters`](super::Split::chapters) của Chương mang số `to`.
    pub chapter: usize,
    pub from: u64,
    pub to: u64,
}

pub(super) fn summarize(chapters: &[SplitChapter]) -> Vec<VolumeNumbers> {
    let mut summary: Vec<VolumeNumbers> = Vec::new();
    let mut seen = HashSet::new();
    let mut previous = 0;
    for (index, chapter) in chapters.iter().enumerate() {
        let Some(number) = &chapter.source_number else {
            continue;
        };
        if chapter.kind != ChapterKind::Main || chapter.unselected {
            continue;
        }
        let Some(value) = number.value else {
            // «Chương 5-6» gộp hai Chương: số kế tiếp là 7.
            if let Some((_, end)) = number.text.split_once('-')
                && let Ok(end) = end.parse()
                && let Some(last) = summary.last_mut()
                && last.volume == chapter.volume
            {
                last.last = last.last.max(end);
                previous = end;
            }
            continue;
        };
        let current = match summary.last_mut() {
            Some(last) if last.volume == chapter.volume => last,
            _ => {
                seen.clear();
                seen.insert(value);
                previous = value;
                summary.push(VolumeNumbers {
                    volume: chapter.volume,
                    first: value,
                    last: value,
                    repeated: Vec::new(),
                    jumps: Vec::new(),
                });
                continue;
            }
        };
        current.first = current.first.min(value);
        current.last = current.last.max(value);
        if !seen.insert(value) {
            // Số gõ lặp không làm mốc để xét số kế tiếp.
            current.repeated.push(index);
            continue;
        }
        if previous.checked_add(1) != Some(value) {
            current.jumps.push(NumberJump {
                chapter: index,
                from: previous,
                to: value,
            });
        }
        previous = value;
    }
    summary
}
