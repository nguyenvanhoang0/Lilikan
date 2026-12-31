//! Vùng đã sửa của một đoạn giữa hai bản, và cách chọn chỗ cho chữ trích có thể lặp trong đoạn đó (P-A79).
//! Mọi vị trí đếm theo Unicode scalar như biên neo của N3; chữ so nguyên dạng, không chuẩn hóa.

use std::ops::Range;

use unicode_normalization::char::is_combining_mark;

use super::AnchorProblem;

/// Chỗ được chọn trong bản mới. Điểm là số chữ hai bên giống bản cũ, tính liền từ neo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    pub(super) start: usize,
    pub(super) score: usize,
}

/// Một đoạn trước và sau lượt lưu. Phần đầu và phần cuối giống nhau tính riêng, dài nhất có thể,
/// nên chồng lên nhau khi lượt lưu thêm hay xóa một khúc lặp chữ.
pub(super) struct ParagraphEdit {
    before: Vec<char>,
    after: Vec<char>,
    prefix: usize,
    suffix: usize,
}

impl ParagraphEdit {
    pub(super) fn new(before: &str, after: &str) -> Self {
        let before: Vec<_> = before.chars().collect();
        let after: Vec<_> = after.chars().collect();
        Self {
            prefix: common_prefix(&before, &after),
            suffix: common_suffix(&before, &after),
            before,
            after,
        }
    }

    /// Bản cũ có đúng chữ trích tại vị trí của neo hay không.
    pub(super) fn holds(&self, start: usize, excerpt: &[char]) -> bool {
        self.before
            .get(start..)
            .is_some_and(|rest| rest.starts_with(excerpt))
    }

    /// Lượt lưu này đưa chữ trích về đúng vị trí `start` hay không (P-G03). Chữ nằm trọn trong phần
    /// cuối giữ nguyên là chữ cũ bị dời tới, không phải chữ trở về.
    pub(super) fn brings_back(&self, start: usize, excerpt: &[char]) -> bool {
        !self.holds(start, excerpt)
            && start + self.suffix < self.after.len()
            && self
                .after
                .get(start..)
                .is_some_and(|rest| rest.starts_with(excerpt))
    }

    /// Chọn chỗ trong bản mới cho neo đang ở `old` của bản cũ. Bên gọi đã kiểm `holds`.
    pub(super) fn place(&self, old: usize, excerpt: &[char]) -> Result<Spot, AnchorProblem> {
        let len = excerpt.len();
        let kept = (old + len <= self.prefix).then(|| self.spot(old, old, len));
        let shifted = (old + self.suffix >= self.before.len())
            .then(|| self.spot(old, old + self.after.len() - self.before.len(), len));
        let spot = match (kept, shifted) {
            (Some(kept), Some(shifted)) if shifted.score > kept.score => shifted,
            (Some(kept), _) => return Ok(kept),
            (None, Some(shifted)) => shifted,
            (None, None) => return self.place_inside(old, excerpt),
        };
        // Khúc chép y nguyên có bối cảnh giống như chỗ dời tới, không đủ căn cứ chọn bên nào.
        if spot.start != old
            && occurrences(&self.after, 0..self.after.len(), excerpt)
                .any(|at| at != spot.start && self.reaches(old, at, len, spot.score))
        {
            return Err(AnchorProblem::Ambiguous);
        }
        Ok(spot)
    }

    /// Neo chạm vùng đã sửa chỉ được nhận chữ nằm trong vùng đó: chữ ở ngoài thuộc chỗ khác từ trước.
    fn place_inside(&self, old: usize, excerpt: &[char]) -> Result<Spot, AnchorProblem> {
        let len = excerpt.len();
        if let Some(only) = single(&self.after, excerpt)
            && single(&self.before, excerpt).is_some()
        {
            return Ok(self.spot(old, only, len));
        }
        let edited = self.prefix..self.after.len() - self.suffix;
        let mut best: Vec<Spot> = Vec::new();
        for at in occurrences(&self.after, edited, excerpt) {
            let spot = self.spot(old, at, len);
            let leader = best.first().map_or(0, |leader| leader.score);
            if spot.score > leader {
                best.clear();
            }
            if spot.score >= leader {
                best.push(spot);
            }
        }
        if let Some(kept) = best.iter().find(|spot| spot.start == old) {
            return Ok(*kept);
        }
        match best[..] {
            [] => Err(AnchorProblem::Lost),
            [spot] if self.keeps_adjacent_word(old, spot.start, len) => Ok(spot),
            _ => Err(AnchorProblem::Ambiguous),
        }
    }

    fn spot(&self, old: usize, at: usize, len: usize) -> Spot {
        let score = common_suffix(&self.before[..old], &self.after[..at])
            + common_prefix(&self.before[old + len..], &self.after[at + len..]);
        Spot { start: at, score }
    }

    /// Chỗ `at` có điểm từ `goal` trở lên. Dừng sớm để đoạn lặp đều không phải so hết chữ ở mọi chỗ.
    fn reaches(&self, old: usize, at: usize, len: usize, goal: usize) -> bool {
        let left_room = old.min(at);
        let (before, after) = (&self.before[old + len..], &self.after[at + len..]);
        if left_room + before.len().min(after.len()) < goal {
            return false;
        }
        let right = common_prefix(before, after);
        left_room + right >= goal
            && right + common_suffix(&self.before[..old], &self.after[..at]) >= goal
    }

    fn keeps_adjacent_word(&self, old: usize, at: usize, len: usize) -> bool {
        let reversed = |text: &[char]| text.iter().rev().copied().collect::<Vec<_>>();
        same_first_word(&reversed(&self.before[..old]), &reversed(&self.after[..at]))
            || same_first_word(&self.before[old + len..], &self.after[at + len..])
    }
}

/// Từ đầu tiên của hai dãy, cùng khoảng trắng và dấu câu đứng trước nó, giống nhau trọn vẹn.
fn same_first_word(old: &[char], new: &[char]) -> bool {
    let Some(start) = old.iter().position(|&c| is_word(c)) else {
        return false;
    };
    let end = old[start..]
        .iter()
        .position(|&c| !is_word(c))
        .map_or(old.len(), |length| start + length);
    new.starts_with(&old[..end]) && !new.get(end).copied().is_some_and(is_word)
}

/// Dấu rời của NFD thuộc về từ, nếu không một chữ tiếng Việt bị cắt giữa chừng.
pub(super) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || is_combining_mark(c)
}

/// Mọi chỗ khớp nằm trọn trong khoảng, kể cả các chỗ chồng nhau. Khoảng ngược coi như rỗng.
fn occurrences<'a>(
    text: &'a [char],
    within: Range<usize>,
    excerpt: &'a [char],
) -> impl Iterator<Item = usize> + 'a {
    let offset = within.start;
    text.get(within)
        .unwrap_or_default()
        .windows(excerpt.len().max(1))
        .enumerate()
        .filter(move |(_, window)| *window == excerpt)
        .map(move |(index, _)| offset + index)
}

fn single(text: &[char], excerpt: &[char]) -> Option<usize> {
    let mut found = occurrences(text, 0..text.len(), excerpt);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// So theo khối trước để đoạn dài giống nhau không phải so từng chữ.
const CHUNK: usize = 32;

pub(super) fn common_prefix(a: &[char], b: &[char]) -> usize {
    let chunks = a
        .as_chunks::<CHUNK>()
        .0
        .iter()
        .zip(b.as_chunks::<CHUNK>().0)
        .take_while(|(a, b)| a == b)
        .count();
    let from = chunks * CHUNK;
    from + a[from..]
        .iter()
        .zip(&b[from..])
        .take_while(|(a, b)| a == b)
        .count()
}

pub(super) fn common_suffix(a: &[char], b: &[char]) -> usize {
    let chunks = a
        .as_rchunks::<CHUNK>()
        .1
        .iter()
        .rev()
        .zip(b.as_rchunks::<CHUNK>().1.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let from = chunks * CHUNK;
    from + a[..a.len() - from]
        .iter()
        .rev()
        .zip(b[..b.len() - from].iter().rev())
        .take_while(|(a, b)| a == b)
        .count()
}

#[cfg(test)]
mod tests;
