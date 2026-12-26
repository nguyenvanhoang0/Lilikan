//! M3 · Cây và vai gia đình tính lại trên cùng ảnh đọc với thẻ Wiki.
use super::{
    AppError, Lifecycle, ProfileGetRequest, Transaction, Uuid, WikiProvider, invalid, story_scope,
    uuid,
};
use crate::contracts::wiki::v1::Gender;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
};
mod types;
pub use types::*;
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
    former: bool,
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
        context: Uuid,
        ego: Uuid,
    ) -> Result<(Self, Uuid), AppError> {
        story_scope(tx, context)?.ok_or_else(|| invalid("context_id"))?;
        let mut q = tx.prepare(
            "SELECT r.relation_id,r.source_id,r.target_id,t.builtin_code='parent',
 coalesce(r.variant='nuôi',0),count(s.span_id)>0 AND min(s.end_mode NOT IN ('unknown','ongoing'))
 FROM rel_relations r JOIN rel_types t USING(type_id)
 JOIN objects o ON o.object_id=r.relation_id
 LEFT JOIN rel_spans s USING(context_id,relation_id)
 WHERE r.context_id=? AND o.lifecycle='active' AND o.presence='present'
 AND r.is_real=1 AND t.builtin_code IN ('parent','spouse')
 GROUP BY r.relation_id ORDER BY r.relation_id",
        )?;
        let mut ids = BTreeSet::from([ego]);
        let rows = q
            .query_map([context.as_bytes()], |r| {
                let a = uuid(r, 1)?;
                let b = uuid(r, 2)?;
                ids.extend([a, b]);
                Ok((
                    uuid(r, 0)?,
                    a,
                    b,
                    r.get::<_, bool>(3)?,
                    r.get::<_, bool>(4)?,
                    r.get::<_, bool>(5)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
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
        for (id, a, b, parent, adopted, former) in rows {
            let (Some(&a), Some(&b)) = (current.get(&a), current.get(&b)) else {
                continue;
            };
            if a == b || !graph.gender.contains_key(&a) || !graph.gender.contains_key(&b) {
                continue;
            }
            for (from, to, step) in [(a, b, Down), (b, a, Up)] {
                graph.links.entry(from).or_default().push(Link {
                    id,
                    to,
                    step: if parent { step } else { Marriage },
                    adopted: parent && adopted,
                    former: !parent && former,
                });
            }
        }
        Ok((graph, ego))
    }
    fn neighbors(&self, id: Uuid) -> impl Iterator<Item = &Link> {
        self.links.get(&id).into_iter().flatten()
    }
    fn half(&self, a: Uuid, b: Uuid) -> bool {
        let parents = |id| {
            self.neighbors(id)
                .filter(|l| l.step == Up)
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
                || (link.former && (!path.is_empty() || !rest.is_empty()))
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

/// Tính vai theo bảng P-M71. Greater nghĩa là người thứ nhất lớn hơn.
/// Trả notfound.object nếu thiếu người xem, contract.provider_off nếu Wiki tắt,
/// input.invalid nếu ngữ cảnh không thuộc Truyện.
pub fn kinship<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    ego: Uuid,
    seniority: impl Fn(Uuid, Uuid) -> Option<Ordering>,
) -> Result<Vec<Kin>, AppError> {
    let (graph, ego) = Graph::read(tx, wiki, context, ego)?;
    let mut found = BTreeMap::new();
    let mut paternal = BTreeSet::new();
    for &(role, steps) in ROUTES {
        graph.walk(steps, &mut vec![ego], &mut vec![], &mut |people, path| {
            let Some(&profile_id) = people.last() else {
                return;
            };
            let k = found.entry(profile_id).or_insert_with(|| Kin {
                profile_id,
                role,
                terms: vec![],
                via: vec![],
                adopted: true,
                half: role == Role::Sibling && graph.half(ego, profile_id),
                former: true,
            });
            if k.role != role {
                return;
            }
            k.adopted &= path.iter().any(|l| l.adopted);
            k.former &= path.iter().any(|l| l.former);
            k.via.push(path.iter().map(|l| l.id).collect());
            if matches!(role, Role::ParentSibling | Role::ParentSiblingSpouse)
                && graph.gender.get(&people[1]) != Some(&Some(Gender::Female))
            {
                paternal.insert(profile_id);
            }
            graph.add_terms(k, people, &seniority);
        });
    }
    let mut result: Vec<_> = found.into_values().collect();
    for k in &mut result {
        k.via.sort();
        terms::order(k, paternal.contains(&k.profile_id));
    }
    result.sort_by_key(|k| (k.role, k.profile_id));
    Ok(result)
}

/// Duyệt rộng để lấy đời theo đường ngắn nhất, kể cả khi có vòng.
/// Lỗi như kinship. Người đứng riêng trả cây rỗng.
pub fn family_tree<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    ego: Uuid,
) -> Result<FamilyTree, AppError> {
    let (graph, ego) = Graph::read(tx, wiki, context, ego)?;
    let mut seen = BTreeSet::from([ego]);
    let mut queue = VecDeque::from([(ego, 0)]);
    let mut nodes = vec![];
    let mut edges = BTreeSet::new();
    while let Some((person, d)) = queue.pop_front() {
        if graph.links.contains_key(&person) {
            nodes.push((person, d));
        }
        for link in graph.neighbors(person) {
            edges.insert(link.id);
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
    Ok(FamilyTree {
        nodes,
        edges: edges.into_iter().collect(),
    })
}
