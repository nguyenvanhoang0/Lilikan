//! M3 · Cây và vai gia đình tính lại trên cùng ảnh đọc với thẻ Wiki.
use super::{
    AppError, Bound, Lifecycle, Period, ProfileGetRequest, Ranks, Span, Transaction, Uuid,
    WikiProvider,
    coverage::{Coverage, Units, coverage},
    invalid, read_span, story_scope, uuid,
};
use crate::{
    common::id::ChapterId,
    contracts::{timeline::v1::TimelineProvider, wiki::v1::Gender},
    modules::m03_rel::ranks::Positions,
};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
};
mod types;
pub use types::*;
mod paths;
mod terms;

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Up,
    Down,
    Marriage,
}
use Step::*;

#[derive(Clone, Copy)]
struct Link {
    id: Uuid,
    to: Uuid,
    step: Step,
    adopted: bool,
    state: Coverage,
    /// Việc nhận nuôi đã thôi từ trước truyện không có mặt trong cây ở mốc nào (P-G06 ca 3).
    before_story: bool,
    /// Đơn vị kể đầu tiên của hôn nhân. `None` khi không ghi khoảng hoặc có khoảng chưa rõ đầu.
    start: Option<u64>,
    /// Đơn vị kể cuối còn hiệu lực trước khi một người qua đời, `ALIVE` khi chưa ai mất. `None`
    /// khi lúc mất không xếp được.
    until: Option<u64>,
}

/// Quan hệ chưa kết thúc vì qua đời: muộn hơn mọi lúc mất.
const ALIVE: Option<u64> = Some(u64::MAX);

struct Row {
    id: Uuid,
    source: Uuid,
    target: Uuid,
    parent: bool,
    adopted: bool,
    spans: Vec<Span>,
}
impl Row {
    /// Việc nhận nuôi đã chấm dứt trước Chương đầu. Cha mẹ ruột thì ở mốc nào cũng là ruột.
    fn adopted_before_story(&self) -> bool {
        self.parent
            && self.adopted
            && !self.spans.is_empty()
            && self.spans.iter().all(|s| s.period == Period::BeforeStory)
    }
    fn birth_parent(&self) -> bool {
        self.parent && !self.adopted
    }
    /// Đã có lúc kết thúc ở mọi khoảng, khi không chọn mốc.
    fn all_ended(&self) -> bool {
        !self.spans.is_empty()
            && self
                .spans
                .iter()
                .filter_map(Span::between)
                .all(|(_, end)| !matches!(end, Bound::Unknown | Bound::Ongoing))
    }
    fn start(&self, positions: Option<&Positions>) -> Option<u64> {
        let starts = self.spans.iter().map(|s| {
            let (start, _) = s.between()?;
            positions?.units(start).map(|(first, _)| first)
        });
        starts.collect::<Option<Vec<_>>>()?.into_iter().min()
    }
    /// Tình trạng tại mốc, kèm `Link::until`.
    fn state(&self, positions: Option<&Positions>, at: Option<Units>) -> (Coverage, Option<u64>) {
        // Cha mẹ ruột là ruột ở mọi mốc, kể cả khi quan hệ có ghi khoảng.
        if self.birth_parent() {
            return (Coverage::Certain, ALIVE);
        }
        let Some((positions, at)) = positions.zip(at) else {
            if !self.all_ended() {
                return (Coverage::Certain, ALIVE);
            }
            return match past_state(self.spans.iter(), positions) {
                // Không chọn mốc thì việc thôi nhận nuôi trong truyện chưa được xét (P-G05).
                (Coverage::Past, _) if self.parent && !self.adopted_before_story() => {
                    (Coverage::Certain, ALIVE)
                }
                state => state,
            };
        };
        let of = |s: &Span| coverage(s, |b| positions.units(b), at);
        match self.spans.iter().map(of).max() {
            None => (Coverage::Certain, ALIVE),
            Some(Coverage::Past) => {
                let past = self.spans.iter().filter(|s| of(s) == Coverage::Past);
                past_state(past, Some(positions))
            }
            Some(state) => (state, ALIVE),
        }
    }
}

/// Khoảng muộn nhất trong các khoảng đã qua quyết định: qua đời hay chấm dứt (P-G83 ca 8).
/// Khoảng qua đời chỉ thua khoảng biết chắc kết thúc sau nó, vì sau khi mất thì không cưới lại.
/// Kèm `Link::until`.
fn past_state<'a>(
    spans: impl Iterator<Item = &'a Span> + Clone,
    positions: Option<&Positions>,
) -> (Coverage, Option<u64>) {
    // «Trước truyện» đứng trước mọi đơn vị kể, tính từ 1.
    let end = |s: &Span| match s.between() {
        None => Some(0),
        Some((_, end)) => positions?.units(end).map(|(_, last)| last),
    };
    let later = |death: &Span, s: &Span| end(s).zip(end(death)).is_some_and(|(s, d)| s > d);
    let deaths = spans.clone().filter(|s| s.by_death());
    let last = deaths.filter(|death| !spans.clone().any(|s| later(death, s)));
    match last.map(end).max() {
        Some(until) => (Coverage::EndedByDeath, until),
        None => (Coverage::Past, ALIVE),
    }
}

#[derive(Default)]
struct Graph {
    links: HashMap<Uuid, Vec<Link>>,
    gender: HashMap<Uuid, Option<Gender>>,
}

impl Graph {
    fn read<'a>(
        tx: &Transaction<'a>,
        wiki: &impl WikiProvider<Transaction<'a>>,
        timeline: &impl TimelineProvider<Transaction<'a>>,
        context: Uuid,
        ego: Uuid,
        at: Option<ChapterId>,
    ) -> Result<(Self, Uuid), AppError> {
        let scope = story_scope(tx, context)?.ok_or_else(|| invalid("context_id"))?;
        let mut q = tx.prepare(
            "SELECT r.relation_id,s.span_id,s.start_mode,s.start_chapter_id,s.start_scene_id,
 s.start_world_min,s.end_mode,s.end_chapter_id,s.end_scene_id,s.end_world_min,s.note,s.before_story,
 s.end_reason,r.source_id,r.target_id,t.builtin_code='parent',coalesce(r.variant='nuôi',0)
 FROM rel_relations r JOIN rel_types t USING(type_id)
 JOIN objects o ON o.object_id=r.relation_id
 LEFT JOIN rel_spans s USING(context_id,relation_id)
 WHERE r.context_id=? AND o.lifecycle='active' AND o.presence='present'
 AND r.is_real=1 AND t.builtin_code IN ('parent','spouse')
 ORDER BY r.relation_id",
        )?;
        let mut ids = BTreeSet::from([ego]);
        let mut rows: Vec<Row> = vec![];
        let mut cursor = q.query([context.as_bytes()])?;
        while let Some(r) = cursor.next()? {
            let id = uuid(r, 0)?;
            if rows.last().is_none_or(|row| row.id != id) {
                rows.push(Row {
                    id,
                    source: uuid(r, 13)?,
                    target: uuid(r, 14)?,
                    parent: r.get(15)?,
                    adopted: r.get(16)?,
                    spans: vec![],
                });
            }
            // LEFT JOIN không có khoảng: suốt Truyện.
            if !matches!(r.get_ref(1)?, rusqlite::types::ValueRef::Null)
                && let Some(row) = rows.last_mut()
            {
                row.spans.push(read_span(r)?);
            }
        }
        // Không chọn mốc thì chỉ cần thứ tự kể khi có người đã mất: để biết khoảng nào muộn nhất
        // và ai cưới trước.
        let any_death = || rows.iter().flat_map(|row| &row.spans).any(Span::by_death);
        let positions = (at.is_some() || any_death())
            .then(|| Ranks::new(tx, wiki, timeline).positions(context, scope))
            .transpose()?;
        let positions = positions.as_ref();
        let moment = at
            .map(|chapter| {
                positions
                    .and_then(|p| p.units(&Bound::Chapter(chapter.0)))
                    .ok_or_else(|| invalid("chapter_id"))
            })
            .transpose()?;
        ids.extend(rows.iter().flat_map(|row| [row.source, row.target]));
        let mut graph = Self::default();
        let mut current = HashMap::new();
        for batch in Vec::from_iter(ids).chunks(500) {
            let result = wiki.profile_get(
                tx,
                ProfileGetRequest {
                    ids: batch.to_vec(),
                },
            )?;
            for card in result.profiles {
                current.insert(card.redirected_from.unwrap_or(card.id), card.id);
                if card.lifecycle == Lifecycle::Active
                    && card.types.iter().any(|t| t == "character")
                {
                    graph.gender.insert(card.id, card.gender);
                }
            }
        }
        let ego = *current
            .get(&ego)
            .ok_or_else(|| AppError::new("notfound.object"))?;
        for row in rows {
            let (Some(&a), Some(&b)) = (current.get(&row.source), current.get(&row.target)) else {
                continue;
            };
            let (state, until) = row.state(positions, moment);
            let start = if row.parent {
                None
            } else {
                row.start(positions)
            };
            if state == Coverage::Upcoming
                || a == b
                || !graph.gender.contains_key(&a)
                || !graph.gender.contains_key(&b)
            {
                continue;
            }
            for (from, to, step) in [(a, b, Down), (b, a, Up)] {
                graph.links.entry(from).or_default().push(Link {
                    id: row.id,
                    to,
                    step: if row.parent { step } else { Marriage },
                    adopted: row.parent && row.adopted,
                    state,
                    before_story: state == Coverage::Past && row.adopted_before_story(),
                    start,
                    until,
                });
            }
        }
        Ok((graph, ego))
    }
    fn neighbors(&self, id: Uuid) -> impl Iterator<Item = &Link> {
        self.links.get(&id).into_iter().flatten()
    }
    /// Chỉ các cạnh có mặt trong cây.
    fn tree_neighbors(&self, id: Uuid) -> impl Iterator<Item = &Link> {
        self.neighbors(id).filter(|link| !link.before_story)
    }
    /// Những người trong cây tới được mà không qua cạnh chưa rõ.
    fn known_from(&self, ego: Uuid) -> BTreeSet<Uuid> {
        let mut seen = BTreeSet::from([ego]);
        let mut stack = vec![ego];
        while let Some(person) = stack.pop() {
            for link in self.tree_neighbors(person) {
                if link.state != Coverage::Unclear && seen.insert(link.to) {
                    stack.push(link.to);
                }
            }
        }
        seen
    }
    fn half(&self, a: Uuid, b: Uuid) -> bool {
        let parents = |id| {
            self.neighbors(id)
                .filter(|l| l.step == Up && !l.adopted)
                .map(|l| l.to)
                .collect::<BTreeSet<_>>()
        };
        let (x, y) = (parents(a), parents(b));
        x.len() == 2 && y.len() == 2 && x.intersection(&y).count() == 1
    }
}

// Chỉ đi các mẫu trong bảng vai. Không dùng tập đã thăm toàn cục vì hai
// đường qua hai cha mẹ có thể cho hai từ và hai lý do khác nhau.
const ROUTES: &[(Role, &[Step])] = &[
    (Role::Parent, &[Up]),
    (Role::Child, &[Down]),
    (Role::Spouse, &[Marriage]),
    (Role::Sibling, &[Up, Down]),
    (Role::Grandparent, &[Up, Up]),
    (Role::Grandchild, &[Down, Down]),
    (Role::ParentSibling, &[Up, Up, Down]),
    (Role::ParentSiblingSpouse, &[Up, Up, Down, Marriage]),
    (Role::Cousin, &[Up, Up, Down, Down]),
    (Role::SiblingChild, &[Up, Down, Down]),
    (Role::SiblingSpouse, &[Up, Down, Marriage]),
    (Role::SpouseParent, &[Marriage, Up]),
    (Role::ChildSpouse, &[Down, Marriage]),
];

// Xét sau mọi vai trực tiếp ở trên, kể cả đã kết thúc: chồng cũ nay là anh của chồng thì vẫn là
// chồng cũ.
const LATER_ROUTES: &[(Role, &[Step])] = &[
    (Role::StepParent, &[Up, Marriage]),
    (Role::SpouseSibling, &[Marriage, Up, Down]),
];

impl Graph {
    fn walk(
        &self,
        steps: &[Step],
        people: &mut Vec<Uuid>,
        path: &mut Vec<Link>,
        visit: &mut impl FnMut(&[Uuid], &[Link]),
    ) {
        let Some((&next, rest)) = steps.split_first() else {
            return visit(people, path);
        };
        let Some(&from) = people.last() else { return };
        for &link in self.neighbors(from) {
            if link.step != next
                || people.contains(&link.to)
                || (link.state == Coverage::Past && (!path.is_empty() || !rest.is_empty()))
            {
                continue;
            }
            people.push(link.to);
            path.push(link);
            self.walk(rest, people, path, visit);
            path.pop();
            people.pop();
        }
    }
}

/// Tính vai theo bảng P-M71 rồi P-G78. Greater nghĩa là người thứ nhất lớn hơn.
/// Có `at` thì hôn nhân và việc nhận nuôi xét theo khoảng tại Chương đó, cha mẹ ruột thì không.
/// Trả notfound.object nếu thiếu người xem, contract.provider_off nếu Wiki tắt,
/// input.invalid nếu ngữ cảnh không thuộc Truyện hoặc Chương không có vị trí kể.
pub fn kinship<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    timeline: &impl TimelineProvider<Transaction<'a>>,
    context: Uuid,
    ego: Uuid,
    at: Option<ChapterId>,
    seniority: impl Fn(Uuid, Uuid) -> Option<Ordering>,
) -> Result<Vec<Kin>, AppError> {
    let (graph, ego) = Graph::read(tx, wiki, timeline, context, ego, at)?;
    Ok(graph.kin(ego, &seniority))
}

/// Cây gia đình kèm đường đi tới người không có vai. Lỗi như kinship. Người đứng riêng trả cây rỗng.
pub fn family_tree<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    timeline: &impl TimelineProvider<Transaction<'a>>,
    context: Uuid,
    ego: Uuid,
    at: Option<ChapterId>,
) -> Result<FamilyTree, AppError> {
    Ok(family_view(tx, wiki, timeline, context, ego, at)?.0)
}

/// Thử từng giới tính, từng thứ bậc trên đúng đường của vai: chỉ nêu điều thật sự đổi được từ.
/// Thứ bậc tuổi coi là chưa biết. Lỗi như kinship.
pub fn kinship_gaps<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    timeline: &impl TimelineProvider<Transaction<'a>>,
    context: Uuid,
    ego: Uuid,
    at: Option<ChapterId>,
) -> Result<KinshipGaps, AppError> {
    Ok(family_view(tx, wiki, timeline, context, ego, at)?.1)
}

/// Cây và điều còn thiếu, chỉ đọc quan hệ và thẻ Wiki một lần. Lỗi như kinship.
pub fn family_view<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    timeline: &impl TimelineProvider<Transaction<'a>>,
    context: Uuid,
    ego: Uuid,
    at: Option<ChapterId>,
) -> Result<(FamilyTree, KinshipGaps), AppError> {
    let (mut graph, ego) = Graph::read(tx, wiki, timeline, context, ego, at)?;
    let kin = graph.kin(ego, &|_, _| None);
    Ok((graph.tree(ego, &kin), graph.gaps(ego, &kin)))
}

/// Đường hết hiệu lực khi cạnh đầu tiên của nó hết. `None` xếp trước mọi lúc đã biết.
fn kept_until(path: &[Link]) -> Option<u64> {
    path.iter().map(|l| l.until).min().flatten()
}

impl Graph {
    fn kin(&self, ego: Uuid, seniority: &impl Fn(Uuid, Uuid) -> Option<Ordering>) -> Vec<Kin> {
        let mut found = BTreeMap::new();
        let mut states = BTreeMap::new();
        let mut paternal = BTreeSet::new();
        let mut hidden = paths::Hidden::default();
        // Vai đã kết thúc chỉ được giữ khi người đó không có vai nào còn hiệu lực: ông nội từng
        // nhận nuôi cháu thì sau đó vẫn là ông nội (P-G06 ca 9).
        // Vai chỉ còn nhờ người đã mất cũng vậy: vợ góa của chú nay lấy cha thì là mẹ kế (P-G83).
        // Có nhiều vai như thế thì giữ vai ngay trước lúc người sau cùng mất, xem `last_kept`.
        // Riêng người từng là vợ, chồng, cha mẹ nuôi, con nuôi thì giữ vai đó trước các vai sau.
        use Coverage::{Certain, EndedByDeath, Past};
        let in_state = |state, routes: &'static [(Role, &'static [Step])]| {
            routes.iter().map(move |route| (state, route))
        };
        let (direct, distant): (Vec<_>, Vec<_>) =
            in_state(EndedByDeath, ROUTES).partition(|(_, (_, steps))| steps.len() == 1);
        let order = in_state(Certain, ROUTES)
            .chain(direct)
            .chain(distant)
            .chain(in_state(Past, ROUTES))
            .chain(in_state(Certain, LATER_ROUTES))
            .chain(in_state(EndedByDeath, LATER_ROUTES));
        let last_kept = self.last_kept(ego);
        for (wanted, &(role, steps)) in order {
            self.walk(steps, &mut vec![ego], &mut vec![], &mut |people, path| {
                let Some(&profile_id) = people.last() else {
                    return;
                };
                // Đường yếu bằng cạnh yếu nhất, người theo đường mạnh nhất.
                let Some(state) = path.iter().map(|l| l.state).min() else {
                    return;
                };
                // Chưa rõ xét chung với chắc chắn: đều là đường còn hiệu lực.
                let group = if state == Coverage::Unclear {
                    Certain
                } else {
                    state
                };
                if group != wanted || (role == Role::StepParent && !self.is_step_parent(ego, path))
                {
                    return;
                }
                if state == EndedByDeath
                    && steps.len() > 1
                    && last_kept.get(&profile_id) != Some(&kept_until(path))
                {
                    if role == Role::StepParent {
                        hidden.offer(profile_id, state, path);
                    }
                    return;
                }
                let k = found.entry(profile_id).or_insert_with(|| Kin {
                    profile_id,
                    role,
                    terms: vec![],
                    via: vec![],
                    adopted: true,
                    half: role == Role::Sibling && self.half(ego, profile_id),
                    former: false,
                    ended_by_death: false,
                    certain: false,
                    extra_path: vec![],
                });
                if k.role != role {
                    if role == Role::StepParent {
                        hidden.offer(profile_id, state, path);
                    }
                    return;
                }
                let best = states.entry(profile_id).or_insert(state);
                // Cùng vai mà đã có đường còn hiệu lực thì từ gọi không lấy theo người đã mất.
                if state == EndedByDeath && *best > state {
                    return;
                }
                k.adopted &= path.iter().any(|l| l.adopted);
                let settled = path.iter().all(|l| l.state != Coverage::Unclear);
                if state > *best {
                    *best = state;
                    k.certain = settled;
                } else if state == *best {
                    k.certain |= settled;
                }
                k.former = *best == Past;
                k.ended_by_death = *best == EndedByDeath;
                k.via.push(path.iter().map(|l| l.id).collect());
                if role == Role::ParentSibling
                    && self.gender.get(&people[1]) != Some(&Some(Gender::Female))
                {
                    paternal.insert(profile_id);
                }
                self.add_terms(k, people, seniority);
            });
        }
        let mut result: Vec<_> = found.into_values().collect();
        for k in &mut result {
            k.via.sort();
            if k.role != Role::StepParent {
                k.extra_path = hidden.path(self, k.profile_id);
            }
            terms::order(k, paternal.contains(&k.profile_id));
        }
        result.sort_by_key(|k| (k.role, k.profile_id));
        result
    }

    /// Với mỗi người, lúc muộn nhất một vai còn hiệu lực, trong các vai chỉ còn nhờ người đã mất
    /// và các vai ở `LATER_ROUTES`. Đường qua đời nào hết sớm hơn lúc đó thì không cho ra vai: một
    /// người mất không đưa họ hàng trở lại tiếng gọi cũ hơn.
    fn last_kept(&self, ego: Uuid) -> HashMap<Uuid, Option<u64>> {
        let mut last = HashMap::new();
        let later = LATER_ROUTES.iter().map(|route| (route, true));
        let routes = ROUTES.iter().map(|route| (route, false)).chain(later);
        for (&(role, steps), is_later) in routes.filter(|((_, steps), _)| steps.len() > 1) {
            self.walk(steps, &mut vec![ego], &mut vec![], &mut |people, path| {
                let Some(&person) = people.last() else {
                    return;
                };
                let until = kept_until(path);
                if (until == ALIVE && !is_later)
                    || (role == Role::StepParent && !self.is_step_parent(ego, path))
                {
                    return;
                }
                let best = last.entry(person).or_insert(until);
                *best = until.max(*best);
            });
        }
        last
    }

    /// Duyệt rộng để lấy đời theo đường ngắn nhất, kể cả khi có vòng.
    fn tree(&self, ego: Uuid, kin: &[Kin]) -> FamilyTree {
        let known = self.known_from(ego);
        let mut paths = self.paths(ego);
        for k in kin {
            paths.remove(&k.profile_id);
        }
        let mut seen = BTreeSet::from([ego]);
        let mut queue = VecDeque::from([(ego, 0)]);
        let mut nodes = vec![];
        let mut edges = BTreeMap::new();
        while let Some((person, d)) = queue.pop_front() {
            if self.tree_neighbors(person).next().is_some() {
                nodes.push(FamilyMember {
                    profile_id: person,
                    generation: d,
                    certain: known.contains(&person),
                    path: paths.remove(&person).unwrap_or_default(),
                });
            }
            for link in self.tree_neighbors(person) {
                edges.insert(link.id, link.state);
                if seen.insert(link.to) {
                    queue.push_back((
                        link.to,
                        d + match link.step {
                            Up => -1,
                            Down => 1,
                            Marriage => 0,
                        },
                    ));
                }
            }
        }
        FamilyTree {
            nodes,
            edges: edges
                .into_iter()
                .map(|(relation_id, state)| FamilyEdge {
                    relation_id,
                    certain: state != Coverage::Unclear,
                    former: state == Coverage::Past,
                    ended_by_death: state == Coverage::EndedByDeath,
                })
                .collect(),
        }
    }

    fn gaps(&mut self, ego: Uuid, kin: &[Kin]) -> KinshipGaps {
        let roles: HashMap<_, _> = kin.iter().map(|k| (k.profile_id, k)).collect();
        let mut routes = vec![];
        for &(role, steps) in ROUTES.iter().chain(LATER_ROUTES) {
            self.walk(steps, &mut vec![ego], &mut vec![], &mut |people, path| {
                // Chỉ xét đường đã cho ra vai được chọn.
                let via = |k: &&Kin| {
                    k.role == role
                        && k.via
                            .iter()
                            .any(|ids| ids.iter().eq(path.iter().map(|l| &l.id)))
                };
                if let Some(k) = people
                    .last()
                    .and_then(|id| roles.get(id))
                    .filter(|k| via(k))
                {
                    routes.push((k.profile_id, role, people.to_vec()));
                }
            });
        }
        let (mut gender, mut seniority) = (BTreeSet::new(), BTreeSet::new());
        for (profile_id, role, people) in routes {
            let known = self.terms_of(profile_id, role, &people, None);
            if known.len() < 2 {
                continue;
            }
            for &person in &people {
                if !matches!(self.gender.get(&person), Some(None)) {
                    continue;
                }
                for guess in [Gender::Male, Gender::Female] {
                    self.gender.insert(person, Some(guess));
                    if self.terms_of(profile_id, role, &people, None) != known {
                        gender.insert(person);
                    }
                }
                self.gender.insert(person, None);
            }
            if self.terms_of(profile_id, role, &people, Some(Ordering::Less)) != known {
                seniority.insert(profile_id);
            }
        }
        KinshipGaps {
            gender: gender.into_iter().collect(),
            seniority: seniority.into_iter().collect(),
        }
    }
}

/// Vì sao một từ xưng hô chưa chốt được.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct KinshipGaps {
    /// Hồ sơ chưa ghi giới tính mà ghi vào thì bớt được từ, xếp theo ID.
    pub gender: Vec<Uuid>,
    /// Người họ hàng còn thiếu thứ bậc tuổi so với người xem, xếp theo ID.
    pub seniority: Vec<Uuid>,
}
