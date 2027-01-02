//! Các khúc khác nhau giữa hai dãy chữ (P-G36). So phần đầu, phần cuối trước; phần giữa so theo từ để
//! nhiều chỗ sửa trong một lượt lưu không gộp thành một khúc lớn.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    ops::Range,
};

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

/// Các khúc khác nhau theo thứ tự. Hai khúc sát nhau là một từ được sửa và chữ ngoài từ ở cạnh nó.
pub(super) fn hunks(old: &[char], new: &[char]) -> Vec<Hunk> {
    let (prefix, suffix) = same_edges(old, new);
    let old_end = old.len() - suffix;
    let new_end = new.len() - suffix;

    let mut found = Vec::new();
    let mut from = (prefix, prefix);
    let matches = if prefix < old_end && prefix < new_end {
        let before = words(old, prefix..old_end);
        let after = words(new, prefix..new_end);
        same_words(old, &before, new, &after, <[char]>::to_vec)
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

/// Ghi chỗ khác nhau giữa hai từ giống nhau. Từ được sửa đứng thành khúc riêng, tách khỏi dấu câu và chỗ
/// xuống đoạn bên cạnh, để một mép vùng nằm giữa hai từ vẫn nằm giữa hai từ đó.
fn push_gap(
    found: &mut Vec<Hunk>,
    old: &[char],
    new: &[char],
    before: Range<usize>,
    after: Range<usize>,
) {
    let (left, right) = (&old[before.clone()], &new[after.clone()]);
    let without = |(prefix, suffix): (usize, usize)| Hunk {
        old: before.start + prefix..before.end - suffix,
        new: after.start + prefix..after.end - suffix,
    };
    let prefix = common_prefix(left, right);
    let changed = without((prefix, common_suffix(&left[prefix..], &right[prefix..])));
    let whole_words = without(same_edges(left, right));
    if changed.old.is_empty() || changed.new.is_empty() {
        if !changed.old.is_empty() || !changed.new.is_empty() {
            found.push(changed);
        }
        return;
    }
    let is_one_word = |text: &[char]| words(text, 0..text.len()).len() < 2;
    for piece in word_by_word(old, before.clone(), new, after.clone()) {
        // Một từ được sửa thì so tới từng chữ cái; nhiều từ chung một khúc thì từ nào cũng đứng trọn một bên.
        let one_to_one =
            is_one_word(&old[piece.old.clone()]) && is_one_word(&new[piece.new.clone()]);
        let changed = if one_to_one { &changed } else { &whole_words };
        let hunk = Hunk {
            old: clip(&piece.old, &changed.old),
            new: clip(&piece.new, &changed.new),
        };
        if !hunk.old.is_empty() || !hunk.new.is_empty() {
            found.push(hunk);
        }
    }
}

/// Độ dài phần đầu và phần cuối giống nhau, không dừng ở giữa một từ của cả hai bên: hai từ chỉ chung vài
/// chữ cái là hai từ khác nhau (P-G63). Từ trọn của một bên nằm trong từ dài hơn của bên kia là chữ dính vào.
fn same_edges(old: &[char], new: &[char]) -> (usize, usize) {
    let inside_word = |text: &[char], at: usize| {
        at > 0 && at < text.len() && is_word(text[at - 1]) && is_word(text[at])
    };
    let mut prefix = common_prefix(old, new);
    if inside_word(old, prefix) && inside_word(new, prefix) {
        prefix -= old[..prefix]
            .iter()
            .rev()
            .take_while(|&&c| is_word(c))
            .count();
    }
    let mut suffix = common_suffix(&old[prefix..], &new[prefix..]);
    if inside_word(old, old.len() - suffix) && inside_word(new, new.len() - suffix) {
        suffix -= old[old.len() - suffix..]
            .iter()
            .take_while(|&&c| is_word(c))
            .count();
    }
    (prefix, suffix)
}

fn clip(range: &Range<usize>, within: &Range<usize>) -> Range<usize> {
    range.start.clamp(within.start, within.end)..range.end.clamp(within.start, within.end)
}

/// Chia một khúc thay thành các khúc liền nhau, lần lượt là chữ ngoài từ và từ. Từ chỉ khác hoa thường
/// ghép với nhau trước; giữa chúng, hai bên cùng số từ thì ghép theo thứ tự, khác thì chung một khúc.
fn word_by_word(
    old: &[char],
    before: Range<usize>,
    new: &[char],
    after: Range<usize>,
) -> Vec<Hunk> {
    let (a, b) = (words(old, before.clone()), words(new, after.clone()));
    let mut pieces = Vec::new();
    let mut from = (before.start, after.start);
    let mut push = |left: &Range<usize>, right: &Range<usize>| {
        pieces.push(Hunk {
            old: from.0..left.start,
            new: from.1..right.start,
        });
        pieces.push(Hunk {
            old: left.clone(),
            new: right.clone(),
        });
        from = (left.end, right.end);
    };
    let mut next = (0, 0);
    let same = same_words(old, &a, new, &b, |word| {
        word.iter().flat_map(|c| c.to_lowercase()).collect()
    });
    for (i, j) in same.into_iter().chain([(a.len(), b.len())]) {
        let (left, right) = (&a[next.0..i], &b[next.1..j]);
        if left.len() == right.len() {
            for (left, right) in left.iter().zip(right) {
                push(left, right);
            }
        } else if let ([first, ..], [.., last]) = (left, left)
            && let ([to_first, ..], [.., to_last]) = (right, right)
        {
            push(&(first.start..last.end), &(to_first.start..to_last.end));
        }
        if let (Some(left), Some(right)) = (a.get(i), b.get(j)) {
            push(left, right);
        }
        next = (i + 1, j + 1);
    }
    pieces.push(Hunk {
        old: from.0..before.end,
        new: from.1..after.end,
    });
    pieces
}

/// Số chữ thuộc từ, không tính khoảng trắng và dấu câu.
pub(super) fn word_chars(text: &[char]) -> usize {
    text.iter().filter(|&&c| is_word(c)).count()
}

/// Số lần mỗi từ xuất hiện.
pub(super) type WordCounts<'c> = HashMap<&'c [char], usize>;

pub(super) fn word_counts(text: &[char]) -> WordCounts<'_> {
    let mut counts = WordCounts::new();
    for word in words(text, 0..text.len()) {
        *counts.entry(&text[word]).or_default() += 1;
    }
    counts
}

/// Số chữ của các từ trong `text` cũng có ở `other`, mỗi lần xuất hiện tính một lần, không xét thứ tự.
pub(super) fn shared_words(text: &[char], other: &[char]) -> usize {
    shared_with(text, &word_counts(other))
}

/// Như [`shared_words`], khi bên kia đã đếm sẵn.
pub(super) fn shared_with(text: &[char], other: &WordCounts<'_>) -> usize {
    shared_counts(&word_counts(text), other)
}

pub(super) fn shared_counts(text: &WordCounts<'_>, other: &WordCounts<'_>) -> usize {
    text.iter()
        .map(|(word, count)| word.len() * count.min(other.get(word).unwrap_or(&0)))
        .sum()
}

/// Nhiều khúc chữ tra được theo từ, để không phải so từng khúc.
#[derive(Default)]
pub(super) struct WordIndex(HashMap<Vec<char>, Vec<usize>>);

impl WordIndex {
    /// Khúc thứ `index` mang chữ này.
    pub(super) fn add(&mut self, index: usize, text: &[char]) {
        for word in word_set(text) {
            match self.0.get_mut(word) {
                Some(found) => found.push(index),
                None => {
                    self.0.insert(word.to_vec(), vec![index]);
                }
            }
        }
    }

    /// Các khúc có thể thiếu không quá `spare` chữ của `text`, tính theo từ còn nguyên. Các từ hiếm nhất cộng lại
    /// đã quá `spare` chữ thì khúc cần tìm phải có một trong số đó; bên gọi còn phải so lại.
    pub(super) fn missing_at_most(&self, text: &[char], spare: usize) -> BTreeSet<usize> {
        let mut words: Vec<_> = word_counts(text)
            .into_iter()
            .map(|(word, count)| {
                let found = self.0.get(word).map_or(&[][..], Vec::as_slice);
                (found, word.len() * count)
            })
            .collect();
        words.sort_by_key(|(found, _)| found.len());
        let mut seen = 0;
        let mut candidates = BTreeSet::new();
        for (found, chars) in words {
            if seen > spare {
                break;
            }
            seen += chars;
            candidates.extend(found);
        }
        candidates
    }
}

/// Các từ khác nhau trong một khoảng chữ.
pub(super) fn word_set(text: &[char]) -> HashSet<&[char]> {
    words(text, 0..text.len())
        .into_iter()
        .map(|word| &text[word])
        .collect()
}

/// Các từ trong một khoảng chữ, theo vị trí.
pub(super) fn words(text: &[char], within: Range<usize>) -> Vec<Range<usize>> {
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
    key: impl Fn(&[char]) -> Vec<char>,
) -> Vec<(usize, usize)> {
    let mut codes = HashMap::new();
    let mut code = |word: &[char]| {
        let next = codes.len();
        *codes.entry(key(word)).or_insert(next)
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
