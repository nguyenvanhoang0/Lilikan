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
        let many = many_value_codes(tx, Uuid::from_bytes(story))?.contains(&request.attribute_code);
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
    start: Option<u64>,
    end: Option<u64>,
    fact: Fact,
}

impl Placed {
    fn new(fact: Fact, positions: &Positions, kept: &Kept) -> Self {
        let (start, end) = span(
            fact.start,
            fact.end,
            Some(kept),
            |b| positions.first(b),
            |b| positions.last(b),
        );
        Self { start, end, fact }
    }

    // Khoảng hỏi luôn nằm trong dãy nên không cần nhánh «sau đơn vị cuối» của `coverage_within`.
    fn coverage(&self, i: u64) -> Coverage {
        if self.fact.nowhere(self.start) {
            return Coverage::Outside;
        }
        coverage_at((self.fact.start, self.start), (self.fact.end, self.end), i)
    }
}

/// Đoạn đơn vị liền nhau có cùng tập căn cứ, nên cùng kết quả.
struct Run {
    from: u64,
    to: u64,
    state: StateAt,
}

// Cách phủ chỉ đổi tại đầu, ngay sau đầu (cuối chưa rõ chỉ chắc chắn ở đúng đơn vị đầu) và tại cuối.
fn runs(placed: &[Placed], first: u64, last: u64, many: bool) -> Vec<Run> {
    let mut starts = BTreeSet::from([first]);
    for p in placed {
        starts.extend(
            [p.start, p.start.map(|s| s + 1), p.end]
                .into_iter()
                .flatten()
                .filter(|i| (first..=last).contains(i)),
        );
    }
    let starts: Vec<_> = starts.into_iter().collect();
    let state = |i| {
        if many {
            let covered = placed.iter().map(|p| (&p.fact, p.coverage(i), p.start));
            StateAt::of_items(&items(covered))
        } else {
            StateAt::pick(placed.iter().map(|p| (&p.fact, p.coverage(i))))
        }
    };
    starts
        .iter()
        .enumerate()
        .map(|(n, &from)| Run {
            from,
            to: starts.get(n + 1).map_or(last, |next| next - 1),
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
