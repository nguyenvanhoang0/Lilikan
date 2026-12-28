//! Đọc mốc theo `moc.schema.json` và quy đổi ra phút thế giới, dùng chung cho các bảng giờ của M5.
use super::*;

/// Trần phút thế giới cho cả hai dạng mốc (MHT-01).
const MAX_WORLD_MIN: f64 = 9_007_199_254_740_991.;

/// Mốc ở dạng JSON của `moc.schema.json`. Chỉ `["w", phút]` và `["at", lịch, vị trí]`
/// ghi được, dạng khác trả `input.invalid` lúc ghi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Mark(pub Value);

/// Mốc đã kiểm dạng. So bằng ở đây bỏ qua thứ tự khóa và cách viết số.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum ParsedMark {
    World(f64),
    At(Uuid, BTreeMap<String, i64>),
}

impl Mark {
    /// Kiểm dạng, chưa đọc lịch. Sai trả `input.invalid` tại `field`.
    pub(super) fn parse(&self, field: &str) -> Result<ParsedMark> {
        let bad = || invalid(field, "invalid");
        let parts = self.0.as_array().ok_or_else(bad)?;
        match (parts.first().and_then(Value::as_str), &parts[..]) {
            (Some("w"), [_, minute]) => {
                world_min(minute.as_f64().ok_or_else(bad)?, field).map(ParsedMark::World)
            }
            (Some("at"), [_, calendar, position]) => {
                let calendar = calendar
                    .as_str()
                    .and_then(|id| Uuid::parse_str(id).ok())
                    .ok_or_else(bad)?;
                let position = position
                    .as_object()
                    .filter(|levels| !levels.is_empty())
                    .ok_or_else(bad)?
                    .iter()
                    .map(|(level, value)| Some((level.clone(), value.as_i64()?)))
                    .collect::<Option<_>>()
                    .ok_or_else(bad)?;
                Ok(ParsedMark::At(calendar, position))
            }
            (Some("rel" | "est" | "span" | "order" | "free" | "unk"), _) => {
                Err(invalid(field, "mode_not_supported"))
            }
            _ => Err(bad()),
        }
    }
}

impl ParsedMark {
    /// Lịch của mốc `at`.
    pub(super) fn calendar(&self) -> Option<Uuid> {
        match self {
            Self::World(_) => None,
            Self::At(calendar, _) => Some(*calendar),
        }
    }

    /// Dạng chuẩn để lưu, giữ nguyên bậc thiếu để biết độ chính xác tác giả đã nhập.
    pub(super) fn to_mark(&self) -> Mark {
        Mark(match self {
            // Phép kiểm trần bảo đảm phút nguyên nằm gọn trong i64.
            Self::World(minute) if minute.fract() == 0. => json!(["w", *minute as i64]),
            Self::World(minute) => json!(["w", minute]),
            Self::At(calendar, position) => json!(["at", calendar, position]),
        })
    }

    /// Phút thế giới của mốc trong một Truyện. Mốc `at` cần `tl.cal` (`module.off`) và lịch
    /// của chính Truyện đó (`notfound.object`). Vị trí sai trả `input.invalid` tại `field`.
    pub(super) fn to_minute(
        &self,
        t: &Connection,
        scope: Uuid,
        calendar_on: bool,
        field: &str,
    ) -> Result<f64> {
        match self {
            Self::World(minute) => Ok(*minute),
            Self::At(calendar, position) => {
                if !calendar_on {
                    return Err(AppError::new("module.off").with_detail("tl.cal"));
                }
                calendar_in_story(t, scope, *calendar)?;
                let position = position
                    .iter()
                    .map(|(level, &value)| (level.clone(), value.into()))
                    .collect();
                let calendar = load_calendar(t, *calendar)?;
                // Phép quy đổi báo trường `position`; đổi sang ô đã gửi mốc, giữ nguyên lý do.
                let minute = to_world_min(&calendar, &position).map_err(|mut e| {
                    for wrong in e.fields.iter_mut().flatten() {
                        wrong.field = field.into();
                    }
                    e
                })?;
                world_min(minute, field)
            }
        }
    }
}

/// Lịch không có hoặc của Truyện khác đều trả `notfound.object`.
pub(super) fn calendar_in_story(t: &Connection, scope: Uuid, calendar: Uuid) -> Result<()> {
    t.query_row(
        "SELECT 1 FROM cal_calendars WHERE calendar_id=?1 AND scope_id=?2",
        params![calendar.as_bytes(), scope.as_bytes()],
        |_| Ok(()),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

/// Phút hữu hạn trong trần của MHT-01, sai trả `input.invalid` tại `field`.
pub(super) fn world_min(minute: f64, field: &str) -> Result<f64> {
    if !minute.is_finite() || minute.abs() > MAX_WORLD_MIN {
        return Err(invalid(field, "out_of_range"));
    }
    // Cộng 0 để `-0` lưu và so như 0.
    Ok(minute + 0.)
}
