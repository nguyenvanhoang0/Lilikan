//! M3 · Kiểm trên từng lát thời gian có chung các cạnh đang hiệu lực.

use super::*;
use crate::contracts::rel::v1::counts_toward_limit;
use std::collections::{HashMap, HashSet};

pub(super) struct Rules {
    pub directed: bool,
    pub half: bool,
    pub acyclic: bool,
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
            Ok(Rules {
                directed: r.get(0)?,
                half: r.get(1)?,
                acyclic: r.get(2)?,
                limit: r.get(3)?,
                side: r.get(4)?,
                from: labels(5)?,
                to: labels(6)?,
                code: r.get(7)?,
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

// Chương theo thứ tự N2. Chuyển hết Chương sang đầu vị trí kế tiếp.
pub(super) fn interval(span: &Span, order: &HashMap<Uuid, usize>) -> Option<(bool, f64, f64)> {
    let (world, start) = match span.start {
        Bound::Chapter(c) => (false, *order.get(&c)? as f64),
        Bound::World(t) => (true, t),
        _ => return None,
    };
    let end = match span.end {
        Bound::Chapter(c) if !world => (*order.get(&c)? + 1) as f64,
        Bound::World(t) if world => t,
        Bound::Ongoing => f64::INFINITY,
        _ => return None,
    };
    (start < end).then_some((world, start, end))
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
    let mut q = tx.prepare(
        "SELECT chapter_id FROM chapter_placements WHERE context_id=?1 ORDER BY
            sort_key, chapter_id",
    )?;
    let order = q
        .query_map([r.context.as_bytes()], |row| uuid(row, 0))?
        .enumerate()
        .map(|(i, id)| id.map(|id| (id, i)))
        .collect::<rusqlite::Result<HashMap<_, _>>>()?;
    if source == SpanSource::Submitted {
        for span in &r.spans {
            if let (Bound::Chapter(start), Bound::Chapter(end)) = (&span.start, &span.end)
                && let (Some(first), Some(last)) = (order.get(start), order.get(end))
                && first > last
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
            start_world_min, end_mode, end_chapter_id, end_scene_id, end_world_min, note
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
    let candidate = Edge {
        source: r.source,
        target: r.target,
        counted: rules.counts(r.variant.as_deref()),
    };
    // Không có khoảng thì luôn hiện diện, kể cả khi cạnh kia có biên chưa biết.
    let always: Vec<_> = edges
        .iter()
        .filter(|(id, _)| !periods.contains_key(id))
        .map(|(_, e)| *e)
        .collect();
    check_active(candidate, rules, always.iter().copied())?;
    if r.spans.is_empty() {
        for id in periods.keys().filter(|id| **id != r.id) {
            check_active(candidate, rules, always.iter().copied().chain([edges[id]]))?;
        }
    }
    let mut events = Vec::new();
    for (id, spans) in periods {
        for span in spans {
            if let Some((axis, start, end)) = interval(&span, &order) {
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
        if delta > 0 && (r.spans.is_empty() || active.contains_key(&r.id)) {
            check_active(
                candidate,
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
