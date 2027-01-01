//! Chữ đã sửa của một lần gắn trước về lại đúng đoạn (P-G63): đoạn cùng ID và còn ít nhất nửa số chữ là đủ căn cứ.

use std::{cell::RefCell, collections::HashMap};

use super::{
    flow::{Flat, Side},
    hunks::{word_chars, words},
};
use crate::foundation::n3_editor::anchor::AnchorBinding;

/// Phần chữ của vùng nằm ở đoạn chứa một mép.
fn part_at(binding: &AnchorBinding, side: Side) -> Option<&str> {
    let excerpt = binding.boundary_excerpt.as_deref()?;
    Some(match side {
        _ if binding.range.start.paragraph_id == binding.range.end.paragraph_id => excerpt,
        Side::Start => excerpt.split_once('\n')?.0,
        Side::End => excerpt.rsplit_once('\n')?.1,
    })
}

pub(super) fn paragraph_of(binding: &AnchorBinding, side: Side) -> &str {
    match side {
        Side::Start => &binding.range.start.paragraph_id,
        Side::End => &binding.range.end.paragraph_id,
    }
}

/// Số lần mỗi từ xuất hiện trong một đoạn.
type WordCounts<'f> = HashMap<&'f [char], usize>;

/// Từ của các đoạn ở một bản, mỗi đoạn chỉ đếm một lần vì nhiều vùng có thể chung đoạn.
struct Paragraphs<'f> {
    flat: &'f Flat,
    counts: RefCell<HashMap<usize, WordCounts<'f>>>,
}

impl<'f> Paragraphs<'f> {
    fn new(flat: &'f Flat) -> Self {
        Self {
            flat,
            counts: RefCell::default(),
        }
    }

    /// Số chữ của các từ trong `part` cũng có ở đoạn `id`, mỗi lần xuất hiện tính một lần.
    fn kept(&self, id: &str, part: &WordCounts<'_>) -> usize {
        let Some(index) = self.flat.index_of(id) else {
            return 0;
        };
        let mut counts = self.counts.borrow_mut();
        let here = counts.entry(index).or_insert_with(|| {
            let chars = &self.flat.chars;
            let mut counts = WordCounts::new();
            for word in words(chars, self.flat.paragraph(index)) {
                *counts.entry(&chars[word]).or_default() += 1;
            }
            counts
        });
        part.iter()
            .map(|(word, count)| word.len() * count.min(here.get(word).unwrap_or(&0)))
            .sum()
    }
}

pub(super) struct Regains<'f> {
    old: Paragraphs<'f>,
    next: Paragraphs<'f>,
}

impl<'f> Regains<'f> {
    pub(super) fn new(old: &'f Flat, next: &'f Flat) -> Self {
        Self {
            old: Paragraphs::new(old),
            next: Paragraphs::new(next),
        }
    }

    /// Lượt lưu này trả chữ của một lần gắn trước về đúng đoạn chứa mép, tới ít nhất nửa số chữ.
    pub(super) fn half(&self, binding: &AnchorBinding, side: Side) -> bool {
        let Some(part) = part_at(binding, side) else {
            return false;
        };
        let part: Vec<_> = part.chars().collect();
        let mut counts = WordCounts::new();
        for word in words(&part, 0..part.len()) {
            *counts.entry(&part[word]).or_default() += 1;
        }
        let id = paragraph_of(binding, side);
        let (all, now) = (word_chars(&part), self.next.kept(id, &counts));
        all > 0 && now * 2 >= all && now > self.old.kept(id, &counts)
    }

    pub(super) fn either_edge(&self, binding: &AnchorBinding) -> bool {
        let one_paragraph = binding.range.start.paragraph_id == binding.range.end.paragraph_id;
        self.half(binding, Side::Start) || (!one_paragraph && self.half(binding, Side::End))
    }
}
