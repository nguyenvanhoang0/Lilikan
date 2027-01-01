//! Neo là vùng có hai đầu (P-G36): hai đầu còn thì vùng còn, dù chữ bên trong đổi bao nhiêu.
//! Mọi vị trí trong tệp này đếm theo Unicode scalar trên cả bản.

use std::{
    collections::{BTreeMap, HashMap, btree_map::Entry},
    ops::Range,
    rc::Rc,
};

use rusqlite::Transaction;
use uuid::Uuid;

use super::{
    AnchorProblem, AnchorSaveHook, ReturningAnchor, Sources,
    flow::{Alignment, Flat, Marks},
    hunks::{hunks, word_chars},
    rebind,
    verbatim::Verbatim,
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
    /// Vừa được đặt vào đúng bản mới: bên gọi bỏ kết quả của neo này, nó chỉ giữ chỗ.
    pub(super) is_settled: bool,
}

pub(super) enum Change {
    Keep,
    Move {
        range: AnchorRange,
        excerpt: String,
        /// Lần gắn trước đó là căn cứ để lấy lại chữ vừa mất, nên không được ghi đè.
        keeps_previous: bool,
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
    /// Đoạn đầu hay đoạn cuối của vùng vừa mất hoặc vừa trống, hay có vùng lồng bên trong vừa mất.
    keeps_previous: bool,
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
        .map(|item| flats.origin(sources, item))
        .collect::<Result<Vec<_>, _>>()?;
    let parent = match sources.parent {
        Some(parent) if !lost.is_empty() => {
            flats.load(sources, parent)?;
            Some(parent)
        }
        _ => None,
    };

    let mut places = follow_all(sources, &mut flats, &next, live, &origins)?;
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
    keep_previous_around_lost(&origins, &mut places);
    let came_back = match parent.and_then(|parent| flats.get(parent)) {
        Some(parent) => came_back(sources, &mut flats, &parent, &next, lost)?,
        None => lost.iter().map(|_| None).collect(),
    };
    let returning = returning(tx, &next, lost, came_back, live, &places, &found)?
        .into_iter()
        .filter_map(|back| {
            Some(ReturningAnchor {
                anchor_id: back.item.anchor_id,
                lost: back.item.binding.clone(),
                range: range_at(&next, revision_id, &back.span)?,
                excerpt: Some(next.chars[back.span].iter().collect()),
                came_back: back.came_back.is_some(),
                rivals: back.rivals,
            })
        })
        .collect::<Vec<_>>();
    let returning = if returning.is_empty() {
        returning
    } else {
        hook.choose_returning(tx, sources.target, returning)?
    };
    let arriving: Vec<_> = returning
        .iter()
        .filter(|back| back.came_back)
        .filter_map(|back| locate(&next, &back.range))
        .collect();
    for place in places.iter_mut().flatten() {
        place.span = make_way(&next, &place.span, &arriving);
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
                keeps_previous: place.keeps_previous,
            }
        })
        .collect();
    Ok((changes, returning))
}

/// Các bản cũ đã trải ra từng chữ, mỗi bản một lần.
#[derive(Default)]
struct Flats(BTreeMap<Uuid, Option<Rc<Flat>>>);

impl Flats {
    fn load(&mut self, sources: &mut Sources<'_>, revision_id: Uuid) -> Result<(), AppError> {
        if let Entry::Vacant(slot) = self.0.entry(revision_id) {
            slot.insert(sources.text(revision_id)?.map(Flat::new).map(Rc::new));
        }
        Ok(())
    }

    fn get(&self, revision_id: Uuid) -> Option<Rc<Flat>> {
        self.0.get(&revision_id)?.clone()
    }

    /// Bản ngay trước lượt lưu đi trước; vừa đổi phiên bản thì lùi về bản neo đang gắn.
    fn origin(
        &mut self,
        sources: &mut Sources<'_>,
        Item {
            binding,
            is_settled,
            ..
        }: &Item,
    ) -> Result<Option<Origin>, AppError> {
        let bound = binding.range.revision_id;
        let parent = sources.parent.filter(|_| !is_settled);
        for revision_id in [parent, Some(bound)].into_iter().flatten() {
            self.load(sources, revision_id)?;
            if let Some(flat) = self.get(revision_id)
                && let Some(span) = locate(&flat, &binding.range)
                && match binding.boundary_excerpt.as_deref() {
                    Some(excerpt) => is_text(&flat, &span, excerpt),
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
    sources: &mut Sources<'_>,
    flats: &mut Flats,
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
        let mut alignment = Alignment::new(&old, next, marks);
        for &(index, origin) in &group {
            let followed = alignment.follow(origin, &mut || {
                breakpoint!("n3.anchor.compare_paragraph");
                Ok::<_, AppError>(())
            })?;
            places[index] = followed
                .filter(|(span, _)| {
                    !is_blank(&next.chars[span.clone()]) || is_blank(&old.chars[origin.clone()])
                })
                .map(|(span, shrunk)| Place {
                    keeps_previous: shrunk
                        || alignment.cuts_edge(origin)
                        || [(origin.start, span.start), (origin.end, span.end)]
                            .iter()
                            .any(|&(from, to)| !old.is_blank_at(from) && next.is_blank_at(to)),
                    span,
                });
        }
        let mut widest =
            restore_paragraphs(sources, flats, (&old, next), live, &group, &mut places)?;
        // Xét mọi vùng cùng lúc để kết quả không theo thứ tự ID; bỏ một vùng có thể làm vùng khác vướng.
        loop {
            let spans: Vec<_> = group
                .iter()
                .map(|&(index, origin)| {
                    let now = places[index].as_ref().map(|place| &place.span);
                    (index, origin, widest.get(&index).or(now).cloned())
                })
                .collect();
            let before = widest.len();
            widest.retain(|index, span| {
                let origin = origins[*index].as_ref().map(|origin| &origin.span);
                !spans.iter().any(|(other, other_origin, place)| {
                    other != index
                        && origin.is_none_or(|origin| !overlaps(origin, other_origin))
                        && place.as_ref().is_some_and(|place| overlaps(place, span))
                })
            });
            if widest.len() == before {
                break;
            }
        }
        for (index, span) in widest {
            places[index] = Some(Place {
                span,
                keeps_previous: false,
            });
        }
    }
    Ok(places)
}

/// Vùng rộng nhất của từng neo khi có đoạn của lần gắn trước trở lại. Neo có đoạn trở lại đúng nguyên
/// văn thì đặt luôn vào `places`; các neo khác trả về để xét tranh chỗ.
fn restore_paragraphs(
    sources: &mut Sources<'_>,
    flats: &mut Flats,
    (old, next): (&Flat, &Flat),
    live: &[Item],
    group: &[(usize, &Range<usize>)],
    places: &mut [Option<Place>],
) -> Result<BTreeMap<usize, Range<usize>>, AppError> {
    let is_back = |binding: &AnchorBinding| {
        returned(old, next, &binding.range.start.paragraph_id)
            || returned(old, next, &binding.range.end.paragraph_id)
    };
    let any_returned = next.ids().any(|id| returned(old, next, id));
    let verbatim = Verbatim::new(old, next);
    let mut earlier = Vec::new();
    for &(index, origin) in group {
        if any_returned || edges_changed(old, next, origin) {
            earlier.extend(
                bindings_back(sources.tx, &live[index])?
                    .into_iter()
                    .skip(1)
                    .filter(|binding| is_back(binding) || verbatim.may_return(binding))
                    .map(|binding| Earlier { index, binding }),
            );
        }
    }
    let mut widest: BTreeMap<usize, Range<usize>> = BTreeMap::new();
    if earlier.is_empty() {
        return Ok(widest);
    }
    let backs = places_in(sources, flats, next, &earlier)?;
    for (Earlier { index, binding }, back) in earlier.iter().zip(&backs) {
        if !is_back(binding) {
            continue;
        }
        let kept = places[*index]
            .as_ref()
            .and_then(|place| kept_part(old, next, &place.span));
        for span in [&back.exact, &back.followed].into_iter().flatten() {
            if kept.as_ref().is_none_or(|kept| contains(span, kept)) {
                keep_widest(widest.entry(*index).or_default(), span.clone());
            }
        }
    }

    // Lần gắn có cả hai mép trở lại đi trước lần chỉ có một mép; cùng mức thì lấy vùng rộng nhất.
    let mut found: BTreeMap<usize, (bool, Range<usize>)> = BTreeMap::new();
    for (Earlier { index, binding }, back) in earlier.iter().zip(&backs) {
        let Some(bound) = flats.get(binding.range.revision_id) else {
            continue;
        };
        let now = places[*index].as_ref().map(|place| &place.span);
        let others = [widest.get(index).or(now), back.followed.as_ref()];
        let mut others = others.into_iter().flatten();
        let back = match verbatim.returned(binding, &bound) {
            // Hai đoạn trở lại theo thứ tự ngược thì không còn là một vùng.
            [Some(start), Some(end)] => (start < end).then_some((true, start..end)),
            [Some(start), None] => others
                .find(|span| start < span.end)
                .map(|span| (false, start..span.end)),
            [None, Some(end)] => others
                .find(|span| span.start < end)
                .map(|span| (false, span.start..end)),
            [None, None] => None,
        };
        let origin = group.iter().find(|(at, _)| at == index);
        if let (Some((both, span)), Some((_, origin))) = (back, origin)
            && now.is_none_or(|now| verbatim.keeps_own_words(origin, now, &span))
            && found
                .get(index)
                .is_none_or(|(known, best)| (both, span.len()) > (*known, best.len()))
        {
            found.insert(*index, (both, span));
        }
    }
    let found = found
        .into_iter()
        .map(|(index, (_, span))| (index, span))
        .collect();
    for index in place_verbatim(next, group, found, places) {
        widest.remove(&index);
    }
    Ok(widest)
}

/// Đặt các vùng vừa trở lại đúng nguyên văn, vùng khác đã lan sang thì nhường. Trả các neo đã đặt: neo
/// tranh chỗ với neo khác cũng vừa trở lại, hay chỗ đó đang trùm một neo khác, thì không đủ căn cứ.
fn place_verbatim(
    next: &Flat,
    group: &[(usize, &Range<usize>)],
    mut found: BTreeMap<usize, Range<usize>>,
    places: &mut [Option<Place>],
) -> Vec<usize> {
    let origins: BTreeMap<_, _> = group.iter().copied().collect();
    let apart = |a: usize, b: usize| a != b && !overlaps(origins[&a], origins[&b]);
    let all = found.clone();
    found.retain(|&index, span| {
        origins
            .keys()
            .filter(|&&other| apart(index, other))
            .all(|other| match (all.get(other), &places[*other]) {
                (Some(taken), _) => !overlaps(taken, span),
                (None, Some(place)) => {
                    give_way(next, &place.span, span).is_some_and(|left| !overlaps(&left, span))
                }
                (None, None) => true,
            })
    });
    for (&index, span) in &found {
        for &other in origins.keys() {
            if apart(index, other)
                && !found.contains_key(&other)
                && let Some(place) = &mut places[other]
                && let Some(left) = give_way(next, &place.span, span)
            {
                place.span = left;
            }
        }
    }
    found
        .into_iter()
        .map(|(index, span)| {
            places[index] = Some(Place {
                span,
                keeps_previous: false,
            });
            index
        })
        .collect()
}

/// Đoạn chứa mép đầu hay mép cuối của vùng đã đổi chữ.
fn edges_changed(old: &Flat, next: &Flat, origin: &Range<usize>) -> bool {
    [origin.start, origin.end].iter().any(|&at| {
        let index = old.paragraph_at(at);
        next.index_of(old.id(index))
            .is_none_or(|to| next.chars[next.paragraph(to)] != old.chars[old.paragraph(index)])
    })
}

/// Đoạn có chữ ở bản mới mà ở bản cũ không có hoặc trống.
fn returned(old: &Flat, next: &Flat, id: &str) -> bool {
    let has_text = |flat: &Flat| {
        flat.index_of(id)
            .is_some_and(|index| !is_blank(&flat.chars[flat.paragraph(index)]))
    };
    has_text(next) && !has_text(old)
}

/// Phần của vùng không kể các đoạn vừa có chữ trở lại ở hai đầu; `None` khi mọi đoạn đều như vậy.
fn kept_part(old: &Flat, next: &Flat, span: &Range<usize>) -> Option<Range<usize>> {
    let (first, last) = (next.paragraph_at(span.start), next.paragraph_at(span.end));
    let mut stayed = (first..=last).filter(|&index| !returned(old, next, next.id(index)));
    let from = stayed.next()?;
    let to = stayed.next_back().unwrap_or(from);
    Some(span.start.max(next.paragraph(from).start)..span.end.min(next.paragraph(to).end))
}

/// Một lần gắn trước của neo thứ `index`.
struct Earlier {
    index: usize,
    binding: AnchorBinding,
}

/// Chỗ của một lần gắn trước ở bản khác.
#[derive(Default)]
struct Back {
    /// Đúng nguyên văn tại đúng đoạn, đúng vị trí.
    exact: Option<Range<usize>>,
    /// Dời từ bản mà lần đó gắn, vẫn còn cả đoạn đầu lẫn đoạn cuối.
    followed: Option<Range<usize>>,
}

/// Lần gắn hiện hành rồi các lần còn chỗ trước đó, mới tới cũ. Chỉ lùi qua các lần do lượt lưu ghi:
/// lần tác giả tự gắn là ý mới nhất của tác giả, nên dừng ở đó.
fn bindings_back(tx: &Transaction<'_>, item: &Item) -> Result<Vec<AnchorBinding>, AppError> {
    let mut found = vec![item.binding.clone()];
    let mut number = item.binding.binding_no;
    let mut lost = item.binding.attachment == Attachment::Lost;
    while number > 1 && (lost || rebind::made_by_scan(tx, item.anchor_id, number)?) {
        number -= 1;
        let Some(binding) = read_binding(tx, item.anchor_id, number)? else {
            break;
        };
        lost = binding.attachment == Attachment::Lost;
        // Lần mất chỉ chép lại lần còn chỗ ngay trước nó.
        if !lost && found.last().is_none_or(|last| last.range != binding.range) {
            found.push(binding);
        }
    }
    Ok(found)
}

/// Tìm chỗ của các lần gắn trước trong bản `to`. Mỗi bản cũ chỉ đọc và ghép đoạn một lần.
fn places_in(
    sources: &mut Sources<'_>,
    flats: &mut Flats,
    to: &Flat,
    earlier: &[Earlier],
) -> Result<Vec<Back>, AppError> {
    let mut found: Vec<Back> = earlier.iter().map(|_| Back::default()).collect();
    let mut groups: BTreeMap<Uuid, Vec<(usize, Range<usize>)>> = BTreeMap::new();
    for (at, Earlier { binding, .. }) in earlier.iter().enumerate() {
        let Some(excerpt) = binding.boundary_excerpt.as_deref() else {
            continue;
        };
        let is_there = |flat: &Flat| {
            locate(flat, &binding.range)
                .filter(|span| is_text(flat, span, excerpt) && !is_blank(&flat.chars[span.clone()]))
        };
        found[at].exact = is_there(to);
        let revision_id = binding.range.revision_id;
        flats.load(sources, revision_id)?;
        if let Some(span) = flats.get(revision_id).and_then(|flat| is_there(&flat)) {
            groups.entry(revision_id).or_default().push((at, span));
        }
    }
    for (revision_id, group) in groups {
        let Some(old) = flats.get(revision_id) else {
            continue;
        };
        let marks = Marks::new(group.iter().map(|(_, span)| span.clone()));
        let mut alignment = Alignment::new(&old, to, marks);
        for (at, span) in group {
            found[at].followed = alignment
                .follow(&span, &mut || Ok::<_, AppError>(()))?
                .filter(|(span, shrunk)| !shrunk && !is_blank(&to.chars[span.clone()]))
                .map(|(span, _)| span);
        }
    }
    Ok(found)
}

/// Vùng chứa một vùng vừa mất thì giữ lại lần gắn đang có, để còn biết hai vùng vốn lồng nhau.
fn keep_previous_around_lost(origins: &[Option<Origin>], places: &mut [Option<Place>]) {
    let gone: Vec<_> = origins
        .iter()
        .zip(places.iter())
        .filter(|(_, place)| place.is_none())
        .filter_map(|(origin, _)| origin.as_ref())
        .collect();
    for (origin, place) in origins.iter().zip(places) {
        if let (Some(origin), Some(place)) = (origin, place) {
            place.keeps_previous |= gone.iter().any(|gone| {
                gone.revision_id == origin.revision_id && contains(&origin.span, &gone.span)
            });
        }
    }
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
                give_way(next, &place.span, &span).filter(|left| *left != place.span)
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
                    keeps_previous: false,
                });
            }
            _ => {}
        }
    }
    problems
}

/// Chỗ mà chữ của neo đã mất vừa về.
struct CameBack {
    span: Range<usize>,
    /// Đúng nguyên văn của một lần gắn trước, tại đúng chỗ của lần đó.
    exact: bool,
    /// Nguyên văn của các lần gắn trước.
    excerpts: Vec<String>,
}

/// Neo đã mất có chữ vừa về trong lượt lưu này. Lượt sửa cuối trước khi mất có thể đã đổi hoặc cắt bớt
/// chữ, nên xét mọi lần gắn trước: đoạn trở lại đúng nguyên văn đi trước, rồi tới vùng rộng nhất.
fn came_back(
    sources: &mut Sources<'_>,
    flats: &mut Flats,
    parent: &Flat,
    next: &Flat,
    lost: &[Item],
) -> Result<Vec<Option<CameBack>>, AppError> {
    let mut excerpts = Vec::with_capacity(lost.len());
    let mut earlier = Vec::new();
    for (index, item) in lost.iter().enumerate() {
        let bindings = bindings_back(sources.tx, item)?;
        excerpts.push(
            bindings
                .iter()
                .filter_map(|binding| binding.boundary_excerpt.clone())
                .collect::<Vec<_>>(),
        );
        earlier.extend(
            bindings
                .into_iter()
                .filter(|binding| {
                    let after = paragraphs_of(next, &binding.range);
                    after.is_some() && after != paragraphs_of(parent, &binding.range)
                })
                .map(|binding| Earlier { index, binding }),
        );
    }
    let mut found: Vec<Option<CameBack>> = lost.iter().map(|_| None).collect();
    let mut best = vec![(false, 0); lost.len()];
    if earlier.is_empty() {
        return Ok(found);
    }
    let now = places_in(sources, flats, next, &earlier)?;
    let before = places_in(sources, flats, parent, &earlier)?;
    let verbatim = Verbatim::new(parent, next);
    for ((Earlier { index, binding }, now), before) in earlier.iter().zip(now).zip(before) {
        let AnchorRange { start, end, .. } = &binding.range;
        // ID đoạn đã mất chỉ quay lại khi hoàn tác hay khôi phục mốc. Đoạn vẫn còn thì xét chữ.
        let paragraph_returned = [start, end]
            .iter()
            .any(|boundary| parent.index_of(&boundary.paragraph_id).is_none());
        let excerpt: Vec<_> = binding
            .boundary_excerpt
            .iter()
            .flat_map(|text| text.chars())
            .collect();
        let resembles = |flat: &Flat, span: &Option<Range<usize>>| {
            span.as_ref()
                .is_some_and(|span| keeps_half(&excerpt, &flat.chars[span.clone()]))
        };
        let exact = now.exact.clone().filter(|_| before.exact.is_none());
        let followed = now.followed.clone().filter(|_| {
            paragraph_returned
                || (resembles(next, &now.followed) && !resembles(parent, &before.followed))
        });
        let is_verbatim = flats
            .get(binding.range.revision_id)
            .is_some_and(|bound| matches!(verbatim.returned(binding, &bound), [Some(_), Some(_)]));
        for (span, exact) in [(exact, true), (followed, false)] {
            let Some(span) = span else { continue };
            let back = found[*index].get_or_insert_with(|| CameBack {
                span: 0..0,
                exact,
                excerpts: std::mem::take(&mut excerpts[*index]),
            });
            let rank = (exact && is_verbatim, span.len());
            if rank > best[*index] {
                best[*index] = rank;
                (back.span, back.exact) = (span, exact);
            }
        }
    }
    Ok(found)
}

/// Còn ít nhất nửa số chữ của `before`, cùng ngưỡng với phép nhận đoạn bị tách hay nối.
fn keeps_half(before: &[char], after: &[char]) -> bool {
    let all = word_chars(before);
    let gone: usize = hunks(before, after)
        .iter()
        .map(|hunk| word_chars(&before[hunk.old.clone()]))
        .sum();
    all > 0 && (all - gone) * 2 >= all
}

struct Returning<'a> {
    item: &'a Item,
    span: Range<usize>,
    came_back: Option<CameBack>,
    rivals: Vec<Uuid>,
}

/// Neo đã mất có chỗ để trở lại: chữ vừa về đúng chỗ cũ, hoặc nguyên văn còn đúng một chỗ.
fn returning<'a>(
    tx: &Transaction<'_>,
    next: &Flat,
    lost: &'a [Item],
    came_back: Vec<Option<CameBack>>,
    live: &[Item],
    places: &[Option<Place>],
    found: &HashMap<&str, Occurrence>,
) -> Result<Vec<Returning<'a>>, AppError> {
    let mut back: Vec<_> = lost
        .iter()
        .zip(came_back)
        .filter_map(|(item, came_back)| {
            let excerpt = item.binding.boundary_excerpt.as_deref();
            let span = match (&came_back, excerpt.and_then(|excerpt| found.get(excerpt))) {
                (Some(back), _) => back.span.clone(),
                (None, Some(Occurrence::Once(span))) => span.clone(),
                _ => return None,
            };
            Some(Returning {
                item,
                span,
                came_back,
                rivals: Vec::new(),
            })
        })
        .collect();
    let arriving: Vec<_> = back
        .iter()
        .filter(|back| back.came_back.is_some())
        .map(|back| back.span.clone())
        .collect();
    let mut rivals = Vec::with_capacity(back.len());
    for this in &back {
        let mut found = Vec::new();
        for (holder, place) in live.iter().zip(places) {
            let Some(place) = place.as_ref().map(|place| &place.span) else {
                continue;
            };
            if overlaps(place, &this.span)
                && !makes_room(tx, next, holder, &make_way(next, place, &arriving), this)?
            {
                found.push(holder.anchor_id);
            }
        }
        // Hai neo cùng đòi một chỗ thì không neo nào đủ căn cứ, trừ neo có chữ vừa về đúng chỗ cũ.
        let claims = |other: &Returning<'_>| match (&this.came_back, &other.came_back) {
            (Some(this), Some(other)) => !(this.exact && other.exact),
            (Some(_), None) => false,
            (None, _) => true,
        };
        found.extend(
            back.iter()
                .filter(|other| {
                    other.item.anchor_id != this.item.anchor_id
                        && overlaps(&other.span, &this.span)
                        && claims(other)
                })
                .map(|other| other.item.anchor_id),
        );
        rivals.push(found);
    }
    for (this, rivals) in back.iter_mut().zip(rivals) {
        this.rivals = rivals;
    }
    Ok(back)
}

/// Vùng còn chỗ `holder` nhường được cho neo đang trở lại. Neo trở lại nằm hẳn bên trong thì phải vốn
/// lồng trong đó từ trước, nếu không là tạo chỗ chồng mới.
fn makes_room(
    tx: &Transaction<'_>,
    next: &Flat,
    holder: &Item,
    place: &Range<usize>,
    back: &Returning<'_>,
) -> Result<bool, AppError> {
    let Some(came_back) = &back.came_back else {
        return Ok(false);
    };
    if !overlaps(place, &back.span) {
        return Ok(true);
    }
    Ok(match give_way(next, place, &back.span) {
        None => false,
        Some(left) if left != *place => true,
        Some(_) => bindings_back(tx, holder)?
            .iter()
            .filter_map(|binding| binding.boundary_excerpt.as_deref())
            .any(|held| {
                came_back
                    .excerpts
                    .iter()
                    .any(|text| !text.is_empty() && held.contains(text))
            }),
    })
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

/// Phần còn lại của `place` khi nhường chỗ cho vùng vừa trở lại, không kể chỗ xuống đoạn giữa hai vùng.
/// Bị phủ hết trả `None`; vùng trở lại nằm hẳn bên trong thì trả nguyên `place`.
fn give_way(flat: &Flat, place: &Range<usize>, arriving: &Range<usize>) -> Option<Range<usize>> {
    if !overlaps(place, arriving) {
        return Some(place.clone());
    }
    let is_break = |c: &&char| **c == '\n';
    match (arriving.start <= place.start, arriving.end >= place.end) {
        (true, true) => None,
        (true, false) => {
            let left = arriving.end..place.end;
            let breaks = flat.chars[left.clone()].iter().take_while(is_break).count();
            Some(left.start + breaks..left.end)
        }
        (false, true) => {
            let left = place.start..arriving.start;
            let breaks = flat.chars[left.clone()]
                .iter()
                .rev()
                .take_while(is_break)
                .count();
            Some(left.start..left.end - breaks)
        }
        (false, false) => Some(place.clone()),
    }
    .filter(|left| !left.is_empty())
}

/// `place` sau khi nhường cho mọi vùng vừa trở lại. Vùng bị phủ hết hay chứa hẳn vùng kia thì giữ nguyên.
/// Lặp vì nhường vùng ngoài cùng xong mới tới vùng kế bên trong.
fn make_way(flat: &Flat, place: &Range<usize>, arriving: &[Range<usize>]) -> Range<usize> {
    let mut place = place.clone();
    while let Some(left) = arriving
        .iter()
        .filter_map(|arriving| give_way(flat, &place, arriving))
        .find(|left| *left != place)
    {
        place = left;
    }
    place
}

fn contains(outer: &Range<usize>, inner: &Range<usize>) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

fn keep_widest(widest: &mut Range<usize>, span: Range<usize>) {
    if span.len() > widest.len() {
        *widest = span;
    }
}

/// Chữ của mọi đoạn mà vùng chạm tới; `None` khi thiếu đoạn đầu hay đoạn cuối.
fn paragraphs_of<'f>(flat: &'f Flat, range: &AnchorRange) -> Option<&'f [char]> {
    let first = flat.paragraph(flat.index_of(&range.start.paragraph_id)?);
    let last = flat.paragraph(flat.index_of(&range.end.paragraph_id)?);
    flat.chars.get(first.start..last.end)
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
