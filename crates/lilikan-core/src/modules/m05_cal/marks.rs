//! Mốc nhập theo phút thế giới hoặc theo lịch. Mọi ca ghi giờ quy đổi mốc qua một hàm.
use super::*;

/// Trần phút thế giới: miền số nguyên qua IPC (MHT-01).
const MAX_WORLD_MIN: f64 = ((1_i64 << 53) - 1) as f64;

/// Mốc tác giả nhập. Phút thế giới là gốc, lịch chỉ là cách nhập.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// Phút thế giới, dạng `["w", <phút>]`.
    World(f64),
    /// Vị trí theo một lịch của Truyện, dạng `["at", <lịch>, {<bậc>: <số>}]`.
    /// Bậc thiếu lấy giá trị đầu của bậc.
    At {
        calendar_id: Uuid,
        position: Position,
    },
}

/// Phút thế giới của mốc trong Truyện `story`. Mốc theo lịch cần `tl.cal`, thiếu thì trả
/// `module.off`; lịch của Truyện khác trả `notfound.object`; ngoài miền trả `input.invalid`.
pub(super) fn world_min(t: &Connection, story: StoryId, mark: &Mark, field: &str) -> Result<f64> {
    let minute = match mark {
        Mark::World(minute) => *minute,
        Mark::At {
            calendar_id,
            position,
        } => {
            require(t, story.0)?;
            let owned: bool = t.query_row(
                "SELECT EXISTS(SELECT 1 FROM cal_calendars WHERE calendar_id=? AND scope_id=?)",
                params![calendar_id.as_bytes(), story.to_bytes()],
                |r| r.get(0),
            )?;
            if !owned {
                return Err(AppError::new("notfound.object"));
            }
            if position.is_empty() {
                return Err(invalid(field, "invalid"));
            }
            to_world_min(&load_calendar(t, *calendar_id)?, position)?
        }
    };
    if !minute.is_finite() || minute.abs() > MAX_WORLD_MIN {
        return Err(invalid(field, "out_of_range"));
    }
    Ok(minute)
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
