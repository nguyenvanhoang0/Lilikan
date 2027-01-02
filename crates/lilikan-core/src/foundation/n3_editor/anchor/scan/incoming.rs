//! Đặt neo của một bản nhận từ gói vào revision vừa ghi, rồi dò lại neo chỉ có ở máy (P-A86).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{append_binding, read_binding, read_current},
    AnchorBinding, AnchorProblem, AnchorRange, AnchorSaveChange, AnchorSaveHook, AnchorSaveNotice,
    Outcome, Place, Sources, Text, contest_losers, follow, is_paragraph_start, offsets,
    paragraph_start, scan_saved_doc, span,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::{
        n3_editor::{DocTarget, anchor::Attachment},
        n4_versions,
    },
};

/// Số lần gắn trong gói của từng neo, rồi số ở kho này.
pub(in crate::foundation) type BindingNumbers = BTreeMap<(Uuid, i64), i64>;

/// Neo của gói cùng các lần gắn nguồn. Revision của chúng có thể không vào kho.
pub(in crate::foundation) struct IncomingAnchor {
    pub anchor_id: Uuid,
    pub created_utc_ms: UtcMs,
    /// Theo số tăng dần, lần cuối là lần hiện hành của gói. Không được trống.
    pub history: Vec<AnchorBinding>,
    /// Các số phải có lần gắn riêng. Mọi số khác đi với lần hiện hành mới.
    pub apart: BTreeSet<i64>,
}

/// Neo ở bản vừa nhận; `place` trống là mất chỗ.
struct Settled<'a> {
    incoming: &'a IncomingAnchor,
    current: AnchorBinding,
    place: Option<(AnchorRange, Attachment, Option<String>)>,
}

/// Bản vừa nhận, cùng các nguồn để dò neo của gói trong đó.
struct Arrival<'a, 'p> {
    tx: &'a Transaction<'a>,
    target: DocTarget,
    revision_id: Uuid,
    content: &'a Value,
    next: &'a Text,
    package_text: &'a dyn Fn(Uuid) -> Option<&'p Value>,
    hooks: BTreeMap<&'static str, &'a dyn AnchorSaveHook>,
}

/// Gắn mọi neo của gói vào `revision_id` rồi dò lại neo chỉ có ở máy đúng như một lượt lưu.
/// Neo giữ chỗ cũ khi chữ ở đó đúng là chữ trích, không thì dò từ bản mà gói gắn nó
/// (`package_text`). Neo có ở cả hai bên được thêm lần gắn mới, lịch sử của máy còn nguyên.
/// Trả số lần gắn mới của từng số trong gói.
pub(in crate::foundation) fn take_incoming<'p>(
    tx: &Transaction<'_>,
    target: DocTarget,
    revision_id: Uuid,
    anchors: &[IncomingAnchor],
    package_text: &dyn Fn(Uuid) -> Option<&'p Value>,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<BindingNumbers, AppError> {
    let revision =
        n4_versions::find_visible_revision(tx, target.context_id, target.doc_id, revision_id)?
            .ok_or_else(|| AppError::new("notfound.object"))?;
    let content = n4_versions::read_content(tx, &revision.content_key)?;
    let next = Text::new(&content);
    let mut active = BTreeMap::new();
    for &hook in hooks {
        if hook.accepts(tx, target)? {
            active.insert(hook.owner_part(), hook);
        }
    }

    let mut settled = Vec::with_capacity(anchors.len());
    for incoming in anchors {
        let mut current =
            incoming.history.last().cloned().ok_or_else(|| {
                AppError::new("internal.bug").with_detail("Anchor without bindings")
            })?;
        if current.boundary_excerpt.is_none() {
            // Dòng cũ thiếu chữ trích: bản mà nó gắn vẫn nằm trong gói.
            current.boundary_excerpt = package_text(current.range.revision_id).and_then(|tree| {
                let text = Text::new(tree);
                let passage = text.between(&current.range)?;
                passage.at(&current.range).map(str::to_owned)
            });
        }
        let hook = active.get(current.owner_part.as_str()).copied();
        let stays = current.attachment != Attachment::Lost
            && !follows_start(hook, &current)
            && next
                .between(&current.range)
                .and_then(|passage| passage.at(&current.range))
                .is_some_and(|text| current.boundary_excerpt.as_deref() == Some(text));
        let place = stays.then(|| {
            let mut range = current.range.clone();
            range.revision_id = revision_id;
            (range, current.attachment, current.boundary_excerpt.clone())
        });
        settled.push(Settled {
            incoming,
            current,
            place,
        });
    }
    let arrival = Arrival {
        tx,
        target,
        revision_id,
        content: &content,
        next: &next,
        package_text,
        hooks: active,
    };
    find_moved(&arrival, &mut settled)?;

    let mut numbers = BindingNumbers::new();
    let mut ids = BTreeSet::new();
    for item in &settled {
        if write(&arrival, item, now, &mut numbers)? {
            ids.insert(item.incoming.anchor_id);
        }
    }
    scan_saved_doc(
        tx,
        target,
        revision_id,
        &revision.content_key,
        now,
        hooks,
        &ids,
    )?;
    Ok(numbers)
}

fn follows_paragraph(hook: Option<&dyn AnchorSaveHook>, binding: &AnchorBinding) -> bool {
    hook.is_some_and(|hook| {
        hook.paragraph_roles()
            .contains(&binding.anchor_role.as_str())
    })
}

/// Neo đầu đoạn không có chữ trích để biết chữ của đoạn còn ở đó, nên luôn dò từ bản mà gói gắn nó.
fn follows_start(hook: Option<&dyn AnchorSaveHook>, binding: &AnchorBinding) -> bool {
    is_paragraph_start(binding) && follows_paragraph(hook, binding)
}

/// Dò các neo không còn đúng chữ tại chỗ cũ, từng phần sở hữu một, theo đúng luật của lượt lưu.
fn find_moved(arrival: &Arrival<'_, '_>, settled: &mut [Settled<'_>]) -> Result<(), AppError> {
    let &Arrival {
        tx,
        target,
        revision_id,
        content,
        next,
        package_text,
        ..
    } = arrival;
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, item) in settled.iter().enumerate() {
        if item.current.attachment != Attachment::Lost {
            let owner = item.current.owner_part.clone();
            groups.entry(owner).or_default().push(index);
        }
    }
    for (owner, group) in groups {
        if group.iter().all(|&index| settled[index].place.is_some()) {
            continue;
        }
        let hook = arrival.hooks.get(owner.as_str()).copied();
        let mut texts = BTreeMap::from([(revision_id, Some(Text::new(content)))]);
        for &index in &group {
            let source = settled[index].current.range.revision_id;
            texts
                .entry(source)
                .or_insert_with(|| package_text(source).map(Text::new));
        }
        let mut sources = Sources {
            tx,
            target,
            parent: None,
            next,
            texts,
            edits: BTreeMap::new(),
        };
        let is_span = |item: &Settled<'_>| {
            hook.is_some_and(|hook| {
                hook.span_roles()
                    .contains(&item.current.anchor_role.as_str())
            })
        };
        let (spans, quotes): (Vec<_>, Vec<_>) = group
            .into_iter()
            .partition(|&index| is_span(&settled[index]));
        if let Some(hook) = hook {
            let live: Vec<_> = spans
                .iter()
                .map(|&index| span_item(&settled[index]))
                .collect();
            let (changes, _) = span::plan(&mut sources, hook, revision_id, &live, &[])?;
            for (index, change) in spans.into_iter().zip(changes) {
                let item = &mut settled[index];
                if item.place.is_some() {
                    continue;
                }
                item.place = match change {
                    span::Change::Problem(_) => None,
                    span::Change::Keep => {
                        let mut range = item.current.range.clone();
                        range.revision_id = revision_id;
                        let excerpt = item.current.boundary_excerpt.clone();
                        Some((range, item.current.attachment, excerpt))
                    }
                    span::Change::Move { range, excerpt, .. } => {
                        Some((range, Attachment::Relinked, Some(excerpt)))
                    }
                };
            }
        }
        find_quotes(&mut sources, revision_id, hook, settled, &quotes)?;
    }
    Ok(())
}

fn span_item(item: &Settled<'_>) -> span::Item {
    let mut binding = item.current.clone();
    // Số của gói không được lẫn với lịch sử cùng số ở máy.
    binding.binding_no = 0;
    if let Some((range, ..)) = &item.place {
        binding.range = range.clone();
    }
    span::Item {
        anchor_id: item.incoming.anchor_id,
        binding,
        is_settled: item.place.is_some(),
    }
}

fn find_quotes(
    sources: &mut Sources<'_>,
    revision_id: Uuid,
    hook: Option<&dyn AnchorSaveHook>,
    settled: &mut [Settled<'_>],
    quotes: &[usize],
) -> Result<(), AppError> {
    let mut outcomes = Vec::with_capacity(quotes.len());
    for &index in quotes {
        let item = &settled[index];
        outcomes.push(if item.place.is_some() {
            // Neo đã đúng chỗ luôn thắng khi neo khác dò ra cùng chỗ.
            Outcome::Found(Place {
                offsets: offsets(&item.current.range),
                score: usize::MAX,
                paragraph_id: None,
            })
        } else if item.current.boundary_excerpt.is_none() {
            Outcome::Problem(AnchorProblem::Lost)
        } else {
            sources.scan(&item.current)?
        });
    }
    let mut following: Vec<_> = quotes
        .iter()
        .zip(&mut outcomes)
        .map(|(&index, outcome)| (&settled[index], outcome))
        .filter(|(item, _)| item.place.is_none() && follows_paragraph(hook, &item.current))
        .map(|(item, outcome)| (&item.current, outcome))
        .collect();
    follow::follow_paragraphs(sources, &mut following)?;
    // Số của gói không được lẫn với lịch sử cùng số ở máy.
    let bindings: Vec<_> = quotes
        .iter()
        .map(|&index| AnchorBinding {
            binding_no: 0,
            ..settled[index].current.clone()
        })
        .collect();
    let mut starts: Vec<_> = quotes
        .iter()
        .zip(&bindings)
        .zip(&mut outcomes)
        .filter(|((_, binding), _)| follows_start(hook, binding))
        .map(|((&index, binding), outcome)| (settled[index].incoming.anchor_id, binding, outcome))
        .collect();
    paragraph_start::follow_starts(sources, &mut starts)?;
    let goals: Vec<_> = quotes
        .iter()
        .zip(&outcomes)
        .map(|(&index, outcome)| (&settled[index].current, outcome))
        .collect();
    for (at, problem) in contest_losers(&goals) {
        outcomes[at] = Outcome::Problem(problem);
    }
    for (&index, outcome) in quotes.iter().zip(&outcomes) {
        let item = &mut settled[index];
        if let (None, Outcome::Found(place)) = (&item.place, outcome) {
            let range = place.range(&item.current.range, revision_id);
            let excerpt = item.current.boundary_excerpt.clone();
            let attachment = if place.is_at(&item.current.range) {
                item.current.attachment
            } else {
                Attachment::Relinked
            };
            item.place = Some((range, attachment, excerpt));
        }
    }
    Ok(())
}

/// Ghi neo và báo phần sở hữu, để bản ghi của máy đang trỏ neo này sang lần gắn mới. Trả `false`
/// khi ID đó ở máy thuộc Doc hay phần khác: neo của máy đứng yên.
fn write(
    arrival: &Arrival<'_, '_>,
    item: &Settled<'_>,
    now: UtcMs,
    numbers: &mut BindingNumbers,
) -> Result<bool, AppError> {
    let Settled {
        incoming, current, ..
    } = item;
    let &Arrival {
        tx,
        target,
        revision_id,
        ..
    } = arrival;
    let hook = arrival.hooks.get(current.owner_part.as_str()).copied();
    let anchor_id = incoming.anchor_id;
    tx.prepare_cached(
        "INSERT INTO text_anchors
            (anchor_id, doc_id, context_id, anchor_role, owner_part, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT (anchor_id) DO NOTHING",
    )?
    .execute(params![
        anchor_id.as_bytes(),
        target.doc_id.to_bytes(),
        target.context_id.to_bytes(),
        current.anchor_role,
        current.owner_part,
        incoming.created_utc_ms,
    ])?;
    let same: Option<bool> = tx
        .prepare_cached(
            "SELECT doc_id = ?2 AND context_id = ?3 AND anchor_role = ?4 AND owner_part = ?5
             FROM text_anchors WHERE anchor_id = ?1",
        )?
        .query_row(
            params![
                anchor_id.as_bytes(),
                target.doc_id.to_bytes(),
                target.context_id.to_bytes(),
                current.anchor_role,
                current.owner_part,
            ],
            |row| row.get(0),
        )
        .optional()?;
    if same != Some(true) {
        return Ok(false);
    }
    let previous = read_current(tx, anchor_id)?;
    let here = |range: &AnchorRange| {
        let mut range = range.clone();
        range.revision_id = revision_id;
        range
    };
    let append = |range: &AnchorRange, attachment, excerpt: Option<&str>| {
        append_binding(tx, anchor_id, target, range, attachment, excerpt, now)
    };
    for old in &incoming.history {
        if incoming.apart.contains(&old.binding_no) {
            let excerpt = old.boundary_excerpt.as_deref();
            let number = append(&here(&old.range), old.attachment, excerpt)?;
            numbers.insert((anchor_id, old.binding_no), number);
        }
    }

    // Neo mất chỗ vẫn cần một lần còn chỗ đứng trước, như mọi neo mất khi lưu: phần sở hữu trỏ lần đó
    // và gắn lại từ đó.
    let base = incoming
        .history
        .iter()
        .rev()
        .find(|binding| binding.attachment != Attachment::Lost)
        .unwrap_or(current);
    let number = match &item.place {
        Some((range, attachment, excerpt)) => append(range, *attachment, excerpt.as_deref())?,
        None => {
            let attachment = match base.attachment {
                Attachment::Lost => Attachment::Exact,
                known => known,
            };
            let excerpt = base.boundary_excerpt.as_deref();
            append(&here(&base.range), attachment, excerpt)?
        }
    };
    for old in &incoming.history {
        numbers.entry((anchor_id, old.binding_no)).or_insert(number);
    }

    let is_lost = item.place.is_none();
    let was_lost = previous
        .as_ref()
        .is_some_and(|binding| binding.attachment == Attachment::Lost);
    // Hai bên đều mất thì việc đang mở ở máy vẫn đúng, không báo lại.
    let told = previous
        .as_ref()
        .zip(hook)
        .filter(|_| !(is_lost && was_lost));
    if let Some((original, hook)) = told {
        hook.apply(
            tx,
            &AnchorSaveNotice {
                anchor_id,
                original,
                change: AnchorSaveChange::Relinked(number),
                now,
            },
        )?;
    }
    if is_lost {
        let excerpt = current.boundary_excerpt.as_deref();
        append(&here(&current.range), Attachment::Lost, excerpt)?;
        // Phần không có bảng theo lần gắn thì dấu mất ở trên đã đủ, báo nữa chỉ thêm một dấu trùng.
        if let Some((_, hook)) = told.filter(|(_, hook)| !hook.followed_tables().is_empty())
            && let Some(original) = read_binding(tx, anchor_id, number)?
        {
            hook.apply(
                tx,
                &AnchorSaveNotice {
                    anchor_id,
                    original: &original,
                    change: AnchorSaveChange::NeedsRelink(AnchorProblem::Lost),
                    now,
                },
            )?;
        }
    }
    Ok(true)
}
