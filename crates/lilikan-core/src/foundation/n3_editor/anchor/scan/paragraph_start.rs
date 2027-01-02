//! Neo rỗng ở đầu đoạn, chỉ cả đoạn chứ không chỉ chữ nào (P-G01). Sửa chữ trong đoạn không chạm tới nó;
//! đoạn bị tách hay nối thì nó theo chữ đầu đoạn, theo cùng phép so đoạn với vùng hai đầu (P-G36).

use std::collections::BTreeMap;

use uuid::Uuid;

use super::{
    Outcome, Place, Sources,
    flow::{Alignment, Flat, Marks},
    follow::same_paragraphs,
    span::bindings_back,
};
use crate::{
    common::{breakpoint::breakpoint, error::AppError},
    foundation::n3_editor::anchor::AnchorBinding,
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

/// Đoạn mà neo đứng trước khi các đoạn bị nối, khi lượt lưu từ bản `old` đưa đoạn đó trở lại, như lúc Hoàn tác
/// (Bất biến 2). Lùi qua từng lần nối, nên nối nhiều lần rồi hoàn tác một lượt vẫn về đoạn đầu tiên. Lần neo theo
/// chữ xuống đoạn mới không phải là nối, và lần tác giả tự gắn thì dừng ở đó.
pub(super) fn before_joins(
    sources: &mut Sources<'_>,
    old: Uuid,
    anchor_id: Uuid,
    binding: &AnchorBinding,
) -> Result<Option<String>, AppError> {
    let next = sources.next;
    let mut found: Option<String> = None;
    let history = bindings_back(sources.tx, anchor_id, binding)?;
    for (newer, older) in history.iter().zip(history.iter().skip(1)) {
        let host = newer.range.start.paragraph_id.as_str();
        let joined = older.range.start.paragraph_id.as_str();
        let here = found
            .as_deref()
            .unwrap_or(&binding.range.start.paragraph_id);
        if host != here || joined == here || next.paragraph(joined).is_none() {
            continue;
        }
        let mut is_missing_at = |revision_id| -> Result<bool, AppError> {
            Ok(sources
                .text(revision_id)?
                .is_some_and(|text| text.paragraph(joined).is_none()))
        };
        if is_missing_at(old)? && is_missing_at(newer.range.revision_id)? {
            found = Some(joined.to_owned());
        }
    }
    Ok(found)
}

/// Xét lại chỗ của các neo đầu đoạn khi lượt lưu có thêm hay bớt đoạn. Đoạn mất mà không để lại đủ chữ ở đâu thì
/// neo mất chỗ, không nhận đoạn bên cạnh.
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
                .filter(|_| new.index_of(id).is_some() || alignment.keeps_half_of(at))
                .and_then(|(span, _)| new.boundary(span.start))
                .map(|(id, _)| id.to_owned());
            if has_arrived
                && let Some(back) = before_joins(sources, revision_id, *anchor_id, binding)?
            {
                to = Some(back);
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
