//! M5 · Lịch và thời gian thế giới.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.
use crate::common::{UtcMs, error::AppError};
use crate::common::{
    error::FieldError,
    id::{ContextId, OpId, StoryId},
};
use crate::foundation::{
    n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        object_registry::create_object,
    },
    n6_framework::configuration::{ScopeTarget, read_scope_features},
};
use rusqlite::OptionalExtension;
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;
type Result<T> = std::result::Result<T, AppError>;
/// Loại đối tượng của lịch trong sổ của N1.
const CALENDAR_KIND: &str = "cal_calendar";
/// Giá trị của từng bậc trên chuỗi chính và giờ nhập được.
/// Giới hạn áp dụng cho x. Bậc cha có thể vượt i64 khi các bậc dưới rất ngắn.
pub type Position = BTreeMap<String, i128>;
/// Một thay đổi Cơ bản. Chỉ số ô dồn tính từ 0.
pub enum BasicEdit<'a> {
    Rename(&'a str),
    RenameLevel(&'a str, &'a str),
    SetEvenN(&'a str, f64),
    SetTable(&'a str, Vec<Value>, Option<usize>),
    SetLeap(&'a str, Leap),
    SetAnchor(f64),
}
/// Ba lựa chọn nhuận của chế độ Cơ bản.
pub enum Leap {
    None,
    Four,
    Gregorian,
}
#[derive(Deserialize, Serialize, PartialEq)]
#[serde(untagged)]
enum Spec {
    One {
        unit: String,
    },
    Even {
        from: String,
        n: f64,
        leap: Vec<[i64; 3]>,
        phase: i64,
    },
    Table {
        from: String,
        within: String,
        lengths: Vec<Value>,
        remainder: Option<usize>,
    },
    Sub {
        divide: i64,
        input: bool,
    },
}
#[derive(Deserialize, PartialEq)]
struct Level {
    name: String,
    parent: Option<String>,
    count: i64,
    astro: Option<f64>,
    sort: i64,
    spec: Spec,
}
#[derive(Deserialize, PartialEq)]
struct Naming {
    id: String,
    name: String,
    level: String,
    list1: Value,
    list2: Option<Value>,
    scope: String,
    leap_after: Option<i64>,
}
#[derive(Deserialize, PartialEq)]
struct Template {
    rate: f64,
    levels: BTreeMap<String, Level>,
    names: Vec<Naming>,
    display: Value,
}
/// Ảnh chụp lịch đã đọc để quy đổi nhiều lần mà không truy vấn lại kho.
pub struct Calendar {
    scope: Uuid,
    code: String,
    name: String,
    anchor: f64,
    data: Template,
}
fn invalid(field: &str, reason: &str) -> AppError {
    let mut e = AppError::new("input.invalid");
    e.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: reason.into(),
    }]);
    e
}
fn range() -> AppError {
    invalid("position", "out_of_range")
}
fn decode<T: serde::de::DeserializeOwned>(s: String) -> Result<T> {
    serde_json::from_str(&s).map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))
}
/// Bốn mẫu Cơ bản theo mã.
fn templates() -> Result<BTreeMap<String, Template>> {
    decode(include_str!("templates.json").into())
}
fn template(code: &str) -> Result<Template> {
    templates()?
        .remove(code)
        .ok_or_else(|| invalid("template_code", "unknown_template"))
}
/// Phạm vi phải là Truyện, và Truyện đang bật Lịch.
fn require(t: &Connection, s: Uuid) -> Result<()> {
    require_feature(t, s, "tl.cal")
}
/// Phạm vi phải là Truyện, và Truyện đang bật tính năng `key`.
fn require_feature(t: &Connection, s: Uuid, key: &str) -> Result<()> {
    if !any_feature(t, s, &[key])? {
        return Err(AppError::new("module.off").with_detail(key));
    }
    Ok(())
}
/// Phạm vi phải là Truyện. Trả Truyện có bật ít nhất một tính năng trong `keys` hay không.
fn any_feature(t: &Connection, s: Uuid, keys: &[&str]) -> Result<bool> {
    require_story(t, s)?;
    let features = read_scope_features(t, ScopeTarget::Story(StoryId(s)))?;
    Ok(keys
        .iter()
        .any(|&key| features.get(key).is_some_and(|f| f.value)))
}
/// Chỉ Truyện dùng được Lịch. Phạm vi thiếu trả notfound.object.
fn require_story(t: &Connection, s: Uuid) -> Result<()> {
    let kind: String = t
        .query_row(
            "SELECT scope_kind FROM scopes WHERE scope_id=?1",
            [s.as_bytes()],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if kind != "story" {
        return Err(invalid("scope_id", "scope_not_story"));
    }
    Ok(())
}
fn event(t: &Transaction, s: Uuid, id: Uuid, now: UtcMs) -> Result<()> {
    append_core_event(
        t,
        &NewCoreEvent {
            event_kind: "cal.calendar_changed",
            scope_id: Some(s),
            context_id: None,
            object_id: Some(id),
            object_kind: Some(CALENDAR_KIND),
            payload: Some(&json!({"calendar_id":id})),
        },
        now,
    )?;
    Ok(())
}
fn spec_json(spec: &Spec) -> Result<String> {
    serde_json::to_string(spec)
        .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))
}
fn insert_parts(t: &Transaction, id: Uuid, data: &Template) -> Result<()> {
    // Khóa ngoại tự tham chiếu đòi hỏi ghi bậc cha trước.
    let mut levels: Vec<_> = data.levels.iter().collect();
    levels.sort_by_key(|(_, l)| std::cmp::Reverse(l.sort));
    for (key, l) in levels {
        let kind = match l.spec {
            Spec::One { .. } => "one",
            Spec::Even { .. } => "even",
            Spec::Table { .. } => "table",
            Spec::Sub { .. } => "sub",
        };
        t.execute("INSERT INTO cal_levels(calendar_id,level_id,name,level_kind,spec,parent_level_id,count_from,astro_length,sort) VALUES(?,?,?,?,?,?,?,?,?)",params![id.as_bytes(),key,l.name,kind,spec_json(&l.spec)?,l.parent,l.count,l.astro,l.sort])?;
    }
    for g in &data.names {
        t.execute("INSERT INTO cal_namings(calendar_id,naming_id,name,level_id,naming_kind,list1,list2,count_scope,leap_after) VALUES(?,?,?,?,?,?,?,?,?)",params![id.as_bytes(),g.id,g.name,g.level,if g.list2.is_some(){"combo"}else{"list"},g.list1.to_string(),g.list2.as_ref().map(Value::to_string),g.scope,g.leap_after])?;
    }
    Ok(())
}
/// Tạo trọn lịch và dòng chính trong giao dịch của bên gọi; `op_id` là ID lịch. Gửi lại cùng nội
/// dung trả lịch cũ, khác nội dung trả `conflict.state` không kèm `detail`. Truyện đang dùng lịch
/// khác cũng trả `conflict.state`, `detail` là ID lịch đó. Tên trống, phạm vi, tính năng hoặc mẫu
/// sai trả lỗi trước khi ghi.
pub fn create_calendar(
    t: &Transaction,
    op_id: OpId,
    s: Uuid,
    code: &str,
    name: &str,
    anchor: f64,
    now: UtcMs,
) -> Result<Uuid> {
    require(t, s)?;
    let name = required_name(name)?;
    if created_before(t, op_id.0, s, code, name, anchor)? {
        return Ok(op_id.0);
    }
    removal::only_calendar(t, s)?;
    insert_calendar(t, op_id.0, s, code, name, anchor, now)?;
    Ok(op_id.0)
}
/// Lượt gửi lại của đúng nội dung này. ID đã dùng cho thứ khác hoặc nội dung khác trả
/// `conflict.state`.
fn created_before(
    t: &Connection,
    id: Uuid,
    s: Uuid,
    code: &str,
    name: &str,
    anchor: f64,
) -> Result<bool> {
    let used: bool = t.query_row(
        "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?)",
        [id.as_bytes()],
        |r| r.get(0),
    )?;
    if !used {
        return Ok(false);
    }
    let same = t
        .query_row(
            "SELECT scope_id=?2 AND template_code IS ?3 AND name=?4,json_extract(anchor,'$.t')
             FROM cal_calendars WHERE calendar_id=?1",
            params![id.as_bytes(), s.as_bytes(), code, name],
            |r| Ok(r.get::<_, bool>(0)? && r.get::<_, f64>(1)? == anchor),
        )
        .optional()?;
    if same != Some(true) {
        return Err(AppError::new("conflict.state"));
    }
    Ok(true)
}
/// Tên đã cắt khoảng trắng hai đầu, trống trả `input.invalid`, `required`.
fn required_name(name: &str) -> Result<&str> {
    Some(name.trim())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| invalid("name", "required"))
}
fn insert_calendar(
    t: &Transaction,
    id: Uuid,
    s: Uuid,
    code: &str,
    name: &str,
    anchor: f64,
    now: UtcMs,
) -> Result<()> {
    let data = template(code)?;
    validate(&data, anchor)?;
    let context: [u8; 16] = t.query_row(
        "SELECT context_id FROM contexts WHERE scope_id=? AND context_kind='main'",
        [s.as_bytes()],
        |r| r.get(0),
    )?;
    create_object(t, id, CALENDAR_KIND, Some(s), now)?;
    t.execute("INSERT INTO cal_calendars(calendar_id,scope_id,name,template_code,world_min_per_unit,anchor,display,created_utc_ms) VALUES(?,?,?,?,?,?,?,?)",params![id.as_bytes(),s.as_bytes(),name,code,data.rate,json!({"t":anchor}).to_string(),data.display.to_string(),now])?;
    insert_parts(t, id, &data)?;
    t.execute(
        "INSERT INTO cal_regions(calendar_id,region_no,region_label,start_mark) VALUES(?,0,'*',?)",
        params![id.as_bytes(), json!(["w", anchor]).to_string()],
    )?;
    main_line(t, ContextId::from_bytes(context))?;
    event(t, s, id, now)
}
/// Dòng chính của ngữ cảnh, tạo khi chưa có.
fn main_line(t: &Transaction, context: ContextId) -> Result<Uuid> {
    t.execute("INSERT INTO cal_world_lines(context_id,line_id,line_kind) SELECT ?1,?2,'main' WHERE NOT EXISTS(SELECT 1 FROM cal_world_lines WHERE context_id=?1 AND line_kind='main')",params![context.to_bytes(),Uuid::new_v4().as_bytes()])?;
    Ok(t.query_row(
        "SELECT line_id FROM cal_world_lines WHERE context_id=? AND line_kind='main'",
        [context.to_bytes()],
        |r| uuid(r, 0),
    )?)
}
fn uuid(r: &rusqlite::Row, index: usize) -> rusqlite::Result<Uuid> {
    r.get(index).map(Uuid::from_bytes)
}
/// Đọc lịch Cơ bản, báo notfound.object khi thiếu lịch và module.off khi tắt.
pub fn load_calendar(t: &Connection, id: Uuid) -> Result<Calendar> {
    // Lịch không dựng từ mẫu nào thì mã trống.
    let (s,code,name,anchor,rate,display)=t.query_row("SELECT scope_id,template_code,name,json_extract(anchor,'$.t'),world_min_per_unit,display FROM cal_calendars WHERE calendar_id=?",[id.as_bytes()],|r|Ok((r.get(0)?,r.get::<_,Option<String>>(1)?.unwrap_or_default(),r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).optional()?.ok_or_else(||AppError::new("notfound.object"))?;
    let scope = Uuid::from_bytes(s);
    require(t, scope)?;
    let mut levels = BTreeMap::new();
    let mut q=t.prepare("SELECT level_id,name,parent_level_id,count_from,astro_length,sort,spec FROM cal_levels WHERE calendar_id=?")?;
    let mut it = q.query([id.as_bytes()])?;
    while let Some(r) = it.next()? {
        levels.insert(
            r.get(0)?,
            Level {
                name: r.get(1)?,
                parent: r.get(2)?,
                count: r.get(3)?,
                astro: r.get(4)?,
                sort: r.get(5)?,
                spec: decode(r.get(6)?)?,
            },
        );
    }
    let mut names = vec![];
    let mut q=t.prepare("SELECT naming_id,coalesce(name,''),level_id,list1,list2,count_scope,leap_after FROM cal_namings WHERE calendar_id=? ORDER BY naming_id")?;
    let mut it = q.query([id.as_bytes()])?;
    while let Some(r) = it.next()? {
        names.push(Naming {
            id: r.get(0)?,
            name: r.get(1)?,
            level: r.get(2)?,
            list1: decode(r.get(3)?)?,
            list2: r.get::<_, Option<String>>(4)?.map(decode).transpose()?,
            scope: r.get(5)?,
            leap_after: r.get(6)?,
        });
    }
    let data = Template {
        levels,
        rate,
        names,
        display: decode(display)?,
    };
    validate(&data, anchor)?;
    Ok(Calendar {
        scope,
        code,
        name,
        anchor,
        data,
    })
}
mod conversion;
pub use conversion::{from_world_min, to_world_min};
pub mod commands;
mod edit;
mod label;
use edit::validate;
pub use edit::{edit_basic, rebuild_from_template};
mod extent;
mod marks;
pub use marks::{Mark, MarkJson};
mod scene_times;
pub use scene_times::{
    EndReason, SceneEndPreview, SceneTimeInput, SceneTimeReviews, SceneTimeRow, SceneTimeView,
    preview_scene_end, refresh_scene_time_reviews, restore_scene_time, scene_times, set_scene_time,
};
mod events;
pub use events::{
    archive_event, create_event, link_event_scene, restore_event, unlink_event_scene, update_event,
};
mod event_time;
pub use event_time::{EventTime, set_event_time};
mod event_order;
pub use event_order::{EventOrder, set_event_order};
mod event_list;
pub use event_list::{
    EventConflict, EventList, ListedEvent, event_conflict, list_archived_events, list_events,
};
mod reader;
pub use reader::CalendarReader;
mod origins;
pub use origins::{StoryOrigins, set_story_origins, story_origins};
mod package;
pub use package::CalendarPackageCodec;
mod removal;
pub use removal::{
    CalendarRemovalPreview, preview_calendar_removal, remove_calendar, restore_calendar,
};
#[cfg(test)]
mod tests;
