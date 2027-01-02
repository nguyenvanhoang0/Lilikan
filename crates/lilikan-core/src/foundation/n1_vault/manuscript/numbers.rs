//! Số Chương tác giả đã ghi trong tệp: khoảng số của từng Quyển, chỗ trùng, chỗ nhảy.

use std::collections::BTreeMap;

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
/// phụ lục, Chương bỏ chọn sẵn và số không nguyên như «12a»; «5-6» tính là 5 và 6.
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

// Số của một Chương; «5-6» là Chương gộp. Số không nguyên như «12a» thì không xét.
fn span(number: &SourceNumber) -> Option<(u64, u64)> {
    if let Some(value) = number.value {
        return Some((value, value));
    }
    let (first, last) = number.text.split_once('-')?;
    let (first, last) = (first.parse().ok()?, last.parse().ok()?);
    (first <= last).then_some((first, last))
}

pub(super) fn summarize(chapters: &[SplitChapter]) -> Vec<VolumeNumbers> {
    let mut summary: Vec<VolumeNumbers> = Vec::new();
    // Các khoảng số đã gặp, không chồng nhau: số đầu tới số cuối.
    let mut seen: BTreeMap<u64, u64> = BTreeMap::new();
    let mut previous = 0;
    for (index, chapter) in chapters.iter().enumerate() {
        if chapter.kind != ChapterKind::Main || chapter.unselected {
            continue;
        }
        let Some((first, last)) = chapter.source_number.as_ref().and_then(span) else {
            continue;
        };
        let current = match summary.last_mut() {
            Some(current) if current.volume == chapter.volume => current,
            _ => {
                seen.clear();
                seen.insert(first, last);
                previous = last;
                summary.push(VolumeNumbers {
                    volume: chapter.volume,
                    first,
                    last,
                    repeated: Vec::new(),
                    jumps: Vec::new(),
                });
                continue;
            }
        };
        current.first = current.first.min(first);
        current.last = current.last.max(last);
        let met = seen.range(..=last).next_back().map(|(_, end)| *end);
        if let Some(end) = met.filter(|end| *end >= first) {
            current.repeated.push(index);
            // Số gõ lặp không làm mốc để xét số kế tiếp; phần mới của Chương gộp thì có.
            if end < last {
                seen.insert(end + 1, last);
                previous = last;
            }
            continue;
        }
        seen.insert(first, last);
        if previous.checked_add(1) != Some(first) {
            current.jumps.push(NumberJump {
                chapter: index,
                from: previous,
                to: first,
            });
        }
        previous = last;
    }
    summary
}
