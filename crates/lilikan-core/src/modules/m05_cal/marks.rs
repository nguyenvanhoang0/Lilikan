//! Đọc mốc theo `moc.schema.json` và quy đổi ra phút thế giới. Mốc theo lịch của mọi ca ghi giờ
//! trong M5 quy đổi qua một hàm `at_minute`.
use super::{
    extent::{Extent, checked_length},
    *,
};

/// Trần phút thế giới: miền số nguyên qua IPC (MHT-01).
const MAX_WORLD_MIN: f64 = ((1_i64 << 53) - 1) as f64;

/// Mốc tác giả nhập. Phút thế giới là gốc, lịch chỉ là cách nhập.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// Phút thế giới, dạng `["w", <phút>]`.
    World(f64),
    /// Vị trí theo một lịch của Truyện, dạng `["at", <lịch>, {<bậc>: <số>}]`.
    /// Bậc thiếu lấy giá trị đầu của bậc khi quy ra phút; giờ của cảnh nhớ thêm độ dài của bậc
    /// nhỏ nhất đã nhập.
    At {
        calendar_id: Uuid,
        position: Position,
    },
}

/// Mốc ở dạng JSON của `moc.schema.json`, dùng khi phải nhớ cách nhập. Chỉ `w` và `at` ghi được,
/// dạng khác trả `input.invalid` lúc ghi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MarkJson(pub Value);

impl MarkJson {
    /// Kiểm dạng, chưa đọc lịch. Sai trả `input.invalid` tại `field`. So bằng trên kết quả
    /// bỏ qua thứ tự khóa và cách viết số.
    pub(super) fn parse(&self, field: &str) -> Result<Mark> {
        let bad = || invalid(field, "invalid");
        let parts = self.0.as_array().ok_or_else(bad)?;
        match (parts.first().and_then(Value::as_str), &parts[..]) {
            (Some("w"), [_, minute]) => {
                in_range(minute.as_f64().ok_or_else(bad)?, field).map(Mark::World)
            }
            (Some("at"), [_, calendar, position]) => {
                let calendar_id = calendar
                    .as_str()
                    .and_then(|id| Uuid::parse_str(id).ok())
                    .ok_or_else(bad)?;
                let position = position
                    .as_object()
                    .filter(|levels| !levels.is_empty())
                    .ok_or_else(bad)?
                    .iter()
                    .map(|(level, value)| Some((level.clone(), value.as_i64()?.into())))
                    .collect::<Option<_>>()
                    .ok_or_else(bad)?;
                Ok(Mark::At {
                    calendar_id,
                    position,
                })
            }
            (Some("rel" | "est" | "span" | "order" | "free" | "unk"), _) => {
                Err(invalid(field, "mode_not_supported"))
            }
            _ => Err(bad()),
        }
    }
}

impl Mark {
    /// Lịch của mốc `at`.
    pub(super) fn calendar(&self) -> Option<Uuid> {
        match self {
            Self::World(_) => None,
            Self::At { calendar_id, .. } => Some(*calendar_id),
        }
    }

    /// Dạng chuẩn để lưu, giữ nguyên bậc thiếu để biết độ chính xác tác giả đã nhập.
    /// Trả `input.invalid` tại `field` khi số của một bậc không viết được vào JSON.
    pub(super) fn to_json(&self, field: &str) -> Result<MarkJson> {
        Ok(MarkJson(match self {
            // Phép kiểm trần bảo đảm phút nguyên nằm gọn trong i64.
            Self::World(minute) if minute.fract() == 0. => json!(["w", *minute as i64]),
            Self::World(minute) => json!(["w", minute]),
            Self::At {
                calendar_id,
                position,
            } => {
                let position = position
                    .iter()
                    .map(|(level, &value)| Ok((level.clone(), i64::try_from(value)?.into())))
                    .collect::<std::result::Result<serde_json::Map<_, _>, std::num::TryFromIntError>>()
                    .map_err(|_| invalid(field, "out_of_range"))?;
                json!(["at", calendar_id, position])
            }
        }))
    }
}

/// Phút thế giới của mốc trong Truyện `story`. Mốc theo lịch cần `tl.cal`, thiếu thì trả
/// `module.off`; lịch của Truyện khác trả `notfound.object`, lịch ở Lưu trữ trả
/// `notfound.archived`; vị trí sai hoặc phút ngoài miền trả `input.invalid` tại `field`.
pub(super) fn world_min(t: &Connection, story: Uuid, mark: &Mark, field: &str) -> Result<f64> {
    match mark {
        Mark::World(minute) => in_range(*minute, field),
        Mark::At {
            calendar_id,
            position,
        } => Ok(at_minute(t, story, *calendar_id, position, field)?.1),
    }
}

/// Khoảng mà mốc của cảnh phủ. Mốc `w` lấy độ dài bên gọi gửi, mốc theo lịch tự tính. Lỗi như
/// `world_min`, thêm `input.invalid` khi các bậc đã nhập không liền nhau từ bậc lớn nhất.
pub(super) fn mark_extent(
    t: &Connection,
    story: Uuid,
    mark: &Mark,
    sent_length: Option<f64>,
    field: &str,
) -> Result<Extent> {
    let (start, length) = match mark {
        Mark::World(minute) => (in_range(*minute, field)?, sent_length),
        Mark::At {
            calendar_id,
            position,
        } => {
            let (calendar, minute) = at_minute(t, story, *calendar_id, position, field)?;
            let length = calendar
                .entered_length(position, minute)
                .map_err(|_| invalid(field, "invalid"))?;
            (minute, checked_length(length, field)?)
        }
    };
    Ok(Extent { start, length })
}

fn at_minute(
    t: &Connection,
    story: Uuid,
    calendar_id: Uuid,
    position: &Position,
    field: &str,
) -> Result<(Calendar, f64)> {
    require(t, story)?;
    calendar_in_use(t, story, calendar_id)?;
    if position.is_empty() {
        return Err(invalid(field, "invalid"));
    }
    let calendar = load_calendar(t, calendar_id)?;
    // Phép quy đổi báo trường `position`; đổi sang ô đã gửi mốc, giữ nguyên lý do.
    let minute = to_world_min(&calendar, position).map_err(|mut e| {
        for wrong in e.fields.iter_mut().flatten() {
            wrong.field = field.into();
        }
        e
    })?;
    Ok((calendar, in_range(minute, field)?))
}

/// Lịch của Truyện đang dùng (`true`) hay ở Lưu trữ (`false`). Lịch không có hoặc của Truyện
/// khác đều trả `notfound.object`.
pub(super) fn is_calendar_active(t: &Connection, story: Uuid, calendar: Uuid) -> Result<bool> {
    t.query_row(
        "SELECT o.lifecycle='active' FROM cal_calendars c JOIN objects o ON o.object_id=c.calendar_id
         WHERE c.calendar_id=?1 AND c.scope_id=?2
           AND o.presence='present' AND o.lifecycle IN ('active','archived')",
        params![calendar.as_bytes(), story.as_bytes()],
        |r| r.get(0),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

/// Lịch nhận được mốc mới và sửa được. Trả `notfound.archived` khi ở Lưu trữ, `notfound.object`
/// như `is_calendar_active`.
pub(super) fn calendar_in_use(t: &Connection, story: Uuid, calendar: Uuid) -> Result<()> {
    if !is_calendar_active(t, story, calendar)? {
        return Err(AppError::new("notfound.archived"));
    }
    Ok(())
}

/// Phút hữu hạn trong trần của MHT-01, sai trả `input.invalid` tại `field`.
pub(super) fn in_range(minute: f64, field: &str) -> Result<f64> {
    if !minute.is_finite() || minute.abs() > MAX_WORLD_MIN {
        return Err(invalid(field, "out_of_range"));
    }
    // Cộng 0 để `-0` lưu và so như 0.
    Ok(minute + 0.)
}

/// Dạng lưu của mốc đã quy đổi.
pub(super) fn stored_world(minute: f64) -> String {
    json!(["w", minute]).to_string()
}

/// Đọc lại mốc do `stored_world` ghi.
pub(super) fn read_world(text: String) -> Result<f64> {
    match decode::<(String, f64)>(text)? {
        (form, minute) if form == "w" => Ok(minute),
        (form, _) => {
            Err(AppError::new("db.integrity").with_detail(format!("Unexpected mark form: {form}")))
        }
    }
}
