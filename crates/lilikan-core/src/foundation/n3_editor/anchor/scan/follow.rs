//! Neo tìm đúng chữ trích đi theo đoạn chứa nó khi đoạn bị tách, nối, hay cắt đi dán chỗ khác (P-G47).
//! Chữ trong neo phải còn nguyên và chỗ mới phải là duy nhất; không đủ căn cứ thì để mất chỗ.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use uuid::Uuid;

use super::{
    AnchorProblem, Outcome, Place, Sources, Text,
    flow::{Alignment, Flat, Marks, Trace},
    hunks::{hunks, word_chars},
};
use crate::{
    common::{breakpoint::breakpoint, error::AppError},
    foundation::n3_editor::anchor::{AnchorBinding, AnchorRange},
};

/// Xét lại kết quả dò trong đoạn cũ của các neo còn chỗ: đoạn có tách, nối thì theo phép so đoạn của
/// `flow`, và cả đoạn dán ở đúng một chỗ khác thì theo sang đó.
pub(super) fn follow_paragraphs(
    sources: &mut Sources<'_>,
    items: &mut [(&AnchorBinding, &mut Outcome)],
) -> Result<(), AppError> {
    let next = sources.next;
    // Lượt gõ thường không thêm bớt đoạn nào: neo đã có chỗ thì không phải xét lại.
    let is_plain_edit = match sources.parent {
        Some(parent) => sources
            .text(parent)?
            .is_some_and(|parent| same_paragraphs(parent, next)),
        None => false,
    };
    let mut groups: BTreeMap<Uuid, Vec<usize>> = BTreeMap::new();
    for (index, (binding, outcome)) in items.iter().enumerate() {
        if is_plain_edit && matches!(outcome, Outcome::Found(_)) {
            continue;
        }
        if let Some(revision_id) = source_of(sources, binding)? {
            groups.entry(revision_id).or_default().push(index);
        }
    }
    let mut next_flat = None;
    for (revision_id, group) in groups {
        let Some(source) = sources.text(revision_id)? else {
            continue;
        };
        if !same_paragraphs(source, next) {
            let old = Flat::new(source);
            let new = next_flat.get_or_insert_with(|| Flat::new(next));
            let mut alignment = Alignment::new(&old, new, Marks::default());
            for &index in &group {
                let (binding, outcome) = &mut items[index];
                trace(&mut alignment, &old, new, binding, outcome)?;
            }
        }
        let mut whole = None;
        for index in group {
            let (binding, outcome) = &mut items[index];
            if matches!(outcome, Outcome::Problem(_)) {
                let whole = whole.get_or_insert_with(|| WholeParagraphs::new(source, next, 1));
                if let Some(place) = whole.place(source, binding) {
                    **outcome = Outcome::Found(place);
                }
            }
        }
    }
    Ok(())
}

/// Chỗ mới của các neo đã mất từ lượt lưu trước, khi lượt này dán lại nguyên đoạn chứa chúng.
pub(super) fn find_pasted(
    sources: &mut Sources<'_>,
    lost: &[&AnchorBinding],
) -> Result<Vec<Option<Place>>, AppError> {
    let mut places: Vec<_> = lost.iter().map(|_| None).collect();
    let next = sources.next;
    let Some(parent) = sources.parent.filter(|_| !lost.is_empty()) else {
        return Ok(places);
    };
    let Some(before) = sources.text(parent)? else {
        return Ok(places);
    };
    let whole = WholeParagraphs::new(before, next, 0);
    for (binding, place) in lost.iter().zip(&mut places) {
        // Chỉ đọc bản cũ của neo khi có đoạn vừa tới mang đúng chữ trích ở đúng vị trí.
        if whole
            .arrived
            .values()
            .any(|text| holds(Some(text), binding))
            && let Some(source) = sources.text(binding.range.revision_id)?
        {
            *place = whole.place(source, binding);
        }
    }
    Ok(places)
}

/// Bản ngay trước lượt lưu đi trước; vừa đổi phiên bản thì lùi về bản neo đang gắn. `None` khi neo
/// không thuộc loại đi theo đoạn: thiếu chữ trích, qua nhiều đoạn, hay chữ đã không còn ở bản cũ.
fn source_of(sources: &mut Sources<'_>, binding: &AnchorBinding) -> Result<Option<Uuid>, AppError> {
    for revision_id in [sources.parent, Some(binding.range.revision_id)]
        .into_iter()
        .flatten()
    {
        if let Some(source) = sources.text(revision_id)?
            && holds(source.paragraph(&binding.range.start.paragraph_id), binding)
        {
            return Ok(Some(revision_id));
        }
    }
    Ok(None)
}

fn holds(paragraph: Option<&str>, binding: &AnchorBinding) -> bool {
    let AnchorRange { start, end, .. } = &binding.range;
    let (Some(paragraph), Some(excerpt)) = (paragraph, binding.boundary_excerpt.as_deref()) else {
        return false;
    };
    !excerpt.is_empty()
        && start.paragraph_id == end.paragraph_id
        && super::scalar_byte(paragraph, start.offset)
            .is_some_and(|at| paragraph[at..].starts_with(excerpt))
}

pub(super) fn same_paragraphs(old: &Text, new: &Text) -> bool {
    old.nodes.len() == new.nodes.len()
        && old
            .nodes
            .iter()
            .zip(&new.nodes)
            .all(|(old, new)| old.0 == new.0)
}

fn trace(
    alignment: &mut Alignment<'_>,
    old: &Flat,
    new: &Flat,
    binding: &AnchorBinding,
    outcome: &mut Outcome,
) -> Result<(), AppError> {
    let AnchorRange { start, end, .. } = &binding.range;
    let (Some(from), Some(to)) = (
        old.position(&start.paragraph_id, start.offset),
        old.position(&end.paragraph_id, end.offset),
    ) else {
        return Ok(());
    };
    let traced = alignment.trace(&(from..to), &mut || {
        breakpoint!("n3.anchor.compare_paragraph");
        Ok::<_, AppError>(())
    })?;
    match traced {
        Trace::SameParagraph => {}
        Trace::At(span) => {
            let place = new
                .boundary(span.start)
                .map(|(id, offset)| (id.to_owned(), offset));
            *outcome = match place {
                Some((paragraph_id, offset)) => Outcome::Found(Place {
                    offsets: (offset, offset + span.len() as i64),
                    score: 0,
                    paragraph_id: (paragraph_id != start.paragraph_id).then_some(paragraph_id),
                }),
                None => Outcome::Problem(AnchorProblem::Lost),
            };
        }
        Trace::Unsure => {
            // Chỗ dò được trong đoạn cũ mà là chữ của chỗ khác vừa dời tới thì không phải chỗ của neo.
            if let Outcome::Found(place) = outcome
                && !new
                    .position(&start.paragraph_id, place.offsets.0)
                    .zip(new.position(&start.paragraph_id, place.offsets.1))
                    .is_some_and(|(start, end)| alignment.is_added(from, &(start..end)))
            {
                *outcome = Outcome::Problem(AnchorProblem::Lost);
            }
        }
    }
    Ok(())
}

/// Các đoạn vừa tới ở bản mới, để tìm đoạn đã cắt đi theo nguyên văn cả đoạn.
struct WholeParagraphs<'a> {
    next: &'a Text,
    /// Theo ID, đoạn mới hoặc đoạn có chữ khác bản trước.
    arrived: BTreeMap<&'a str, &'a str>,
    count_before: HashMap<String, usize>,
    /// Số đoạn có nguyên văn ấy ở bản trước mà vẫn chắc: chính đoạn chứa neo, khi neo còn chỗ.
    own: usize,
    count_after: HashMap<&'a str, usize>,
}

impl<'a> WholeParagraphs<'a> {
    fn new(before: &Text, next: &'a Text, own: usize) -> Self {
        let mut count_before = HashMap::new();
        for (_, range) in &before.nodes {
            *count_before
                .entry(before.text[range.clone()].to_owned())
                .or_default() += 1;
        }
        let mut count_after = HashMap::new();
        let mut seen = BTreeSet::new();
        let mut arrived = BTreeMap::new();
        for (id, range) in &next.nodes {
            let text = &next.text[range.clone()];
            *count_after.entry(text).or_default() += 1;
            // Đoạn trùng ID không gắn được neo.
            if !id.is_empty() && seen.insert(id.as_str()) && before.paragraph(id) != Some(text) {
                arrived.insert(id.as_str(), text);
            }
        }
        Self {
            next,
            arrived,
            count_before,
            own,
            count_after,
        }
    }

    /// Đoạn chứa neo ở `source` nay nằm nguyên văn ở đúng một đoạn vừa tới. Trong bản ngay trước, chỉ
    /// chính đoạn đó được có nguyên văn ấy: đoạn giống hệt vốn có sẵn thì không biết đoạn nào vừa dời.
    fn place(&self, source: &Text, binding: &AnchorBinding) -> Option<Place> {
        let AnchorRange { start, end, .. } = &binding.range;
        let text = source.paragraph(&start.paragraph_id)?;
        if !holds(Some(text), binding)
            || self.count_after.get(text) != Some(&1)
            || self
                .count_before
                .get(text)
                .is_some_and(|&count| count > self.own)
        {
            return None;
        }
        let (&paragraph_id, _) = self.arrived.iter().find(|(_, arrived)| **arrived == text)?;
        let stays = self
            .next
            .paragraph(&start.paragraph_id)
            .is_some_and(|now| keeps_most_words(text, now));
        (!stays).then(|| Place {
            offsets: (start.offset, end.offset),
            score: 0,
            paragraph_id: (paragraph_id != start.paragraph_id).then(|| paragraph_id.to_owned()),
        })
    }
}

/// Đoạn cũ còn từ nửa số chữ trở lên thì nó đang được sửa tại chỗ, đoạn giống hệt là bản chép.
fn keeps_most_words(old: &str, new: &str) -> bool {
    let old: Vec<_> = old.chars().collect();
    let new: Vec<_> = new.chars().collect();
    let removed: usize = hunks(&old, &new)
        .iter()
        .map(|hunk| word_chars(&old[hunk.old.clone()]))
        .sum();
    removed * 2 <= word_chars(&old)
}
