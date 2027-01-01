//! Vùng dời tới chỗ không còn chữ của mình thì không biết chắc, nên chờ gắn lại chứ không im lặng nhận chữ của
//! nơi khác (P-G63, Bất biến 1).

use super::{
    Sources,
    flow::Side,
    hunks::{shared_words, word_chars},
    regain::paragraph_of,
    span::{Flats, Item, Pass, bindings_back, keeps_half},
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

/// Vùng bỏ lại quá nửa chữ của mình ở một lượt lưu có hoàn tác hay dồn đoạn thì chữ ở chỗ mới là của nơi
/// khác. Viết lại cả câu tại chỗ, không đoạn nào về hay mất, thì vùng vẫn ở đó.
pub(super) fn stray(
    sources: &mut Sources<'_>,
    flats: &mut Flats,
    pass: &Pass<'_>,
    item: &Item,
    (before, after): (&[char], &[char]),
) -> Result<Option<Stray>, AppError> {
    let (old, next) = (pass.old, pass.next);
    let (all, kept) = (word_chars(before), shared_words(before, after));
    if all == 0 || kept * 2 >= all {
        return Ok(None);
    }
    let came = |id: &str| next.index_of(id).is_some() && old.index_of(id).is_none();
    let earlier = bindings_back(sources.tx, item)?;
    if earlier.iter().skip(1).any(|binding| {
        [Side::Start, Side::End]
            .into_iter()
            .any(|side| came(paragraph_of(binding, side)))
    }) {
        return Ok(Some(Stray::Refused));
    }
    let moved_to_new_paragraph = (0..next.len())
        .filter(|&index| old.index_of(next.id(index)).is_none())
        .any(|index| keeps_half(before, &next.chars[next.paragraph(index)]));
    if moved_to_new_paragraph {
        return Ok(Some(Stray::Elsewhere));
    }
    if kept > 0 {
        return Ok(None);
    }
    for binding in &earlier {
        let revision_id = binding.range.revision_id;
        flats.load(sources, revision_id)?;
        if flats
            .get(revision_id)
            .is_some_and(|bound| bound.ids().any(came))
        {
            return Ok(Some(Stray::Elsewhere));
        }
    }
    let gone: Vec<_> = (0..old.len())
        .filter(|&index| next.index_of(old.id(index)).is_none())
        .flat_map(|index| {
            old.chars[old.paragraph(index)]
                .iter()
                .copied()
                .chain(['\n'])
        })
        .collect();
    let written = word_chars(after);
    if written == 0 {
        return Ok(None);
    }
    if shared_words(after, &gone) * 2 >= written {
        return Ok(Some(Stray::Elsewhere));
    }
    // Cả chữ mới đều là chữ vùng khác từng giữ mà bản ngay trước không có: hoàn tác rồi xóa tiếp trong
    // cùng một lượt lưu.
    if shared_words(after, &old.chars) > 0 {
        return Ok(None);
    }
    for other in pass
        .live
        .iter()
        .filter(|other| other.anchor_id != item.anchor_id)
    {
        for binding in bindings_back(sources.tx, other)? {
            let held: Vec<_> = binding
                .boundary_excerpt
                .iter()
                .flat_map(|text| text.chars())
                .collect();
            if shared_words(after, &held) == written {
                return Ok(Some(Stray::Elsewhere));
            }
        }
    }
    Ok(None)
}
