//! M3 · Kiểm trên từng lát thời gian có chung các cạnh đang hiệu lực.

use super::*;
use crate::contracts::rel::v1::{LimitPolicy, counts_toward_limit, limit_policy};
use crate::modules::m03_rel::ranks::read::active_chapters;
use std::collections::{HashMap, HashSet};

pub(super) struct Rules {
    pub directed: bool,
    pub half: bool,
    pub acyclic: bool,
    /// Số tối đa phải chặn. Loại chỉ nhắc thì để trống, xem `overlaps`.
    pub limit: Option<i64>,
    pub side: Option<String>,
    pub from: Vec<String>,
    pub to: Vec<String>,
    code: Option<String>,
}

impl Rules {
    /// Quan hệ mang biến thể này có chiếm một chỗ trong số tối đa không.
    pub fn counts(&self, variant: Option<&str>) -> bool {
        counts_toward_limit(self.code.as_deref(), variant)
    }
    /// Các đầu mà loại giới hạn số lượng. Trống khi loại không chặn.
    pub fn limited_ends(&self, r: &Relation) -> Vec<Uuid> {
        match (self.limit, self.directed, self.side.as_deref()) {
            (None, ..) => vec![],
            (_, false, _) => vec![r.source, r.target],
            (_, true, Some("source")) => vec![r.source],
            (_, true, _) => vec![r.target],
        }
    }
    /// Cha mẹ con cái không đảo được theo thời gian: cạnh này vẫn xét vòng ở mọi lát, dù đã
    /// kết thúc trước truyện hay chưa rõ lúc nào.
    pub fn timeless(&self, spans: &[Span]) -> bool {
        self.acyclic
            && self.code.as_deref() == Some("parent")
            && spans.iter().any(|s| match s.between() {
                None => true,
                Some((start, end)) => [start, end].contains(&&Bound::Unknown),
            })
    }
}

pub(super) fn rules(tx: &Transaction, scope: Uuid, id: Uuid) -> Result<Rules, AppError> {
    tx.query_row(
        "SELECT directed, half_edge, acyclic, max_count, max_side, from_types,
            to_types, builtin_code FROM rel_types t JOIN objects o ON o.object_id=t.type_id WHERE
            type_id=?1 AND scope_id=?2 AND lifecycle='active' AND presence='present'",
        params![id.as_bytes(), scope.as_bytes()],
        |r| {
            let labels = |i: usize| {
                serde_json::from_str(&r.get::<_, String>(i)?).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        i,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })
            };
            let code: Option<String> = r.get(7)?;
            let blocks = limit_policy(code.as_deref()) == LimitPolicy::Block;
            Ok(Rules {
                directed: r.get(0)?,
                half: r.get(1)?,
                acyclic: r.get(2)?,
                limit: r.get::<_, Option<i64>>(3)?.filter(|_| blocks),
                side: r.get(4)?,
                from: labels(5)?,
                to: labels(6)?,
                code,
            })
        },
    )
    .optional()?
    .ok_or_else(|| invalid("type_id"))
}

#[derive(Clone, Copy)]
struct Edge {
    source: Uuid,
    target: Uuid,
    counted: bool,
}

fn check_active(
    candidate: Edge,
    rules: &Rules,
    active: impl Iterator<Item = Edge>,
) -> Result<(), AppError> {
    let (a, b) = (candidate.source, candidate.target);
    let mut count = [0_i64; 2];
    let mut paths: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for edge in active {
        let (x, y) = (edge.source, edge.target);
        if !edge.counted {
            // Không chiếm chỗ, nhưng vẫn phải đi qua khi tìm vòng.
        } else if !rules.directed {
            count[0] += i64::from(x == a || y == a);
            count[1] += i64::from(x == b || y == b);
        } else {
            count[0] += i64::from(rules.side.as_deref() == Some("source") && x == a);
            count[1] += i64::from(rules.side.as_deref() == Some("target") && y == b);
        }
        if rules.acyclic {
            paths.entry(x).or_default().push(y);
            if !rules.directed {
                paths.entry(y).or_default().push(x);
            }
        }
    }
    if candidate.counted
        && rules
            .limit
            .is_some_and(|max| count.iter().any(|n| *n >= max))
    {
        return Err(invalid_fields([("type_id", "max_count_exceeded")]));
    }
    if rules.acyclic {
        let mut stack = vec![b];
        let mut seen = HashSet::new();
        while let Some(node) = stack.pop() {
            if node == a {
                return Err(invalid_fields([("target_id", "cycle")]));
            }
            if seen.insert(node)
                && let Some(next) = paths.get(&node)
            {
                stack.extend(next);
            }
        }
    }
    Ok(())
}

/// Chỗ của một Chương khi chỉ đếm các Chương đang dùng, nửa mở. Chương ở Lưu trữ rộng bằng không,
/// nằm giữa hai Chương kề: khoảng có biên ở đó vẫn phủ các Chương còn lại.
pub(super) struct Place {
    from: usize,
    to: usize,
    /// Thứ tự kể, tính cả Chương ở Lưu trữ.
    row: usize,
}
pub(super) type Places = HashMap<Uuid, Place>;

pub(super) fn places(tx: &Transaction, context: Uuid) -> Result<Places, AppError> {
    let active = order(tx, context)?;
    let mut q = tx.prepare(
        "SELECT chapter_id FROM chapter_placements WHERE context_id=?1 ORDER BY
            sort_key, chapter_id",
    )?;
    let mut next = 0;
    q.query_map([context.as_bytes()], |row| uuid(row, 0))?
        .enumerate()
        .map(|(row, id)| {
            let id = id?;
            let from = next;
            next += usize::from(active.contains_key(&id));
            let to = next;
            Ok((id, Place { from, to, row }))
        })
        .collect()
}

// Chương theo thứ tự N2. Chuyển hết Chương sang đầu vị trí kế tiếp.
pub(super) fn interval(span: &Span, places: &Places) -> Option<(bool, f64, f64)> {
    let (start, end) = span.between()?;
    let (world, start) = match start {
        Bound::Chapter(c) => (false, places.get(c)?.from as f64),
        Bound::World(t) => (true, *t),
        _ => return None,
    };
    let end = match end {
        Bound::Chapter(c) if !world => places.get(c)?.to as f64,
        Bound::World(t) if world => *t,
        Bound::Ongoing => f64::INFINITY,
        _ => return None,
    };
    (start < end).then_some((world, start, end))
}

/// Vị trí của Chương đang dùng. Chương ở Lưu trữ không có vị trí.
pub(super) fn order(tx: &Transaction, context: Uuid) -> Result<HashMap<Uuid, usize>, AppError> {
    Ok(positions_of(&active_chapters(tx, context)?))
}
pub(super) fn positions_of(chapters: &[Uuid]) -> HashMap<Uuid, usize> {
    chapters.iter().enumerate().map(|(i, c)| (*c, i)).collect()
}

/// Chỉ kiểm thứ tự biên khi nhận khoảng mới. Việc đổi thứ tự Chương
/// sau khi ghi thuộc quy trình N2, không phân loại lại khi khôi phục.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SpanSource {
    Submitted,
    Stored,
}

/// Kiểm cả khi sửa khoảng hoặc khôi phục. Loại chính cạnh đang thay thế khỏi tập cũ.
pub(super) fn validate(
    tx: &Transaction,
    r: &Relation,
    rules: &Rules,
    source: SpanSource,
) -> Result<Option<Uuid>, AppError> {
    if r.source == r.target {
        return Err(invalid_fields([("target_id", "self_reference")]));
    }
    let places = places(tx, r.context)?;
    if source == SpanSource::Submitted {
        for span in &r.spans {
            if let Some((Bound::Chapter(start), Bound::Chapter(end))) = span.between()
                && let (Some(first), Some(last)) = (places.get(start), places.get(end))
                && first.row > last.row
            {
                return Err(invalid("spans"));
            }
        }
    }
    let mut stmt = tx.prepare(
        "SELECT relation_id, source_id, target_id, variant FROM rel_relations JOIN objects ON
            object_id=relation_id WHERE context_id=?1 AND type_id=?2 AND relation_id<>?3
            AND lifecycle='active' AND presence='present'",
    )?;
    let mut edges = HashMap::new();
    for item in stmt.query_map(
        params![r.context.as_bytes(), r.type_id.as_bytes(), r.id.as_bytes()],
        |row| {
            let variant: Option<String> = row.get(3)?;
            Ok((
                uuid(row, 0)?,
                Edge {
                    source: uuid(row, 1)?,
                    target: uuid(row, 2)?,
                    counted: rules.counts(variant.as_deref()),
                },
            ))
        },
    )? {
        let (id, edge) = item?;
        let ends = (edge.source, edge.target);
        if !rules.directed && (ends == (r.source, r.target) || ends == (r.target, r.source)) {
            return Ok(Some(id));
        }
        if rules.half && ends == (r.source, r.target) {
            return Err(invalid("target_id"));
        }
        edges.insert(id, edge);
    }
    if edges.is_empty() || (!rules.acyclic && rules.limit.is_none()) {
        return Ok(None);
    }
    let mut periods = HashMap::new();
    let mut q = tx.prepare(
        "SELECT relation_id, span_id, start_mode, start_chapter_id, start_scene_id,
            start_world_min, end_mode, end_chapter_id, end_scene_id, end_world_min, note,
            before_story
            FROM rel_spans WHERE context_id=?1",
    )?;
    for item in q.query_map([r.context.as_bytes()], |row| {
        Ok((uuid(row, 0)?, read_span(row)?))
    })? {
        let (id, span) = item?;
        if edges.contains_key(&id) {
            periods.entry(id).or_insert_with(Vec::new).push(span);
        }
    }
    periods.insert(r.id, r.spans.clone());
    // Chỉ có «Trước truyện» thì không cùng lúc với cạnh nào.
    let in_story = |spans: &[Span]| spans.is_empty() || spans.iter().any(|s| s.between().is_some());
    let timeless = rules.timeless(&r.spans);
    if !in_story(&r.spans) && !timeless {
        return Ok(None);
    }
    let candidate = Edge {
        source: r.source,
        target: r.target,
        counted: rules.counts(r.variant.as_deref()) && in_story(&r.spans),
    };
    // Không có khoảng thì luôn hiện diện, kể cả khi cạnh kia có biên chưa biết. Cạnh `timeless`
    // góp đường đi vào mọi lát nhưng không chiếm chỗ ở đó.
    let always: Vec<_> = edges
        .iter()
        .filter_map(|(id, edge)| match periods.get(id) {
            None => Some(*edge),
            Some(spans) => rules.timeless(spans).then_some(Edge {
                counted: false,
                ..*edge
            }),
        })
        .collect();
    check_active(candidate, rules, always.iter().copied())?;
    // Cạnh `timeless` chỉ xét vòng ở những lát nó chưa chắc có mặt.
    let outside = Edge {
        counted: candidate.counted && r.spans.is_empty(),
        ..candidate
    };
    if r.spans.is_empty() || timeless {
        for (id, spans) in &periods {
            if *id != r.id && in_story(spans) {
                check_active(outside, rules, always.iter().copied().chain([edges[id]]))?;
            }
        }
    }
    let mut events = Vec::new();
    for (id, spans) in periods {
        for span in spans {
            if let Some((axis, start, end)) = interval(&span, &places) {
                events.push((axis, start, 1_i32, id));
                events.push((axis, end, -1, id));
            }
        }
    }
    // Cùng mốc thì gỡ trước, thêm sau. Nhiều khoảng của một ID chỉ tính một lần.
    // Hai dấu của số 0 là cùng một phút. total_cmp phân biệt chúng.
    let time = |t: f64| if t == 0.0 { 0.0 } else { t };
    events.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| time(a.1).total_cmp(&time(b.1)))
            .then(a.2.cmp(&b.2))
    });
    let mut active = HashMap::<Uuid, i32>::new();
    for (_, _, delta, id) in events {
        let n = active.entry(id).or_default();
        *n += delta;
        if *n == 0 {
            active.remove(&id);
        }
        let present = r.spans.is_empty() || active.contains_key(&r.id);
        if delta > 0 && (present || timeless) {
            check_active(
                if present { candidate } else { outside },
                rules,
                always
                    .iter()
                    .copied()
                    .chain(active.keys().filter_map(|id| edges.get(id).copied())),
            )?;
        }
    }
    Ok(None)
}
