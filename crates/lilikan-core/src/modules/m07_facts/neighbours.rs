//! Sửa, gỡ dữ kiện kéo theo bản ghi kề bên, trong một giao dịch và một Hoàn tác (phiếu P-G71).
//! Chuyển mốc của cả Chương ở `chapter_marks.rs` dùng chung kiểu thay đổi, dấu gửi lại và Hoàn tác.
//!
//! Lượt gửi trùng nhận ra bằng sự kiện mang `op_id`, kèm nguyên thay đổi đã trả. Sự kiện bị dọn theo
//! hạn giữ thì lượt gửi lại là lượt mới.
use super::storage::{CertainUnits, Chain, Removal, Rows, Series, mark_removed};
use super::*;
use crate::{
    common::breakpoint::breakpoint,
    foundation::n1_vault::core_events::{NewCoreEvent, append_core_event},
};
use serde_json::json;

const CHANGED: &str = "moc.fact_changed";

/// Nội dung một lượt sửa. Đổi được qua lại «chỉ trong Chương này» (hai biên cùng một Chương). `seen` là hiện trạng tác giả đã xem.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FactEdit {
    pub fact_id: Uuid,
    pub seen: FactSnapshot,
    pub value: String,
    pub start: Bound,
    pub end: Bound,
    /// Dời kèm chỗ kết thúc của bản ghi trước theo đầu mới. Trường nhiều điều thì không có tác dụng.
    pub with_neighbour: bool,
    /// Khi đổi sang «chỉ trong Chương này»: bản ghi vừa hết ở đầu cũ chạy tiếp tới bản ghi kế, không có
    /// thì còn tiếp diễn. Lượt sửa khác, và trường nhiều điều, thì không có tác dụng.
    #[serde(default)]
    pub extend_previous: bool,
}

/// Một hàng đã đổi. `removed` là hàng vừa bị đánh dấu gỡ, giữ nguyên giá trị và biên.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupRow {
    #[serde(flatten)]
    pub row: RowChange,
    pub removed: bool,
}

/// Các hàng đã đổi của một trường ở một hồ sơ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FactGroup {
    /// Hồ sơ sau chuyển hướng lúc ghi.
    pub profile_id: Uuid,
    pub attribute_code: String,
    pub rows: Vec<GroupRow>,
}

/// Kết quả một lượt có thể chạm nhiều hồ sơ và trường, đủ để hoàn tác bằng [`undo_facts`].
/// `groups` trống nghĩa là lượt đó không ghi gì.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FactsChange {
    pub context_id: ContextId,
    pub groups: Vec<FactGroup>,
}

impl FactsChange {
    /// Số bản ghi đã đổi, tính cả bản ghi vừa bị gỡ.
    pub fn count(&self) -> usize {
        self.groups.iter().map(|group| group.rows.len()).sum()
    }
}

/// Bản ghi khác giá trị sẽ cùng phủ một chỗ với bản ghi đang sửa.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OverlappedFact {
    pub fact_id: Uuid,
    pub value: Value,
    pub start: Bound,
    pub end: Bound,
}

/// Lượt sửa sẽ làm gì, chưa ghi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdatePreview {
    /// Bản ghi kề bên sẽ đổi chỗ kết thúc.
    pub neighbours: Vec<RowChange>,
    /// Giá trị sẽ bị chồng sau lượt sửa, theo ID. Không bản ghi nào trong số này tự bị gỡ.
    pub overlapped: Vec<OverlappedFact>,
    /// Bản ghi cùng mốc đầu sẽ được gỡ vì điều đang sửa thay nó, như khi ghi từ mốc đó.
    pub replaced: Vec<OverlappedFact>,
    /// Chỗ đang có bản ghi phủ mà sau lượt sửa thành trống, theo thứ tự kể.
    pub emptied: Vec<EmptiedSpan>,
}

/// Một đoạn đơn vị kể liền nhau, tính cả hai đầu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmptiedSpan {
    pub from: NarrativeUnit,
    pub to: NarrativeUnit,
}

fn changed_since() -> AppError {
    AppError::new("conflict.state").with_detail("fact changed")
}

fn broken<E>(_: E) -> AppError {
    AppError::new("internal.bug")
}

/// Thay đổi đã trả cho `op_id`. Cùng `op_id` mà khác nội dung trả conflict.state.
pub(super) fn replayed(
    tx: &Transaction,
    op_id: OpId,
    request: &Value,
) -> Result<Option<FactsChange>, AppError> {
    let payload: Option<String> = tx
        .query_row(
            "SELECT payload FROM core_events
             WHERE event_kind=?1 AND json_extract(payload,'$.op_id')=?2",
            params![CHANGED, op_id.0.to_string()],
            |r| r.get(0),
        )
        .optional()?;
    let Some(payload) = payload else {
        return Ok(None);
    };
    let mut payload: Value = serde_json::from_str(&payload).map_err(broken)?;
    if payload["request"] != *request {
        return Err(AppError::new("conflict.state").with_detail("operation id reused"));
    }
    serde_json::from_value(payload["change"].take())
        .map(Some)
        .map_err(broken)
}

/// Ghi dấu của một lượt đã đổi dữ liệu. Lượt không đổi gì thì chạy lại vẫn không đổi, không cần dấu.
pub(super) fn remember(
    tx: &Transaction,
    op_id: OpId,
    request: &Value,
    change: &FactsChange,
    now: UtcMs,
) -> Result<(), AppError> {
    if change.groups.is_empty() {
        return Ok(());
    }
    let scope = readable_story(tx, change.context_id, None)?;
    let payload = json!({ "op_id": op_id.0, "request": request, "change": change });
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: CHANGED,
            scope_id: Some(Uuid::from_bytes(scope)),
            context_id: Some(change.context_id.0),
            object_id: None,
            object_kind: None,
            payload: Some(&payload),
        },
        now,
    )?;
    Ok(())
}

// Hàng bị gỡ giữ nguyên biên cũ, để lấy lại riêng nó vẫn ra đúng khoảng tác giả đã ghi.
pub(super) fn remove(
    chain: &Chain,
    fact: &Fact,
    reason: Removal,
    now: UtcMs,
) -> Result<GroupRow, AppError> {
    let row = chain.rewrite(fact, None, fact.start, fact.end)?;
    mark_removed(chain.tx, fact.id, Some((now, reason)))?;
    Ok(GroupRow { row, removed: true })
}

fn kept_rows(rows: Vec<RowChange>) -> Vec<GroupRow> {
    rows.into_iter()
        .map(|row| GroupRow {
            row,
            removed: false,
        })
        .collect()
}

/// Một lượt sửa kéo theo những gì.
struct EditPlan<'f> {
    /// Chỗ kết thúc thật của bản ghi đang sửa.
    end: Bound,
    /// Chỗ kết thúc mới của các bản ghi khác.
    ends: Vec<(&'f Fact, Bound)>,
    /// Bản ghi cùng đầu bị điều đang sửa thay.
    replaced: Option<&'f Fact>,
}

impl Facts<'_, '_> {
    /// Như [`Self::update_fact`], và khi [`FactEdit::with_neighbour`] thì bản ghi trước kết thúc đúng ở
    /// đầu mới. Bản ghi mà đầu mới vượt qua hẳn thì giữ nguyên, xem [`Self::preview_update`].
    /// Đổi sang «chỉ trong Chương này»: theo [`FactEdit::extend_previous`]. Đổi ngược lại thành còn tiếp
    /// diễn: như [`Self::record_from`], bản ghi trước hết ở đầu này và bản ghi này chạy tới bản ghi kế.
    /// Gửi lại cùng `op_id` trả thay đổi cũ; khác nội dung trả conflict.state.
    pub fn update_fact_with_neighbours(
        &self,
        op_id: OpId,
        edit: &FactEdit,
        now: UtcMs,
    ) -> Result<FactsChange, AppError> {
        let v = self.view(true)?;
        let request = self.request("update", json!(edit));
        if let Some(change) = replayed(self.tx, op_id, &request)? {
            return Ok(change);
        }
        let Some(fact) = self.editable(&v, edit)? else {
            return Ok(self.change(&v, vec![]));
        };
        let chain = self.chain(&v);
        let others = chain.line(Some(fact.id))?;
        let plan = self.plan(&v, &chain, &others, &fact, edit)?;
        let mut rows = vec![];
        for (neighbour, end) in plan.ends {
            rows.push(chain.rewrite(neighbour, None, neighbour.start, end)?);
            breakpoint!("m7.neighbours.write");
        }
        let mut rows = kept_rows(rows);
        if let Some(replaced) = plan.replaced {
            rows.push(remove(&chain, replaced, Removal::Move, now)?);
            breakpoint!("m7.neighbours.write");
        }
        rows.extend(kept_rows(vec![chain.rewrite(
            &fact,
            Some(&edit.value),
            edit.start,
            plan.end,
        )?]));
        self.refresh(&v, now)?;
        let change = self.change(&v, rows);
        remember(self.tx, op_id, &request, &change, now)?;
        Ok(change)
    }

    /// Lượt sửa sẽ dời, thay bản ghi nào, chồng lên giá trị nào và để trống chỗ nào. Lỗi như lượt sửa
    /// thật.
    pub fn preview_update(&self, edit: &FactEdit) -> Result<UpdatePreview, AppError> {
        let v = self.view(true)?;
        let mut preview = UpdatePreview {
            neighbours: vec![],
            overlapped: vec![],
            replaced: vec![],
            emptied: vec![],
        };
        let Some(fact) = self.editable(&v, edit)? else {
            return Ok(preview);
        };
        let chain = self.chain(&v);
        let others = chain.line(Some(fact.id))?;
        let plan = self.plan(&v, &chain, &others, &fact, edit)?;
        let moved: HashMap<_, _> = plan
            .ends
            .iter()
            .map(|(neighbour, end)| (neighbour.id, *end))
            .collect();
        let replaced = plan.replaced.map(|fact| fact.id);
        // Điều chồng lên nhau ở trường nhiều điều, và khoảng bị bản ghi trọn một Chương đè, không phải mâu thuẫn.
        let compares = !self.is_many(&v) && !only_here(edit.start, plan.end);
        let value = storage::validate(&edit.value)?;
        let edited = CertainUnits::of(&v, edit.start, plan.end);
        let mut spans = vec![(edit.start, plan.end)];
        for other in &others {
            let end = moved.get(&other.id).copied().unwrap_or(other.end);
            let listed = || OverlappedFact {
                fact_id: other.id,
                value: other.value.clone(),
                start: other.start,
                end,
            };
            if replaced == Some(other.id) {
                preview.replaced.push(listed());
                continue;
            }
            spans.push((other.start, end));
            if end != other.end {
                let before = chain.snapshot(other)?;
                let after = FactSnapshot {
                    end,
                    ..before.clone()
                };
                preview.neighbours.push(RowChange {
                    fact_id: other.id,
                    before: Some(before),
                    after,
                });
            }
            let overlaps = edited
                .as_ref()
                .zip(CertainUnits::of(&v, other.start, end))
                .is_some_and(|(units, known)| units.meets(&known));
            if compares && overlaps && other.value != value {
                preview.overlapped.push(listed());
            }
        }
        let facts = self.load(v.profile)?;
        let alone = facts.iter().filter(|f| f.only_here() && f.id != fact.id);
        spans.extend(alone.map(|f| (f.start, f.end)));
        let before: Vec<_> = facts.iter().map(|f| (f.start, f.end)).collect();
        preview.emptied = emptied(&v, &before, &spans);
        Ok(preview)
    }

    /// Như [`Self::remove_fact`], và khi `extend_previous` thì bản ghi vừa hết ở đầu của bản ghi bị gỡ
    /// chạy tiếp tới bản ghi kế, không có thì còn tiếp diễn. Trường nhiều điều không kéo dài điều nào.
    /// Bản ghi đã gỡ từ trước thì thành công, không ghi. Gửi lại như [`Self::update_fact_with_neighbours`].
    pub fn remove_fact_with_neighbours(
        &self,
        op_id: OpId,
        id: Uuid,
        extend_previous: bool,
        now: UtcMs,
    ) -> Result<FactsChange, AppError> {
        let v = self.view(true)?;
        let request = self.request(
            "remove",
            json!({ "fact_id": id, "extend_previous": extend_previous }),
        );
        if let Some(change) = replayed(self.tx, op_id, &request)? {
            return Ok(change);
        }
        let fact = self.find(&v, id)?.ok_or_else(missing)?;
        if fact.removed_utc_ms.is_some() {
            return Ok(self.change(&v, vec![]));
        }
        let chain = self.chain(&v);
        let mut rows = vec![];
        if extend_previous && !self.is_many(&v) && !fact.only_here() {
            let others = chain.line(Some(id))?;
            for (previous, end) in run_on(&v, &chain, &others, fact.start) {
                rows.push(chain.rewrite(previous, None, previous.start, end)?);
                breakpoint!("m7.neighbours.write");
            }
        }
        let mut rows = kept_rows(rows);
        rows.push(remove(&chain, &fact, Removal::Author, now)?);
        self.refresh(&v, now)?;
        let change = self.change(&v, rows);
        remember(self.tx, op_id, &request, &change, now)?;
        Ok(change)
    }

    fn request(&self, kind: &str, content: Value) -> Value {
        json!({
            "kind": kind,
            "context_id": self.context_id,
            "profile_id": self.profile_id,
            "attribute_code": self.attribute_code,
            "content": content,
        })
    }

    fn change(&self, v: &View, rows: Vec<GroupRow>) -> FactsChange {
        let group = FactGroup {
            profile_id: v.profile,
            attribute_code: self.attribute_code.into(),
            rows,
        };
        FactsChange {
            context_id: self.context_id,
            groups: if group.rows.is_empty() {
                vec![]
            } else {
                vec![group]
            },
        }
    }

    fn editable(&self, v: &View, edit: &FactEdit) -> Result<Option<Fact>, AppError> {
        self.check_update(
            v,
            edit.fact_id,
            &edit.seen,
            &edit.value,
            (edit.start, edit.end),
            true,
        )
    }

    fn plan<'f>(
        &self,
        v: &View,
        chain: &Chain,
        others: &'f [Fact],
        fact: &Fact,
        edit: &FactEdit,
    ) -> Result<EditPlan<'f>, AppError> {
        let mut plan = EditPlan {
            end: edit.end,
            ends: vec![],
            replaced: None,
        };
        // Các điều của trường nhiều điều chạy song song nên không kéo theo nhau.
        if self.is_many(v) {
            return Ok(plan);
        }
        if only_here(edit.start, edit.end) {
            if edit.extend_previous && !fact.only_here() {
                plan.ends = run_on(v, chain, others, fact.start);
            }
            return Ok(plan);
        }
        let at = v.spot(edit.start);
        if fact.only_here() && edit.end == Bound::Ongoing && at.is_some() {
            let mut same = others.iter().filter(|other| v.spot(other.start) == at);
            plan.replaced = same.next();
            if same.next().is_some() {
                return Err(invalid("start", "invalid"));
            }
            plan.ends = chain.ends_before(others, edit.start)?;
            plan.end = chain.next_start(others, at).unwrap_or(Bound::Ongoing);
            return Ok(plan);
        }
        if edit.with_neighbour {
            plan.ends = self.moved_ends(v, chain, others, fact, edit)?;
        }
        Ok(plan)
    }

    // Chỗ kết thúc mới của các bản ghi trước, khi đầu của `fact` dời đi.
    fn moved_ends<'f>(
        &self,
        v: &View,
        chain: &Chain,
        others: &'f [Fact],
        fact: &Fact,
        edit: &FactEdit,
    ) -> Result<Vec<(&'f Fact, Bound)>, AppError> {
        let to = v.spot(edit.start);
        let from = v.spot(fact.start).filter(|_| !fact.only_here());
        if to.is_none() || from == to {
            return Ok(vec![]);
        }
        let mut ends = chain.ends_before(others, edit.start)?;
        // Dời về sau: bản ghi vừa hết ở đầu cũ chạy tiếp, nhưng không đè lên bản ghi đứng giữa.
        if from.is_some() && from < to {
            let next = chain.next_start(others, from);
            let end = next.filter(|b| v.spot(*b) < to).unwrap_or(edit.start);
            ends.extend(ending_at(v, others, from).map(|previous| (previous, end)));
        }
        Ok(ends)
    }
}

// Các khoảng bắt đầu trước một chỗ và hết đúng ở đó. Còn bản ghi khác bắt đầu ở chính chỗ ấy thì
// không có khoảng nào: chỗ ấy vẫn có điều mới, kéo dài là đè lên nó.
fn ending_at<'f>(v: &View, facts: &'f [Fact], at: Option<Spot>) -> impl Iterator<Item = &'f Fact> {
    let taken = facts.iter().any(|fact| v.spot(fact.start) == at);
    let ends_there = move |fact: &Fact| at.is_some() && !taken && v.spot(fact.end) == at;
    facts
        .iter()
        .filter(move |fact| ends_there(fact) && v.spot(fact.start) < at)
}

// Bản ghi vừa hết ở `start` chạy tiếp khi bản ghi bắt đầu ở đó rời đi: tới đầu chắc chắn kế tiếp, không
// có thì còn tiếp diễn.
fn run_on<'f>(v: &View, chain: &Chain, others: &'f [Fact], start: Bound) -> Vec<(&'f Fact, Bound)> {
    let at = v.spot(start);
    let end = chain.next_start(others, at).unwrap_or(Bound::Ongoing);
    ending_at(v, others, at)
        .map(|previous| (previous, end))
        .collect()
}

// Các đoạn có khoảng của `before` phủ mà không khoảng nào của `after` phủ.
fn emptied(v: &View, before: &[(Bound, Bound)], after: &[(Bound, Bound)]) -> Vec<EmptiedSpan> {
    let placed = |spans: &[(Bound, Bound)]| -> Vec<_> {
        let all = spans.iter().map(|&(start, end)| {
            let (first, after) = v.span(start, end);
            ((start, first), (end, after))
        });
        // Bản ghi trọn một Chương không còn trong mạch thì không phủ đâu cả.
        all.filter(|((start, first), (end, _))| !only_here(*start, *end) || first.is_some())
            .collect()
    };
    let (before, after) = (placed(before), placed(after));
    let last = v.last_unit();
    type Edge = (Bound, Option<u64>);
    let covered = |spans: &[(Edge, Edge)], i| {
        let outside =
            |&(start, end)| matches!(coverage_within(last, start, end, i), Coverage::Outside);
        !spans.iter().all(outside)
    };
    let mut found: Vec<EmptiedSpan> = vec![];
    for unit in &v.units {
        let i = unit.index.get();
        if !covered(&before, i) || covered(&after, i) {
            continue;
        }
        match found.last_mut() {
            Some(open) if open.to.index.get() + 1 == i => open.to = unit.clone(),
            _ => found.push(EmptiedSpan {
                from: unit.clone(),
                to: unit.clone(),
            }),
        }
    }
    found
}

pub(super) fn load_group(
    tx: &Transaction,
    context_id: ContextId,
    (profile, attribute): &(Uuid, String),
) -> Result<Vec<Fact>, AppError> {
    Fact::load(tx, context_id, Some(*profile), Some(attribute), Rows::All)
}

/// Trả mọi hàng của một lượt về như trước, kể cả hàng vừa bị gỡ. Có hàng đã đổi tiếp, hay hồ sơ đã gộp
/// đi, thì trả conflict.state và không ghi gì. Mọi hàng đã như trước thì thành công, không ghi.
/// Không kiểm lại biên cũ: nó có thể trỏ Chương đã vào Lưu trữ.
pub fn undo_facts<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    change: &FactsChange,
    now: UtcMs,
) -> Result<(), AppError> {
    let context_id = change.context_id;
    let mut v = context_view(tx, timeline, context_id)?;
    let (mut undone, mut applied) = (true, true);
    for group in &change.groups {
        let id = group.profile_id;
        if wiki.resolve(tx, ResolveRequest { id })? != id {
            return Err(changed_since());
        }
        let facts = load_group(tx, context_id, &(id, group.attribute_code.clone()))?;
        for row in &group.rows {
            let fact = facts.iter().find(|fact| fact.id == row.row.fact_id);
            let fact = fact.ok_or_else(changed_since)?;
            undone &= row.row.undone(fact);
            applied &= if row.removed {
                fact.removed_utc_ms.is_some() && row.row.after.matches(fact)
            } else {
                row.row.applied(fact)
            };
        }
    }
    if undone {
        return Ok(());
    }
    if !applied {
        return Err(changed_since());
    }
    for group in &change.groups {
        v.profile = group.profile_id;
        let chain = Chain {
            tx,
            context_id,
            view: &v,
            series: Series::Fact {
                profile: group.profile_id,
                attribute_code: &group.attribute_code,
            },
        };
        for GroupRow { row, removed } in &group.rows {
            match &row.before {
                Some(before) => chain.write(row.fact_id, before)?,
                None => mark_removed(tx, row.fact_id, Some((now, Removal::Undo)))?,
            }
            if *removed {
                mark_removed(tx, row.fact_id, None)?;
            }
            breakpoint!("m7.neighbours.undo");
        }
    }
    refresh_groups(tx, timeline, wiki, &mut v, change, now)
}

/// Mạch kể của một nhánh, chưa chọn hồ sơ và trường.
pub(super) fn context_view<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
) -> Result<View, AppError> {
    readable_story(tx, context_id, None)?;
    let (units, kept) = narrative_line(tx, timeline, context_id)?;
    Ok(View {
        profile: Uuid::nil(),
        units,
        kept,
        many: HashSet::new(),
    })
}

pub(super) fn refresh_groups<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    v: &mut View,
    change: &FactsChange,
    now: UtcMs,
) -> Result<(), AppError> {
    let story = readable_story(tx, change.context_id, None)?;
    let codes = change.groups.iter().map(|g| g.attribute_code.as_str());
    v.many = many_codes(tx, wiki, Uuid::from_bytes(story), codes)?;
    for group in &change.groups {
        v.profile = group.profile_id;
        Facts {
            tx,
            timeline,
            wiki,
            context_id: change.context_id,
            profile_id: group.profile_id,
            attribute_code: &group.attribute_code,
        }
        .refresh(v, now)?;
    }
    Ok(())
}
