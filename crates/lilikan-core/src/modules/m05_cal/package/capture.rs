//! Chụp theo phạm vi, và từ chối dữ liệu mà bản ghi chưa có chỗ mang.

use rusqlite::Connection;
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::Result,
    records::{Line, Record, unreadable},
    storage::{calendar, event, id, list, order, origin, scene_time},
};
use crate::{
    common::error::{AppError, FieldError},
    foundation::n1_vault::package::PackageSelection,
};

/// Bảng codec mang. Bảng `cal_*` khác có hàng thì chụp phải dừng.
const TABLES: &[&str] = &[
    "cal_story_origins",
    "cal_calendars",
    "cal_levels",
    "cal_namings",
    "cal_regions",
    "cal_world_lines",
    "cal_scene_times",
    "cal_events",
    "cal_world_points",
    "cal_event_placements",
    "cal_event_constraints",
    "cal_tellings",
];

/// Cột M5 chưa ghi, hoặc giá trị chưa có mã ghi. Bản ghi không có chỗ cho chúng.
pub(super) const COLUMNS: &[(&str, &str, &str)] = &[
    ("cal_calendars", "edit_mode", "t.edit_mode<>'basic'"),
    ("cal_calendars", "owner_id", "t.owner_id IS NOT NULL"),
    (
        "cal_calendars",
        "borrowed_from_id",
        "t.borrowed_from_id IS NOT NULL",
    ),
    ("cal_calendars", "overrides", "t.overrides IS NOT NULL"),
    ("cal_calendars", "unit_kind", "t.unit_kind<>'flow'"),
    ("cal_calendars", "unit_error", "t.unit_error IS NOT NULL"),
    (
        "cal_calendars",
        "rate_segments",
        "t.rate_segments IS NOT NULL",
    ),
    ("cal_calendars", "tick_marks", "t.tick_marks IS NOT NULL"),
    (
        "cal_calendars",
        "owner_states",
        "t.owner_states IS NOT NULL",
    ),
    ("cal_regions", "place_id", "t.place_id IS NOT NULL"),
    ("cal_regions", "end_mark", "t.end_mark IS NOT NULL"),
    ("cal_regions", "note", "t.note IS NOT NULL"),
    ("cal_world_lines", "line_kind", "t.line_kind<>'main'"),
    ("cal_world_lines", "name", "t.name IS NOT NULL"),
    (
        "cal_world_lines",
        "from_line_id",
        "t.from_line_id IS NOT NULL",
    ),
    (
        "cal_world_lines",
        "split_world_min",
        "t.split_world_min IS NOT NULL",
    ),
    ("cal_scene_times", "line_id", "t.line_id IS NOT NULL"),
    ("cal_scene_times", "place_id", "t.place_id IS NOT NULL"),
    (
        "cal_world_points",
        "coordinate_kind",
        "t.coordinate_kind NOT IN ('world_min','calendar') OR t.world_min IS NULL",
    ),
    ("cal_world_points", "label", "t.label IS NOT NULL"),
    // Điểm không chỗ đặt nào trỏ tới thì không bản ghi nào mang nó. Hỏi riêng từng phía vì gộp
    // hai cột vào một `IN` thì không chỉ mục nào dùng được, mỗi điểm quét cả dòng.
    (
        "cal_world_points",
        "point_id",
        "NOT EXISTS(SELECT 1 FROM cal_event_placements p WHERE p.context_id=t.context_id
           AND p.line_id=t.line_id AND p.start_point_id=t.point_id)
         AND NOT EXISTS(SELECT 1 FROM cal_event_placements p WHERE p.context_id=t.context_id
           AND p.line_id=t.line_id AND p.end_point_id=t.point_id)",
    ),
    (
        "cal_event_placements",
        "placement_code",
        "t.placement_code<>'confirmed'",
    ),
    (
        "cal_event_placements",
        "start_point_id",
        "t.start_point_id IS NULL",
    ),
    (
        "cal_event_constraints",
        "constraint_code",
        "t.constraint_code NOT IN ('before','same_time')",
    ),
    (
        "cal_event_constraints",
        "evidence",
        "t.evidence IS NOT NULL",
    ),
    (
        "cal_tellings",
        "scene_part_id",
        "t.scene_part_id IS NOT NULL",
    ),
    ("cal_tellings", "pov_id", "t.pov_id IS NOT NULL"),
];

fn unsupported(field: String) -> AppError {
    let mut error = unreadable("Calendar data cannot be packaged yet");
    error.fields = Some(vec![FieldError {
        field,
        reason_key: "unsupported_table".into(),
    }]);
    error
}

// Bảng lạ chưa có hợp đồng phạm vi nên kiểm cả kho, như M9.
fn check_tables(db: &Connection) -> Result<()> {
    let names: Vec<String> = list(
        db,
        "SELECT name FROM sqlite_schema WHERE type='table' AND name GLOB 'cal_*' ORDER BY name",
        [],
        |r| r.get(0),
    )?;
    for name in names.into_iter().filter(|n| !TABLES.contains(&&**n)) {
        let quoted = name.replace('"', "\"\"");
        let sql = format!("SELECT EXISTS(SELECT 1 FROM \"{quoted}\")");
        if db.query_row(&sql, [], |r| r.get(0))? {
            return Err(unsupported(name));
        }
    }
    Ok(())
}

/// Câu tìm hàng của phạm vi `?1` mà bản ghi chưa mang được.
pub(super) fn column_sql(table: &str, filled: &str) -> String {
    let scoped = match table {
        "cal_calendars" => "t.scope_id=?1",
        "cal_regions" => {
            "t.calendar_id IN (SELECT calendar_id FROM cal_calendars WHERE scope_id=?1)"
        }
        _ => "t.context_id IN (SELECT context_id FROM contexts WHERE scope_id=?1)",
    };
    format!("SELECT EXISTS(SELECT 1 FROM {table} t WHERE {scoped} AND ({filled}))")
}

pub(super) fn check_columns(db: &Connection, scope: Uuid) -> Result<()> {
    for (table, column, filled) in COLUMNS {
        let sql = column_sql(table, filled);
        if db.query_row(&sql, [scope.as_bytes()], |r| r.get(0))? {
            return Err(unsupported(format!("{table}.{column}")));
        }
    }
    Ok(())
}

/// Chụp M5 của các phạm vi đã chọn, không xét công tắc tính năng. Mục ở Lưu trữ đi theo.
pub(super) fn capture(db: &Connection, selection: &PackageSelection) -> Result<Vec<Value>> {
    check_tables(db)?;
    let scopes = list(
        db,
        "SELECT scope_id FROM scopes ORDER BY scope_id",
        [],
        |r| id(r, "scope_id"),
    )?;
    let mut out = vec![];
    let mut push = |record: Option<Record>| -> Result<()> {
        // Khóa vừa đọc trong cùng giao dịch nên thiếu hàng là kho hỏng.
        let record = record.ok_or_else(|| unreadable("Calendar row disappeared"))?;
        record.check()?;
        out.push(record.encode()?);
        Ok(())
    };
    let keys = |sql: &str, scope: Uuid| {
        list(db, sql, [scope.as_bytes()], |r| {
            Ok((
                r.get(0).map(Uuid::from_bytes)?,
                r.get(1).map(Uuid::from_bytes)?,
            ))
        })
    };
    for scope in scopes.into_iter().filter(|s| selection.contains_scope(*s)) {
        check_columns(db, scope)?;
        let sql = "SELECT calendar_id,scope_id FROM cal_calendars WHERE scope_id=?";
        for (key, _) in keys(sql, scope)? {
            if selection.contains_object(key) {
                push(calendar(db, key)?.map(Record::Calendar))?;
            }
        }
        let sql = "SELECT l.line_id,l.context_id FROM cal_world_lines l JOIN contexts c
                   USING(context_id) WHERE c.scope_id=?";
        for (key, context_id) in keys(sql, scope)? {
            push(Some(Record::Line(Line {
                id: key,
                owner_scope_id: scope,
                context_id,
            })))?;
        }
        if let Some(found) = origin(db, scope)? {
            push(Some(Record::Origin(found)))?;
        }
        let sql = "SELECT e.event_id,e.context_id FROM cal_events e JOIN contexts c
                   USING(context_id) WHERE c.scope_id=?";
        for (key, context) in keys(sql, scope)? {
            if selection.contains_object(key) {
                let mut found = event(db, context, key)?;
                if let Some(event) = &mut found {
                    event
                        .tellings
                        .retain(|t| selection.contains_object(t.scene_id));
                }
                push(found.map(Record::Event))?;
            }
        }
        let sql = "SELECT t.scene_id,t.context_id FROM cal_scene_times t JOIN contexts c
                   USING(context_id) WHERE c.scope_id=?";
        for (key, context) in keys(sql, scope)? {
            if selection.contains_object(key) {
                push(scene_time(db, context, key)?.map(Record::SceneTime))?;
            }
        }
        let sql = "SELECT t.constraint_id,t.context_id FROM cal_event_constraints t JOIN contexts c
                   USING(context_id) WHERE c.scope_id=?";
        for (key, _) in keys(sql, scope)? {
            let found = order(db, key)?;
            if found.as_ref().is_none_or(|o| {
                selection.contains_object(o.left_event_id)
                    && selection.contains_object(o.right_event_id)
            }) {
                push(found.map(Record::Order))?;
            }
        }
    }
    Ok(out)
}
