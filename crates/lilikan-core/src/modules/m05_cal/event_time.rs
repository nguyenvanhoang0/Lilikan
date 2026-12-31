//! Giờ đang dùng của sự kiện trên dòng chính.
use super::events::{EVENT_KIND, require_event, writable_story};
use super::marks::world_min;
use super::*;

/// Giờ của sự kiện. Có cuối thì phải có đầu, nên đầu là bắt buộc.
#[derive(Clone, Debug, PartialEq)]
pub struct EventTime {
    /// Lúc sự kiện bắt đầu.
    pub start: Mark,
    /// Lúc sự kiện kết thúc, trống khi chưa biết.
    pub end: Option<Mark>,
}

struct Placement {
    id: Uuid,
    points: [Option<Uuid>; 2],
    minutes: (f64, Option<f64>),
}

fn confirmed(t: &Connection, context: ContextId, event: Uuid) -> Result<Option<Placement>> {
    let optional = |r: &rusqlite::Row, i| {
        Ok::<_, rusqlite::Error>(r.get::<_, Option<_>>(i)?.map(Uuid::from_bytes))
    };
    Ok(t.query_row(
        "SELECT p.placement_id,p.start_point_id,p.end_point_id,s.world_min,e.world_min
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
                minutes: (r.get(3)?, r.get(4)?),
            })
        },
    )
    .optional()?)
}

/// Phút đầu và phút cuối đang dùng của sự kiện, trống khi chưa có giờ.
pub(super) fn event_minutes(
    t: &Connection,
    context: ContextId,
    event: Uuid,
) -> Result<Option<(f64, Option<f64>)>> {
    Ok(confirmed(t, context, event)?.map(|p| p.minutes))
}

/// Đặt, đổi hoặc xóa giờ của sự kiện, trả giờ cũ theo phút thế giới. Mốc theo lịch quy đổi một
/// lần lúc ghi. Mỗi sự kiện chỉ có một giờ đang dùng và không để lại điểm mồ côi. Giờ trái
/// với thứ tự vẫn ghi được. Ghi lại đúng giờ cũ thì không phát sự kiện. Trả `input.invalid`
/// khi mốc ngoài miền hoặc cuối trước đầu, `module.off` khi `tl.world` tắt hoặc mốc theo lịch
/// mà `tl.cal` tắt, `notfound.*` khi sự kiện hay lịch không dùng được.
pub fn set_event_time(
    t: &Transaction,
    context_id: ContextId,
    event_id: Uuid,
    time: Option<EventTime>,
    now: UtcMs,
) -> Result<Option<EventTime>> {
    let story = writable_story(t, context_id)?;
    require_event(t, story, event_id)?;
    let minutes = match &time {
        None => None,
        Some(time) => {
            let start = world_min(t, story.0, &time.start, "start")?;
            let end = match &time.end {
                Some(end) => Some(world_min(t, story.0, end, "end")?),
                None => None,
            };
            if end.is_some_and(|end| end < start) {
                return Err(invalid("end", "out_of_range"));
            }
            Some((start, end))
        }
    };
    let old = confirmed(t, context_id, event_id)?;
    let old_minutes = old.as_ref().map(|p| p.minutes);
    if minutes != old_minutes {
        write_time(t, context_id, event_id, old, minutes, now)?;
        time_changed(t, story, context_id, Some(event_id), now)?;
    }
    Ok(old_minutes.map(|(start, end)| EventTime {
        start: Mark::World(start),
        end: end.map(Mark::World),
    }))
}

fn write_time(
    t: &Transaction,
    context: ContextId,
    event: Uuid,
    old: Option<Placement>,
    minutes: Option<(f64, Option<f64>)>,
    now: UtcMs,
) -> Result<()> {
    let context_id = context.to_bytes();
    if let Some((start, end)) = minutes {
        let line = main_line(t, context)?;
        let point = |minute: f64| -> Result<[u8; 16]> {
            let id = Uuid::new_v4().into_bytes();
            t.execute(
                "INSERT INTO cal_world_points(context_id,line_id,point_id,coordinate_kind,world_min)
                 VALUES(?,?,?,'world_min',?)",
                params![context_id, line.as_bytes(), id, minute],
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
