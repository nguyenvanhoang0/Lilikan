//! Cây nơi chốn trong ảnh chụp của bên gọi.
use super::{
    AppError, Bound, Uuid,
    coverage::{Coverage, coverage},
    invalid, read_span, uuid,
};
use crate::{common::id::ChapterId, contracts::wiki::v1::*};
use rusqlite::Transaction;
use std::collections::{HashMap, HashSet};
/// Nơi ở đầu kia và quan hệ trực tiếp dẫn tới đó.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct PlaceLink {
    pub profile_id: Uuid,
    pub relation_id: Uuid,
    pub certain: bool,
}
/// Một nơi trong thứ tự duyệt trước. Gốc không có cạnh lên cha.
#[derive(Debug, PartialEq, Eq)]
pub struct PlaceNode {
    pub profile_id: Uuid,
    pub title: String,
    pub parent_id: Option<Uuid>,
    pub depth: usize,
    pub relation_id: Option<Uuid>,
    pub certain: bool,
    pub other_parents: Vec<PlaceLink>,
    pub adjacent: Vec<PlaceLink>,
}
/// Hồ sơ đang ở hoặc đặt tại một nơi trong nhánh được hỏi.
#[derive(Debug, PartialEq, Eq)]
pub struct Occupant {
    pub profile_id: Uuid,
    pub title: String,
    pub at_place_id: Uuid,
    pub relation_id: Uuid,
    pub certain: bool,
}

#[derive(Clone)]
struct Edge {
    link: PlaceLink,
    start: u64,
    created: i64,
}
impl Edge {
    // Xếp tăng, lấy cuối. Với cạnh không chắc, ưu tiên quan hệ tạo trước.
    fn priority(&self) -> impl Ord + use<> {
        let key = (self.created, self.link.relation_id);
        (
            self.link.certain,
            self.link.certain.then_some((self.start, key)),
            std::cmp::Reverse(key),
        )
    }
}

#[derive(Default)]
struct View {
    profiles: Vec<ProfileListItem>,
    parents: HashMap<Uuid, Edge>,
    other: HashMap<Uuid, Vec<PlaceLink>>,
    adjacent: HashMap<Uuid, Vec<PlaceLink>>,
    locations: HashMap<Uuid, Vec<Edge>>,
}
fn has(p: &ProfileListItem, kind: &str) -> bool {
    p.types.iter().any(|t| t == kind)
}

struct Chapters {
    order: HashMap<Uuid, u64>,
    at: Option<u64>,
}
impl Chapters {
    fn read(tx: &Transaction, context: Uuid, at: Option<ChapterId>) -> Result<Self, AppError> {
        let mut q = tx.prepare(
            "SELECT p.chapter_id FROM chapter_placements p
             JOIN chapters c USING(chapter_id) JOIN objects o ON o.object_id=c.chapter_id
             LEFT JOIN volumes v ON v.volume_id=p.volume_id LEFT JOIN objects vo ON vo.object_id=v.volume_id
             WHERE p.context_id=? AND c.detached=0 AND o.lifecycle='active' AND o.presence='present'
             AND (p.volume_id IS NULL OR (v.detached=0 AND vo.lifecycle='active' AND vo.presence='present'))
             ORDER BY p.sort_key,p.chapter_id",
        )?;
        let order = q
            .query_map([context.as_bytes()], |r| uuid(r, 0))?
            .enumerate()
            .map(|(i, id)| id.map(|id| (id, i as u64 + 1)))
            .collect::<rusqlite::Result<HashMap<_, _>>>()?;
        let at = at
            .map(|id| {
                order
                    .get(&id.0)
                    .copied()
                    .ok_or_else(|| invalid("chapter_id"))
            })
            .transpose()?;
        Ok(Self { order, at })
    }
    fn coverage(&self, row: &rusqlite::Row) -> Result<Option<(bool, u64)>, AppError> {
        // LEFT JOIN không có khoảng: trước mọi Chương.
        if matches!(row.get_ref(1)?, rusqlite::types::ValueRef::Null) {
            return Ok(Some((true, 0)));
        }
        let span = read_span(row)?;
        // «Trước truyện» không ở cây, kể cả khi không chọn mốc.
        let Some((from, to)) = span.between() else {
            return Ok(None);
        };
        // Cổng nơi chốn không nhận Timeline nên chưa hiểu biên theo cảnh.
        let position = |b: &Bound| match b {
            Bound::Chapter(id) => self.order.get(id).map(|&i| (i, i)),
            _ => None,
        };
        if let Some(at) = self.at
            && coverage(&span, position, (at, at)) <= Coverage::Past
        {
            return Ok(None);
        }
        // Giữ luật P-M53: thiếu một biên là chưa chắc, kể cả ở đúng Chương bắt đầu.
        let start = position(from).map(|(first, _)| first);
        let ended = *to == Bound::Ongoing || position(to).is_some();
        Ok(Some((start.is_some() && ended, start.unwrap_or_default())))
    }
}

impl View {
    fn read<'a>(
        tx: &Transaction<'a>,
        wiki: &impl WikiProvider<Transaction<'a>>,
        context: Uuid,
        at: Option<ChapterId>,
        places_only: bool,
    ) -> Result<Self, AppError> {
        use rusqlite::OptionalExtension;
        let scope_id = tx.query_row(
            "SELECT scope_id FROM contexts JOIN stories ON story_id=scope_id WHERE context_id=?",
            [context.as_bytes()], |r| uuid(r, 0),
        ).optional()?.ok_or_else(||invalid("context_id"))?;
        let chapters = Chapters::read(tx, context, at)?;
        let mut view = Self::default();
        let mut types = vec!["place".into()];
        if !places_only {
            types.extend(["character".into(), "organization".into()]);
        }
        let mut after = None;
        loop {
            let page = wiki.profiles_list(
                tx,
                ProfilesListRequest {
                    scope_id,
                    types: Some(types.clone()),
                    after,
                    limit: Some(500),
                },
            )?;
            view.profiles.extend(page.items);
            after = page.next;
            if after.is_none() {
                break;
            }
        }
        // Wiki đã xếp theo tên bỏ dấu, tên gốc rồi ID. Giữ thứ tự này khi chia nhánh.
        let profiles: HashMap<_, _> = view.profiles.iter().map(|p| (p.id, p)).collect();
        let mut redirects = HashMap::new();
        let mut resolve = |id: Uuid| -> Result<Uuid, AppError> {
            if profiles.contains_key(&id) {
                return Ok(id);
            }
            if let Some(&current) = redirects.get(&id) {
                return Ok(current);
            }
            let current = match wiki.resolve(tx, ResolveRequest { id }) {
                Err(e) if e.code == "notfound.object" => id,
                result => result?,
            };
            redirects.insert(id, current);
            Ok(current)
        };
        let mut q = tx.prepare(
            "SELECT r.relation_id,s.span_id,s.start_mode,s.start_chapter_id,s.start_scene_id,
             s.start_world_min,s.end_mode,s.end_chapter_id,s.end_scene_id,s.end_world_min,s.note,s.before_story,
             s.end_reason,r.source_id,r.target_id,t.builtin_code,r.created_utc_ms
             FROM rel_relations r JOIN rel_types t USING(type_id)
             JOIN objects o ON o.object_id=r.relation_id
             LEFT JOIN rel_spans s USING(context_id,relation_id)
             WHERE r.context_id=?1 AND o.lifecycle='active' AND o.presence='present'
             AND (t.builtin_code IN ('inside','adjacent') OR (?2 AND t.builtin_code IN ('stay','located')))
             ORDER BY r.created_utc_ms,r.relation_id",
        )?;
        let mut rows = q.query(rusqlite::params![context.as_bytes(), !places_only])?;
        let mut candidates: HashMap<Uuid, Vec<Edge>> = HashMap::new();
        // Gom các khoảng của cùng một quan hệ trước khi xét ưu tiên giữa các cạnh.
        let mut row = rows.next()?;
        while let Some(r) = row {
            let relation_id = uuid(r, 0)?;
            let source = uuid(r, 13)?;
            let target = uuid(r, 14)?;
            let code: String = r.get(15)?;
            let created = r.get(16)?;
            let mut coverage = chapters.coverage(r)?;
            loop {
                row = rows.next()?;
                let Some(next) = row else { break };
                if uuid(next, 0)? != relation_id {
                    break;
                }
                coverage = coverage.max(chapters.coverage(next)?);
            }
            let Some((certain, start)) = coverage else {
                continue;
            };
            let (a, b) = (resolve(source)?, resolve(target)?);
            let (Some(from), Some(to)) = (profiles.get(&a), profiles.get(&b)) else {
                continue;
            };
            if !has(to, "place") {
                continue;
            }
            let link = PlaceLink {
                profile_id: b,
                relation_id,
                certain,
            };
            let edge = Edge {
                link,
                start,
                created,
            };
            match code.as_str() {
                "inside" if has(from, "place") => candidates.entry(a).or_default().push(edge),
                "adjacent" if has(from, "place") && a != b => {
                    view.adjacent.entry(b).or_default().push(PlaceLink {
                        profile_id: a,
                        ..edge.link
                    });
                    view.adjacent.entry(a).or_default().push(edge.link);
                }
                "stay" if has(from, "character") => view.locations.entry(a).or_default().push(edge),
                "located" if has(from, "organization") => {
                    view.locations.entry(a).or_default().push(edge)
                }
                _ => {}
            }
        }
        for (id, mut edges) in candidates {
            edges.sort_by_key(Edge::priority);
            if let Some(parent) = edges.pop() {
                view.parents.insert(id, parent);
            }
            view.other
                .insert(id, edges.into_iter().map(|e| e.link).collect());
        }
        view.cut_cycles();
        Ok(view)
    }

    fn cut_cycles(&mut self) {
        // Mỗi nút chỉ còn một cha. Chỉ xét đoạn lặp, không cắt đuôi dẫn vào vòng.
        let mut seen = HashSet::new();
        for p in &self.profiles {
            let mut id = p.id;
            let mut path = vec![];
            while let Some(edge) = self.parents.get(&id) {
                if !seen.insert(id) {
                    if let Some(i) = path.iter().position(|&x| x == id)
                        && let Some(&cut) =
                            path[i..].iter().min_by_key(|x| self.parents[x].priority())
                        && let Some(edge) = self.parents.remove(&cut)
                    {
                        self.other.entry(cut).or_default().push(edge.link);
                    }
                    break;
                }
                path.push(id);
                id = edge.link.profile_id;
            }
        }
    }
}

/// Duyệt cha trước con. Trả input.invalid nếu ngữ cảnh hoặc Chương sai,
/// giữ nguyên contract.provider_off khi Wiki tắt.
pub fn place_tree<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    at: Option<ChapterId>,
) -> Result<Vec<PlaceNode>, AppError> {
    let mut v = View::read(tx, wiki, context, at, true)?;
    let mut children: HashMap<_, Vec<_>> = HashMap::new();
    for p in v.profiles.into_iter().filter(|p| has(p, "place")) {
        let parent = v.parents.get(&p.id).map(|e| e.link.profile_id);
        children.entry(parent).or_default().push(p);
    }
    let mut stack = vec![];
    let mut result = vec![];
    let mut next = (None, 0);
    loop {
        let (parent_id, depth) = next;
        for p in children.remove(&parent_id).into_iter().flatten().rev() {
            stack.push((p, parent_id, depth))
        }
        let Some((p, parent_id, depth)) = stack.pop() else {
            break;
        };
        let id = p.id;
        let edge = v.parents.get(&id);
        result.push(PlaceNode {
            profile_id: id,
            title: p.title,
            parent_id,
            depth,
            relation_id: edge.map(|e| e.link.relation_id),
            certain: edge.is_none_or(|e| e.link.certain),
            other_parents: v.other.remove(&id).unwrap_or_default(),
            adjacent: v.adjacent.remove(&id).unwrap_or_default(),
        });
        next = (Some(id), depth + 1);
    }
    Ok(result)
}

/// Từ nơi gần nhất ra ngoài, bỏ chính nơi được hỏi. Lỗi như place_tree và resolve.
pub fn place_path<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    profile_id: Uuid,
    at: Option<ChapterId>,
) -> Result<Vec<PlaceLink>, AppError> {
    let v = View::read(tx, wiki, context, at, false)?;
    let mut id = wiki.resolve(tx, ResolveRequest { id: profile_id })?;
    let mut path = vec![];
    if !v.profiles.iter().any(|p| p.id == id && has(p, "place"))
        && let Some(edge) = v
            .locations
            .get(&id)
            .and_then(|edges| edges.iter().max_by_key(|e| e.priority()))
    {
        path.push(edge.link.clone());
        id = edge.link.profile_id;
    }
    while let Some(edge) = v.parents.get(&id) {
        path.push(edge.link.clone());
        id = edge.link.profile_id;
    }
    Ok(path)
}

/// Liệt kê từng quan hệ đang ở hoặc đặt tại trong nhánh. Lỗi như place_tree và resolve.
pub fn occupants<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    place_id: Uuid,
    at: Option<ChapterId>,
) -> Result<Vec<Occupant>, AppError> {
    let v = View::read(tx, wiki, context, at, false)?;
    let root = wiki.resolve(tx, ResolveRequest { id: place_id })?;
    let mut children: HashMap<_, Vec<_>> = HashMap::new();
    for (&id, e) in &v.parents {
        children
            .entry(e.link.profile_id)
            .or_default()
            .push((id, e.link.certain));
    }
    let mut branch = HashMap::new();
    let mut stack = vec![(root, true)];
    while let Some((id, certain)) = stack.pop() {
        branch.insert(id, certain);
        for (child, known) in children.remove(&id).unwrap_or_default() {
            stack.push((child, certain && known))
        }
    }
    let mut result = vec![];
    for p in v.profiles {
        for e in v.locations.get(&p.id).into_iter().flatten() {
            if let Some(&known) = branch.get(&e.link.profile_id) {
                result.push(Occupant {
                    profile_id: p.id,
                    title: p.title.clone(),
                    at_place_id: e.link.profile_id,
                    relation_id: e.link.relation_id,
                    certain: known && e.link.certain,
                })
            }
        }
    }
    Ok(result)
}
