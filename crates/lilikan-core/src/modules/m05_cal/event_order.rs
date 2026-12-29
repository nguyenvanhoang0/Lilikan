//! Thứ tự trước, sau, đồng thời giữa các sự kiện, và phép xét vòng.
use super::events::{require_event, writable_story};
use super::*;
use std::collections::{HashMap, HashSet};

/// Quan hệ của sự kiện bên trái với sự kiện bên phải.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventOrder {
    /// Bên trái xảy ra trước.
    Before,
    /// Bên trái xảy ra sau.
    After,
    /// Hai bên xảy ra cùng lúc.
    Same,
}

/// Một hàng quan hệ như đã lưu: «trước» theo chiều trái sang phải, hoặc «đồng thời».
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Edge {
    left: Uuid,
    right: Uuid,
    before: bool,
}

/// Quan hệ giữa các sự kiện đang dùng. `also` được tính như đang dùng, để xét trước khi khôi
/// phục nó.
pub(super) fn active_edges(
    t: &Connection,
    context: ContextId,
    also: Option<Uuid>,
) -> Result<Vec<Edge>> {
    let mut stmt = t.prepare(
        "SELECT c.left_event_id,c.right_event_id,c.constraint_code='before'
         FROM cal_event_constraints c
         JOIN objects l ON l.object_id=c.left_event_id AND l.presence='present'
         JOIN objects r ON r.object_id=c.right_event_id AND r.presence='present'
         WHERE c.context_id=?1 AND c.constraint_code IN ('before','same_time')
           AND (l.lifecycle='active' OR l.object_id IS ?2)
           AND (r.lifecycle='active' OR r.object_id IS ?2)
         ORDER BY c.left_event_id,c.right_event_id",
    )?;
    let also = also.map(Uuid::into_bytes);
    let edges = stmt
        .query_map(params![context.to_bytes(), also], |r| {
            Ok(Edge {
                left: uuid(r, 0)?,
                right: uuid(r, 1)?,
                before: r.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(edges)
}

/// Đồ thị thứ tự. «Trước» đi một chiều, «đồng thời» đi hai chiều nên các sự kiện đồng thời
/// tự thành một nhóm.
#[derive(Default)]
pub(super) struct OrderGraph {
    ids: Vec<Uuid>,
    index: HashMap<Uuid, usize>,
    /// Mỗi bước tới: sự kiện kề, và bước đó có phải «trước» không.
    later: Vec<Vec<(usize, bool)>>,
    earlier: Vec<Vec<(usize, bool)>>,
}

/// Một điểm đã tới: sự kiện, đường đi có bước «trước» nào chưa, và điểm liền trước.
#[derive(Debug)]
pub(super) struct Visit {
    pub(super) event: Uuid,
    pub(super) ordered: bool,
    node: usize,
    from: Option<usize>,
}

/// Các điểm tới được từ một sự kiện, gần trước xa sau. Điểm đầu là chính sự kiện đó.
#[derive(Debug)]
pub(super) struct Trail(pub(super) Vec<Visit>);

impl Trail {
    /// Các sự kiện trên đường ngắn nhất tới điểm `at`, kể cả hai đầu.
    pub(super) fn path(&self, at: usize) -> Vec<Uuid> {
        let mut path = vec![];
        let mut next = Some(at);
        while let Some(visit) = next.and_then(|i| self.0.get(i)) {
            path.push(visit.event);
            next = visit.from;
        }
        path.reverse();
        path
    }
}

impl OrderGraph {
    pub(super) fn new(edges: &[Edge]) -> Self {
        let mut graph = Self::default();
        for edge in edges {
            graph.add(edge);
        }
        graph
    }

    fn add(&mut self, edge: &Edge) {
        let left = self.node(edge.left);
        let right = self.node(edge.right);
        self.later[left].push((right, edge.before));
        self.earlier[right].push((left, edge.before));
        if !edge.before {
            self.later[right].push((left, false));
            self.earlier[left].push((right, false));
        }
    }

    /// Thêm `edge` có khép vòng chứa bước «trước» không.
    fn closes_cycle(&self, edge: &Edge) -> bool {
        // Đường chỉ gồm «đồng thời» khép vòng với «trước»; với «đồng thời» thì cần một bước
        // «trước» trên đường, theo chiều nào cũng vậy.
        self.reaches(edge.right, edge.left, !edge.before)
            || (!edge.before && self.reaches(edge.left, edge.right, true))
    }

    fn reaches(&self, from: Uuid, to: Uuid, ordered: bool) -> bool {
        let (Some(&from), Some(&to)) = (self.index.get(&from), self.index.get(&to)) else {
            return false;
        };
        let mut seen = vec![[false; 2]; self.ids.len()];
        let mut stack = vec![(from, false)];
        while let Some((node, passed)) = stack.pop() {
            if std::mem::replace(&mut seen[node][usize::from(passed)], true) {
                continue;
            }
            if node == to && (passed || !ordered) {
                return true;
            }
            let steps = self.later[node].iter();
            stack.extend(steps.map(|&(next, before)| (next, passed || before)));
        }
        false
    }

    fn node(&mut self, id: Uuid) -> usize {
        *self.index.entry(id).or_insert_with(|| {
            self.ids.push(id);
            self.later.push(vec![]);
            self.earlier.push(vec![]);
            self.ids.len() - 1
        })
    }

    /// Quan hệ trực tiếp, nhìn từ `event`.
    pub(super) fn relations(&self, event: Uuid) -> Vec<(EventOrder, Uuid)> {
        let Some(&node) = self.index.get(&event) else {
            return vec![];
        };
        let later = self.later[node].iter().map(|&(other, before)| {
            let order = if before {
                EventOrder::Before
            } else {
                EventOrder::Same
            };
            (order, self.ids[other])
        });
        // «Đồng thời» đã có ở chiều kia.
        let earlier = self.earlier[node]
            .iter()
            .filter(|(_, before)| *before)
            .map(|&(other, _)| (EventOrder::After, self.ids[other]));
        later.chain(earlier).collect()
    }

    /// Mọi sự kiện mà `event` đứng trước hoặc đồng thời theo bắc cầu. Một sự kiện có thể tới
    /// bằng hai loại đường: chỉ gồm «đồng thời», và có ít nhất một bước «trước».
    pub(super) fn trail(&self, event: Uuid) -> Trail {
        let Some(&start) = self.index.get(&event) else {
            return Trail(vec![]);
        };
        let mut trail = vec![Visit {
            event,
            ordered: false,
            node: start,
            from: None,
        }];
        let mut seen = vec![[false; 2]; self.ids.len()];
        seen[start][0] = true;
        let mut at = 0;
        while at < trail.len() {
            let (node, ordered) = (trail[at].node, trail[at].ordered);
            for &(next, before) in &self.later[node] {
                let ordered = ordered || before;
                if !std::mem::replace(&mut seen[next][usize::from(ordered)], true) {
                    trail.push(Visit {
                        event: self.ids[next],
                        ordered,
                        node: next,
                        from: Some(at),
                    });
                }
            }
            at += 1;
        }
        Trail(trail)
    }

    /// Các sự kiện bắc cầu «trước hoặc đồng thời» một trong `sources`.
    pub(super) fn not_after(&self, sources: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
        self.spread(&self.earlier, sources)
    }

    /// Các sự kiện bắc cầu «sau hoặc đồng thời» một trong `sources`.
    pub(super) fn not_before(&self, sources: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
        self.spread(&self.later, sources)
    }

    fn spread(
        &self,
        steps: &[Vec<(usize, bool)>],
        sources: impl Iterator<Item = Uuid>,
    ) -> Vec<Uuid> {
        let mut stack: Vec<usize> = sources
            .filter_map(|id| self.index.get(&id).copied())
            .collect();
        let mut seen = vec![false; self.ids.len()];
        let mut reached = vec![];
        while let Some(node) = stack.pop() {
            if !std::mem::replace(&mut seen[node], true) {
                reached.push(self.ids[node]);
                stack.extend(steps[node].iter().map(|&(next, _)| next));
            }
        }
        reached
    }
}

/// Từ chối khi `edges` có vòng chứa ít nhất một bước «trước» và đi qua `event`. Chỉ cần xét
/// sự kiện vừa đổi, vì trước lượt ghi chưa có vòng nào.
pub(super) fn reject_cycle(edges: &[Edge], event: Uuid) -> Result<()> {
    let trail = OrderGraph::new(edges).trail(event);
    let end = trail.0.iter().position(|v| v.ordered && v.event == event);
    let Some(end) = end else {
        return Ok(());
    };
    let mut path = trail.path(end);
    path.pop();
    let ids: Vec<_> = path.iter().map(Uuid::to_string).collect();
    Err(invalid("right_event_id", "cycle").with_detail(ids.join(", ")))
}

/// Xét lần lượt các quan hệ sắp nhập trên một đồ thị dựng một lần, và cho biết quan hệ nào ghép
/// được. Quan hệ bị bỏ không ảnh hưởng quan hệ sau nó. Như `set_event_order`, chỉ xét giữa các sự
/// kiện đang dùng; phần ở Lưu trữ do `restore_event` xét lúc khôi phục.
pub(super) fn without_cycles(
    t: &Connection,
    context: ContextId,
    incoming: &[(Uuid, Uuid, bool)],
) -> Result<Vec<bool>> {
    let mut graph = OrderGraph::new(&active_edges(t, context, None)?);
    let active: HashSet<Uuid> = t
        .prepare_cached(
            "SELECT e.event_id FROM cal_events e JOIN objects o ON o.object_id=e.event_id
             WHERE e.context_id=? AND o.presence='present' AND o.lifecycle='active'",
        )?
        .query_map([context.to_bytes()], |r| uuid(r, 0))?
        .collect::<rusqlite::Result<_>>()?;
    let fits = incoming.iter().map(|&(left, right, before)| {
        if !active.contains(&left) || !active.contains(&right) {
            return true;
        }
        let edge = Edge {
            left,
            right,
            before,
        };
        let fits = !graph.closes_cycle(&edge);
        if fits {
            graph.add(&edge);
        }
        fits
    });
    Ok(fits.collect())
}

/// Đặt quan hệ của một cặp, thay quan hệ cũ của cặp đó kể cả khi đổi chiều; `None` là gỡ.
/// Trái với giờ thì vẫn ghi. Khép vòng thì không ghi, trả `input.invalid`, `cycle`, các ID của
/// vòng ở `detail`. Một sự kiện với chính nó trả `self_reference`. Trả `notfound.*` khi một
/// bên không dùng được, `module.off` khi `tl.world` tắt.
pub fn set_event_order(
    t: &Transaction,
    context_id: ContextId,
    left: Uuid,
    right: Uuid,
    order: Option<EventOrder>,
    // Bảng quan hệ không có cột giờ và thứ tự không phát sự kiện.
    _now: UtcMs,
) -> Result<()> {
    let story = writable_story(t, context_id)?;
    if left == right {
        return Err(invalid("right_event_id", "self_reference"));
    }
    require_event(t, story, left)?;
    require_event(t, story, right)?;
    let wanted = order.map(|order| {
        let (left, right) = match order {
            EventOrder::Before => (left, right),
            EventOrder::After => (right, left),
            EventOrder::Same => (left.min(right), left.max(right)),
        };
        Edge {
            left,
            right,
            before: order != EventOrder::Same,
        }
    });
    let mut edges = active_edges(t, context_id, None)?;
    if let Some(wanted) = wanted {
        if edges.contains(&wanted) {
            return Ok(());
        }
        edges.retain(|e| {
            [(left, right), (right, left)]
                .iter()
                .all(|p| *p != (e.left, e.right))
        });
        edges.push(wanted);
        reject_cycle(&edges, left)?;
    }
    t.execute(
        "DELETE FROM cal_event_constraints
         WHERE context_id=?1 AND constraint_code IN ('before','same_time')
           AND ((left_event_id=?2 AND right_event_id=?3)
             OR (left_event_id=?3 AND right_event_id=?2))",
        params![context_id.to_bytes(), left.as_bytes(), right.as_bytes()],
    )?;
    if let Some(edge) = wanted {
        t.execute(
            "INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,
             right_event_id,constraint_code) VALUES(?,?,?,?,?)",
            params![
                Uuid::new_v4().as_bytes(),
                context_id.to_bytes(),
                edge.left.as_bytes(),
                edge.right.as_bytes(),
                if edge.before { "before" } else { "same_time" }
            ],
        )?;
    }
    Ok(())
}
