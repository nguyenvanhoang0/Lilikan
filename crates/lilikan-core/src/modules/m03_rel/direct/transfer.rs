//! M3 · Chuyển người giữ, chủ, nơi ở trong một giao dịch, và hoàn tác đúng lượt đó.
use super::*;
use crate::{
    contracts::timeline::v1::TimelineProvider,
    foundation::n1_vault::core_events::{NewCoreEvent, append_core_event},
    modules::m03_rel::ranks::Positions,
};
use coverage::{Coverage, coverage};
use serde::{Deserialize, Serialize};

/// Mã sự kiện của cả lượt chuyển lẫn lượt hoàn tác.
const TRANSFERRED: &str = "rel.transferred";

/// Từ Chương `from_chapter`, hồ sơ ở đầu bị giới hạn `kept` nối với `receiver` thay cho hồ sơ đang nối.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transfer {
    pub context: Uuid,
    pub type_id: Uuid,
    /// Hồ sơ ở đầu bị giới hạn: đồ vật của «đang giữ», người của «đang ở».
    pub kept: Uuid,
    pub receiver: Uuid,
    pub from_chapter: Uuid,
}

/// Kết quả một lượt chuyển, giữ nguyên khi gửi lại.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transferred {
    /// Người nhận đã giữ sẵn ở Chương đó, không ghi gì.
    pub already_held: bool,
    /// Quan hệ vừa bị cắt khoảng, trống khi trước đó chưa ai giữ.
    pub previous: Option<Uuid>,
    /// Quan hệ của người nhận.
    pub current: Uuid,
}

/// Khoảng của một quan hệ trước và sau lượt, kèm hai đầu để biết quan hệ đã đổi tiếp chưa.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Changed {
    relation: Uuid,
    source: Uuid,
    target: Uuid,
    /// Trống khi quan hệ do chính lượt này tạo.
    before: Option<Vec<Span>>,
    after: Vec<Span>,
}

/// Payload của lượt chuyển. `request` giữ ID hồ sơ như bên gọi gửi để so khi gửi lại.
#[derive(Serialize, Deserialize)]
struct Recorded {
    op_id: Uuid,
    request: Transfer,
    result: Transferred,
    changes: Vec<Changed>,
}

/// Payload của lượt hoàn tác.
#[derive(Serialize, Deserialize)]
struct Undone {
    op_id: Uuid,
    undo_of: Uuid,
    /// Quan hệ còn lại sau khi trả khoảng cũ.
    relations: Vec<Uuid>,
}

fn state_conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}

// Nêu khoảng đang có để màn mời tác giả sửa.
fn blocked(reason: &str, at: Option<(Uuid, Uuid)>) -> AppError {
    let ids = at.map(|(relation, span)| (relation.to_string(), span.to_string()));
    let mut fields = vec![("from_chapter_id", reason)];
    if let Some((relation, span)) = &ids {
        fields.extend([("relation_id", relation.as_str()), ("span_id", span)]);
    }
    AppError {
        code: "conflict.state".into(),
        ..invalid_fields(fields)
    }
}

fn event(tx: &Transaction, op_id: Uuid) -> Result<Option<String>, AppError> {
    Ok(tx
        .query_row(
            "SELECT payload FROM core_events WHERE event_kind=? AND json_extract(payload,'$.op_id')=?",
            params![TRANSFERRED, op_id.to_string()],
            |row| row.get(0),
        )
        .optional()?)
}

fn record(
    tx: &Transaction,
    scope: Uuid,
    context: Uuid,
    relation: Uuid,
    payload: &impl Serialize,
    now: UtcMs,
) -> Result<(), AppError> {
    let payload = serde_json::to_value(payload).map_err(|_| AppError::new("internal.bug"))?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: TRANSFERRED,
            scope_id: Some(scope),
            context_id: Some(context),
            object_id: Some(relation),
            object_kind: Some("rel_relation"),
            payload: Some(&payload),
        },
        now,
    )?;
    Ok(())
}

/// Một khoảng của quan hệ cùng đầu bị giới hạn. Quan hệ không khoảng là suốt Truyện, `span` trống.
struct Place<'a> {
    relation: &'a Relation,
    span: Option<&'a Span>,
    coverage: Coverage,
}
impl Place<'_> {
    fn ids(&self) -> (Uuid, Uuid) {
        let relation = self.relation.id;
        (relation, self.span.map_or(relation, |span| span.id))
    }
}

/// Chuyển từ một Chương trong một giao dịch: cắt khoảng đang phủ Chương đó tới Chương liền trước và
/// thêm khoảng của người nhận, tới trước lần giữ kế tiếp nếu đã ghi. Chưa ai giữ thì chỉ thêm.
///
/// Gửi lại cùng `op_id` trả kết quả cũ, khác yêu cầu trả `conflict.state`. Loại không hướng, tối đa
/// khác một, hoặc chỉ nhắc khi quá số trả `input.invalid` tại `type_id`; Chương không đang dùng trả
/// `input.invalid` tại `from_chapter_id`. Chuyển ở đúng Chương bắt đầu, trước lần giữ đầu, hay khi
/// chưa chắc ai đang giữ trả `conflict.state`, `fields` nêu lý do và khoảng đang có.
pub fn transfer_relation(
    v: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    op_id: OpId,
    request: Transfer,
    now: UtcMs,
) -> Result<Transferred, AppError> {
    v.write(DbFile::Workspace, |tx| {
        let (scope, world) = scope_for(tx, request.context)?;
        if let Some(payload) = event(tx, op_id.0)? {
            return match serde_json::from_str::<Recorded>(&payload) {
                Ok(done) if done.request == request => Ok(done.result),
                _ => Err(state_conflict("Operation id was used for another request")),
            };
        }
        let rules = graph::rules(tx, scope, request.type_id)?;
        if !rules.directed || rules.half || rules.limit != Some(1) {
            return Err(invalid("type_id"));
        }
        let keeps_source = rules.side.as_deref() == Some("source");
        let (kept_types, other_types) = if keeps_source {
            (&rules.from, &rules.to)
        } else {
            (&rules.to, &rules.from)
        };
        let kept = profile(tx, wiki, scope, request.kept, "kept_profile_id", kept_types)?;
        let receiver = profile(
            tx,
            wiki,
            scope,
            request.receiver,
            "new_profile_id",
            other_types,
        )?;
        let (source, target) = if keeps_source {
            (kept, receiver)
        } else {
            (receiver, kept)
        };
        let order = graph::order(tx, request.context)?;
        let at = *order
            .get(&request.from_chapter)
            .ok_or_else(|| invalid("from_chapter_id"))?;
        let chapter_at = |index: usize| {
            let found = order.iter().find(|(_, i)| **i == index);
            found.map(|(id, _)| Bound::Chapter(*id))
        };
        let positions = Positions::read(tx, Some(timeline), request.context, scope)?;
        let here = positions
            .units(&Bound::Chapter(request.from_chapter))
            .ok_or_else(|| invalid("from_chapter_id"))?;

        let side = if keeps_source { "source" } else { "target" };
        let relations = tx
            .prepare(&format!(
                "SELECT relation_id FROM rel_relations JOIN objects ON object_id=relation_id
                 WHERE context_id=? AND type_id=? AND {side}_id=? AND lifecycle='active'
                 AND presence='present' ORDER BY rel_relations.created_utc_ms,relation_id"
            ))?
            .query_map(
                params![
                    request.context.as_bytes(),
                    request.type_id.as_bytes(),
                    kept.as_bytes()
                ],
                |row| uuid(row, 0),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .map(|id| load(tx, request.context, id))
            .collect::<Result<Vec<_>, _>>()?;
        let places: Vec<_> = relations
            .iter()
            .flat_map(|relation| {
                let whole = relation.spans.is_empty().then_some(Place {
                    relation,
                    span: None,
                    coverage: Coverage::Certain,
                });
                whole
                    .into_iter()
                    .chain(relation.spans.iter().map(|span| Place {
                        relation,
                        span: Some(span),
                        coverage: coverage(span, |b| positions.units(b), here),
                    }))
            })
            .collect();
        let with = |wanted| places.iter().filter(move |p| p.coverage == wanted);

        let mut holding = with(Coverage::Certain);
        let current = holding.next();
        if let Some(other) = holding.next() {
            return Err(blocked("many_holders", Some(other.ids())));
        }
        let receiving = relations
            .iter()
            .find(|r| (r.source, r.target) == (source, target));
        if let Some(current) = current
            && (current.relation.source, current.relation.target) == (source, target)
        {
            return Ok(Transferred {
                already_held: true,
                previous: None,
                current: current.relation.id,
            });
        }
        if current.is_none() {
            if let Some(unclear) = with(Coverage::Unclear).next() {
                return Err(blocked("uncertain_span", Some(unclear.ids())));
            }
            let past = with(Coverage::Past).next().is_some();
            if let Some(later) = with(Coverage::Upcoming).next().filter(|_| !past) {
                return Err(blocked("before_first_span", Some(later.ids())));
            }
        }

        let mut changes = vec![];
        if let Some(current) = current {
            let before = current.relation.spans.clone();
            let previous = at.checked_sub(1).and_then(chapter_at);
            let cut = match current.span.and_then(Span::between) {
                // Suốt Truyện thành từ Chương đầu tới Chương liền trước, hoặc «Trước truyện».
                None => Span {
                    id: Uuid::new_v4(),
                    note: None,
                    end_reason: None,
                    period: match chapter_at(0).zip(previous) {
                        Some((start, end)) => Period::Between { start, end },
                        None => Period::BeforeStory,
                    },
                },
                Some((start, _)) => {
                    let begins_here = positions
                        .units(start)
                        .is_none_or(|(_, last)| last >= here.0);
                    let Some(end) = previous.filter(|_| !begins_here) else {
                        return Err(blocked("span_starts_here", Some(current.ids())));
                    };
                    Span {
                        period: Period::Between {
                            start: start.clone(),
                            end,
                        },
                        // Lý do cũ nói về biên cuối vừa bị cắt.
                        end_reason: None,
                        ..current
                            .span
                            .cloned()
                            .ok_or_else(|| AppError::new("internal.bug"))?
                    }
                }
            };
            let mut old = current.relation.clone();
            match old.spans.iter_mut().find(|span| span.id == cut.id) {
                Some(span) => *span = cut,
                None => old.spans.push(cut),
            }
            store(tx, &old)?;
            changes.push(Changed {
                relation: old.id,
                source: old.source,
                target: old.target,
                before: Some(before),
                after: old.spans,
            });
        }

        // Lần giữ kế tiếp của bất kỳ ai, kể cả của người giữ cũ, không bị đè lên.
        let next = with(Coverage::Upcoming)
            .filter_map(|p| match p.span?.between()?.0 {
                Bound::Chapter(c) => order.get(c).copied(),
                start @ Bound::Scene(_) => {
                    let chapter = positions.chapter_of(start)?;
                    order.get(&chapter).copied()
                }
                _ => None,
            })
            .min();
        let end = match next {
            Some(next) => next
                .checked_sub(1)
                .and_then(chapter_at)
                .ok_or_else(|| AppError::new("internal.bug"))?,
            None => Bound::Ongoing,
        };
        let span = Span {
            id: Uuid::new_v4(),
            note: None,
            end_reason: None,
            period: Period::Between {
                start: Bound::Chapter(request.from_chapter),
                end,
            },
        };
        let before = receiving.map(|r| r.spans.clone());
        let mut new = receiving.cloned().unwrap_or(Relation {
            id: op_id.0,
            context: request.context,
            type_id: request.type_id,
            source,
            target,
            spans: vec![],
            note: None,
            variant: None,
            important: None,
        });
        new.spans.push(span);
        bounds(tx, scope, world, &new.spans)?;
        // Khoảng cũ của người nhận có thể đã đảo vì dời Chương, không để nó chặn lượt này.
        if graph::validate(tx, &new, &rules, SpanSource::Stored)?.is_some() {
            return Err(invalid("new_profile_id"));
        }
        if before.is_none() {
            insert_relation(tx, scope, &new, now)?;
        }
        store(tx, &new)?;
        changes.push(Changed {
            relation: new.id,
            source,
            target,
            before,
            after: new.spans,
        });

        let result = Transferred {
            already_held: false,
            previous: current.map(|p| p.relation.id),
            current: new.id,
        };
        let recorded = Recorded {
            op_id: op_id.0,
            request,
            result: result.clone(),
            changes,
        };
        record(tx, scope, request.context, new.id, &recorded, now)?;
        shift::refresh(tx, Some(timeline), request.context)?;
        Ok(result)
    })
}

/// Hoàn tác lượt chuyển `target`: trả đúng các khoảng cũ và cất quan hệ mà lượt đó tạo. Trả ngữ cảnh
/// và các quan hệ còn lại. Gửi lại cùng `op_id` trả kết quả cũ.
///
/// `target` không phải lượt chuyển, đã hoàn tác, hoặc quan hệ đã đổi tiếp trả `conflict.state`.
pub fn undo_transfer(
    v: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    op_id: OpId,
    target: OpId,
    now: UtcMs,
) -> Result<(Uuid, Vec<Uuid>), AppError> {
    v.write(DbFile::Workspace, |tx| {
        let recorded = event(tx, target.0)?
            .and_then(|payload| serde_json::from_str::<Recorded>(&payload).ok())
            .ok_or_else(|| state_conflict("Operation is not a transfer"))?;
        let context = recorded.request.context;
        let (scope, _) = scope_for(tx, context)?;
        if let Some(payload) = event(tx, op_id.0)? {
            return match serde_json::from_str::<Undone>(&payload) {
                Ok(done) if done.undo_of == target.0 => Ok((context, done.relations)),
                _ => Err(state_conflict("Operation id was used for another request")),
            };
        }
        let undone = tx
            .prepare(
                "SELECT 1 FROM core_events WHERE event_kind=?
                 AND json_extract(payload,'$.undo_of')=?",
            )?
            .exists(params![TRANSFERRED, target.0.to_string()])?;
        if undone {
            return Err(state_conflict("Transfer is already undone"));
        }
        let changed = || state_conflict("Relation changed after the transfer");
        let mut restored = vec![];
        for change in recorded.changes {
            check_object(tx, scope, change.relation, "rel_relation", "relation_id")
                .map_err(|_| changed())?;
            let mut r = load(tx, context, change.relation)?;
            if (r.source, r.target) != (change.source, change.target)
                || !same_spans(&r.spans, &change.after)
            {
                return Err(changed());
            }
            match change.before {
                Some(before) => {
                    r.spans = before;
                    store(tx, &r)?;
                    restored.push(r);
                }
                None => archive::archive(tx, &operation(op_id, r.id, now), &[])?,
            }
        }
        // Lần giữ ghi thêm sau lượt chuyển có thể nằm đúng chỗ sắp trả lại.
        for r in &restored {
            let rules = graph::rules(tx, scope, r.type_id)?;
            graph::validate(tx, r, &rules, SpanSource::Stored).map_err(|e| {
                if e.code == "input.invalid" {
                    changed()
                } else {
                    e
                }
            })?;
        }
        let relations: Vec<_> = restored.iter().map(|r| r.id).collect();
        let done = Undone {
            op_id: op_id.0,
            undo_of: target.0,
            relations: relations.clone(),
        };
        record(tx, scope, context, recorded.result.current, &done, now)?;
        shift::refresh(tx, Some(timeline), context)?;
        Ok((context, relations))
    })
}
