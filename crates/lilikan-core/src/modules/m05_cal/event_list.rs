//! Danh sách sự kiện kèm thứ tự, vị trí so với truyện, và chỗ giờ trái thứ tự.
use super::event_order::{OrderGraph, Trail, active_edges};
use super::event_time::event_span;
use super::events::context_story;
use super::extent::{Extent, Span};
use super::*;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Một sự kiện trong danh sách.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedEvent {
    pub event_id: Uuid,
    pub title: String,
    pub summary: Option<String>,
    /// Phút đầu, trống khi chưa biết giờ.
    pub start_world_min: Option<f64>,
    /// Phút cuối, trống khi chưa biết.
    pub end_world_min: Option<f64>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở giờ đầu. Trống là chính xác tới phút.
    pub start_length_min: Option<f64>,
    /// Như trên, cho giờ cuối.
    pub end_length_min: Option<f64>,
    /// Các cảnh đang dùng kể sự kiện này, theo thứ tự gắn.
    pub told_in: Vec<Uuid>,
    /// Quan hệ trực tiếp nhìn từ sự kiện này: `(Before, x)` là sự kiện này trước `x`.
    pub relations: Vec<(EventOrder, Uuid)>,
    /// Xảy ra trước mốc truyện bắt đầu hay không, trống khi chưa biết.
    pub before_story: Option<bool>,
}

impl ListedEvent {
    fn span(&self) -> Option<Span> {
        let extent = |start: Option<f64>, length| start.map(|start| Extent { start, length });
        Some(Span {
            start: extent(self.start_world_min, self.start_length_min)?,
            end: extent(self.end_world_min, self.end_length_min),
        })
    }
}

/// Hai sự kiện có giờ trái với thứ tự bắc cầu giữa chúng.
#[derive(Clone, Debug)]
pub struct EventConflict {
    pub left: Uuid,
    pub right: Uuid,
    /// `Before`: bên trái phải đứng trước mà giờ đầu chắc chắn không sớm hơn. `Same`: hai bên
    /// phải đồng thời mà hai khoảng không chạm nhau.
    pub order: EventOrder,
    // Các cặp cùng bên trái dùng chung một bộ đường đi: chép riêng từng đường thì danh sách
    // 1.000 sự kiện ngược thứ tự tốn hàng GB.
    trail: Arc<Trail>,
    at: usize,
}

impl EventConflict {
    /// Các sự kiện nối hai bên theo thứ tự, kể cả hai đầu.
    pub fn path(&self) -> Vec<Uuid> {
        self.trail.path(self.at)
    }
}

/// Sự kiện của một ngữ cảnh: chỉ sự kiện đang dùng, hoặc chỉ sự kiện ở Lưu trữ.
#[derive(Clone, Debug)]
pub struct EventList {
    /// Có giờ, xếp theo phút đầu; cùng phút thì mốc chính xác đứng trước.
    pub timed: Vec<ListedEvent>,
    /// Chưa có giờ, xếp theo lúc tạo.
    pub untimed: Vec<ListedEvent>,
    /// Mọi cặp có giờ trái với thứ tự.
    pub conflicts: Vec<EventConflict>,
}

/// Đọc danh sách sự kiện, kể cả khi `tl.world` tắt. Đường bắc cầu bỏ qua sự kiện ở Lưu trữ.
/// Số câu SQL không phụ thuộc số sự kiện. Trả `notfound.object` khi thiếu ngữ cảnh,
/// `input.invalid` khi ngữ cảnh không phải ngữ cảnh chính của Truyện.
pub fn list_events(t: &Connection, context_id: ContextId) -> Result<EventList> {
    let graph = OrderGraph::new(&active_edges(t, context_id, None)?);
    read_list(t, context_id, "active", &graph)
}

/// Đọc danh sách sự kiện ở Lưu trữ. Thứ tự chỉ tính giữa các sự kiện đang dùng nên quan hệ và
/// cặp trái giờ đều trống. Lỗi như `list_events`.
pub fn list_archived_events(t: &Connection, context_id: ContextId) -> Result<EventList> {
    read_list(t, context_id, "archived", &OrderGraph::default())
}

/// Đọc riêng một cặp trái giờ, trống khi cặp không trái giờ hoặc một bên không còn dùng. Cặp
/// đồng thời đọc được từ cả hai chiều, đường đi luôn từ `left` tới `right`. Lỗi như
/// `list_events`.
pub fn event_conflict(
    t: &Connection,
    context_id: ContextId,
    left: Uuid,
    right: Uuid,
) -> Result<Option<EventConflict>> {
    context_story(t, context_id)?;
    let mut spans = HashMap::new();
    for event in [left, right] {
        if let Some(span) = event_span(t, context_id, event)? {
            spans.insert(event, span);
        }
    }
    let graph = OrderGraph::new(&active_edges(t, context_id, None)?);
    Ok(clashes(&graph, &spans, left).find(|c| c.right == right))
}

fn read_list(
    t: &Connection,
    context_id: ContextId,
    lifecycle: &str,
    graph: &OrderGraph,
) -> Result<EventList> {
    let story = context_story(t, context_id)?;
    let mut told = scenes(t, context_id)?;
    let mut stmt = t.prepare(
        "SELECT e.event_id,e.title,e.summary,s.world_min,f.world_min,s.length_min,f.length_min
         FROM cal_events e
         JOIN objects o ON o.object_id=e.event_id AND o.lifecycle=?2
           AND o.presence='present'
         LEFT JOIN cal_world_lines l ON l.context_id=e.context_id AND l.line_kind='main'
         LEFT JOIN cal_event_placements p ON p.context_id=e.context_id AND p.event_id=e.event_id
           AND p.line_id=l.line_id AND p.placement_code='confirmed'
         LEFT JOIN cal_world_points s ON s.context_id=p.context_id AND s.line_id=p.line_id
           AND s.point_id=p.start_point_id
         LEFT JOIN cal_world_points f ON f.context_id=p.context_id AND f.line_id=p.line_id
           AND f.point_id=p.end_point_id
         WHERE e.context_id=?1
         ORDER BY s.world_min,s.length_min IS NOT NULL,o.created_utc_ms,e.event_id",
    )?;
    let events = stmt
        .query_map(params![context_id.to_bytes(), lifecycle], |r| {
            let event_id = uuid(r, 0)?;
            Ok(ListedEvent {
                event_id,
                title: r.get(1)?,
                summary: r.get(2)?,
                start_world_min: r.get(3)?,
                end_world_min: r.get(4)?,
                start_length_min: r.get(5)?,
                end_length_min: r.get(6)?,
                told_in: told.remove(&event_id).unwrap_or_default(),
                relations: graph.relations(event_id),
                before_story: None,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let (mut timed, mut untimed): (Vec<_>, Vec<_>) = events
        .into_iter()
        .partition(|e| e.start_world_min.is_some());
    if let Some(narrator) = origins::narrator(t, story)? {
        place_in_story(graph, narrator, &mut timed, &mut untimed);
    }
    let conflicts = conflicts(graph, &timed);
    Ok(EventList {
        timed,
        untimed,
        conflicts,
    })
}

/// Cảnh đang dùng kể từng sự kiện, theo thứ tự gắn.
pub(super) fn scenes(t: &Connection, context: ContextId) -> Result<HashMap<Uuid, Vec<Uuid>>> {
    let mut stmt = t.prepare(
        "SELECT c.event_id,c.scene_id FROM cal_tellings c
         JOIN objects o ON o.object_id=c.scene_id AND o.lifecycle='active'
           AND o.presence='present'
         WHERE c.context_id=? ORDER BY c.rowid",
    )?;
    let mut rows = stmt.query([context.to_bytes()])?;
    let mut told: HashMap<_, Vec<_>> = HashMap::new();
    while let Some(row) = rows.next()? {
        told.entry(uuid(row, 0)?).or_default().push(uuid(row, 1)?);
    }
    Ok(told)
}

/// So giờ đầu của chính sự kiện với mốc trước. Chưa có giờ, hoặc hai khoảng chồng nhau, thì suy
/// theo bắc cầu từ các sự kiện đã chắc chắn; suy ra cả hai chiều hoặc không suy được thì để trống.
fn place_in_story(
    graph: &OrderGraph,
    narrator: Extent,
    timed: &mut [ListedEvent],
    untimed: &mut [ListedEvent],
) {
    for event in timed.iter_mut() {
        event.before_story = event.span().and_then(|span| {
            if span.start.is_before(narrator) {
                Some(true)
            } else {
                span.start.is_not_before(narrator).then_some(false)
            }
        });
    }
    let known = |before: bool| {
        timed
            .iter()
            .filter(move |e| e.before_story == Some(before))
            .map(|e| e.event_id)
    };
    let early: HashSet<_> = graph.not_after(known(true)).into_iter().collect();
    let late: HashSet<_> = graph.not_before(known(false)).into_iter().collect();
    let unknown = timed.iter_mut().chain(untimed);
    for event in unknown.filter(|e| e.before_story.is_none()) {
        let id = &event.event_id;
        event.before_story = match (early.contains(id), late.contains(id)) {
            (true, false) => Some(true),
            (false, true) => Some(false),
            _ => None,
        };
    }
}

fn conflicts(graph: &OrderGraph, timed: &[ListedEvent]) -> Vec<EventConflict> {
    let spans: HashMap<_, _> = timed
        .iter()
        .filter_map(|e| Some((e.event_id, e.span()?)))
        .collect();
    timed
        .iter()
        .flat_map(|e| clashes(graph, &spans, e.event_id))
        // Cặp đồng thời gặp hai lần, mỗi bên một lần.
        .filter(|c| c.order != EventOrder::Same || c.left < c.right)
        .collect()
}

/// Các sự kiện trong `spans` mà `left` đứng trước hoặc đồng thời theo bắc cầu, nhưng giờ lại trái.
fn clashes(
    graph: &OrderGraph,
    spans: &HashMap<Uuid, Span>,
    left: Uuid,
) -> impl Iterator<Item = EventConflict> {
    let trail = Arc::new(graph.trail(left));
    (1..trail.0.len()).filter_map(move |at| {
        let visit = &trail.0[at];
        let (a, b) = (spans.get(&left)?, spans.get(&visit.event)?);
        let (order, clash) = if visit.ordered {
            // «Trước» chỉ so giờ đầu: sự kiện dài có thể trùm qua đầu của sự kiện sau.
            (EventOrder::Before, a.start.is_not_before(b.start))
        } else {
            (EventOrder::Same, !a.touches(*b))
        };
        clash.then(|| EventConflict {
            left,
            right: visit.event,
            order,
            trail: Arc::clone(&trail),
            at,
        })
    })
}
