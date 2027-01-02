//! Đường đi từ người xem, tính bằng chặng, để màn ghép chữ khi không có từ xưng hô.
use super::{
    BTreeMap, BTreeSet, Coverage, Gender, Graph, HashMap, Link, PathRole, PathStep, Step::*, Uuid,
};

/// Số chặng tối đa, tính sau khi gộp anh chị em.
const MAX_HOPS: usize = 4;

/// Cách vừa tới một người. Vừa đi lên thì bước xuống kế tiếp gộp được thành anh chị em mà không
/// thêm chặng, nên hai cách tới cùng một người phải xét riêng.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Arrival {
    Up { ended: bool },
    Other,
}

impl Arrival {
    fn by(link: &Link) -> Self {
        if link.step == Up {
            Self::Up { ended: ended(link) }
        } else {
            Self::Other
        }
    }
    /// Chỉ gộp khi hai bước cùng đã hoặc cùng chưa kết thúc, để không gọi nhầm là anh chị em cũ.
    fn merges(self, link: &Link) -> bool {
        link.step == Down && self == Self::Up { ended: ended(link) }
    }
}

/// Đã chấm dứt. Hôn nhân, việc nhận nuôi kết thúc vì qua đời thì đi tiếp như còn hiệu lực.
fn ended(link: &Link) -> bool {
    link.state == Coverage::Past
}

/// Đường nào thắng khi bằng nhau về độ chắc chắn và số chặng.
fn precedes(a: &[Link], b: &[Link]) -> bool {
    a.iter().map(|l| l.id).lt(b.iter().map(|l| l.id))
}

/// Mỗi người, theo cách tới, chỉ giữ đường tốt nhất.
type Layer = BTreeMap<(Uuid, Arrival), Vec<Link>>;

fn offer(layer: &mut Layer, ego: Uuid, walk: &[Link], link: Link) {
    if link.to == ego || walk.iter().any(|l| l.to == link.to) {
        return;
    }
    let walk = [walk, &[link]].concat();
    let best = layer
        .entry((link.to, Arrival::by(&link)))
        .or_insert_with(|| walk.clone());
    if precedes(&walk, best) {
        *best = walk;
    }
}

impl Graph {
    /// Đường đi tới mọi người trong vòng bốn chặng. Chắc chắn trước, rồi chưa rõ, qua đời, chấm
    /// dứt; rồi ít chặng hơn; rồi theo mã quan hệ.
    pub(super) fn paths(&self, ego: Uuid) -> HashMap<Uuid, Vec<PathStep>> {
        let mut found = HashMap::new();
        for weakest in [
            Coverage::Certain,
            Coverage::Unclear,
            Coverage::EndedByDeath,
            Coverage::Past,
        ] {
            // Không có cạnh nào yếu tới mức này thì lượt tìm trước đã đủ.
            let mut links = self.links.keys().flat_map(|&id| self.tree_neighbors(id));
            if links.any(|l| l.state == weakest) {
                for (person, walk) in self.shortest(ego, weakest) {
                    found.entry(person).or_insert_with(|| self.hops(&walk));
                }
            }
        }
        found
    }

    /// Đường ít chặng nhất tới từng người, chỉ qua cạnh mạnh từ `weakest` trở lên.
    fn shortest(&self, ego: Uuid, weakest: Coverage) -> HashMap<Uuid, Vec<Link>> {
        let usable = |id| {
            self.tree_neighbors(id)
                .filter(move |l| l.state >= weakest)
                .copied()
        };
        let mut best: HashMap<Uuid, Vec<Link>> = HashMap::new();
        let mut done = BTreeSet::new();
        let mut layer = Layer::from([((ego, Arrival::Other), vec![])]);
        for _ in 0..MAX_HOPS {
            let mut next = Layer::new();
            for (&(person, arrival), walk) in &layer {
                // Bước gộp được thì đã đi ở vòng trước.
                for link in usable(person).filter(|l| !arrival.merges(l)) {
                    offer(&mut next, ego, walk, link);
                }
            }
            let merged: Vec<_> = next
                .iter()
                .filter(|(place, _)| !done.contains(*place))
                .flat_map(|(&(person, arrival), walk)| {
                    usable(person)
                        .filter(move |l| arrival.merges(l))
                        .map(|link| (walk.clone(), link))
                })
                .collect();
            for (walk, link) in merged {
                offer(&mut next, ego, &walk, link);
            }
            next.retain(|&place, _| done.insert(place));
            let mut reached: HashMap<Uuid, &Vec<Link>> = HashMap::new();
            for (&(person, _), walk) in &next {
                let first = reached.entry(person).or_insert(walk);
                if precedes(walk, first) {
                    *first = walk;
                }
            }
            for (person, walk) in reached {
                best.entry(person).or_insert_with(|| walk.clone());
            }
            layer = next;
        }
        best
    }

    /// Đổi các quan hệ của một đường thành chặng, gộp lên rồi xuống thành anh chị em.
    pub(super) fn hops(&self, walk: &[Link]) -> Vec<PathStep> {
        let mut steps: Vec<PathStep> = vec![];
        let mut arrival = Arrival::Other;
        for link in walk {
            let gender = self.gender.get(&link.to).copied().flatten();
            let mut role = match (link.step, gender) {
                (Up, Some(Gender::Male)) => PathRole::Father,
                (Up, Some(Gender::Female)) => PathRole::Mother,
                (Up, _) => PathRole::Parent,
                (Down, _) => PathRole::Child,
                (Marriage, _) => PathRole::Spouse,
            };
            let mut ended_by_death = link.state == Coverage::EndedByDeath;
            if arrival.merges(link) {
                ended_by_death |= steps.pop().is_some_and(|up| up.ended_by_death);
                role = PathRole::Sibling;
            }
            steps.push(PathStep {
                role,
                ended: ended(link),
                ended_by_death,
                gender,
                profile_id: link.to,
            });
            arrival = Arrival::by(link);
        }
        steps
    }

    /// Lần cưới đầu của hai người. Không ghi, hoặc có lần chưa rõ lúc cưới, thì `None`.
    fn married_at(&self, a: Uuid, b: Uuid) -> Option<u64> {
        let marriages = self
            .neighbors(a)
            .filter(|l| l.step == Marriage && l.to == b)
            .map(|l| l.start);
        marriages.collect::<Option<Vec<_>>>()?.into_iter().min()
    }

    /// Vợ hay chồng của cha mẹ ruột chỉ là mẹ kế, cha dượng khi người cha mẹ ruột còn lại đã
    /// được ghi và là người khác. Chưa ghi thì rất có thể đó là cha mẹ ruột ghi thiếu.
    /// Người vợ hay chồng đã mất thì còn phải biết chắc cưới sau cha mẹ ruột: người mất trước đó
    /// chưa từng là mẹ kế, cha dượng.
    pub(super) fn is_step_parent(&self, ego: Uuid, walk: &[Link]) -> bool {
        let [parent, spouse] = walk else { return false };
        let gender = |id| self.gender.get(&id).copied().flatten();
        let same = |id| {
            matches!(gender(id), Some(Gender::Male | Gender::Female))
                && gender(id) == gender(parent.to)
        };
        let after = |other| {
            let birth = self.married_at(parent.to, other);
            spouse.start.zip(birth).is_some_and(|(s, b)| s > b)
        };
        !parent.adopted
            && self.neighbors(ego).any(|l| {
                l.step == Up
                    && !l.adopted
                    && l.to != parent.to
                    && l.to != spouse.to
                    && !same(l.to)
                    && (spouse.state != Coverage::EndedByDeath || after(l.to))
            })
    }
}

/// Đường mẹ kế, cha dượng của người đang giữ vai khác, chọn như `Graph::paths`.
#[derive(Default)]
pub(super) struct Hidden(HashMap<Uuid, (Coverage, Vec<Link>)>);

impl Hidden {
    pub(super) fn offer(&mut self, person: Uuid, state: Coverage, walk: &[Link]) {
        let best = self
            .0
            .entry(person)
            .or_insert_with(|| (state, walk.to_vec()));
        if state > best.0 || (state == best.0 && precedes(walk, &best.1)) {
            *best = (state, walk.to_vec());
        }
    }
    pub(super) fn path(&self, graph: &Graph, person: Uuid) -> Vec<PathStep> {
        self.0
            .get(&person)
            .map_or_else(Vec::new, |(_, walk)| graph.hops(walk))
    }
}
