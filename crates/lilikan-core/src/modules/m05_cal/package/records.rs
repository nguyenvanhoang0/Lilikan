//! Bản ghi trao đổi của M5.
//!
//! Cột JSON giữ nguyên chữ đã lưu. Riêng mốc của cảnh là mảng JSON để N1 thấy ID lịch bên trong.

use std::collections::BTreeSet;

use rusqlite::Connection;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{CALENDAR_KIND, MarkJson, Result, events::EVENT_KIND, marks::BY_CALENDAR},
    storage::{calendar, event, main_line, order, origin, scene_time},
};
use crate::common::error::AppError;

pub(super) const LINE: &str = "cal_world_line";
pub(super) const ORIGIN: &str = "cal_story_origin";
pub(super) const SCENE_TIME: &str = "cal_scene_time";
pub(super) const ORDER: &str = "cal_event_constraint";
const VERSION: u64 = 1;

pub(super) fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Calendar {
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub created_utc_ms: i64,
    pub name: String,
    pub template_code: Option<String>,
    pub world_min_per_unit: Option<f64>,
    pub anchor: String,
    pub display: String,
    pub levels: Vec<Level>,
    pub namings: Vec<Naming>,
    pub regions: Vec<Region>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Level {
    pub level_id: String,
    pub name: String,
    pub level_kind: String,
    pub spec: String,
    pub parent_level_id: Option<String>,
    pub count_from: i64,
    pub astro_length: Option<f64>,
    pub sort: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Naming {
    pub naming_id: String,
    pub name: Option<String>,
    pub level_id: String,
    pub naming_kind: String,
    pub list1: String,
    pub list2: Option<String>,
    pub offset1: i64,
    pub offset2: i64,
    pub count_scope: String,
    pub leap_after: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Region {
    pub region_no: i64,
    pub region_label: Option<String>,
    pub start_mark: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Event {
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub context_id: Uuid,
    pub created_utc_ms: i64,
    pub title: String,
    pub summary: Option<String>,
    pub placement: Option<Placement>,
    pub tellings: Vec<Telling>,
}

// Không ghi dòng: chỉ dòng chính được mang, và mỗi máy tự sinh ID cho dòng đó.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Placement {
    pub placement_id: Uuid,
    pub start: Point,
    pub end: Option<Point>,
    pub confirmed_utc_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Point {
    pub point_id: Uuid,
    pub world_min: f64,
    /// Gói cũ không có hai trường dưới: mốc chính xác tới phút và nhập theo phút.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinate_kind: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Telling {
    pub telling_id: Uuid,
    pub scene_id: Uuid,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Line {
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub context_id: Uuid,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Origin {
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub world_start_mark: Option<String>,
    pub narrator_mark: Option<String>,
    pub gap_threshold_min: Option<f64>,
    /// Gói cũ không có bốn trường dưới, như `Point`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_start_length_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narrator_length_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_start_coordinate_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narrator_coordinate_kind: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct SceneTime {
    pub id: Uuid,
    pub context_id: Uuid,
    pub scene_id: Uuid,
    pub start_mark: MarkJson,
    pub end_mark: Option<MarkJson>,
    pub start_world_min: Option<f64>,
    pub end_world_min: Option<f64>,
    /// Gói cũ không có hai độ dài: mốc coi là chính xác tới phút.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_length_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_length_min: Option<f64>,
    pub shown_calendar_id: Option<Uuid>,
    pub calendar_link_hidden: bool,
    pub updated_utc_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Order {
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub context_id: Uuid,
    pub left_event_id: Uuid,
    pub right_event_id: Uuid,
    pub constraint_code: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Record {
    Calendar(Calendar),
    Event(Event),
    Line(Line),
    Origin(Origin),
    SceneTime(SceneTime),
    Order(Order),
}

/// Độ dài phải dương, và cách nhập chỉ nêu tên khi theo lịch; vắng là theo phút.
fn check_mark(length: Option<f64>, kind: &Option<String>) -> Result<()> {
    if length.is_some_and(|length| length <= 0.) || kind.as_ref().is_some_and(|k| k != BY_CALENDAR)
    {
        return Err(unreadable("Invalid calendar field: mark precision"));
    }
    Ok(())
}

impl Record {
    pub(super) fn decode(value: &Value) -> Result<Self> {
        fn typed<T: DeserializeOwned>(value: &Value) -> Result<T> {
            T::deserialize(value).map_err(|e| unreadable(format!("Invalid calendar record: {e}")))
        }
        if value["codec_version"] != VERSION {
            return Err(unreadable("Unsupported calendar record version"));
        }
        let record = match value["kind"].as_str() {
            Some(CALENDAR_KIND) => Self::Calendar(typed(value)?),
            Some(EVENT_KIND) => Self::Event(typed(value)?),
            Some(LINE) => Self::Line(typed(value)?),
            Some(ORIGIN) => Self::Origin(typed(value)?),
            Some(SCENE_TIME) => Self::SceneTime(typed(value)?),
            Some(ORDER) => Self::Order(typed(value)?),
            _ => return Err(unreadable("Unknown calendar record kind")),
        };
        record.check()?;
        Ok(record)
    }

    pub(super) fn encode(&self) -> Result<Value> {
        let (kind, value) = match self {
            Self::Calendar(r) => (CALENDAR_KIND, serde_json::to_value(r)),
            Self::Event(r) => (EVENT_KIND, serde_json::to_value(r)),
            Self::Line(r) => (LINE, serde_json::to_value(r)),
            Self::Origin(r) => (ORIGIN, serde_json::to_value(r)),
            Self::SceneTime(r) => (SCENE_TIME, serde_json::to_value(r)),
            Self::Order(r) => (ORDER, serde_json::to_value(r)),
        };
        let mut value = value.map_err(|e| unreadable(format!("Cannot encode {kind}: {e}")))?;
        value["kind"] = kind.into();
        value["codec_version"] = VERSION.into();
        Ok(value)
    }

    // Bắt gói hỏng trước lô ghi đầu, khi còn từ chối được cả gói.
    pub(super) fn check(&self) -> Result<()> {
        let bad = |field: &str| Err(unreadable(format!("Invalid calendar field: {field}")));
        let is_json = |text: &String| serde_json::from_str::<Value>(text).is_ok();
        match self {
            Self::Calendar(r) => {
                let ids: BTreeSet<_> = r.levels.iter().map(|l| &l.level_id).collect();
                let known = |id: &String| ids.contains(id);
                if !is_json(&r.anchor) || !is_json(&r.display) {
                    return bad("anchor");
                }
                if ids.len() != r.levels.len()
                    || r.levels
                        .iter()
                        .any(|l| !is_json(&l.spec) || !l.parent_level_id.iter().all(known))
                {
                    return bad("levels");
                }
                if r.namings.iter().any(|n| {
                    !known(&n.level_id) || !is_json(&n.list1) || !n.list2.iter().all(is_json)
                }) {
                    return bad("namings");
                }
                if r.regions
                    .iter()
                    .any(|r| r.region_label.is_none() || !r.start_mark.iter().all(is_json))
                {
                    return bad("regions");
                }
            }
            Self::Origin(r) => {
                if !r.world_start_mark.iter().all(is_json) || !r.narrator_mark.iter().all(is_json) {
                    return bad("origins");
                }
                let marks = [
                    (
                        r.world_start_mark.is_some(),
                        r.world_start_length_min,
                        &r.world_start_coordinate_kind,
                    ),
                    (
                        r.narrator_mark.is_some(),
                        r.narrator_length_min,
                        &r.narrator_coordinate_kind,
                    ),
                ];
                for (marked, length, kind) in marks {
                    if !marked && (length.is_some() || kind.is_some()) {
                        return bad("origins");
                    }
                    check_mark(length, kind)?;
                }
            }
            Self::SceneTime(r) => {
                let marks = std::iter::once(&r.start_mark).chain(&r.end_mark);
                if marks.into_iter().any(|mark| mark.parse("mark").is_err()) {
                    return bad("mark");
                }
                let lengths = [r.start_length_min, r.end_length_min];
                if lengths.into_iter().flatten().any(|length| length <= 0.)
                    || r.end_mark.is_none() && r.end_length_min.is_some()
                {
                    return bad("length");
                }
            }
            Self::Order(r) => {
                if r.left_event_id == r.right_event_id
                    || !matches!(r.constraint_code.as_str(), "before" | "same_time")
                {
                    return bad("constraint_code");
                }
            }
            Self::Event(r) => {
                let points = r.placement.iter();
                for point in points.flat_map(|p| std::iter::once(&p.start).chain(&p.end)) {
                    check_mark(point.length_min, &point.coordinate_kind)?;
                }
            }
            Self::Line(_) => {}
        }
        Ok(())
    }

    /// Bản đang có ở kho theo khóa đích của bản ghi.
    pub(super) fn stored(&self, db: &Connection) -> Result<Option<Self>> {
        Ok(match self {
            Self::Calendar(r) => calendar(db, r.id)?.map(Self::Calendar),
            Self::Event(r) => event(db, r.context_id, r.id)?.map(Self::Event),
            Self::Line(r) => {
                main_line(db, r.context_id)?.map(|id| Self::Line(Line { id, ..r.clone() }))
            }
            Self::Origin(r) => origin(db, r.owner_scope_id)?.map(Self::Origin),
            Self::SceneTime(r) => scene_time(db, r.context_id, r.scene_id)?.map(Self::SceneTime),
            Self::Order(r) => order(db, r.id)?.map(Self::Order),
        })
    }

    /// Nội dung tác giả thấy có giống kho không. ID con, giờ ghi và cờ ẩn lịch là của từng máy.
    /// Dòng chính luôn giống: hai máy tự sinh ID, và thiếu nó thì lượt nạp tự tạo.
    pub(super) fn same_in(&self, db: &Connection) -> Result<bool> {
        if matches!(self, Self::Line(_)) {
            return Ok(true);
        }
        Ok(self
            .stored(db)?
            .is_some_and(|stored| stored.content() == self.clone().content()))
    }

    fn content(mut self) -> Self {
        match &mut self {
            Self::Event(r) => {
                r.created_utc_ms = 0;
                if let Some(placement) = &mut r.placement {
                    placement.placement_id = Uuid::nil();
                    placement.confirmed_utc_ms = None;
                    placement.start.point_id = Uuid::nil();
                    if let Some(end) = &mut placement.end {
                        end.point_id = Uuid::nil();
                    }
                }
                for telling in &mut r.tellings {
                    telling.telling_id = Uuid::nil();
                }
                r.tellings.sort_by_key(|t| t.scene_id);
            }
            Self::Calendar(r) => r.created_utc_ms = 0,
            Self::Origin(r) => r.id = Uuid::nil(),
            Self::SceneTime(r) => {
                r.id = Uuid::nil();
                r.updated_utc_ms = 0;
                r.calendar_link_hidden = false;
            }
            Self::Line(_) | Self::Order(_) => {}
        }
        self
    }
}
