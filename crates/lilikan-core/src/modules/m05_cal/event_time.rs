//! Giờ đang dùng của sự kiện trên dòng chính.
use super::events::{EVENT_KIND, require_event, writable_story};
use super::extent::{Extent, Span};
use super::marks::{BY_CALENDAR, PlacedMark};
use super::*;

/// Giờ của sự kiện. Có cuối thì phải có đầu, nên đầu là bắt buộc. Độ dài, theo phút, là của bậc nhỏ
/// nhất đã nhập ở mốc đó, trống là chính xác tới phút. Lúc ghi chỉ gửi kèm mốc `w`, mốc theo lịch
/// thì lõi tự tính.
#[derive(Clone, Debug, PartialEq)]
pub struct EventTime {
    /// Lúc sự kiện bắt đầu.
    pub start: Mark,
    /// Độ dài của mốc đầu.
    pub start_length_min: Option<f64>,
    /// Lúc sự kiện kết thúc, trống khi chưa biết.
    pub end: Option<Mark>,
    /// Độ dài của mốc cuối.
    pub end_length_min: Option<f64>,
}

struct Placement {
    id: Uuid,
    points: [Option<Uuid>; 2],
    time: Time,
}

/// Mốc đầu và mốc cuối đã quy đổi.
type Time = (PlacedMark, Option<PlacedMark>);

fn confirmed(t: &Connection, context: ContextId, event: Uuid) -> Result<Option<Placement>> {
    let optional = |r: &rusqlite::Row, i| {
        Ok::<_, rusqlite::Error>(r.get::<_, Option<_>>(i)?.map(Uuid::from_bytes))
    };
    let mark = |r: &rusqlite::Row, start, i: usize| {
        Ok::<_, rusqlite::Error>(PlacedMark {
            extent: Extent {
                start,
                length: r.get(i)?,
            },
            by_calendar: r.get(i + 1)?,
        })
    };
    Ok(t.query_row(
        "SELECT p.placement_id,p.start_point_id,p.end_point_id,s.world_min,s.length_min,
                s.coordinate_kind='calendar',e.world_min,e.length_min,e.coordinate_kind='calendar'
         FROM cal_event_placements p
         JOIN cal_world_lines l ON l.context_id=p.context_id AND l.line_id=p.line_id
           AND l.line_kind='main'
         JOIN cal_world_points s ON s.context_id=p.context_id AND s.line_id=p.line_id
           AND s.point_id=p.start_point_id
         LEFT JOIN cal_world_points e ON e.context_id=p.context_id AND e.line_id=p.line_id
           AND e.point_id=p.end_point_id
         WHERE p.context_id=? AND p.event_id=? AND p.placement_code='confirmed'",
        params![context.to_bytes(), event.as_bytes()],
        |r| {
            Ok(Placement {
                id: uuid(r, 0)?,
                points: [optional(r, 1)?, optional(r, 2)?],
                time: (
                    mark(r, r.get(3)?, 4)?,
                    r.get::<_, Option<f64>>(6)?
                        .map(|end| mark(r, end, 7))
                        .transpose()?,
                ),
            })
        },
    )
    .optional()?)
}

/// Giờ đang dùng của sự kiện, trống khi chưa có giờ.
pub(super) fn event_span(t: &Connection, context: ContextId, event: Uuid) -> Result<Option<Span>> {
    Ok(confirmed(t, context, event)?.map(|p| Span {
        start: p.time.0.extent,
        end: p.time.1.map(|end| end.extent),
    }))
}

/// Đặt, đổi hoặc xóa giờ của sự kiện, trả giờ cũ theo phút thế giới kèm độ dài. Mốc theo lịch quy
/// đổi một lần lúc ghi, và kho nhớ là nó nhập theo lịch. Mỗi sự kiện chỉ có một giờ đang dùng và
/// không để lại điểm mồ côi. Giờ trái với thứ tự vẫn ghi được. Ghi lại đúng giờ cũ thì không phát
/// sự kiện. Trả `input.invalid` khi mốc ngoài miền, bậc đã nhập không liền nhau, gửi độ dài kèm mốc
/// theo lịch, hoặc cuối sớm hơn hẳn đầu; `module.off` khi `tl.world` tắt hoặc mốc theo lịch mà
/// `tl.cal` tắt; `notfound.*` khi sự kiện hay lịch không dùng được.
pub fn set_event_time(
    t: &Transaction,
    context_id: ContextId,
    event_id: Uuid,
    time: Option<EventTime>,
    now: UtcMs,
) -> Result<Option<EventTime>> {
    let story = writable_story(t, context_id)?;
    require_event(t, story, event_id)?;
    let old = confirmed(t, context_id, event_id)?;
    let old_time = old.as_ref().map(|p| p.time);
    let time = time
        .map(|time| resolve(t, story, &time, old_time))
        .transpose()?;
    if time != old_time {
        write_time(t, context_id, event_id, old, time, now)?;
        time_changed(t, story, context_id, Some(event_id), now)?;
    }
    Ok(old_time.map(|(start, end)| {
        let (start, start_length_min) = start.to_world();
        let (end, end_length_min) = end.map(PlacedMark::to_world).unzip();
        EventTime {
            start,
            start_length_min,
            end,
            end_length_min: end_length_min.flatten(),
        }
    }))
}

fn resolve(t: &Transaction, story: StoryId, time: &EventTime, old: Option<Time>) -> Result<Time> {
    let (old_start, old_end) = old.unzip();
    let start = PlacedMark::resolve(
        t,
        story.0,
        &time.start,
        time.start_length_min,
        "start",
        old_start,
    )?;
    let end = PlacedMark::resolve_optional(
        t,
        story.0,
        time.end.as_ref(),
        time.end_length_min,
        "end",
        old_end.flatten(),
    )?;
    if end.is_some_and(|end| end.extent.is_before(start.extent)) {
        return Err(invalid("end", "out_of_range"));
    }
    Ok((start, end))
}

fn write_time(
    t: &Transaction,
    context: ContextId,
    event: Uuid,
    old: Option<Placement>,
    time: Option<Time>,
    now: UtcMs,
) -> Result<()> {
    let context_id = context.to_bytes();
    if let Some((start, end)) = time {
        let line = main_line(t, context)?;
        let point = |mark: PlacedMark| -> Result<[u8; 16]> {
            let id = Uuid::new_v4().into_bytes();
            t.execute(
                "INSERT INTO cal_world_points(context_id,line_id,point_id,coordinate_kind,world_min,
                 length_min) VALUES(?,?,?,?,?,?)",
                params![
                    context_id,
                    line.as_bytes(),
                    id,
                    if mark.by_calendar {
                        BY_CALENDAR
                    } else {
                        "world_min"
                    },
                    mark.extent.start,
                    mark.extent.length
                ],
            )?;
            Ok(id)
        };
        let start = point(start)?;
        let end = end.map(point).transpose()?;
        let placement = old.as_ref().map_or_else(Uuid::new_v4, |p| p.id);
        t.execute(
            "INSERT INTO cal_event_placements(placement_id,context_id,event_id,line_id,
             start_point_id,end_point_id,placement_code,confirmed_utc_ms)
             VALUES(?,?,?,?,?,?,'confirmed',?) ON CONFLICT(placement_id) DO UPDATE SET
             start_point_id=excluded.start_point_id,end_point_id=excluded.end_point_id,
             confirmed_utc_ms=excluded.confirmed_utc_ms",
            params![
                placement.as_bytes(),
                context_id,
                event.as_bytes(),
                line.as_bytes(),
                start,
                end,
                now
            ],
        )?;
    } else if let Some(old) = &old {
        t.execute(
            "DELETE FROM cal_event_placements WHERE placement_id=?",
            [old.id.as_bytes()],
        )?;
    }
    for point in old.iter().flat_map(|p| p.points).flatten() {
        // Mốc đang thử có thể trỏ chung điểm, nên chỉ xóa điểm không còn ai dùng.
        t.execute(
            "DELETE FROM cal_world_points WHERE context_id=?1 AND point_id=?2 AND NOT EXISTS(
               SELECT 1 FROM cal_event_placements
               WHERE context_id=?1 AND (start_point_id=?2 OR end_point_id=?2))",
            params![context_id, point.as_bytes()],
        )?;
    }
    Ok(())
}

/// Báo giờ sự kiện đổi, hoặc mốc gốc của Truyện đổi khi không có đối tượng.
pub(super) fn time_changed(
    t: &Transaction,
    story: StoryId,
    context: ContextId,
    event: Option<Uuid>,
    now: UtcMs,
) -> Result<()> {
    append_core_event(
        t,
        &NewCoreEvent {
            event_kind: "cal.time_changed",
            scope_id: Some(story.0),
            context_id: Some(context.0),
            object_id: event,
            object_kind: event.map(|_| EVENT_KIND),
            payload: None,
        },
        now,
    )?;
    Ok(())
}
