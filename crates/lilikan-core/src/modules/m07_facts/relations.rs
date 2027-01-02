//! Quan hệ có hiệu lực tại mốc và giá trị đổi theo mốc của quan hệ (phiếu P-M68).
//!
//! Khoảng tồn tại là của M3, chỉ đọc qua `rel.v1`. M7 chỉ ghi giá trị trong khoảng đó.
use super::reader::Positions;
use super::storage::{Chain, Series};
use super::*;
use crate::common::UtcMs;
use crate::contracts::rel::v1::{
    Bound as SpanBound, BoundMode, Direction, RelationGetRequest, RelationItem, RelationProvider,
    RelationsOfRequest, Side, Span, TypesListRequest, counts_toward_limit,
};

/// Quan hệ phủ chắc chắn mốc tra, hoặc chưa xác định kèm lý do của biên.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationStatus {
    InEffect,
    Undetermined(&'static str),
}

/// Quan hệ tại mốc, nhìn từ hồ sơ được hỏi.
#[derive(Debug, PartialEq)]
pub struct RelationAt {
    pub relation_id: Uuid,
    pub type_id: Uuid,
    pub type_code: Option<String>,
    pub label: String,
    pub direction: Direction,
    pub other_id: Uuid,
    pub status: RelationStatus,
    /// Quá số lượng của loại tại mốc này. Mâu thuẫn giữa các giá trị nằm ở `value`.
    pub conflicting: bool,
    pub value: Status,
    pub state_ids: Vec<Uuid>,
}

type Relations<'a, 'db> = &'a dyn RelationProvider<Transaction<'db>>;
type Timeline<'a, 'db> = &'a dyn TimelineProvider<Transaction<'db>>;

fn module_off(mut error: AppError) -> AppError {
    if error.code == "contract.provider_off" {
        let key = error.detail.take().unwrap_or_else(|| "wiki.rel".into());
        return AppError::new("module.off").with_detail(key);
    }
    error
}

fn relations_of<'db>(
    tx: &Transaction<'db>,
    rel: Relations<'_, 'db>,
    context_id: ContextId,
    profile_id: Uuid,
) -> Result<Vec<RelationItem>, AppError> {
    let request = RelationsOfRequest {
        context_id,
        profile_id,
    };
    rel.relations_of(tx, request).map_err(module_off)
}

fn point(bound: &SpanBound) -> Result<Bound, AppError> {
    let broken = || AppError::new("internal.bug").with_detail("rel.v1 bound without its id");
    Ok(match bound.mode {
        BoundMode::Chapter => Bound::Chapter(ChapterId(bound.chapter_id.ok_or_else(broken)?)),
        BoundMode::Scene => Bound::Scene(bound.scene_id.ok_or_else(broken)?),
        BoundMode::World => Bound::World,
        BoundMode::Unknown => Bound::Unknown,
        BoundMode::Ongoing => Bound::Ongoing,
    })
}

/// Khoảng tồn tại xét tại một chỉ số, dùng chung cho mọi quan hệ của một lượt.
struct Existence {
    positions: Positions,
    last_unit: Option<u64>,
    at: u64,
}

impl Existence {
    fn new(view: &View, at: u64) -> Self {
        Self {
            positions: Positions::new(&view.units),
            last_unit: view.last_unit(),
            at,
        }
    }

    fn of(&self, spans: &[Span]) -> Result<Coverage, AppError> {
        // Không khai khoảng là suốt Truyện.
        if spans.is_empty() {
            return Ok(Coverage::Certain);
        }
        let mut found = Coverage::Outside;
        // «Trước truyện» không phủ Chương hay cảnh nào.
        for span in spans.iter().filter(|span| !span.before_story) {
            let start = point(&span.start)?;
            let end = point(&span.end)?;
            // M3 tính trọn Chương, cảnh cuối. Cộng một để thành biên nửa mở của M7.
            let after_end = self.positions.last(end).map(|i| i + 1);
            let extent = Extent {
                start: self.positions.first(start),
                end: after_end,
                sure: self.positions.last(start),
            };
            let coverage = coverage_within(self.last_unit, (start, end), extent, self.at);
            match (&found, &coverage) {
                (_, Coverage::Certain) => return Ok(coverage),
                (Coverage::Outside, _) => found = coverage,
                _ => {}
            }
        }
        Ok(found)
    }
}

/// Loại và chiều của các quan hệ phủ chắc chắn mốc tra, nhìn từ một hồ sơ.
type Certain = Vec<(Uuid, Direction)>;

/// Cùng phép đếm với M3 lúc ghi: cha mẹ nuôi không tính vào số tối đa.
fn takes_place(item: &RelationItem) -> bool {
    counts_toward_limit(item.type_code.as_deref(), item.variant.as_deref())
}

fn exceeds(certain: &Certain, type_id: Uuid, direction: Direction, max: i64) -> bool {
    let same = |peer: &&(Uuid, Direction)| **peer == (type_id, direction);
    certain.iter().filter(same).count() as i64 > max
}

/// Đếm ở các đầu mà loại giới hạn. Đầu bên kia phải hỏi lại `rel.v1`, mỗi hồ sơ một lần.
struct Crowding<'a, 'db> {
    tx: &'a Transaction<'db>,
    rel: Relations<'a, 'db>,
    context_id: ContextId,
    existence: &'a Existence,
    limits: HashMap<Uuid, (i64, Option<Side>)>,
    own: Certain,
    others: HashMap<Uuid, Certain>,
}

impl Crowding<'_, '_> {
    fn flags(&mut self, item: &RelationItem) -> Result<bool, AppError> {
        use Direction::{Both, In, Out};
        let Some(&(max, side)) = self.limits.get(&item.type_id) else {
            return Ok(false);
        };
        if !takes_place(item) {
            return Ok(false);
        }
        let (here, there) = match (item.direction, side) {
            // Loại không hướng đếm cả hai đầu, như M3 lúc ghi.
            (Both, _) | (_, None) => (true, true),
            (Out, Some(Side::Source)) | (In, Some(Side::Target)) => (true, false),
            (In, Some(Side::Source)) | (Out, Some(Side::Target)) => (false, true),
        };
        if here && exceeds(&self.own, item.type_id, item.direction, max) {
            return Ok(true);
        }
        if !there {
            return Ok(false);
        }
        if !self.others.contains_key(&item.other_id) {
            let mut certain = vec![];
            for peer in relations_of(self.tx, self.rel, self.context_id, item.other_id)? {
                if takes_place(&peer)
                    && matches!(self.existence.of(&peer.spans)?, Coverage::Certain)
                {
                    certain.push((peer.type_id, peer.direction));
                }
            }
            self.others.insert(item.other_id, certain);
        }
        let seen_from_there = match item.direction {
            In => Out,
            Out => In,
            Both => Both,
        };
        Ok(self
            .others
            .get(&item.other_id)
            .is_some_and(|c| exceeds(c, item.type_id, seen_from_there, max)))
    }
}

/// Quan hệ của hồ sơ còn hiệu lực hoặc chưa xác định tại mốc, xếp như `relations_of`.
/// Hồ sơ không có trong Truyện trả danh sách trống, mốc thiếu trả `notfound.object`,
/// tính năng tắt trả `module.off` kèm khóa đang tắt.
#[allow(clippy::too_many_arguments, reason = "chữ ký chốt ở phiếu P-M68")]
pub fn relations_at<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    rel: &dyn RelationProvider<Transaction<'db>>,
    context_id: ContextId,
    profile_id: Uuid,
    unit: Bound,
    phase: Phase,
    type_id: Option<Uuid>,
) -> Result<Vec<RelationAt>, AppError> {
    let story = readable_story(tx, context_id, None)?;
    let items = relations_of(tx, rel, context_id, profile_id)?;
    let view = View {
        profile: profile_id,
        units: narrative_units(tx, timeline, context_id)?,
        kept: Kept::default(),
        // Giá trị của quan hệ luôn là một giá trị.
        many: HashSet::new(),
    };
    let at = view.phase_index(unit, phase)?;
    let existence = Existence::new(&view, at);

    let mut found = vec![];
    let mut own = vec![];
    for item in items {
        if type_id.is_some_and(|wanted| wanted != item.type_id) {
            continue;
        }
        let status = match existence.of(&item.spans)? {
            Coverage::Outside => continue,
            Coverage::Possible(reason) => RelationStatus::Undetermined(reason),
            Coverage::Certain => {
                if takes_place(&item) {
                    own.push((item.type_id, item.direction));
                }
                RelationStatus::InEffect
            }
        };
        found.push((item, status));
    }

    let mut limits = HashMap::new();
    if !own.is_empty() {
        let scope_id = Uuid::from_bytes(story);
        for t in rel
            .types_list(tx, TypesListRequest { scope_id })
            .map_err(module_off)?
        {
            if let Some(max) = t.max_count {
                limits.insert(t.id, (max, t.max_side));
            }
        }
    }
    let mut crowding = Crowding {
        tx,
        rel,
        context_id,
        existence: &existence,
        limits,
        own,
        others: HashMap::new(),
    };
    found
        .into_iter()
        .map(|(item, status)| {
            let states = Series::Relation(item.relation_id).load(tx, context_id)?;
            let state = StateAt::pick(states.iter().map(|s| (s, s.coverage(&view, at))));
            Ok(RelationAt {
                conflicting: status == RelationStatus::InEffect && crowding.flags(&item)?,
                relation_id: item.relation_id,
                type_id: item.type_id,
                type_code: item.type_code,
                label: item.label,
                direction: item.direction,
                other_id: item.other_id,
                status,
                value: state.status,
                state_ids: state.fact_ids,
            })
        })
        .collect()
}

/// Dãy đơn vị và khoảng tồn tại của quan hệ nhận giá trị mới.
fn writable<'db>(
    tx: &Transaction<'db>,
    timeline: Timeline<'_, 'db>,
    rel: Relations<'_, 'db>,
    context_id: ContextId,
    relation_id: Uuid,
) -> Result<(View, Vec<Span>), AppError> {
    readable_story(tx, context_id, None)?;
    let request = RelationGetRequest {
        context_id,
        ids: vec![relation_id],
    };
    let found = rel.relation_get(tx, request).map_err(module_off)?;
    let source = found.relations.first().ok_or_else(missing)?.source_id;
    // `relation_get` trả cả quan hệ Lưu trữ hay có đầu Lưu trữ. Chỉ nhận thứ đọc lại thấy.
    let spans = relations_of(tx, rel, context_id, source)?
        .into_iter()
        .find(|item| item.relation_id == relation_id)
        .ok_or_else(missing)?
        .spans;
    let view = View {
        profile: source,
        units: narrative_units(tx, timeline, context_id)?,
        kept: Kept::default(),
        // Giá trị của quan hệ luôn là một giá trị.
        many: HashSet::new(),
    };
    Ok((view, spans))
}

fn start_inside(view: &View, spans: &[Span], start: Bound) -> Result<(), AppError> {
    let at = view.required(start, "start")?;
    if matches!(Existence::new(view, at).of(spans)?, Coverage::Outside) {
        return Err(invalid("start", "invalid"));
    }
    Ok(())
}

/// Ghi giá trị của quan hệ từ mốc này, cắt giá trị đang phủ như dữ kiện.
/// Mốc chắc chắn nằm ngoài khoảng tồn tại trả `input.invalid` (`start`), quan hệ không
/// đọc được trả `notfound.object`. Bên gọi phải hủy giao dịch khi có lỗi.
#[allow(clippy::too_many_arguments, reason = "chữ ký chốt ở phiếu P-M68")]
pub fn record_relation_from<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    rel: &dyn RelationProvider<Transaction<'db>>,
    context_id: ContextId,
    relation_id: Uuid,
    unit: Bound,
    value: &str,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let (view, spans) = writable(tx, timeline, rel, context_id, relation_id)?;
    start_inside(&view, &spans, unit)?;
    Chain {
        tx,
        context_id,
        view: &view,
        series: Series::Relation(relation_id),
    }
    .record_from(Uuid::new_v4(), value, unit, now)
    .map(|(id, _)| id)
}

/// Ghi khoảng độc lập, không tách giá trị khác. Lỗi như [`record_relation_from`],
/// cuối không sau đầu trả `input.invalid` (`end`).
#[allow(clippy::too_many_arguments, reason = "chữ ký chốt ở phiếu P-M68")]
pub fn record_relation_span<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    rel: &dyn RelationProvider<Transaction<'db>>,
    context_id: ContextId,
    relation_id: Uuid,
    start: Bound,
    end: Bound,
    value: &str,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let (view, spans) = writable(tx, timeline, rel, context_id, relation_id)?;
    // Đầu chưa rõ thì chưa chắc nằm ngoài.
    if start != Bound::Unknown {
        start_inside(&view, &spans, start)?;
    }
    Chain {
        tx,
        context_id,
        view: &view,
        series: Series::Relation(relation_id),
    }
    .record_span(Uuid::new_v4(), value, start, end, now)
    .map(|row| row.fact_id)
}
