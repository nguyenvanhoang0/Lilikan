//! Đoạn trở lại đúng nguyên văn của một lần gắn trước thì phần của vùng gắn ở đoạn đó về lần gắn ấy
//! (P-G36, Quyết định TL vòng 3). Xét trước chữ mà vùng đang giữ: chữ đó có thể vừa trở lại cho vùng bên cạnh.

use std::{collections::HashMap, ops::Range};

use super::{
    flow::{Flat, Side},
    hunks::word_set,
};
use crate::foundation::n3_editor::anchor::{AnchorBinding, Boundary};

/// Hai bản của lượt lưu, cùng số đoạn có cùng một nguyên văn ở bản mới.
pub(super) struct Verbatim<'a> {
    old: &'a Flat,
    next: &'a Flat,
    same_text: HashMap<&'a [char], usize>,
}

impl<'a> Verbatim<'a> {
    pub(super) fn new(old: &'a Flat, next: &'a Flat) -> Self {
        let mut same_text = HashMap::new();
        for index in 0..next.len() {
            *same_text
                .entry(&next.chars[next.paragraph(index)])
                .or_default() += 1;
        }
        Self {
            old,
            next,
            same_text,
        }
    }

    /// Có mép vừa trở lại không, khi chưa đọc bản mà lần gắn thuộc về.
    pub(super) fn may_return(&self, binding: &AnchorBinding) -> bool {
        [Side::Start, Side::End]
            .into_iter()
            .any(|side| self.arrived(binding, side).is_some())
    }

    /// Chỗ của mép đầu và mép cuối ở bản mới khi đoạn chứa mép đã trở lại như ở `bound`, bản mà lần gắn
    /// thuộc về. Có đoạn khác cùng nguyên văn thì không đủ căn cứ.
    pub(super) fn returned(&self, binding: &AnchorBinding, bound: &Flat) -> [Option<usize>; 2] {
        [Side::Start, Side::End].map(|side| {
            self.arrived(binding, side)?;
            self.standing(binding, bound, side)
        })
    }

    /// Chỗ của một mép khi đoạn chứa nó giống như ở `bound`, không kể nó vừa trở lại hay vẫn nằm yên.
    pub(super) fn standing(
        &self,
        binding: &AnchorBinding,
        bound: &Flat,
        side: Side,
    ) -> Option<usize> {
        let now = place(self.next, binding, side)?;
        let there = place(bound, binding, side)?;
        let paragraph = self.next.paragraph(self.next.paragraph_at(now));
        (outside(bound, there, side) == outside(self.next, now, side)
            && self.same_text.get(&self.next.chars[paragraph]) == Some(&1))
        .then_some(now)
    }

    /// Phần của vùng ở đoạn chứa mép có đúng nguyên văn ở bản mới; ở bản ngay trước thì không, hoặc chữ
    /// sát ngoài mép khác.
    fn arrived(&self, binding: &AnchorBinding, side: Side) -> Option<usize> {
        let now = place(self.next, binding, side)?;
        place(self.old, binding, side)
            .is_none_or(|before| outside(self.old, before, side) != outside(self.next, now, side))
            .then_some(now)
    }

    /// Đổi từ `now` sang `back` không bỏ lại từ nào mà vùng vốn có ở bản trước.
    pub(super) fn keeps_own_words(
        &self,
        origin: &Range<usize>,
        now: &Range<usize>,
        back: &Range<usize>,
    ) -> bool {
        let next = &self.next.chars;
        let left = now.start..now.end.min(back.start).max(now.start);
        let right = now.start.max(back.end).min(now.end)..now.end;
        if left.is_empty() && right.is_empty() {
            return true;
        }
        let dropped = &word_set(&next[left]) | &word_set(&next[right]);
        let kept = word_set(&next[back.clone()]);
        word_set(&self.old.chars[origin.clone()])
            .iter()
            .all(|word| kept.contains(word) || !dropped.contains(word))
    }
}

/// Vị trí của mép trong `flat` khi phần của vùng ở đoạn chứa mép còn đúng nguyên văn và có chữ.
fn place(flat: &Flat, binding: &AnchorBinding, side: Side) -> Option<usize> {
    let range = &binding.range;
    let Boundary {
        paragraph_id,
        offset,
    } = match side {
        Side::Start => &range.start,
        Side::End => &range.end,
    };
    let at = flat.position(paragraph_id, *offset)?;
    let paragraph = flat.paragraph(flat.index_of(paragraph_id)?);
    let excerpt: Vec<_> = binding.boundary_excerpt.as_deref()?.chars().collect();
    let inside = match side {
        Side::Start => at..paragraph.end,
        Side::End => paragraph.start..at,
    };
    let part = if range.start.paragraph_id == range.end.paragraph_id {
        if inside.len() < excerpt.len() {
            return None;
        }
        match side {
            Side::Start => at..at + excerpt.len(),
            Side::End => at - excerpt.len()..at,
        }
    } else {
        inside
    };
    let text = &flat.chars[part];
    let rest = excerpt.len().checked_sub(text.len())?;
    let is_whole = rest == 0;
    let same = match side {
        Side::Start => {
            excerpt.starts_with(text) && (is_whole || excerpt.get(text.len()) == Some(&'\n'))
        }
        Side::End => excerpt.ends_with(text) && (is_whole || excerpt[rest - 1] == '\n'),
    };
    (same && !text.iter().all(|c| c.is_whitespace())).then_some(at)
}

/// Chữ sát ngoài mép trong cùng đoạn; `None` khi mép ở đầu hay cuối đoạn.
fn outside(flat: &Flat, at: usize, side: Side) -> Option<char> {
    let next_to = match side {
        Side::Start => at.checked_sub(1)?,
        Side::End => at,
    };
    flat.chars.get(next_to).copied().filter(|&c| c != '\n')
}
