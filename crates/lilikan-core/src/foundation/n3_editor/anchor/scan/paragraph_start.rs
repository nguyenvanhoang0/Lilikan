//! Neo rỗng ở đầu đoạn, chỉ cả đoạn chứ không chỉ chữ nào (P-G01). Sửa chữ trong đoạn không chạm tới nó;
//! đoạn bị tách hay nối thì nó theo chữ đầu đoạn, theo cùng phép so đoạn với vùng hai đầu (P-G36).

use std::collections::BTreeMap;

use uuid::Uuid;

use super::{
    Outcome, Place, Sources,
    flow::{Alignment, Flat, Marks},
    follow::same_paragraphs,
};
use crate::{
    common::{breakpoint::breakpoint, error::AppError},
    foundation::n3_editor::anchor::{AnchorBinding, read_binding},
};

pub(super) fn is_paragraph_start(binding: &AnchorBinding) -> bool {
    let range = &binding.range;
    binding.boundary_excerpt.as_deref() == Some("")
        && range.start == range.end
        && range.start.offset == 0
}

/// Đoạn của neo đã mất có lại trong bản vừa lưu mà bản ngay trước không có.
pub(super) fn returns(sources: &mut Sources<'_>, lost: &AnchorBinding) -> Result<bool, AppError> {
    let id = lost.range.start.paragraph_id.as_str();
    let Some(parent) = sources.parent else {
        return Ok(false);
    };
    if sources.next.paragraph(id).is_none() {
        return Ok(false);
    }
    Ok(sources
        .text(parent)?
        .is_some_and(|before| before.paragraph(id).is_none()))
}

/// Xét lại chỗ của các neo đầu đoạn khi lượt lưu có thêm hay bớt đoạn.
pub(super) fn follow_starts(
    sources: &mut Sources<'_>,
    items: &mut [(Uuid, &AnchorBinding, &mut Outcome)],
) -> Result<(), AppError> {
    let next = sources.next;
    let mut groups: BTreeMap<Uuid, Vec<usize>> = BTreeMap::new();
    for (index, (_, binding, _)) in items.iter().enumerate() {
        // Bản ngay trước lượt lưu đi trước; vừa đổi phiên bản thì lùi về bản neo đang gắn.
        for revision_id in [sources.parent, Some(binding.range.revision_id)]
            .into_iter()
            .flatten()
        {
            let has_paragraph = sources.text(revision_id)?.is_some_and(|source| {
                source
                    .paragraph(&binding.range.start.paragraph_id)
                    .is_some()
            });
            if has_paragraph {
                groups.entry(revision_id).or_default().push(index);
                break;
            }
        }
    }
    let mut next_flat = None;
    for (revision_id, group) in groups {
        let tx = sources.tx;
        let Some(source) = sources.text(revision_id)? else {
            continue;
        };
        if same_paragraphs(source, next) {
            continue;
        }
        let old = Flat::new(source);
        let new = next_flat.get_or_insert_with(|| Flat::new(next));
        let has_arrived = new.ids().any(|id| old.index_of(id).is_none());
        let mut alignment = Alignment::new(&old, new, Marks::default());
        for index in group {
            let (anchor_id, binding, outcome) = &mut items[index];
            let id = binding.range.start.paragraph_id.as_str();
            let Some(at) = old.index_of(id) else {
                continue;
            };
            let followed = alignment.follow(&old.paragraph(at), &mut || {
                breakpoint!("n3.anchor.compare_paragraph");
                Ok::<_, AppError>(())
            })?;
            let mut to = followed
                .and_then(|(span, _)| new.boundary(span.start))
                .map(|(id, _)| id.to_owned());
            // Vừa nối đoạn rồi tách lại đúng đoạn cũ, như khi Hoàn tác: neo về đoạn nó đứng trước đó.
            if has_arrived
                && let Some(before) = read_binding(tx, *anchor_id, binding.binding_no - 1)?
                && is_paragraph_start(&before)
                && old.index_of(&before.range.start.paragraph_id).is_none()
                && let Some(back) = new.index_of(&before.range.start.paragraph_id)
                && alignment.splits_into(at, back)
            {
                to = Some(before.range.start.paragraph_id);
            }
            if let Some(to) = to {
                **outcome = Outcome::Found(Place {
                    offsets: (0, 0),
                    score: 0,
                    paragraph_id: (to != id).then_some(to),
                });
            }
        }
    }
    Ok(())
}
