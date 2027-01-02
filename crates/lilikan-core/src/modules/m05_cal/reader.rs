//! Bên cung cấp hợp đồng đọc `lich.v1` (phiếu P-M98).
use super::{event_list, events::context_story, label::LabelForm, scene_times::SWITCHES, *};
use crate::{
    contracts::{
        MAX_SAFE_INTEGER, calendar::v1 as contract, timeline::v1::TimelineProvider,
        validate_id_batch,
    },
    foundation::n6_framework::configuration::interface_language,
};
use std::collections::{HashMap, HashSet};

/// Giờ xác nhận của sự kiện `e` trên dòng `l`: `s` là điểm đầu, `f` là điểm cuối.
const PLACEMENT: &str = "cal_event_placements p ON p.context_id=e.context_id
       AND p.event_id=e.event_id AND p.line_id=l.line_id AND p.placement_code='confirmed'
     LEFT JOIN cal_world_points s ON s.context_id=p.context_id AND s.line_id=p.line_id
       AND s.point_id=p.start_point_id
     LEFT JOIN cal_world_points f ON f.context_id=p.context_id AND f.line_id=p.line_id
       AND f.point_id=p.end_point_id";

/// Đọc Lịch với thứ tự kể của Timeline do bên gọi nối vào. Mọi hàm chỉ đọc.
pub struct CalendarReader<'a, T> {
    /// Nguồn thứ tự kể, dùng để suy giờ cuối của cảnh.
    pub timeline: &'a T,
}

impl<'tx, T> contract::CalendarProvider<Transaction<'tx>> for CalendarReader<'_, T>
where
    T: TimelineProvider<Transaction<'tx>>,
{
    fn lines(
        &self,
        tx: &Transaction<'tx>,
        request: contract::LinesRequest,
    ) -> Result<Vec<contract::WorldLine>> {
        provided(tx, request.context_id)?;
        let mut stmt = tx.prepare(
            "SELECT line_id,line_kind,name,from_line_id,split_world_min FROM cal_world_lines
             WHERE context_id=? ORDER BY line_kind<>'main',line_id",
        )?;
        let mut rows = stmt.query([request.context_id.to_bytes()])?;
        let mut lines = vec![];
        while let Some(r) = rows.next()? {
            lines.push(contract::WorldLine {
                id: uuid(r, 0)?,
                kind: code(r.get(1)?)?,
                name: r.get(2)?,
                from_line_id: r.get::<_, Option<_>>(3)?.map(Uuid::from_bytes),
                split_world_min: r.get(4)?,
            });
        }
        Ok(lines)
    }

    fn scene_times(
        &self,
        tx: &Transaction<'tx>,
        request: contract::SceneTimesRequest,
    ) -> Result<Vec<contract::SceneTime>> {
        validate_id_batch("scene_ids", request.scene_ids.len())?;
        let context_id = request.context_id;
        provided(tx, context_id)?;
        let main_line = tx
            .query_row(
                "SELECT line_id FROM cal_world_lines WHERE context_id=? AND line_kind='main'",
                [context_id.to_bytes()],
                |r| uuid(r, 0),
            )
            .optional()?;
        let times = scene_times(tx, self.timeline, context_id, &request.scene_ids)?;
        Ok(times
            .into_iter()
            .map(|time| contract::SceneTime {
                scene_id: time.scene_id,
                // Cảnh chưa có giờ thì chưa nằm trên dòng nào.
                line_id: time.start_mark.and_then(|_| time.line_id.or(main_line)),
                start_world_min: time.start_world_min,
                end_world_min: time.end_world_min,
                start_length_min: time.start_length_min,
                end_length_min: time.end_length_min,
                axis_world_min: time.axis_world_min,
                end_inferred: time.end_inferred,
                calendar_id: time.calendar_id,
                calendar_link_hidden: time.calendar_link_hidden,
            })
            .collect())
    }

    fn events_in_range(
        &self,
        tx: &Transaction<'tx>,
        request: contract::EventsInRangeRequest,
    ) -> Result<Vec<contract::WorldEvent>> {
        let (from, to) = (request.from_world_min, request.to_world_min);
        for (bound, field) in [(from, "from_world_min"), (to, "to_world_min")] {
            if bound.is_some_and(|minute| !minute.is_finite()) {
                return Err(invalid(field, "out_of_range"));
            }
        }
        if let (Some(from), Some(to)) = (from, to)
            && from > to
        {
            return Err(invalid("to_world_min", "invalid"));
        }
        provided(tx, request.context_id)?;
        let context = request.context_id.to_bytes();
        let line = request.line_id.as_bytes();
        let known: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM cal_world_lines WHERE context_id=? AND line_id=?)",
            params![context, line],
            |r| r.get(0),
        )?;
        if !known {
            return Err(AppError::new("notfound.object"));
        }
        let mut told = event_list::scenes(tx, request.context_id)?;
        // Hai khoảng chạm nhau là khớp, nên sự kiện bắt đầu trước cận đầu vẫn có thể được trả. Mốc
        // cuối đã biết (hoặc mốc đầu khi chưa có cuối) mà chưa đủ bậc thì sự kiện kéo tới hết bậc
        // đó, không tính điểm cuối, như `Span::touches`.
        let mut stmt = tx.prepare(&format!(
            "SELECT e.event_id,e.title,s.world_min,f.world_min,s.length_min,f.length_min
             FROM cal_events e
             JOIN objects o ON o.object_id=e.event_id AND o.lifecycle='active'
               AND o.presence='present'
             JOIN cal_world_lines l ON l.context_id=e.context_id AND l.line_id=?2
             JOIN {PLACEMENT}
             WHERE e.context_id=?1 AND s.world_min IS NOT NULL
               AND (?3 IS NULL OR CASE
                 WHEN f.world_min IS NULL AND s.length_min IS NULL THEN s.world_min>=?3
                 WHEN f.world_min IS NULL THEN s.world_min+s.length_min>?3
                 WHEN f.length_min IS NULL THEN f.world_min>=?3
                 ELSE f.world_min+f.length_min>?3 END)
               AND (?4 IS NULL OR s.world_min<=?4)
             ORDER BY s.world_min,s.length_min IS NOT NULL,e.event_id"
        ))?;
        Ok(stmt
            .query_map(params![context, line, from, to], |r| {
                let event_id = uuid(r, 0)?;
                Ok(contract::WorldEvent {
                    event_id,
                    title: r.get(1)?,
                    line_id: request.line_id,
                    start_world_min: r.get(2)?,
                    end_world_min: r.get(3)?,
                    start_length_min: r.get(4)?,
                    end_length_min: r.get(5)?,
                    placement: contract::EventPlacement::Confirmed,
                    told_in: told.remove(&event_id).unwrap_or_default(),
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    fn events_get(
        &self,
        tx: &Transaction<'tx>,
        request: contract::EventsGetRequest,
    ) -> Result<contract::EventsGetResult> {
        validate_id_batch("event_ids", request.event_ids.len())?;
        provided(tx, request.context_id)?;
        let list = vec!["?"; request.event_ids.len()].join(",");
        let mut stmt = tx.prepare(&format!(
            "SELECT e.event_id,o.lifecycle,s.world_min,f.world_min,s.length_min,f.length_min
             FROM cal_events e
             JOIN objects o ON o.object_id=e.event_id AND o.lifecycle IN ('active','archived')
               AND o.presence='present'
             LEFT JOIN cal_world_lines l ON l.context_id=e.context_id AND l.line_kind='main'
             LEFT JOIN {PLACEMENT}
             WHERE e.context_id=? AND e.event_id IN ({list})"
        ))?;
        let ids = request.event_ids.iter().map(|id| id.into_bytes());
        let args = std::iter::once(request.context_id.to_bytes()).chain(ids);
        let mut rows = stmt.query(rusqlite::params_from_iter(args))?;
        let mut found = HashMap::new();
        while let Some(r) = rows.next()? {
            let event_id = uuid(r, 0)?;
            let time = contract::EventTime {
                event_id,
                lifecycle: code(r.get(1)?)?,
                start_world_min: r.get(2)?,
                end_world_min: r.get(3)?,
                start_length_min: r.get(4)?,
                end_length_min: r.get(5)?,
            };
            found.insert(event_id, time);
        }
        let mut result = contract::EventsGetResult {
            events: vec![],
            missing: vec![],
        };
        let mut seen = HashSet::new();
        for id in request.event_ids {
            if seen.insert(id) {
                match found.remove(&id) {
                    Some(time) => result.events.push(time),
                    None => result.missing.push(id),
                }
            }
        }
        Ok(result)
    }

    fn format(
        &self,
        tx: &Transaction<'tx>,
        request: contract::FormatRequest,
    ) -> Result<contract::Label> {
        let id = request.calendar_id;
        let calendar = load_calendar(tx, id).map_err(provider_off)?;
        let lifecycle: Option<String> = tx
            .query_row(
                "SELECT lifecycle FROM objects WHERE object_id=? AND presence='present'",
                [id.as_bytes()],
                |r| r.get(0),
            )
            .optional()?;
        match lifecycle.as_deref() {
            Some("active") => {}
            Some("archived") => return Err(AppError::new("notfound.archived")),
            _ => return Err(AppError::new("notfound.object")),
        }
        let mut form = LabelForm::new(request.min_level, request.length_min, request.style)?;
        form.language = interface_language(tx)?;
        let minute = || invalid("world_min", "out_of_range");
        calendar
            .base_unit(request.world_min)
            .map_err(|_| minute())?;
        let (text, parts) = calendar.label(request.world_min, &form)?;
        // MHT-01: bậc cao của lịch có bậc dưới rất ngắn có thể vượt trần số nguyên an toàn.
        let parts = parts
            .into_iter()
            .map(|(level, value)| {
                i64::try_from(value)
                    .ok()
                    .filter(|value| (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(value))
                    .map(|value| (level, value))
                    .ok_or_else(minute)
            })
            .collect::<Result<_>>()?;
        Ok(contract::Label {
            text,
            parts: Some(parts),
        })
    }
}

/// Truyện của ngữ cảnh bật ít nhất một trong hai công tắc, không thì `contract.provider_off`.
fn provided(t: &Connection, context_id: ContextId) -> Result<()> {
    let story = context_story(t, context_id)?;
    if !any_feature(t, story.0, &SWITCHES)? {
        return Err(AppError::new("contract.provider_off"));
    }
    Ok(())
}

fn provider_off(error: AppError) -> AppError {
    if error.code == "module.off" {
        return AppError::new("contract.provider_off");
    }
    error
}

/// Mã trong kho thành kiểu của hợp đồng.
fn code<T: serde::de::DeserializeOwned>(code: String) -> Result<T> {
    decode(Value::String(code).to_string())
}
