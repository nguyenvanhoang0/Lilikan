//! Neo là vùng có hai đầu (P-G36): hai đầu còn thì vùng còn, dù chữ bên trong đổi bao nhiêu.
//! Mọi vị trí trong tệp này đếm theo Unicode scalar trên cả bản.

use std::{
    collections::{BTreeMap, HashMap, btree_map::Entry},
    ops::Range,
};

use rusqlite::Transaction;
use uuid::Uuid;

use super::{
    AnchorProblem, AnchorSaveHook, ReturningAnchor, Sources,
    flow::{Alignment, Flat, Marks},
    rebind,
};
use crate::{
    common::{breakpoint::breakpoint, error::AppError},
    foundation::n3_editor::anchor::{
        AnchorBinding, AnchorRange, Attachment, Boundary, read_binding,
    },
};

pub(super) struct Item {
    pub(super) anchor_id: Uuid,
    pub(super) binding: AnchorBinding,
}

pub(super) enum Change {
    Keep,
    Move {
        range: AnchorRange,
        excerpt: String,
        /// Vùng vừa bỏ đoạn đầu hay đoạn cuối. Lần gắn trước đó là căn cứ để lấy lại đoạn ấy.
        shrunk: bool,
    },
    Problem(AnchorProblem),
}

/// Vùng ở bản mà lần gắn còn khớp.
struct Origin {
    revision_id: Uuid,
    span: Range<usize>,
}

struct Place {
    span: Range<usize>,
    shrunk: bool,
}

/// Dời các neo còn chỗ của một phần sở hữu, và chọn neo đã mất được trở lại. Kết quả của neo còn chỗ
/// theo đúng thứ tự `live`. Chưa ghi gì.
pub(super) fn plan(
    sources: &mut Sources<'_>,
    hook: &dyn AnchorSaveHook,
    revision_id: Uuid,
    live: &[Item],
    lost: &[Item],
) -> Result<(Vec<Change>, Vec<ReturningAnchor>), AppError> {
    let tx = sources.tx;
    let next = Flat::new(sources.next);
    let mut flats = Flats::default();
    let origins = live
        .iter()
        .map(|item| flats.origin(sources, &item.binding))
        .collect::<Result<Vec<_>, _>>()?;
    let parent = match sources.parent {
        Some(parent) if !lost.is_empty() => {
            flats.load(sources, parent)?;
            Some(parent)
        }
        _ => None,
    };

    let mut places = follow_all(tx, &flats, &next, live, &origins)?;
    let patterns: Vec<_> = live
        .iter()
        .zip(&places)
        .filter(|(_, place)| place.is_none())
        .map(|(item, _)| item)
        .chain(lost)
        .filter_map(|item| item.binding.boundary_excerpt.as_deref())
        .collect();
    let found = find_once(&next.chars, &patterns);

    let problems = relocate(&flats, &next, live, &origins, &mut places, &found);
    let parent = parent.and_then(|parent| flats.get(parent));
    let returning = returning(&next, parent, lost, live, &places, &found)
        .into_iter()
        .filter_map(|back| {
            Some(ReturningAnchor {
                anchor_id: back.item.anchor_id,
                lost: back.item.binding.clone(),
                range: range_at(&next, revision_id, &back.span)?,
                came_back: back.came_back,
                rivals: back.rivals,
            })
        })
        .collect::<Vec<_>>();
    let returning = if returning.is_empty() {
        returning
    } else {
        hook.choose_returning(tx, sources.target, returning)?
    };
    for back in returning.iter().filter(|back| back.came_back) {
        if let Some(arriving) = locate(&next, &back.range) {
            for place in places.iter_mut().flatten() {
                if let Some(span) = give_way(&place.span, &arriving) {
                    place.span = span;
                }
            }
        }
    }

    let changes = places
        .into_iter()
        .zip(&origins)
        .zip(live)
        .zip(problems)
        .map(|(((place, origin), item), problem)| {
            let moved =
                place.and_then(|place| Some((range_at(&next, revision_id, &place.span)?, place)));
            let Some((range, place)) = moved else {
                return Change::Problem(problem);
            };
            let text = &next.chars[place.span];
            let same_text = origin.as_ref().is_some_and(|origin| {
                flats
                    .get(origin.revision_id)
                    .is_some_and(|flat| flat.chars[origin.span.clone()] == *text)
            });
            if same_text
                && range.start == item.binding.range.start
                && range.end == item.binding.range.end
            {
                return Change::Keep;
            }
            Change::Move {
                range,
                excerpt: text.iter().collect(),
                shrunk: place.shrunk,
            }
        })
        .collect();
    Ok((changes, returning))
}

/// Các bản cũ đã trải ra từng chữ, mỗi bản một lần.
#[derive(Default)]
struct Flats(BTreeMap<Uuid, Option<Flat>>);

impl Flats {
    fn load(&mut self, sources: &mut Sources<'_>, revision_id: Uuid) -> Result<(), AppError> {
        if let Entry::Vacant(slot) = self.0.entry(revision_id) {
            slot.insert(sources.text(revision_id)?.map(Flat::new));
        }
        Ok(())
    }

    fn get(&self, revision_id: Uuid) -> Option<&Flat> {
        self.0.get(&revision_id)?.as_ref()
    }

    /// Bản ngay trước lượt lưu đi trước; vừa đổi phiên bản thì lùi về bản neo đang gắn.
    fn origin(
        &mut self,
        sources: &mut Sources<'_>,
        binding: &AnchorBinding,
    ) -> Result<Option<Origin>, AppError> {
        let bound = binding.range.revision_id;
        for revision_id in [sources.parent, Some(bound)].into_iter().flatten() {
            self.load(sources, revision_id)?;
            if let Some(flat) = self.get(revision_id)
                && let Some(span) = locate(flat, &binding.range)
                && match binding.boundary_excerpt.as_deref() {
                    Some(excerpt) => is_text(flat, &span, excerpt),
                    None => revision_id == bound,
                }
            {
                return Ok(Some(Origin { revision_id, span }));
            }
        }
        Ok(None)
    }
}

/// Dời hai đầu của mọi vùng theo đoạn chứa chúng. `None` khi vùng không còn đoạn nào có chữ.
fn follow_all(
    tx: &Transaction<'_>,
    flats: &Flats,
    next: &Flat,
    live: &[Item],
    origins: &[Option<Origin>],
) -> Result<Vec<Option<Place>>, AppError> {
    let mut places: Vec<Option<Place>> = origins.iter().map(|_| None).collect();
    let mut groups: BTreeMap<Uuid, Vec<(usize, &Range<usize>)>> = BTreeMap::new();
    for (index, origin) in origins.iter().enumerate() {
        if let Some(Origin { revision_id, span }) = origin {
            groups.entry(*revision_id).or_default().push((index, span));
        }
    }
    for (revision_id, group) in groups {
        let Some(old) = flats.get(revision_id) else {
            continue;
        };
        let marks = Marks::new(group.iter().map(|(_, span)| (*span).clone()));
        let mut alignment = Alignment::new(old, next, marks);
        for &(index, origin) in &group {
            let followed = alignment.follow(origin, &mut || {
                breakpoint!("n3.anchor.compare_paragraph");
                Ok::<_, AppError>(())
            })?;
            places[index] = followed
                .filter(|(span, _)| {
                    !is_blank(&next.chars[span.clone()]) || is_blank(&old.chars[origin.clone()])
                })
                .map(|(span, shrunk)| Place { span, shrunk });
        }
        if !alignment.has_fresh_paragraph() {
            continue;
        }
        for &(index, origin) in &group {
            let Some(span) = paragraphs_back(tx, &alignment, next, &live[index])? else {
                continue;
            };
            let taken = group.iter().any(|&(other, other_origin)| {
                other != index
                    && !overlaps(origin, other_origin)
                    && places[other]
                        .as_ref()
                        .is_some_and(|place| overlaps(&place.span, &span))
            });
            if !taken {
                places[index] = Some(Place {
                    span,
                    shrunk: false,
                });
            }
        }
    }
    Ok(places)
}

/// Vùng trước khi co, nếu đoạn đã mất vừa trở lại với đúng nguyên văn của lần gắn đó. Chỉ lùi qua các
/// lần gắn do lượt lưu tạo: lần tác giả tự gắn là ý mới nhất của tác giả.
fn paragraphs_back(
    tx: &Transaction<'_>,
    alignment: &Alignment<'_>,
    next: &Flat,
    item: &Item,
) -> Result<Option<Range<usize>>, AppError> {
    let mut found = None;
    let mut number = item.binding.binding_no;
    while number > 1 && rebind::made_by_scan(tx, item.anchor_id, number)? {
        number -= 1;
        let Some(earlier) = read_binding(tx, item.anchor_id, number)? else {
            break;
        };
        let AnchorRange { start, end, .. } = &earlier.range;
        let returned =
            alignment.is_fresh(&start.paragraph_id) || alignment.is_fresh(&end.paragraph_id);
        let span = locate(next, &earlier.range).filter(|span| {
            earlier
                .boundary_excerpt
                .as_deref()
                .is_some_and(|excerpt| is_text(next, span, excerpt))
        });
        if earlier.attachment == Attachment::Lost || !returned || span.is_none() {
            break;
        }
        found = span;
    }
    Ok(found)
}

/// Vùng mất cả hai đầu theo nguyên văn sang chỗ khác khi chỉ có một chỗ, và chỗ đó chưa thuộc vùng nào.
fn relocate(
    flats: &Flats,
    next: &Flat,
    live: &[Item],
    origins: &[Option<Origin>],
    places: &mut [Option<Place>],
    found: &HashMap<&str, Occurrence>,
) -> Vec<AnchorProblem> {
    let mut problems = vec![AnchorProblem::Lost; live.len()];
    let mut arrivals = Vec::new();
    for (index, item) in live.iter().enumerate() {
        if places[index].is_some() {
            continue;
        }
        let excerpt = item.binding.boundary_excerpt.as_deref();
        match excerpt.and_then(|excerpt| found.get(excerpt)) {
            Some(Occurrence::Once(span)) => arrivals.push((index, span.clone())),
            Some(Occurrence::Many) => problems[index] = AnchorProblem::Ambiguous,
            None => {}
        }
    }
    let were_together = |a: usize, b: usize| {
        matches!((&origins[a], &origins[b]), (Some(a), Some(b))
            if a.revision_id == b.revision_id && overlaps(&a.span, &b.span))
    };
    let claimed: Vec<_> = arrivals
        .iter()
        .map(|(index, span)| {
            arrivals.iter().any(|(other, other_span)| {
                index != other && overlaps(span, other_span) && !were_together(*index, *other)
            })
        })
        .collect();
    for ((index, span), claimed) in arrivals.into_iter().zip(claimed) {
        let crossed: Vec<_> = (0..places.len())
            .filter(|&other| {
                places[other]
                    .as_ref()
                    .is_some_and(|place| overlaps(&place.span, &span))
                    && !were_together(index, other)
            })
            .collect();
        // Chữ có sẵn ở đó từ trước thuộc vùng đang giữ nó. Chữ vừa dán thì vùng kia chỉ vừa lan tới.
        let just_arrived = || {
            origins[index].as_ref().is_some_and(|origin| {
                flats.get(origin.revision_id).is_some_and(|old| {
                    let text: String = next.chars[span.clone()].iter().collect();
                    matches!(
                        find_once(&old.chars, &[&text]).get(text.as_str()),
                        Some(Occurrence::Once(_))
                    )
                })
            })
        };
        let make_room: Option<Vec<_>> = crossed
            .iter()
            .map(|&other| {
                let place = places[other].as_ref()?;
                give_way(&place.span, &span).filter(|left| *left != place.span)
            })
            .collect();
        match make_room {
            Some(rooms) if !claimed && (crossed.is_empty() || just_arrived()) => {
                for (other, left) in crossed.into_iter().zip(rooms) {
                    if let Some(place) = &mut places[other] {
                        place.span = left;
                    }
                }
                places[index] = Some(Place {
                    span,
                    shrunk: false,
                });
            }
            _ => {}
        }
    }
    problems
}

struct Back<'a> {
    item: &'a Item,
    span: Range<usize>,
    came_back: bool,
    rivals: Vec<Uuid>,
}

/// Neo đã mất có chỗ để trở lại: chữ vừa về đúng chỗ cũ, hoặc nguyên văn còn đúng một chỗ.
fn returning<'a>(
    next: &Flat,
    parent: Option<&Flat>,
    lost: &'a [Item],
    live: &[Item],
    places: &[Option<Place>],
    found: &HashMap<&str, Occurrence>,
) -> Vec<Back<'a>> {
    let mut back: Vec<_> = lost
        .iter()
        .filter_map(|item| {
            let excerpt = item.binding.boundary_excerpt.as_deref()?;
            let old_place = |flat: &Flat| {
                locate(flat, &item.binding.range).filter(|span| is_text(flat, span, excerpt))
            };
            let returned = old_place(next).filter(|span| {
                !is_blank(&next.chars[span.clone()])
                    && parent.is_some_and(|parent| old_place(parent).is_none())
            });
            let came_back = returned.is_some();
            let span = returned.or_else(|| match found.get(excerpt) {
                Some(Occurrence::Once(span)) => Some(span.clone()),
                _ => None,
            })?;
            Some(Back {
                item,
                span,
                came_back,
                rivals: Vec::new(),
            })
        })
        .collect();
    let rivals: Vec<Vec<_>> = back
        .iter()
        .map(|this| {
            let holders = live.iter().zip(places).filter(|(_, place)| {
                place.as_ref().is_some_and(|place| {
                    overlaps(&place.span, &this.span)
                        && !(this.came_back && give_way(&place.span, &this.span).is_some())
                })
            });
            // Hai neo cùng đòi một chỗ thì không neo nào đủ căn cứ, trừ neo có chữ vừa về đúng chỗ cũ.
            let claimants = back.iter().filter(|other| {
                !this.came_back
                    && other.item.anchor_id != this.item.anchor_id
                    && overlaps(&other.span, &this.span)
            });
            holders
                .map(|(item, _)| item.anchor_id)
                .chain(claimants.map(|other| other.item.anchor_id))
                .collect()
        })
        .collect();
    for (this, rivals) in back.iter_mut().zip(rivals) {
        this.rivals = rivals;
    }
    back
}

enum Occurrence {
    Once(Range<usize>),
    Many,
}

/// Tìm mọi mẫu trong một lượt đi qua bản văn. Mẫu không có chữ hoặc không thấy thì vắng mặt.
fn find_once<'p>(text: &[char], patterns: &[&'p str]) -> HashMap<&'p str, Occurrence> {
    let mut found = HashMap::new();
    let mut wanted: HashMap<&'p str, Vec<char>> = HashMap::new();
    for &pattern in patterns {
        let chars: Vec<_> = pattern.chars().collect();
        if !is_blank(&chars) {
            wanted.insert(pattern, chars);
        }
    }
    let Some(head) = wanted.values().map(Vec::len).min() else {
        return found;
    };
    // Nhóm theo phần đầu dài bằng nhau để mỗi vị trí chỉ tra một lần.
    let head = head.min(LOOKUP_HEAD);
    let mut by_head: HashMap<&[char], Vec<(&'p str, &[char])>> = HashMap::new();
    for (pattern, chars) in &wanted {
        by_head
            .entry(&chars[..head])
            .or_default()
            .push((pattern, chars));
    }
    for (at, window) in text.windows(head).enumerate() {
        for (pattern, chars) in by_head.get(window).into_iter().flatten() {
            if text[at..].starts_with(chars) {
                found
                    .entry(*pattern)
                    .and_modify(|occurrence| *occurrence = Occurrence::Many)
                    .or_insert_with(|| Occurrence::Once(at..at + chars.len()));
            }
        }
    }
    found
}

/// Đủ dài để ít mẫu chung phần đầu, đủ ngắn để tra nhanh.
const LOOKUP_HEAD: usize = 16;

/// Phần còn lại của `place` khi nhường chỗ cho vùng vừa trở lại. Bị phủ hết trả `None`; vùng trở lại
/// nằm hẳn bên trong thì vốn đã lồng nhau, giữ nguyên.
fn give_way(place: &Range<usize>, arriving: &Range<usize>) -> Option<Range<usize>> {
    if !overlaps(place, arriving) {
        return Some(place.clone());
    }
    match (arriving.start <= place.start, arriving.end >= place.end) {
        (true, true) => None,
        (true, false) => Some(arriving.end..place.end),
        (false, true) => Some(place.start..arriving.start),
        (false, false) => Some(place.clone()),
    }
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

fn is_blank(text: &[char]) -> bool {
    text.iter().all(|c| c.is_whitespace())
}

fn locate(flat: &Flat, range: &AnchorRange) -> Option<Range<usize>> {
    let start = flat.position(&range.start.paragraph_id, range.start.offset)?;
    let end = flat.position(&range.end.paragraph_id, range.end.offset)?;
    (start <= end).then_some(start..end)
}

fn is_text(flat: &Flat, span: &Range<usize>, text: &str) -> bool {
    flat.chars[span.clone()].iter().copied().eq(text.chars())
}

fn range_at(flat: &Flat, revision_id: Uuid, span: &Range<usize>) -> Option<AnchorRange> {
    let boundary = |at| {
        let (id, offset) = flat.boundary(at)?;
        Some(Boundary {
            paragraph_id: id.to_owned(),
            offset,
        })
    };
    Some(AnchorRange {
        revision_id,
        start: boundary(span.start)?,
        end: boundary(span.end)?,
    })
}
