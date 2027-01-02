//! Vùng dời tới chỗ không còn chữ của mình thì không biết chắc, nên chờ gắn lại chứ không im lặng nhận chữ của
//! nơi khác (P-G63, Bất biến 1).

use std::{
    cell::OnceCell,
    collections::{BTreeMap, btree_map::Entry},
    ops::Range,
};

use uuid::Uuid;

use super::{
    Sources,
    flow::{Flat, Side},
    hunks::{WordCounts, WordIndex, shared_with, shared_words, word_chars, word_counts, word_set},
    regain::paragraph_of,
    span::{Flats, Pass, bindings_back, keeps_half},
};
use crate::common::error::AppError;

/// Vì sao chỗ dời tới không phải chỗ của vùng (P-G63, Bất biến 1).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stray {
    /// Chữ của vùng có thể ở chỗ khác: còn tìm theo nguyên văn.
    Elsewhere,
    /// Đoạn của vùng đã trở lại mà còn dưới nửa số chữ: để tác giả gắn lại.
    Refused,
}

/// Xét mọi vùng của một lượt dời. Phần phải đọc cả Chương chỉ dựng một lần, khi có vùng cần tới.
pub(super) struct Strays<'p> {
    pub(super) pass: &'p Pass<'p>,
    /// Các đoạn mới của bản vừa lưu, tìm theo từ.
    new_paragraphs: OnceCell<WordIndex>,
    old_words: OnceCell<WordCounts<'p>>,
    gone_words: OnceCell<WordCounts<'p>>,
    /// Bản cũ có đoạn mà bản ngay trước không có, bản vừa lưu lại có.
    has_returned: BTreeMap<Uuid, bool>,
    held: Option<Held>,
}

/// Chữ mà các vùng đang hoặc từng giữ, kèm vị trí của vùng trong `live`.
#[derive(Default)]
struct Held {
    texts: Vec<(usize, Vec<char>)>,
    by_word: WordIndex,
}

impl<'p> Strays<'p> {
    pub(super) fn new(pass: &'p Pass<'p>) -> Self {
        Self {
            pass,
            new_paragraphs: OnceCell::new(),
            old_words: OnceCell::new(),
            gone_words: OnceCell::new(),
            has_returned: BTreeMap::new(),
            held: None,
        }
    }

    /// Vùng thứ `index` từ `origin` dời tới `place`. Bỏ lại quá nửa chữ của mình ở một lượt lưu có hoàn
    /// tác hay dồn đoạn thì chữ ở chỗ mới là của nơi khác. Còn đứng ở một đoạn của mình, hay viết lại cả
    /// câu tại chỗ mà không đoạn nào về hay mất, thì vùng vẫn ở đó.
    pub(super) fn stray(
        &mut self,
        sources: &mut Sources<'_>,
        flats: &mut Flats,
        index: usize,
        (origin, place): (&Range<usize>, &Range<usize>),
    ) -> Result<Option<Stray>, AppError> {
        let &Pass {
            old, next, live, ..
        } = self.pass;
        let (before, after) = (&old.chars[origin.clone()], &next.chars[place.clone()]);
        let (all, kept) = (word_chars(before), shared_words(before, after));
        if all == 0 || kept * 2 >= all {
            return Ok(None);
        }
        let came = |id: &str| next.index_of(id).is_some() && old.index_of(id).is_none();
        let earlier = bindings_back(sources.tx, live[index].anchor_id, &live[index].binding)?;
        if earlier.iter().skip(1).any(|binding| {
            [Side::Start, Side::End]
                .into_iter()
                .any(|side| came(paragraph_of(binding, side)))
        }) {
            return Ok(Some(Stray::Refused));
        }
        if self.moved_to_new_paragraph(origin, place, all) {
            return Ok(Some(Stray::Elsewhere));
        }
        if kept > 0 {
            return Ok(None);
        }
        for binding in &earlier {
            let revision_id = binding.range.revision_id;
            let has_returned = match self.has_returned.entry(revision_id) {
                Entry::Occupied(known) => *known.get(),
                Entry::Vacant(slot) => {
                    flats.load(sources, revision_id)?;
                    let bound = flats.get(revision_id);
                    *slot.insert(bound.is_some_and(|bound| bound.ids().any(came)))
                }
            };
            if has_returned {
                return Ok(Some(Stray::Elsewhere));
            }
        }
        let written = word_chars(after);
        if written == 0 {
            return Ok(None);
        }
        if shared_with(after, self.gone_words()) * 2 >= written {
            return Ok(Some(Stray::Elsewhere));
        }
        // Cả chữ mới đều là chữ vùng khác từng giữ mà bản ngay trước không có: hoàn tác rồi xóa tiếp trong
        // cùng một lượt lưu.
        if shared_with(after, self.old_words()) > 0 {
            return Ok(None);
        }
        let held = self.held(sources)?;
        Ok(held
            .by_word
            .missing_at_most(after, 0)
            .into_iter()
            .map(|at| &held.texts[at])
            .any(|(other, text)| *other != index && shared_words(after, text) == written)
            .then_some(Stray::Elsewhere))
    }

    /// Có đoạn mới giữ ít nhất nửa số chữ của vùng, và ở chỗ cũ không còn chữ nào của vùng ngoài phần đã sang
    /// đoạn mới đó. Còn thì vùng ở lại với phần còn đứng đó, dù phần đi chỗ khác dài hơn (P-G36, Bất biến 1, 2).
    fn moved_to_new_paragraph(
        &self,
        origin: &Range<usize>,
        place: &Range<usize>,
        all: usize,
    ) -> bool {
        let &Pass { old, next, .. } = self.pass;
        let before = &old.chars[origin.clone()];
        let new_paragraphs = self.new_paragraphs.get_or_init(|| {
            let mut found = WordIndex::default();
            for index in (0..next.len()).filter(|&at| old.index_of(next.id(at)).is_none()) {
                found.add(index, &next.chars[next.paragraph(index)]);
            }
            found
        });
        new_paragraphs
            .missing_at_most(before, all / 2)
            .into_iter()
            .map(|index| &next.chars[next.paragraph(index)])
            .any(|moved| {
                keeps_half(before, moved) && {
                    let (all, moved) = (word_counts(before), word_counts(moved));
                    !still_standing(old, next, origin, place)
                        .any(|word| all.get(word) > moved.get(word))
                }
            })
    }

    fn old_words(&self) -> &WordCounts<'p> {
        self.old_words
            .get_or_init(|| word_counts(&self.pass.old.chars))
    }

    /// Từ của các đoạn mà lượt lưu bỏ đi.
    fn gone_words(&self) -> &WordCounts<'p> {
        let &Pass { old, next, .. } = self.pass;
        self.gone_words.get_or_init(|| {
            let mut counts = WordCounts::new();
            for index in (0..old.len()).filter(|&index| next.index_of(old.id(index)).is_none()) {
                for (word, count) in word_counts(&old.chars[old.paragraph(index)]) {
                    *counts.entry(word).or_default() += count;
                }
            }
            counts
        })
    }

    fn held(&mut self, sources: &Sources<'_>) -> Result<&Held, AppError> {
        if self.held.is_none() {
            let mut held = Held::default();
            for (index, item) in self.pass.live.iter().enumerate() {
                for binding in bindings_back(sources.tx, item.anchor_id, &item.binding)? {
                    if let Some(text) = &binding.boundary_excerpt {
                        let text: Vec<_> = text.chars().collect();
                        held.by_word.add(held.texts.len(), &text);
                        held.texts.push((index, text));
                    }
                }
            }
            self.held = Some(held);
        }
        Ok(self.held.get_or_insert_default())
    }
}

/// Các từ của vùng còn ở đúng đoạn của mình, trong chỗ mới.
fn still_standing<'c>(
    old: &'c Flat,
    next: &'c Flat,
    origin: &'c Range<usize>,
    place: &'c Range<usize>,
) -> impl Iterator<Item = &'c [char]> {
    let within = |paragraph: Range<usize>, span: &Range<usize>| {
        let start = paragraph.start.max(span.start);
        start..paragraph.end.min(span.end).max(start)
    };
    (old.paragraph_at(origin.start)..=old.paragraph_at(origin.end))
        .filter_map(move |index| {
            let to = next.index_of(old.id(index))?;
            let now = word_set(&next.chars[within(next.paragraph(to), place)]);
            let mut kept = word_set(&old.chars[within(old.paragraph(index), origin)]);
            kept.retain(|word| now.contains(word));
            Some(kept)
        })
        .flatten()
}
