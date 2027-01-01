//! Đọc bản ghi từ kho. Chụp, so sánh và hậu kiểm cùng dùng các hàm này, nên cột nào vào gói thì
//! cột đó cũng được kiểm sau khi nạp.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{CALENDAR_KIND, MarkJson, Result, decode as stored_json, events::EVENT_KIND},
    records::{
        Calendar, Event, Level, Naming, ORIGIN, Order, Origin, Placement, Point, Region, SceneTime,
        Telling,
    },
};

pub(super) fn id(row: &Row, column: &str) -> rusqlite::Result<Uuid> {
    row.get(column).map(Uuid::from_bytes)
}

fn optional_id(row: &Row, column: &str) -> rusqlite::Result<Option<Uuid>> {
    Ok(row.get::<_, Option<_>>(column)?.map(Uuid::from_bytes))
}

pub(super) fn list<T>(
    db: &Connection,
    sql: &str,
    key: impl rusqlite::Params,
    read: impl FnMut(&Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let mut stmt = db.prepare_cached(sql)?;
    let rows = stmt
        .query_map(key, read)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// Tên của lịch hay sự kiện; loại khác thì không có.
pub(super) fn item_title(db: &Connection, kind: &str, key: Uuid) -> Result<Option<String>> {
    let sql = match kind {
        CALENDAR_KIND => "SELECT name FROM cal_calendars WHERE calendar_id=?",
        EVENT_KIND => "SELECT title FROM cal_events WHERE event_id=? LIMIT 1",
        _ => return Ok(None),
    };
    Ok(db
        .prepare_cached(sql)?
        .query_row([key.as_bytes()], |r| r.get(0))
        .optional()?)
}

pub(super) fn calendar(db: &Connection, key: Uuid) -> Result<Option<Calendar>> {
    let found = db
        .prepare_cached("SELECT * FROM cal_calendars WHERE calendar_id=?")?
        .query_row([key.as_bytes()], |r| {
            Ok(Calendar {
                id: key,
                owner_scope_id: id(r, "scope_id")?,
                created_utc_ms: r.get("created_utc_ms")?,
                name: r.get("name")?,
                template_code: r.get("template_code")?,
                world_min_per_unit: r.get("world_min_per_unit")?,
                anchor: r.get("anchor")?,
                display: r.get("display")?,
                levels: vec![],
                namings: vec![],
                regions: vec![],
            })
        })
        .optional()?;
    let Some(mut calendar) = found else {
        return Ok(None);
    };
    calendar.levels = list(
        db,
        "SELECT * FROM cal_levels WHERE calendar_id=? ORDER BY level_id",
        [key.as_bytes()],
        |r| {
            Ok(Level {
                level_id: r.get("level_id")?,
                name: r.get("name")?,
                level_kind: r.get("level_kind")?,
                spec: r.get("spec")?,
                parent_level_id: r.get("parent_level_id")?,
                count_from: r.get("count_from")?,
                astro_length: r.get("astro_length")?,
                sort: r.get("sort")?,
            })
        },
    )?;
    calendar.namings = list(
        db,
        "SELECT * FROM cal_namings WHERE calendar_id=? ORDER BY naming_id",
        [key.as_bytes()],
        |r| {
            Ok(Naming {
                naming_id: r.get("naming_id")?,
                name: r.get("name")?,
                level_id: r.get("level_id")?,
                naming_kind: r.get("naming_kind")?,
                list1: r.get("list1")?,
                list2: r.get("list2")?,
                offset1: r.get("offset1")?,
                offset2: r.get("offset2")?,
                count_scope: r.get("count_scope")?,
                leap_after: r.get("leap_after")?,
            })
        },
    )?;
    calendar.regions = list(
        db,
        "SELECT * FROM cal_regions WHERE calendar_id=? ORDER BY region_no",
        [key.as_bytes()],
        |r| {
            Ok(Region {
                region_no: r.get("region_no")?,
                region_label: r.get("region_label")?,
                start_mark: r.get("start_mark")?,
            })
        },
    )?;
    Ok(Some(calendar))
}

pub(super) fn event(db: &Connection, context: Uuid, key: Uuid) -> Result<Option<Event>> {
    let keys = params![context.as_bytes(), key.as_bytes()];
    let found = db
        .prepare_cached(
            "SELECT e.title,e.summary,o.owner_scope_id,o.created_utc_ms FROM cal_events e
             JOIN objects o ON o.object_id=e.event_id WHERE e.context_id=? AND e.event_id=?",
        )?
        .query_row(keys, |r| {
            Ok(Event {
                id: key,
                owner_scope_id: id(r, "owner_scope_id")?,
                context_id: context,
                created_utc_ms: r.get("created_utc_ms")?,
                title: r.get("title")?,
                summary: r.get("summary")?,
                placement: None,
                tellings: vec![],
            })
        })
        .optional()?;
    let Some(mut event) = found else {
        return Ok(None);
    };
    event.placement = db
        .prepare_cached(
            "SELECT p.placement_id,p.start_point_id,p.end_point_id,p.confirmed_utc_ms,
                    s.world_min AS start_min,e.world_min AS end_min,
                    s.length_min AS start_length,e.length_min AS end_length,
                    nullif(s.coordinate_kind,'world_min') AS start_kind,
                    nullif(e.coordinate_kind,'world_min') AS end_kind
             FROM cal_event_placements p
             JOIN cal_world_lines l ON l.context_id=p.context_id AND l.line_id=p.line_id
               AND l.line_kind='main'
             JOIN cal_world_points s ON s.context_id=p.context_id AND s.line_id=p.line_id
               AND s.point_id=p.start_point_id
             LEFT JOIN cal_world_points e ON e.context_id=p.context_id AND e.line_id=p.line_id
               AND e.point_id=p.end_point_id
             WHERE p.context_id=? AND p.event_id=? AND p.placement_code='confirmed'",
        )?
        .query_row(keys, |r| {
            Ok(Placement {
                placement_id: id(r, "placement_id")?,
                start: Point {
                    point_id: id(r, "start_point_id")?,
                    world_min: r.get("start_min")?,
                    length_min: r.get("start_length")?,
                    coordinate_kind: r.get("start_kind")?,
                },
                end: match optional_id(r, "end_point_id")? {
                    Some(point_id) => Some(Point {
                        point_id,
                        world_min: r.get("end_min")?,
                        length_min: r.get("end_length")?,
                        coordinate_kind: r.get("end_kind")?,
                    }),
                    None => None,
                },
                confirmed_utc_ms: r.get("confirmed_utc_ms")?,
            })
        })
        .optional()?;
    event.tellings = list(
        db,
        "SELECT telling_id,scene_id FROM cal_tellings WHERE context_id=? AND event_id=?
         ORDER BY telling_id",
        keys,
        |r| {
            Ok(Telling {
                telling_id: id(r, "telling_id")?,
                scene_id: id(r, "scene_id")?,
            })
        },
    )?;
    Ok(Some(event))
}

pub(super) fn main_line(db: &Connection, context: Uuid) -> Result<Option<Uuid>> {
    Ok(db
        .prepare_cached(
            "SELECT line_id FROM cal_world_lines WHERE context_id=? AND line_kind='main'",
        )?
        .query_row([context.as_bytes()], |r| id(r, "line_id"))
        .optional()?)
}

pub(super) fn origin(db: &Connection, story: Uuid) -> Result<Option<Origin>> {
    Ok(db
        .prepare_cached("SELECT * FROM cal_story_origins WHERE story_id=?")?
        .query_row([story.as_bytes()], |r| {
            Ok(Origin {
                // Bảng không có ID riêng. Dùng thẳng ID Truyện sẽ trùng với chính Truyện.
                id: Uuid::new_v5(&story, ORIGIN.as_bytes()),
                owner_scope_id: story,
                world_start_mark: r.get("world_start_mark")?,
                narrator_mark: r.get("narrator_mark")?,
                gap_threshold_min: r.get("gap_threshold_min")?,
                world_start_length_min: r.get("world_start_length_min")?,
                narrator_length_min: r.get("narrator_length_min")?,
                world_start_coordinate_kind: r.get("world_start_coordinate_kind")?,
                narrator_coordinate_kind: r.get("narrator_coordinate_kind")?,
            })
        })
        .optional()?)
}

pub(super) fn scene_time(db: &Connection, context: Uuid, scene: Uuid) -> Result<Option<SceneTime>> {
    let found = db
        .prepare_cached("SELECT * FROM cal_scene_times WHERE context_id=? AND scene_id=?")?
        .query_row(params![context.as_bytes(), scene.as_bytes()], |r| {
            let marks: (String, Option<String>) = (r.get("start_mark")?, r.get("end_mark")?);
            Ok((
                marks,
                SceneTime {
                    id: Uuid::new_v5(&scene, context.as_bytes()),
                    context_id: context,
                    scene_id: scene,
                    start_mark: MarkJson(Value::Null),
                    end_mark: None,
                    start_world_min: r.get("start_world_min")?,
                    end_world_min: r.get("end_world_min")?,
                    start_length_min: r.get("start_length_min")?,
                    end_length_min: r.get("end_length_min")?,
                    shown_calendar_id: optional_id(r, "shown_calendar_id")?,
                    calendar_link_hidden: r.get("calendar_link_hidden")?,
                    updated_utc_ms: r.get("updated_utc_ms")?,
                },
            ))
        })
        .optional()?;
    let Some(((start, end), mut time)) = found else {
        return Ok(None);
    };
    time.start_mark = stored_json(start)?;
    time.end_mark = end.map(stored_json).transpose()?;
    Ok(Some(time))
}

pub(super) fn order(db: &Connection, key: Uuid) -> Result<Option<Order>> {
    Ok(db
        .prepare_cached(
            "SELECT c.*,x.scope_id FROM cal_event_constraints c JOIN contexts x USING(context_id)
             WHERE c.constraint_id=?",
        )?
        .query_row([key.as_bytes()], |r| {
            Ok(Order {
                id: key,
                owner_scope_id: id(r, "scope_id")?,
                context_id: id(r, "context_id")?,
                left_event_id: id(r, "left_event_id")?,
                right_event_id: id(r, "right_event_id")?,
                constraint_code: r.get("constraint_code")?,
            })
        })
        .optional()?)
}
