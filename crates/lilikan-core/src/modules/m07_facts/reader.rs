//! Bên cung cấp hợp đồng đọc `moc.v1` (phiếu P-M59).
use super::storage::Rows;
use super::*;
use crate::contracts::{ID_BATCH_SIZE, facts::v1 as facts};
use std::collections::{BTreeMap, BTreeSet};

/// Đọc dữ kiện theo thứ tự kể của Timeline và chuyển hướng của Wiki do bên gọi nối vào.
pub struct FactsReader<'a, T, W> {
    /// Nguồn thứ tự kể.
    pub timeline: &'a T,
    /// Nguồn hồ sơ và chuyển hướng gộp.
    pub wiki: &'a W,
}

impl<'tx, T, W> facts::FactsProvider<Transaction<'tx>> for FactsReader<'_, T, W>
where
    T: TimelineProvider<Transaction<'tx>>,
    W: WikiProvider<Transaction<'tx>>,
{
    fn state_at(
        &self,
        tx: &Transaction<'tx>,
        request: facts::StateAtRequest,
    ) -> Result<facts::StateAt, AppError> {
        let unit = unit(request.chapter_id, request.scene_id, "chapter_id")?;
        Facts {
            tx,
            timeline: self.timeline,
            wiki: self.wiki,
            context_id: request.context_id,
            profile_id: request.profile_id,
            attribute_code: &request.attribute_code,
        }
        .read_at(unit, request.phase)
        .and_then(TryInto::try_into)
        .map_err(provider_off)
    }

    fn fact_history(
        &self,
        tx: &Transaction<'tx>,
        request: facts::FactHistoryRequest,
    ) -> Result<Vec<facts::FactItem>, AppError> {
        history(
            tx,
            self.timeline,
            self.wiki,
            request.context_id,
            request.profile_id,
            request.attribute_code.as_deref(),
            false,
        )
        .map_err(provider_off)?
        .into_iter()
        .map(TryInto::try_into)
        .collect()
    }

    fn states_query(
        &self,
        tx: &Transaction<'tx>,
        request: facts::StatesQueryRequest,
    ) -> Result<facts::StatesQueryResult, AppError> {
        let from = unit(
            request.from_chapter_id,
            request.from_scene_id,
            "from_chapter_id",
        )?;
        let to = unit(request.to_chapter_id, request.to_scene_id, "to_chapter_id")?;
        let attribute_code = Some(request.attribute_code.as_str());
        let story = readable_story(tx, request.context_id, attribute_code).map_err(provider_off)?;
        let scope = Uuid::from_bytes(story);
        let many = !many_codes(tx, self.wiki, scope, attribute_code)?.is_empty();
        let (units, kept) =
            narrative_line(tx, self.timeline, request.context_id).map_err(provider_off)?;
        let positions = Positions::new(&units);
        let first = positions.first(from).ok_or_else(missing)?;
        let last = positions.last(to).ok_or_else(missing)?;
        if first > last {
            let field = match to {
                Bound::Scene(_) => "to_scene_id",
                _ => "to_chapter_id",
            };
            return Err(invalid(field, "invalid"));
        }

        // Ở trường nhiều điều, mỗi điều có đoạn riêng nên tính riêng từng giá trị.
        let mut series = BTreeMap::<_, Vec<_>>::new();
        for fact in Fact::load(tx, request.context_id, None, attribute_code, Rows::InUse)? {
            let item = many.then(|| fact.value.to_string());
            series
                .entry((fact.subject, item))
                .or_default()
                .push(Placed::new(fact, &positions, &kept));
        }
        let mut result = facts::StatesQueryResult {
            hits: vec![],
            unresolved: vec![],
        };
        for (&(profile, _), placed) in &series {
            let runs = runs(placed, first, last, many);
            if runs
                .iter()
                .any(|r| matches!(r.state.status, Status::Undetermined(_) | Status::Conflict))
            {
                result.unresolved.push(profile);
            }
            let found = match request.mode {
                facts::QueryMode::Changed => changes(&runs),
                facts::QueryMode::Sometime => stretches(&runs),
                facts::QueryMode::Throughout => {
                    let mut whole = stretches(&runs);
                    whole.retain(|s| (s.from, s.to) == (first, last));
                    whole
                }
            };
            result.hits.extend(
                found
                    .into_iter()
                    .filter(|s| {
                        request
                            .value
                            .as_ref()
                            .is_none_or(|wanted| wanted == s.value)
                    })
                    .map(|s| facts::StateHit {
                        profile_id: profile,
                        value: s.value.clone(),
                        from_index: s.from,
                        to_index: s.to,
                        fact_ids: s.fact_ids.into_iter().collect(),
                    }),
            );
        }
        // Chỉ hỏi Wiki về hồ sơ có trong kết quả.
        let mut ids: Vec<_> = result.unresolved.clone();
        ids.extend(result.hits.iter().map(|h| h.profile_id));
        ids.sort_unstable();
        ids.dedup();
        let current = self.current_profiles(tx, &ids)?;
        result.unresolved.dedup();
        result.unresolved.retain(|id| current.contains(id));
        result.hits.retain(|h| current.contains(&h.profile_id));
        result.hits.sort_by_key(|h| (h.from_index, h.profile_id));
        Ok(result)
    }
}

impl<T, W> FactsReader<'_, T, W> {
    // Hồ sơ đã gộp vẫn `active` ở sổ đối tượng, chỉ nhận ra qua thẻ đã đi theo chuyển hướng.
    fn current_profiles<'tx>(
        &self,
        tx: &Transaction<'tx>,
        ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, AppError>
    where
        W: WikiProvider<Transaction<'tx>>,
    {
        let mut current = HashSet::new();
        for batch in ids.chunks(*ID_BATCH_SIZE.end()) {
            let ids = batch.to_vec();
            let found = self.wiki.profile_get(tx, ProfileGetRequest { ids })?;
            current.extend(
                found
                    .profiles
                    .into_iter()
                    .filter(|p| p.redirected_from.is_none() && p.lifecycle == Lifecycle::Active)
                    .map(|p| p.id),
            );
        }
        Ok(current)
    }
}

fn provider_off(mut error: AppError) -> AppError {
    if error.code == "module.off" {
        let detail = error.detail.take();
        error = AppError::new("contract.provider_off");
        error.detail = detail;
    }
    error
}

fn unit(chapter: Option<ChapterId>, scene: Option<Uuid>, field: &str) -> Result<Bound, AppError> {
    match (chapter, scene) {
        (Some(chapter), None) => Ok(Bound::Chapter(chapter)),
        (None, Some(scene)) => Ok(Bound::Scene(scene)),
        (None, None) => Err(invalid(field, "required")),
        (Some(_), Some(_)) => Err(invalid(field, "invalid")),
    }
}

/// Bảng tra vị trí dựng một lần cho cả lượt, cùng quy tắc với `View::index`.
pub(super) struct Positions {
    chapters: HashMap<ChapterId, (u64, u64)>,
    scenes: HashMap<Uuid, u64>,
}

impl Positions {
    pub(super) fn new(units: &[NarrativeUnit]) -> Self {
        let mut table = Self {
            chapters: HashMap::new(),
            scenes: HashMap::new(),
        };
        for unit in units {
            // Cảnh chưa có bản văn chưa xếp được.
            let Some(chapter) = unit.chapter_id else {
                continue;
            };
            let i = unit.index.get();
            table.chapters.entry(chapter).or_insert((i, i)).1 = i;
            if let Some(scene) = unit.scene_id {
                table.scenes.entry(scene).or_insert(i);
            }
        }
        table
    }

    pub(super) fn first(&self, bound: Bound) -> Option<u64> {
        match bound {
            Bound::Chapter(id) => self.chapters.get(&id).map(|(first, _)| *first),
            Bound::Scene(id) => self.scenes.get(&id).copied(),
            _ => None,
        }
    }

    // Chương ở cuối khoảng tính tới hết Chương; cảnh là chính nó.
    pub(super) fn last(&self, bound: Bound) -> Option<u64> {
        match bound {
            Bound::Chapter(id) => self.chapters.get(&id).map(|(_, last)| *last),
            _ => self.first(bound),
        }
    }
}

struct Placed {
    extent: Extent,
    /// Đầu ở Chương, cảnh đang Lưu trữ nên đang tính từ đơn vị kế tiếp.
    moved_start: bool,
    fact: Fact,
}

impl Placed {
    fn new(fact: Fact, positions: &Positions, kept: &Kept) -> Self {
        let extent = span(
            fact.start,
            fact.end,
            Some(kept),
            |b| positions.first(b),
            |b| positions.last(b),
        );
        Self {
            extent,
            moved_start: kept.spot(fact.start).is_some(),
            fact,
        }
    }

    // `last_unit` là đơn vị cuối của mạch kể; mốc tra có thể nằm ngay sau nó.
    fn coverage(&self, last_unit: Option<u64>, i: u64) -> Coverage {
        if self.fact.nowhere(self.extent.start) {
            return Coverage::Outside;
        }
        let bounds = (self.fact.start, self.fact.end);
        coverage_within(last_unit, bounds, self.extent, i)
    }

    // Đầu còn trong mạch kể, để xếp thứ tự các điều.
    fn live_start(&self) -> Option<u64> {
        self.extent.start.filter(|_| !self.moved_start)
    }

    // Cách phủ chỉ đổi tại đầu, ngay sau chỗ còn chắc chắn khi chưa rõ đến đâu, và tại cuối.
    fn turns(&self) -> impl Iterator<Item = u64> {
        let Extent { start, end, sure } = self.extent;
        [start, sure.map(|last| last + 1), end]
            .into_iter()
            .flatten()
    }
}

/// Mọi điều cần để tra một trường của một hồ sơ. Tra tại mốc và đọc lưới cùng đi qua đây nên không thể
/// trả khác nhau.
pub(super) struct Track {
    many: bool,
    last_unit: Option<u64>,
    in_use: Vec<Placed>,
    /// Tác giả đã gỡ.
    removed: Vec<Placed>,
    base: Option<Value>,
}

impl Track {
    /// `facts` lấy từ [`Fact::load_readable`], theo ID.
    pub(super) fn new(
        facts: Vec<Fact>,
        positions: &Positions,
        kept: &Kept,
        last_unit: Option<u64>,
        many: bool,
        base: Option<Value>,
    ) -> Self {
        let placed = facts
            .into_iter()
            .map(|fact| Placed::new(fact, positions, kept));
        let (in_use, removed) = placed.partition(|p| p.fact.removed_utc_ms.is_none());
        Self {
            many,
            last_unit,
            in_use,
            removed,
            base,
        }
    }

    pub(super) fn reading(&self, i: u64) -> Reading {
        let covered = || {
            let facts = self.in_use.iter();
            facts.map(|p| (&p.fact, p.coverage(self.last_unit, i), p.live_start()))
        };
        let (state, items) = if self.many {
            let items = items(covered());
            (StateAt::of_items(&items), Some(items))
        } else {
            let covered = covered().map(|(fact, coverage, _)| (fact, coverage));
            (StateAt::pick(covered), None)
        };
        let empty = state.status == Status::Empty;
        let empty_after_remove = empty && self.emptied_by_author(i);
        let base = self
            .base
            .as_ref()
            .filter(|_| self.many || (empty && !empty_after_remove))
            .cloned();
        let uncertain_fact_ids = self
            .in_use
            .iter()
            .filter(|p| p.moved_start && state.fact_ids.contains(&p.fact.id))
            .map(|p| p.fact.id)
            .collect();
        Reading {
            state,
            items,
            base,
            uncertain_fact_ids,
            empty_after_remove,
        }
    }

    // Ở mốc không bản ghi nào phủ: có bản ghi tác giả đã gỡ phủ chắc chắn mốc đó, và trước nó còn một
    // khoảng đang dùng.
    fn emptied_by_author(&self, i: u64) -> bool {
        // Mốc trống nên khoảng nào không bắt đầu sau nó thì đã kết thúc trước nó.
        let ended_before = self.in_use.iter().any(|p| {
            let Extent { start, end, .. } = p.extent;
            let covers_something = !start.zip(end).is_some_and(|(s, e)| s >= e);
            !p.fact.only_here() && covers_something && start.is_none_or(|s| s <= i)
        });
        let sure = |p: &Placed| matches!(p.coverage(self.last_unit, i), Coverage::Certain);
        ended_before && self.removed.iter().any(|p| !p.moved_start && sure(p))
    }

    /// Kết quả trên cả khoảng đơn vị, tính cả hai đầu. Đơn vị kề nhau đọc ra y hệt nhau thì gộp một băng.
    pub(super) fn bands(&self, first: u64, last: u64) -> Vec<GridBand> {
        let starts = turning_points(self.in_use.iter().chain(&self.removed), first, last);
        let mut bands: Vec<GridBand> = vec![];
        for (from, to) in stretches_between(&starts, last) {
            let reading = self.reading(from);
            match bands.last_mut() {
                Some(open) if open.reading == reading => open.to = to,
                _ => bands.push(GridBand { from, to, reading }),
            }
        }
        bands
    }
}

// Các đơn vị mà từ đó cách phủ có thể đổi, gồm cả đơn vị đầu của khoảng hỏi.
fn turning_points<'p>(placed: impl Iterator<Item = &'p Placed>, first: u64, last: u64) -> Vec<u64> {
    let mut starts = BTreeSet::from([first]);
    starts.extend(
        placed
            .flat_map(Placed::turns)
            .filter(|i| (first..=last).contains(i)),
    );
    starts.into_iter().collect()
}

fn stretches_between(starts: &[u64], last: u64) -> impl Iterator<Item = (u64, u64)> {
    let ends = starts.iter().skip(1).map(|next| next - 1);
    starts.iter().copied().zip(ends.chain([last]))
}

/// Đoạn đơn vị liền nhau có cùng tập căn cứ, nên cùng kết quả.
struct Run {
    from: u64,
    to: u64,
    state: StateAt,
}

// Khoảng hỏi luôn nằm trong mạch kể nên không cần đơn vị cuối.
fn runs(placed: &[Placed], first: u64, last: u64, many: bool) -> Vec<Run> {
    let starts = turning_points(placed.iter(), first, last);
    let state = |i| {
        if many {
            let covered = placed
                .iter()
                .map(|p| (&p.fact, p.coverage(None, i), p.extent.start));
            StateAt::of_items(&items(covered))
        } else {
            StateAt::pick(placed.iter().map(|p| (&p.fact, p.coverage(None, i))))
        }
    };
    stretches_between(&starts, last)
        .map(|(from, to)| Run {
            from,
            to,
            state: state(from),
        })
        .collect()
}

struct Stretch<'r> {
    from: u64,
    to: u64,
    value: &'r Value,
    fact_ids: BTreeSet<Uuid>,
}

fn stretches(runs: &[Run]) -> Vec<Stretch<'_>> {
    let mut found: Vec<Stretch> = vec![];
    for run in runs {
        let Status::Value(value) = &run.state.status else {
            continue;
        };
        match found.last_mut() {
            Some(open) if open.to + 1 == run.from && open.value == value => {
                open.to = run.to;
                open.fact_ids.extend(&run.state.fact_ids);
            }
            _ => found.push(Stretch {
                from: run.from,
                to: run.to,
                value,
                fact_ids: run.state.fact_ids.iter().copied().collect(),
            }),
        }
    }
    found
}

// Giá trị chỉ có thể đổi ở đầu một đoạn. Sau đơn vị chưa xác định thì không biết có đổi hay không.
fn changes(runs: &[Run]) -> Vec<Stretch<'_>> {
    runs.windows(2)
        .filter_map(|pair| {
            let Status::Value(value) = &pair[1].state.status else {
                return None;
            };
            let changed = match &pair[0].state.status {
                Status::Value(before) => before != value,
                Status::Empty => true,
                Status::Undetermined(_) | Status::Conflict => false,
            };
            changed.then(|| Stretch {
                from: pair[1].from,
                to: pair[1].from,
                value,
                fact_ids: pair[1].state.fact_ids.iter().copied().collect(),
            })
        })
        .collect()
}

fn reason(code: &str) -> Result<facts::UndeterminedReason, AppError> {
    use facts::UndeterminedReason as Reason;
    match code {
        "boundary_missing" => Ok(Reason::BoundaryMissing),
        "uncertain_boundary" => Ok(Reason::UncertainBoundary),
        "author_undecided" => Ok(Reason::AuthorUndecided),
        _ => Err(AppError::new("internal.bug").with_detail(code)),
    }
}

impl TryFrom<StateItem> for facts::StateItem {
    type Error = AppError;

    fn try_from(item: StateItem) -> Result<Self, AppError> {
        Ok(Self {
            status: match item.reason {
                None => facts::StateStatus::Value,
                Some(_) => facts::StateStatus::Undetermined,
            },
            value: item.value,
            reason: item.reason.map(reason).transpose()?,
            fact_ids: item.fact_ids,
        })
    }
}

impl TryFrom<Reading> for facts::StateAt {
    type Error = AppError;

    fn try_from(reading: Reading) -> Result<Self, AppError> {
        use facts::StateStatus;
        let Reading {
            state,
            items,
            base,
            uncertain_fact_ids,
            empty_after_remove,
        } = reading;
        let (status, value, reason) = match state.status {
            Status::Value(value) => (StateStatus::Value, value, None),
            Status::Conflict => (StateStatus::Conflict, Value::Null, None),
            Status::Empty => (StateStatus::Empty, Value::Null, None),
            Status::Undetermined(code) => {
                (StateStatus::Undetermined, Value::Null, Some(reason(code)?))
            }
        };
        Ok(Self {
            status,
            value,
            reason,
            fact_ids: state.fact_ids,
            items: items
                .map(|items| items.into_iter().map(TryInto::try_into).collect())
                .transpose()?,
            base,
            uncertain_fact_ids,
            empty_after_remove,
        })
    }
}

impl TryFrom<Bound> for facts::Bound {
    type Error = AppError;

    fn try_from(bound: Bound) -> Result<Self, AppError> {
        use facts::BoundMode;
        let (mode, chapter_id, scene_id) = match bound {
            Bound::Chapter(id) => (BoundMode::Chapter, Some(id), None),
            Bound::Scene(id) => (BoundMode::Scene, None, Some(id)),
            Bound::Unknown => (BoundMode::Unknown, None, None),
            Bound::Ongoing => (BoundMode::Ongoing, None, None),
            // `Fact::load` chỉ đọc bốn chế độ trên.
            Bound::Anchor | Bound::World | Bound::Event => {
                return Err(AppError::new("internal.bug"));
            }
        };
        Ok(Self {
            mode,
            chapter_id,
            scene_id,
        })
    }
}

impl TryFrom<HistoryItem> for facts::FactItem {
    type Error = AppError;

    fn try_from(item: HistoryItem) -> Result<Self, AppError> {
        Ok(Self {
            fact_id: item.fact_id,
            attribute_code: item.attribute_code,
            value: item.value,
            start: item.start.try_into()?,
            end: item.end.try_into()?,
            start_index: item.start_index,
            end_index: item.end_index,
            conflicting: item.conflicting,
        })
    }
}
