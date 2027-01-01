//! M3 xét quan hệ có biên bị động tới trong cùng giao dịch với N2 hoặc Timeline. Không sửa quan hệ.
use super::*;
use crate::{
    common::{
        clock::{Clock, SystemClock},
        id::{ChapterId, ContextId},
    },
    contracts::{
        scene_change::{SceneChange, SceneChangeHook},
        timeline::v1::TimelineProvider,
    },
    foundation::n2_library::{
        NarrativeChange, NarrativeChangeHook, NarrativeKind,
        review::{ShiftReview, ShiftSubject, relation_shift_reviews},
    },
    modules::m03_rel::ranks::{Positions, read::active_chapters},
};
use graph::{Rules, positions_of};
use std::{
    any::Any,
    collections::{BTreeSet, HashMap, HashSet, hash_map::Entry},
};

/// Cổng Timeline của bên gọi. Ca dùng không có cổng thì để trống: việc của biên cảnh giữ nguyên.
pub(super) type Timeline<'a> = dyn for<'db> TimelineProvider<Transaction<'db>> + 'a;

/// Nhận mạch kể trước và sau khi ghi. Chuyển nguyên lỗi đọc và ghi để bên gọi quay lui.
pub struct RelationsShift<'a>(pub &'a Timeline<'a>);

const GAP: &str = "gap";
const CONFLICT: &str = "conflict";

/// Vì sao xét lại. Quyết định việc nào được mở, việc sẵn có thì luôn theo hiện trạng.
#[derive(Clone, Copy)]
enum Cause<'a> {
    /// Tác giả sửa quan hệ: không mở việc.
    Edited,
    /// Cảnh đổi chỗ: chỉ mở vì biên mất hoặc đảo.
    Scenes,
    /// Chương đổi, kèm thứ tự đọc trước lượt dời. Việc đang có ở quan hệ không bị động tới cũng
    /// được xét, chỉ để đóng khi hết lý do.
    Chapters(Option<&'a [Uuid]>),
    /// Xét lại cả ngữ cảnh. Không biết mâu thuẫn hay chỗ hở do đâu nên không mở việc vì chúng.
    Rechecked,
}
impl Cause<'_> {
    fn may_open(self, reason: &str) -> bool {
        match self {
            Self::Edited => false,
            Self::Scenes | Self::Rechecked => !matches!(reason, CONFLICT | GAP),
            Self::Chapters(_) => true,
        }
    }
}

// Truyện tắt Quan hệ thì không xét gì, lượt dời vẫn chạy.
fn readable(tx: &Transaction, context: ContextId) -> Result<Option<Uuid>, AppError> {
    let Some(scope) = story_scope(tx, context.0)? else {
        return Ok(None);
    };
    match require_features(tx, scope) {
        Ok(_) => Ok(Some(scope)),
        Err(e) if e.code == "module.off" => Ok(None),
        Err(e) => Err(e),
    }
}

impl NarrativeChangeHook for RelationsShift<'_> {
    /// Chỗ hở chỉ xét khi dời Chương, nên chỉ lượt dời mới cần thứ tự đọc cũ.
    fn before(
        &self,
        tx: &Transaction,
        context: ContextId,
        chapters: &[ChapterId],
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        if chapters.is_empty() || readable(tx, context)?.is_none() {
            return Ok(None);
        }
        Ok(Some(Box::new(active_chapters(tx, context.0)?)))
    }
    fn apply(&self, tx: &Transaction, change: &NarrativeChange) -> Result<(), AppError> {
        NarrativeChangeHook::apply_after(self, tx, change, None)
    }
    fn apply_after(
        &self,
        tx: &Transaction,
        change: &NarrativeChange,
        held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        let (NarrativeKind::Moved(chapters)
        | NarrativeKind::Archived(chapters)
        | NarrativeKind::Restored(chapters)) = &change.kind;
        let context = change.context_id;
        let Some(scope) = readable(tx, context)? else {
            return Ok(());
        };
        let scenes = match self.0.scenes_of_chapters(tx, context, chapters) {
            Ok(scenes) => scenes,
            Err(e) if e.code == "contract.provider_off" => vec![],
            Err(e) => return Err(e),
        };
        let chapters: Vec<_> = chapters.iter().map(|c| c.0).collect();
        let mut ids = HashSet::new();
        collect(tx, context, "chapter", &chapters, &mut ids)?;
        collect(tx, context, "scene", &scenes, &mut ids)?;
        let old = held.and_then(|held| held.downcast::<Vec<Uuid>>().ok());
        let cause = Cause::Chapters(old.as_ref().map(|old| old.as_slice()));
        sync(tx, Some(self.0), (scope, context), &ids, cause, change.now)
    }
}
impl SceneChangeHook for RelationsShift<'_> {
    fn apply(&self, tx: &Transaction, change: &SceneChange) -> Result<(), AppError> {
        let context = change.context_id;
        let Some(scope) = readable(tx, context)? else {
            return Ok(());
        };
        let mut ids = HashSet::new();
        collect(tx, context, "scene", change.scenes, &mut ids)?;
        let place = (scope, context);
        sync(tx, Some(self.0), place, &ids, Cause::Scenes, change.now)
    }
}
impl RelationsShift<'_> {
    /// Xét lại mọi quan hệ có khoảng của một ngữ cảnh khi không có lời báo, như sau khi nhập gói
    /// hoặc bật lại công cụ. Chạy lại khi không có gì đổi thì không ghi.
    /// Tắt `wiki.rel` thì không làm gì. Lỗi đọc, ghi trả nguyên để bên gọi quay lui.
    pub fn recalculate(
        &self,
        tx: &Transaction,
        context: ContextId,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let Some(scope) = readable(tx, context)? else {
            return Ok(());
        };
        let mut ids: HashSet<_> = tx
            .prepare(
                "SELECT DISTINCT relation_id FROM rel_spans WHERE context_id=?
                 AND (start_mode IN ('chapter','scene') OR end_mode IN ('chapter','scene'))",
            )?
            .query_map([context.to_bytes()], |row| uuid(row, 0))?
            .collect::<rusqlite::Result<_>>()?;
        ids.extend(
            relation_shift_reviews(tx, context)?
                .into_iter()
                .map(|r| r.relation),
        );
        let place = (scope, context);
        sync(tx, Some(self.0), place, &ids, Cause::Rechecked, now)
    }
}

/// Việc đang có theo kịp khi tác giả thêm, sửa, gỡ, lấy lại hoặc chuyển quan hệ; không mở việc mới.
/// Ca dùng nào ghi quan hệ cũng gọi, sau lần ghi cuối.
pub(super) fn refresh(
    tx: &Transaction,
    timeline: Option<&Timeline>,
    context: Uuid,
) -> Result<(), AppError> {
    let context = ContextId(context);
    let ids: HashSet<_> = relation_shift_reviews(tx, context)?
        .into_iter()
        .map(|r| r.relation)
        .collect();
    let Some(scope) = story_scope(tx, context.0)?.filter(|_| !ids.is_empty()) else {
        return Ok(());
    };
    let now = SystemClock::default().utc_now_ms()?;
    sync(tx, timeline, (scope, context), &ids, Cause::Edited, now)
}

/// Như `refresh`, cho mọi ngữ cảnh của một Truyện.
pub(super) fn refresh_scope(tx: &Transaction, scope: Uuid) -> Result<(), AppError> {
    let contexts = tx
        .prepare("SELECT context_id FROM contexts WHERE scope_id=?")?
        .query_map([scope.as_bytes()], |row| uuid(row, 0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for context in contexts {
        refresh(tx, None, context)?;
    }
    Ok(())
}

// Lọc ngay trên cột biên, không đọc quan hệ khác.
fn collect(
    tx: &Transaction,
    context: ContextId,
    column: &str,
    ids: &[Uuid],
    found: &mut HashSet<Uuid>,
) -> Result<(), AppError> {
    for batch in ids.chunks(500) {
        let list = (2..=batch.len() + 1)
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(",");
        let mut q = tx.prepare_cached(&format!(
            "SELECT DISTINCT relation_id FROM rel_spans WHERE context_id=?1
             AND (start_{column}_id IN ({list}) OR end_{column}_id IN ({list}))"
        ))?;
        let args = std::iter::once(context.to_bytes()).chain(batch.iter().map(|id| *id.as_bytes()));
        for id in q.query_map(rusqlite::params_from_iter(args), |row| uuid(row, 0))? {
            found.insert(id?);
        }
    }
    Ok(())
}

/// Các quan hệ đang hiện và chiếm chỗ ở một đầu bị giới hạn.
struct Group {
    relations: Vec<Relation>,
}
impl Group {
    fn load(tx: &Transaction, rules: &Rules, r: &Relation, end: Uuid) -> Result<Self, AppError> {
        let ids = tx
            .prepare_cached(
                "SELECT relation_id FROM rel_relations JOIN objects ON object_id=relation_id
                 WHERE context_id=?1 AND type_id=?2 AND (source_id=?3 OR target_id=?3)
                 AND lifecycle='active' AND presence='present' ORDER BY relation_id",
            )?
            .query_map(
                params![r.context.as_bytes(), r.type_id.as_bytes(), end.as_bytes()],
                |row| uuid(row, 0),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut relations = vec![];
        for id in ids {
            let item = load(tx, r.context, id)?;
            if rules.limited_ends(&item).contains(&end) && rules.counts(item.variant.as_deref()) {
                relations.push(item);
            }
        }
        Ok(Self { relations })
    }

    /// Khoảng theo Chương, tính cả hai đầu, xếp theo Chương đầu. Quan hệ không khoảng là suốt
    /// Truyện. Kèm cờ sai khi có lần giữ không xếp được, tức không biết chắc Chương nào trống.
    fn intervals(&self, order: &HashMap<Uuid, usize>) -> (Vec<Interval>, bool) {
        let mut result = vec![];
        let mut settled = true;
        for r in &self.relations {
            if r.spans.is_empty() {
                result.push(Interval {
                    first: 0,
                    last: usize::MAX,
                    relation: r.id,
                    span: r.id,
                });
            }
            for span in &r.spans {
                let Some((start, end)) = span.between() else {
                    continue;
                };
                let at = |b: &Bound| match b {
                    Bound::Chapter(c) => order.get(c).copied(),
                    Bound::Ongoing => Some(usize::MAX),
                    _ => None,
                };
                match (at(start), at(end)) {
                    (Some(first), Some(last)) if first <= last => result.push(Interval {
                        first,
                        last,
                        relation: r.id,
                        span: span.id,
                    }),
                    (Some(_), Some(_)) => {}
                    _ => settled = false,
                }
            }
        }
        result.sort_by_key(|i| (i.first, i.last));
        (result, settled)
    }

    /// Số quan hệ cùng lúc vượt số tối đa ở một Chương mà `id` có mặt.
    fn crowded(&self, order: &HashMap<Uuid, usize>, id: Uuid, max: i64) -> bool {
        let (all, _) = self.intervals(order);
        let mine: Vec<_> = all.iter().filter(|i| i.relation == id).collect();
        // Số người chỉ tăng ở Chương đầu của một khoảng.
        all.iter().map(|i| i.first).any(|at| {
            mine.iter().any(|i| i.covers(at))
                && all
                    .iter()
                    .filter(|i| i.covers(at))
                    .map(|i| i.relation)
                    .collect::<BTreeSet<_>>()
                    .len() as i64
                    > max
        })
    }

    /// Các cặp khoảng kề nhau có Chương trống ở giữa mà `id` là một bên.
    fn gaps(&self, order: &HashMap<Uuid, usize>, id: Uuid) -> Vec<[Uuid; 2]> {
        let (all, settled) = self.intervals(order);
        if !settled {
            return vec![];
        }
        let mut found = vec![];
        let mut last: Option<Interval> = None;
        for next in all {
            if let Some(last) = last
                && next.first > last.last.saturating_add(1)
                && [last.relation, next.relation].contains(&id)
            {
                found.push([last.span, next.span]);
            }
            if last.is_none_or(|last| next.last > last.last) {
                last = Some(next);
            }
        }
        found
    }

    /// Mọi lần giữ đều xếp được, tức biết chắc Chương nào trống, Chương nào trùng người.
    fn settled(&self, order: &HashMap<Uuid, usize>) -> bool {
        self.intervals(order).1
    }

    /// Hai khoảng này có Chương trống ở giữa theo thứ tự đọc đã cho, không kể bên nào đứng trước.
    fn open_between(&self, order: &HashMap<Uuid, usize>, pair: &[Uuid; 2]) -> bool {
        let (all, _) = self.intervals(order);
        let find = |span| all.iter().find(|i| i.span == span);
        let (Some(a), Some(b)) = (find(pair[0]), find(pair[1])) else {
            return false;
        };
        let (a, b) = if a.first <= b.first { (a, b) } else { (b, a) };
        let mut at = a.last;
        while let Some(next) = at.checked_add(1).filter(|next| *next < b.first) {
            match all.iter().filter(|i| i.covers(next)).map(|i| i.last).max() {
                Some(last) => at = last,
                None => return true,
            }
        }
        false
    }
}

#[derive(Clone, Copy)]
struct Interval {
    first: usize,
    last: usize,
    relation: Uuid,
    span: Uuid,
}
impl Interval {
    fn covers(&self, at: usize) -> bool {
        (self.first..=self.last).contains(&at)
    }
}

/// Kết quả xét một quan hệ.
enum Verdict {
    /// Chưa biết chắc lý do còn hay hết, như khi Timeline tắt: giữ việc như đang có.
    Keep,
    Reason(Option<&'static str>),
}

// Biên trên từng khoảng: mất chỗ trước, đảo đầu đuôi sau.
fn on_bounds(r: &Relation, positions: &Positions) -> Option<Verdict> {
    let bounds = || r.spans.iter().filter_map(Span::between);
    let each = || bounds().flat_map(|(start, end)| [start, end]);
    let missing = |chapter: bool| {
        each().any(|b| match b {
            Bound::Chapter(_) => chapter && positions.units(b).is_none(),
            Bound::Scene(_) => !chapter && positions.units(b).is_none(),
            _ => false,
        })
    };
    if missing(true) {
        return Some(Verdict::Reason(Some("boundary_missing")));
    }
    if positions.scenes_unknown() && each().any(|b| matches!(b, Bound::Scene(_))) {
        return Some(Verdict::Keep);
    }
    if missing(false) {
        return Some(Verdict::Reason(Some("boundary_missing")));
    }
    let reversed = |(start, end)| {
        let units = positions.units(start).zip(positions.units(end));
        units.is_some_and(|((first, _), (_, last))| first > last)
    };
    bounds()
        .any(reversed)
        .then_some(Verdict::Reason(Some("empty_range")))
}

// Mạch kể đọc đúng một lần cho mọi quan hệ. Không có quan hệ nào thì không đọc.
fn sync(
    tx: &Transaction,
    timeline: Option<&Timeline>,
    (scope, context): (Uuid, ContextId),
    ids: &HashSet<Uuid>,
    cause: Cause,
    now: UtcMs,
) -> Result<(), AppError> {
    let saved: HashMap<_, _> = relation_shift_reviews(tx, context)?
        .into_iter()
        .map(|r| (r.relation, r))
        .collect();
    let touched = ids;
    let mut ids: BTreeSet<_> = touched.iter().copied().collect();
    if matches!(cause, Cause::Chapters(_)) {
        ids.extend(saved.keys());
    }
    if ids.is_empty() {
        return Ok(());
    }
    let positions = Positions::read(tx, timeline, context.0, scope)?;
    let order = graph::order(tx, context.0)?;
    let old = match cause {
        Cause::Chapters(Some(old)) => Some(positions_of(old)),
        _ => None,
    };
    let mut rules = HashMap::new();
    for id in ids {
        let touched = touched.contains(&id);
        // Chỗ hở đã báo, kể cả khi lý do khác đang che nó.
        let was_open = saved.get(&id).is_some_and(|r| r.was_gap || r.reason == GAP);
        let review = |profile, reason: Option<&str>| ShiftReview {
            scope,
            context,
            profile,
            subject: ShiftSubject::Relation {
                id,
                was_gap: was_open && reason.is_some_and(|reason| reason != GAP),
            },
        };
        // Loại đang ở Lưu trữ thì mọi quan hệ của nó cũng ở đó.
        let active = tx
            .prepare_cached(
                "SELECT 1 FROM rel_relations r JOIN objects o ON o.object_id=r.relation_id
                 JOIN objects t ON t.object_id=r.type_id WHERE context_id=? AND relation_id=?
                 AND o.lifecycle='active' AND o.presence='present'
                 AND t.lifecycle='active' AND t.presence='present'",
            )?
            .exists([context.to_bytes(), *id.as_bytes()])?;
        if !active {
            // Đóng việc chỉ cần khóa, không dùng hồ sơ.
            review(Uuid::nil(), None).sync(tx, None, now, false)?;
            continue;
        }
        let r = load(tx, context.0, id)?;
        let rules = match rules.entry(r.type_id) {
            Entry::Occupied(known) => &*known.into_mut(),
            Entry::Vacant(new) => &*new.insert(graph::rules(tx, scope, r.type_id)?),
        };
        let ends = rules.limited_ends(&r);
        let verdict = match on_bounds(&r, &positions) {
            Some(verdict) => verdict,
            None => {
                let mut reason = None;
                if let Some(max) = rules.limit.filter(|_| rules.counts(r.variant.as_deref())) {
                    let groups = ends
                        .iter()
                        .map(|end| Group::load(tx, rules, &r, *end))
                        .collect::<Result<Vec<_>, _>>()?;
                    // Hở sẵn trước lượt dời thì không báo, trừ khi việc của chính chỗ hở đó đang có.
                    let open = |group: &Group, pair: &[Uuid; 2]| {
                        was_open
                            || old
                                .as_ref()
                                .filter(|_| touched)
                                .is_some_and(|old| !group.open_between(old, pair))
                    };
                    if groups.iter().any(|g| g.crowded(&order, id, max)) {
                        reason = Some(CONFLICT);
                    } else if max == 1
                        && groups
                            .iter()
                            .any(|g| g.gaps(&order, id).iter().any(|pair| open(g, pair)))
                    {
                        reason = Some(GAP);
                    }
                    // Biên của bên kia đang cất thì chưa biết chắc là đã hết lý do.
                    if !touched && reason.is_none() && !groups.iter().all(|g| g.settled(&order)) {
                        continue;
                    }
                }
                Verdict::Reason(reason)
            }
        };
        if let Verdict::Reason(reason) = verdict {
            // Quan hệ không bị động tới: việc tác giả đã đóng mà lý do còn thì để yên.
            if !touched && reason.is_some() && saved.get(&id).is_none_or(|r| !r.saved.is_open()) {
                continue;
            }
            let open = touched && reason.is_some_and(|reason| cause.may_open(reason));
            let profile = ends.first().copied().unwrap_or(r.source);
            review(profile, reason).sync(tx, reason, now, open)?;
        }
    }
    Ok(())
}
