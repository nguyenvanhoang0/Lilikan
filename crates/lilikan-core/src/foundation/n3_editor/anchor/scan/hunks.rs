//! Các khúc khác nhau giữa hai dãy chữ (P-G36). So phần đầu, phần cuối trước; phần giữa so theo từ để
//! nhiều chỗ sửa trong một lượt lưu không gộp thành một khúc lớn.

use std::{collections::HashMap, ops::Range};

use super::edit::{common_prefix, common_suffix, is_word};

/// Khúc cũ được thay bằng khúc mới. Một bên có thể rỗng, không bao giờ rỗng cả hai.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hunk {
    pub(super) old: Range<usize>,
    pub(super) new: Range<usize>,
}

/// Quá số từ thêm và bỏ này thì hai đoạn coi như viết lại, không tìm từ chung nữa.
/// Chặn chi phí so, vốn tăng theo bình phương số từ khác nhau.
const MAX_WORD_EDITS: usize = 512;

/// Các khúc khác nhau theo thứ tự, giữa hai khúc liền nhau có ít nhất một chữ giống.
pub(super) fn hunks(old: &[char], new: &[char]) -> Vec<Hunk> {
    let prefix = common_prefix(old, new);
    let suffix = common_suffix(&old[prefix..], &new[prefix..]);
    let old_end = old.len() - suffix;
    let new_end = new.len() - suffix;

    let mut found = Vec::new();
    let mut from = (prefix, prefix);
    let matches = if prefix < old_end && prefix < new_end {
        let before = words(old, prefix..old_end);
        let after = words(new, prefix..new_end);
        same_words(old, &before, new, &after)
            .into_iter()
            .map(|(i, j)| (before[i].clone(), after[j].clone()))
            .collect()
    } else {
        Vec::new()
    };
    for (before, after) in matches {
        push_gap(
            &mut found,
            old,
            new,
            from.0..before.start,
            from.1..after.start,
        );
        from = (before.end, after.end);
    }
    push_gap(&mut found, old, new, from.0..old_end, from.1..new_end);
    found
}

fn push_gap(
    found: &mut Vec<Hunk>,
    old: &[char],
    new: &[char],
    before: Range<usize>,
    after: Range<usize>,
) {
    let (left, right) = (&old[before.clone()], &new[after.clone()]);
    let prefix = common_prefix(left, right);
    let suffix = common_suffix(&left[prefix..], &right[prefix..]);
    let hunk = Hunk {
        old: before.start + prefix..before.end - suffix,
        new: after.start + prefix..after.end - suffix,
    };
    if !hunk.old.is_empty() || !hunk.new.is_empty() {
        found.push(hunk);
    }
}

/// Số chữ thuộc từ, không tính khoảng trắng và dấu câu.
pub(super) fn word_chars(text: &[char]) -> usize {
    text.iter().filter(|&&c| is_word(c)).count()
}

fn words(text: &[char], within: Range<usize>) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    for at in within {
        if !is_word(text[at]) {
            continue;
        }
        match found.last_mut() {
            Some(word) if word.end == at => word.end = at + 1,
            _ => found.push(at..at + 1),
        }
    }
    found
}

/// Các cặp từ giống nhau của một cách sửa ít bước nhất (Myers). Rỗng khi quá [`MAX_WORD_EDITS`].
fn same_words(
    old: &[char],
    before: &[Range<usize>],
    new: &[char],
    after: &[Range<usize>],
) -> Vec<(usize, usize)> {
    let mut codes = HashMap::new();
    let mut code = |word: &[char]| {
        let next = codes.len();
        *codes.entry(word.to_vec()).or_insert(next)
    };
    let a: Vec<_> = before.iter().map(|word| code(&old[word.clone()])).collect();
    let b: Vec<_> = after.iter().map(|word| code(&new[word.clone()])).collect();

    let limit = (a.len() + b.len()).min(MAX_WORD_EDITS);
    // Đường chéo k = x − y, dời thêm `limit + 1` để chỉ số không âm.
    let center = limit + 1;
    let mut reach = vec![0usize; 2 * limit + 3];
    let mut trace: Vec<Vec<usize>> = Vec::new();
    for steps in 0..=limit {
        trace.push(reach[center - steps..=center + steps].to_vec());
        for diagonal in (center - steps..=center + steps).step_by(2) {
            let mut x = if goes_down(&reach, diagonal, center, steps) {
                reach[diagonal + 1]
            } else {
                reach[diagonal - 1] + 1
            };
            let mut y = x + center - diagonal;
            while x < a.len() && y < b.len() && a[x] == b[y] {
                x += 1;
                y += 1;
            }
            reach[diagonal] = x;
            if x >= a.len() && y >= b.len() {
                return walk_back(&trace, center, (a.len(), b.len()));
            }
        }
    }
    Vec::new()
}

fn goes_down(reach: &[usize], diagonal: usize, center: usize, steps: usize) -> bool {
    diagonal == center - steps
        || (diagonal != center + steps && reach[diagonal - 1] < reach[diagonal + 1])
}

/// Lần ngược từ cuối. `trace[n]` là tầm với trước bước `n`, chỉ giữ các đường chéo mà bước đó đọc.
fn walk_back(trace: &[Vec<usize>], center: usize, end: (usize, usize)) -> Vec<(usize, usize)> {
    let (mut x, mut y) = end;
    let mut pairs = Vec::new();
    for (steps, reach) in trace.iter().enumerate().rev() {
        let (from_x, from_y) = if steps == 0 {
            (0, 0)
        } else {
            let diagonal = center + x - y;
            let local = diagonal + steps - center;
            if goes_down(reach, local, steps, steps) {
                (reach[local + 1], reach[local + 1] + center - diagonal - 1)
            } else {
                (reach[local - 1], reach[local - 1] + center + 1 - diagonal)
            }
        };
        while x > from_x && y > from_y {
            x -= 1;
            y -= 1;
            pairs.push((x, y));
        }
        (x, y) = (from_x, from_y);
    }
    pairs.reverse();
    pairs
}

#[cfg(test)]
mod tests;
