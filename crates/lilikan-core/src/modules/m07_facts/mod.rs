//! M7 · Dữ kiện theo mốc (mã phần `m07_moc` trong danh mục).
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

mod change;
mod chapter_marks;
mod grid;
mod history;
mod shift;
pub use shift::FactsShift;
mod line;
mod merge;
mod neighbours;
mod package;
mod reader;
use reader::{Positions, Track};
mod relations;
mod review_places;
pub use review_places::FactReviewPlaces;
mod storage;
mod text_move;
pub use crate::contracts::facts::v1::Phase;
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, OpId, StoryId},
    },
    contracts::{
        ATTRIBUTE_CODE_BATCH_SIZE,
        timeline::v1::{
            NarrativeUnit, NarrativeUnitsRequest, TimelineProvider, UnitPlace, UnitPlacesRequest,
        },
        wiki::v1::{
            BaseValuesRequest, Lifecycle, ManyValueCodesRequest, ProfileGetRequest, ResolveRequest,
            WikiProvider,
        },
    },
    foundation::n6_framework::configuration::{ScopeTarget, read_scope_features},
};
pub use change::{FactChange, FactSnapshot, RowChange};
pub use chapter_marks::{ChapterFacts, count_chapter_facts, move_chapter_facts};
pub use grid::{Grid, GridBand, GridRequest, GridRow, read_grid};
pub use history::{HistoryItem, history};
use line::{Kept, Spot};
pub use merge::FactsMerge;
pub use neighbours::{
    EmptiedSpan, FactEdit, FactGroup, FactsChange, GroupRow, OverlappedFact, UpdatePreview,
    undo_facts,
};
pub use package::FactPackageCodec;
pub use reader::FactsReader;
pub use relations::{
    RelationAt, RelationStatus, record_relation_from, record_relation_span, relations_at,
};
use rusqlite::{OptionalExtension, Transaction, params};
pub use text_move::FactsTextMove;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use uuid::Uuid;

/// Biên lưu theo ID. Ba chế độ ngoài phạm vi chỉ dùng để báo lỗi đầu vào.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    Chapter(ChapterId),
    Scene(Uuid),
    Unknown,
    Ongoing,
    Anchor,
    World,
    Event,
}

/// Kết quả tra một thuộc tính đơn trị.
#[derive(Debug, PartialEq)]
pub enum Status {
    Value(Value),
    Undetermined(&'static str),
    Conflict,
    Empty,
}

/// Giữ đủ căn cứ kể cả khi gộp giá trị giống nhau.
#[derive(Debug, PartialEq)]
pub struct StateAt {
    pub status: Status,
    pub fact_ids: Vec<Uuid>,
}

/// Một điều của trường nhiều điều tại mốc. Các bản ghi cùng giá trị gộp làm một.
#[derive(Debug, PartialEq)]
pub struct StateItem {
    pub value: Value,
    /// Trống là chắc chắn.
    pub reason: Option<&'static str>,
    pub fact_ids: Vec<Uuid>,
}

/// Kết quả tra đủ phần của trường nhiều điều và giá trị nền.
#[derive(Debug, PartialEq)]
pub struct Reading {
    /// Ở trường nhiều điều là kết quả của điều đầu, kèm căn cứ của mọi điều.
    pub state: StateAt,
    /// Chỉ có ở trường nhiều điều: điều chắc chắn trước, rồi điều chưa rõ.
    pub items: Option<Vec<StateItem>>,
    /// Giá trị chung ghi ở hồ sơ. Trường nhiều điều: có ở mọi mốc. Trường một giá trị: chỉ có khi
    /// không bản ghi nào phủ mốc và chỗ đó không phải trống do gỡ.
    pub base: Option<Value>,
    /// Căn cứ có đầu ở Chương, cảnh đang Lưu trữ, nên đang tính từ đơn vị kể kế tiếp. Là một phần
    /// của `state.fact_ids`.
    pub uncertain_fact_ids: Vec<Uuid>,
    /// Chỗ này trống vì tác giả đã gỡ bản ghi phủ nó, trong khi trước đó còn bản ghi khác đang dùng.
    pub empty_after_remove: bool,
}

/// Phạm vi một thuộc tính trong giao dịch của bên gọi.
pub struct Facts<'a, 'db> {
    pub tx: &'a Transaction<'db>,
    pub timeline: &'a dyn TimelineProvider<Transaction<'db>>,
    pub wiki: &'a dyn WikiProvider<Transaction<'db>>,
    pub context_id: ContextId,
    pub profile_id: Uuid,
    pub attribute_code: &'a str,
}

fn invalid(field: &str, reason: &str) -> AppError {
    let mut e = AppError::new("input.invalid");
    e.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: reason.into(),
    }]);
    e
}
fn missing() -> AppError {
    AppError::new("notfound.object")
}

struct View {
    profile: Uuid,
    units: Vec<NarrativeUnit>,
    /// Chỗ của mục ở Lưu trữ. Trống ở phép tính chỉ nhận mục đang dùng.
    kept: Kept,
    /// Mã trường nhiều điều trong số các trường của lượt đọc hay ghi này.
    many: HashSet<String>,
}

/// Bản ghi «chỉ trong Chương này»: hai biên cùng một Chương, phủ trọn Chương đó.
fn only_here(start: Bound, end: Bound) -> bool {
    matches!((start, end), (Bound::Chapter(a), Bound::Chapter(b)) if a == b)
}

/// Khoảng nửa mở của một bản ghi, tính theo đơn vị kể. Trống là biên không có vị trí.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Extent {
    start: Option<u64>,
    end: Option<u64>,
    /// Chưa rõ đến đâu thì chắc chắn tới hết đơn vị này: đơn vị cuối của Chương bắt đầu, hoặc đúng cảnh
    /// bắt đầu.
    sure: Option<u64>,
}

// Quy hai biên về khoảng nửa mở. `last` là đơn vị cuối của một Chương.
// Biên ở Lưu trữ lấy chỗ trong `kept`, trừ bản ghi trọn một Chương: Chương cất thì nó không phủ đâu cả.
fn span(
    start: Bound,
    end: Bound,
    kept: Option<&Kept>,
    first: impl Fn(Bound) -> Option<u64>,
    last: impl Fn(Bound) -> Option<u64>,
) -> Extent {
    let sure = last(start);
    if only_here(start, end) {
        return Extent {
            start: first(start),
            end: sure.map(|i| i + 1),
            sure,
        };
    }
    let at = |b| first(b).or_else(|| kept?.index(b));
    let from = at(start);
    Extent {
        start: from,
        end: at(end),
        sure: sure.or(from),
    }
}

impl View {
    // Chương bắt đầu ở đơn vị đầu tiên. Cảnh chưa có bản văn chưa xếp được.
    fn index(&self, b: Bound) -> Option<u64> {
        self.units
            .iter()
            .find(|u| match b {
                Bound::Chapter(c) => u.chapter_id == Some(c),
                Bound::Scene(s) => u.chapter_id.is_some() && u.scene_id == Some(s),
                _ => false,
            })
            .map(|u| u.index.get())
    }
    /// Chỗ của biên trong mạch kể, kể cả khi nó ở Lưu trữ. Dùng để so trước sau.
    fn spot(&self, b: Bound) -> Option<Spot> {
        self.index(b).map(Spot::live).or_else(|| self.kept.spot(b))
    }
    fn span(&self, start: Bound, end: Bound) -> Extent {
        self.span_with(start, end, Some(&self.kept))
    }
    /// Như [`Self::span`], biên ở Lưu trữ thì không có vị trí.
    fn live_span(&self, start: Bound, end: Bound) -> Extent {
        self.span_with(start, end, None)
    }
    fn span_with(&self, start: Bound, end: Bound, kept: Option<&Kept>) -> Extent {
        span(start, end, kept, |b| self.index(b), |b| self.last_index(b))
    }
    // Chương tính tới đơn vị cuối của nó; cảnh là chính nó.
    fn last_index(&self, b: Bound) -> Option<u64> {
        match b {
            Bound::Chapter(c) => self
                .units
                .iter()
                .rfind(|u| u.chapter_id == Some(c))
                .map(|u| u.index.get()),
            _ => self.index(b),
        }
    }
    fn required(&self, b: Bound, field: &str) -> Result<u64, AppError> {
        match b {
            Bound::Chapter(_) | Bound::Scene(_) => self.index(b).ok_or_else(missing),
            Bound::Unknown | Bound::Ongoing => Err(invalid(field, "invalid")),
            _ => Err(invalid(field, "mode_not_supported")),
        }
    }
    // Tra tại một Chương là tra tới hết Chương: trước là hết Chương liền trước, sau là đầu Chương kế.
    // Đường ghi vẫn tính Chương từ đơn vị đầu, xem `index`.
    fn phase_index(&self, unit: Bound, phase: Phase) -> Result<u64, AppError> {
        let first = self.required(unit, "unit_ref")?;
        let last = self.last_index(unit).unwrap_or(first);
        Ok(match phase {
            Phase::Before => first - 1,
            Phase::During => last,
            Phase::After => last + 1,
        })
    }
    fn last_unit(&self) -> Option<u64> {
        self.units.last().map(|u| u.index.get())
    }
}
/// Một giá trị theo mốc. Với giá trị của quan hệ, `subject` là ID quan hệ và
/// `attribute_code` trống.
struct Fact {
    subject: Uuid,
    attribute_code: String,
    id: Uuid,
    start: Bound,
    end: Bound,
    value: Value,
    removed_utc_ms: Option<UtcMs>,
}
enum Coverage {
    Outside,
    Certain,
    Possible(&'static str),
}

impl Fact {
    fn coverage(&self, v: &View, i: u64) -> Coverage {
        let extent = v.span(self.start, self.end);
        if self.nowhere(extent.start) {
            return Coverage::Outside;
        }
        coverage_within(v.last_unit(), (self.start, self.end), extent, i)
    }
    fn only_here(&self) -> bool {
        only_here(self.start, self.end)
    }
    // Chương của bản ghi «chỉ trong Chương này» không còn trong mạch thì bản ghi không phủ đâu cả,
    // không làm Chương khác thành chưa xác định.
    fn nowhere(&self, start: Option<u64>) -> bool {
        self.only_here() && start.is_none()
    }
}

// Dùng khi mốc tra có thể nằm sau đơn vị cuối: ở đó cả biên theo mạch kể đã mất cũng
// không thể phủ. Thời gian thế giới không theo mạch kể nên vẫn chưa xác định.
fn coverage_within(
    last_unit: Option<u64>,
    bounds: (Bound, Bound),
    extent: Extent,
    i: u64,
) -> Coverage {
    if matches!(bounds.1, Bound::Chapter(_) | Bound::Scene(_))
        && last_unit.is_some_and(|last| i > last)
    {
        return Coverage::Outside;
    }
    coverage_at(bounds, extent, i)
}

// Hai đường đọc dùng chung quy tắc phủ sau khi quy biên về vị trí.
fn coverage_at((start_mode, end_mode): (Bound, Bound), extent: Extent, i: u64) -> Coverage {
    let Extent { start, end, sure } = extent;
    if start.is_some_and(|s| s > i) || end.is_some_and(|e| i >= e) {
        return Coverage::Outside;
    }
    let lost = |mode, index: Option<u64>| {
        index.is_none() && !matches!(mode, Bound::Unknown | Bound::Ongoing | Bound::World)
    };
    if lost(start_mode, start) || lost(end_mode, end) {
        return Coverage::Possible("boundary_missing");
    }
    // Chỉ khoảng tồn tại của quan hệ có biên này, chờ Lịch. Dữ kiện không đọc chế độ `world`.
    if start_mode == Bound::World || end_mode == Bound::World {
        return Coverage::Possible("world_time");
    }
    if start.is_none() || (end_mode == Bound::Unknown && sure.is_none_or(|sure| i > sure)) {
        return Coverage::Possible("uncertain_boundary");
    }
    Coverage::Certain
}
impl Facts<'_, '_> {
    fn view(&self, writing: bool) -> Result<View, AppError> {
        View::read(
            self.tx,
            self.timeline,
            self.wiki,
            self.context_id,
            self.profile_id,
            Some(self.attribute_code),
            writing,
        )
    }
}

// Truyện của nhánh, sau khi kiểm công tắc và mã thuộc tính. Dùng chung cho mọi đường đọc và ghi.
fn readable_story(
    tx: &Transaction,
    context_id: ContextId,
    attribute_code: Option<&str>,
) -> Result<[u8; 16], AppError> {
    let story = tx
        .query_row(
            "SELECT scope_id FROM contexts WHERE context_id=?",
            [context_id.to_bytes()],
            |r| r.get::<_, [u8; 16]>(0),
        )
        .optional()?
        .ok_or_else(missing)?;
    let features = read_scope_features(tx, ScopeTarget::Story(StoryId::from_bytes(story)))?;
    if !features.get("wiki.time").is_some_and(|f| f.value) {
        return Err(AppError::new("module.off").with_detail("wiki.time"));
    }
    if let Some(code) = attribute_code {
        let code = code.as_bytes();
        if code.len() > 64
            || !code.first().is_some_and(u8::is_ascii_lowercase)
            || !code
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.'))
        {
            return Err(invalid("attribute_code", "invalid"));
        }
    }
    Ok(story)
}

fn narrative_units<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
) -> Result<Vec<NarrativeUnit>, AppError> {
    timeline
        .narrative_units(
            tx,
            NarrativeUnitsRequest {
                context_id,
                from_chapter_id: None,
                to_chapter_id: None,
            },
        )
        .map_err(timeline_off)
}

fn timeline_off(error: AppError) -> AppError {
    if error.code == "contract.provider_off" {
        AppError::new("module.off").with_detail("tl.lin")
    } else {
        error
    }
}

/// Đơn vị kể đang dùng cùng chỗ của các mục ở Lưu trữ, từ một lượt đọc.
fn narrative_line<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
) -> Result<(Vec<NarrativeUnit>, Kept), AppError> {
    let places = timeline
        .unit_places(tx, UnitPlacesRequest { context_id })
        .map_err(timeline_off)?;
    Ok(line::split(places))
}

/// Mã «nhiều điều» trong số các mã được hỏi, hỏi Wiki theo lô. Không hỏi gì khi không có mã nào.
fn many_codes<'db, 'c>(
    tx: &Transaction<'db>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    scope_id: Uuid,
    codes: impl IntoIterator<Item = &'c str>,
) -> Result<HashSet<String>, AppError> {
    let codes: BTreeSet<_> = codes.into_iter().collect();
    let codes: Vec<_> = codes.into_iter().map(String::from).collect();
    let mut many = HashSet::new();
    for batch in codes.chunks(*ATTRIBUTE_CODE_BATCH_SIZE.end()) {
        let codes = batch.to_vec();
        many.extend(wiki.many_value_codes(tx, ManyValueCodesRequest { scope_id, codes })?);
    }
    Ok(many)
}

impl View {
    /// Để trống `attribute_code` thì bên gọi tự hỏi cờ «nhiều điều» của các trường nó đọc.
    fn read<'db>(
        tx: &Transaction<'db>,
        timeline: &dyn TimelineProvider<Transaction<'db>>,
        wiki: &dyn WikiProvider<Transaction<'db>>,
        context_id: ContextId,
        profile_id: Uuid,
        attribute_code: Option<&str>,
        writing: bool,
    ) -> Result<Self, AppError> {
        let story = readable_story(tx, context_id, attribute_code)?;
        let check = |id: Uuid, active: bool| -> Result<(), AppError> {
            tx.query_row(
                "SELECT 1 FROM objects
                 WHERE object_id=? AND kind='wiki_profile' AND owner_scope_id=?
                   AND presence='present' AND lifecycle!='purged_stub'
                   AND (NOT ? OR lifecycle='active')",
                params![id.as_bytes(), story, active],
                |_| Ok(()),
            )
            .optional()?
            .ok_or_else(missing)
        };
        check(profile_id, false)?;
        let profile = wiki.resolve(tx, ResolveRequest { id: profile_id })?;
        check(profile, writing)?;
        let found = wiki.profile_get(tx, ProfileGetRequest { ids: vec![profile] })?;
        if !found
            .profiles
            .iter()
            .any(|p| p.id == profile && (!writing || p.lifecycle == Lifecycle::Active))
        {
            return Err(missing());
        }
        let (units, kept) = narrative_line(tx, timeline, context_id)?;
        let many = many_codes(tx, wiki, Uuid::from_bytes(story), attribute_code)?;
        Ok(View {
            profile,
            units,
            kept,
            many,
        })
    }
}

impl StateAt {
    // Tra tại mốc và tìm theo khoảng cùng chọn kết quả ở đây. Bản ghi vào theo thứ tự ID.
    // Bản ghi «chỉ trong Chương này» thắng mọi khoảng đang phủ, nên khoảng bị đè không là căn cứ.
    fn pick<'f>(facts: impl Iterator<Item = (&'f Fact, Coverage)>) -> Self {
        let mut facts: Vec<_> = facts
            .filter(|(_, coverage)| !matches!(coverage, Coverage::Outside))
            .collect();
        if facts.iter().any(|(fact, _)| fact.only_here()) {
            facts.retain(|(fact, _)| fact.only_here());
        }
        let mut fact_ids = Vec::new();
        let mut value = None;
        let mut conflict = false;
        let mut reason = None;
        for (fact, coverage) in facts {
            match coverage {
                Coverage::Outside => continue,
                Coverage::Possible(r) => {
                    reason.get_or_insert(r);
                }
                Coverage::Certain if fact.value.is_null() => {
                    reason.get_or_insert("author_undecided");
                }
                Coverage::Certain => {
                    if value.is_some_and(|prev| prev != &fact.value) {
                        conflict = true
                    }
                    value = Some(&fact.value)
                }
            }
            fact_ids.push(fact.id)
        }
        let status = if conflict {
            Status::Conflict
        } else if let Some(r) = reason {
            Status::Undetermined(r)
        } else {
            value.map_or(Status::Empty, |v| Status::Value(v.clone()))
        };
        Self { status, fact_ids }
    }

    fn of_items(items: &[StateItem]) -> Self {
        let mut fact_ids: Vec<_> = items.iter().flat_map(|i| &i.fact_ids).copied().collect();
        fact_ids.sort_unstable();
        let status = match items.first() {
            None => Status::Empty,
            Some(StateItem {
                reason: Some(reason),
                ..
            }) => Status::Undetermined(reason),
            Some(item) => Status::Value(item.value.clone()),
        };
        Self { status, fact_ids }
    }
}

// Mỗi giá trị khác nhau là một điều. Có một bản ghi phủ chắc chắn thì điều đó chắc chắn.
// Bản ghi vào theo thứ tự ID, kèm vị trí mốc đầu.
fn items<'f>(facts: impl Iterator<Item = (&'f Fact, Coverage, Option<u64>)>) -> Vec<StateItem> {
    type Order = (bool, Option<u64>);
    let mut found: Vec<(Order, StateItem)> = vec![];
    let mut known = HashMap::new();
    for (fact, coverage, start) in facts {
        let reason = match coverage {
            Coverage::Outside => continue,
            Coverage::Possible(reason) => Some(reason),
            Coverage::Certain => fact.value.is_null().then_some("author_undecided"),
        };
        let order = (reason.is_some(), start);
        let at = *known
            .entry(fact.value.to_string())
            .or_insert_with(|| found.len());
        match found.get_mut(at) {
            Some((best, item)) => {
                if order < *best {
                    *best = order;
                    item.reason = reason;
                }
                item.fact_ids.push(fact.id);
            }
            None => found.push((
                order,
                StateItem {
                    value: fact.value.clone(),
                    reason,
                    fact_ids: vec![fact.id],
                },
            )),
        }
    }
    found.sort_by_key(|(order, item)| (*order, item.fact_ids.first().copied()));
    found.into_iter().map(|(_, item)| item).collect()
}

impl Facts<'_, '_> {
    /// Tra theo thứ tự hiện tại. Lỗi phạm vi và tính năng theo P-M47, mốc thiếu trả notfound.object.
    pub fn state_at(&self, unit: Bound, phase: Phase) -> Result<StateAt, AppError> {
        Ok(self.read_at(unit, phase)?.state)
    }

    /// Như [`Self::state_at`], kèm từng điều của trường nhiều điều, giá trị chung và các dấu.
    pub fn read_at(&self, unit: Bound, phase: Phase) -> Result<Reading, AppError> {
        let v = self.view(false)?;
        let i = v.phase_index(unit, phase)?;
        let profiles = [v.profile];
        let bases = self.wiki.base_values(
            self.tx,
            BaseValuesRequest {
                profile_ids: profiles.to_vec(),
                codes: vec![self.attribute_code.into()],
            },
        )?;
        let facts = Fact::load_readable(self.tx, self.context_id, &profiles, self.attribute_code)?;
        let track = Track::new(
            facts,
            &Positions::new(&v.units),
            &v.kept,
            v.last_unit(),
            self.is_many(&v),
            bases.into_iter().next().map(|base| base.value),
        );
        Ok(track.reading(i))
    }
}

#[cfg(test)]
mod tests;
