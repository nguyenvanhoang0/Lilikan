//! Quy đổi nhiều mốc một lượt, để màn không tự tính lịch.
use super::*;
use crate::common::core_text::TextLanguage;
use crate::contracts::calendar::v1::LabelStyle;
use crate::foundation::n6_framework::configuration::interface_language;
use crate::modules::m05_cal::{
    Calendar, Position,
    extent::checked_length,
    from_world_min,
    label::{LabelForm, YEAR_LEVEL},
    load_calendar,
    marks::{in_range, is_calendar_active},
    to_world_min,
};
use std::collections::BTreeMap;

/// Trần số nguyên JavaScript giữ đúng (MHT-01).
const MAX_NUMBER: i128 = (1 << 53) - 1;

/// Một mốc cần quy đổi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CalConvertItem {
    /// Vị trí theo lịch sang phút thế giới. Bậc thiếu lấy số đầu của bậc.
    ToWorld {
        /// Số của từng bậc.
        #[ts(type = "Record<string, number>")]
        position: BTreeMap<String, Value>,
    },
    /// Phút thế giới sang vị trí và chữ.
    FromWorld {
        /// Phút thế giới.
        #[ts(type = "number")]
        world_min: Value,
        /// Bậc nhỏ nhất cần hiện. Không gửi cùng `length_min`.
        #[serde(default)]
        #[ts(optional)]
        min_level: Option<String>,
        /// Độ dài của mốc, theo phút: chữ dừng ở bậc nhỏ nhất dài ít nhất bằng nó. Trống là
        /// chính xác tới phút.
        #[serde(default)]
        #[ts(optional, type = "number")]
        length_min: Option<Value>,
        /// Dạng chữ, thiếu là đầy đủ.
        #[serde(default)]
        #[ts(optional)]
        style: Option<LabelStyle>,
        /// Dạng ngắn bỏ năm khi cùng năm với mục đổi ra chữ được liền trước trong lô. Dạng đầy đủ
        /// và chữ chỉ có năm thì luôn giữ.
        #[serde(default)]
        #[ts(optional)]
        omit_same_year: Option<bool>,
    },
}

/// Kết quả của một mốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CalConverted {
    /// Phút thế giới.
    World {
        /// Phút thế giới.
        world_min: f64,
        /// Độ dài, theo phút, của bậc nhỏ nhất đã gửi. Trống khi vị trí tới phút, tới bậc nhỏ nhất
        /// của lịch, hoặc các bậc không liền nhau từ bậc lớn nhất.
        length_min: Option<f64>,
    },
    /// Vị trí theo lịch.
    Position {
        /// Số của từng bậc.
        #[ts(type = "Record<string, number>")]
        position: BTreeMap<String, i64>,
        /// Chữ theo mẫu hiển thị của lịch.
        label: String,
    },
    /// Mốc này không quy đổi được, các mốc khác vẫn có kết quả.
    Error {
        /// Trường sai.
        field: String,
        /// Lý do của lõi, ví dụ `out_of_range`.
        reason_key: String,
    },
}

/// Yêu cầu quy đổi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalConvertReq {
    /// ID lịch.
    pub calendar_id: Uuid,
    /// 1 đến 500 mốc.
    pub items: Vec<CalConvertItem>,
    /// Ngôn ngữ giao diện đang hiện, thẻ BCP 47, cho phần chữ lõi thêm vào nhãn («trước mốc», «nhuận»).
    /// Thiếu thì theo `ui.lang` của máy. Tên bậc, tên tháng là dữ liệu của lịch nên giữ nguyên.
    #[serde(default)]
    #[ts(optional)]
    pub language_tag: Option<String>,
}

/// Kết quả đúng thứ tự mốc gửi lên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalConvertRes {
    /// Mỗi mốc một kết quả.
    pub results: Vec<CalConverted>,
}

/// Quy đổi từng mốc; mốc sai chỉ làm hỏng kết quả của nó. Số mốc ngoài 1 đến 500 trả
/// `input.invalid`, `tl.cal` tắt trả `module.off`, lịch lạ trả `notfound.object`.
pub fn cal_convert(vault: &Vault, req: CalConvertReq) -> Result<CalConvertRes, AppError> {
    if !(1..=500).contains(&req.items.len()) {
        return Err(invalid("items", "out_of_range"));
    }
    let (calendar, language) = vault.read(DbFile::Workspace, |conn| {
        let calendar = load_calendar(conn, req.calendar_id)?;
        is_calendar_active(conn, calendar.scope, req.calendar_id)?;
        let language = match &req.language_tag {
            Some(tag) => TextLanguage::of_tag(tag),
            None => interface_language(conn)?,
        };
        Ok((calendar, language))
    })?;
    let mut last_year = None;
    let results = req
        .items
        .into_iter()
        .map(|item| convert(&calendar, item, language, &mut last_year).or_else(item_error))
        .collect::<Result<_, _>>()?;
    Ok(CalConvertRes { results })
}

/// `last_year` là năm của mục đổi ra chữ được liền trước, trống khi chưa có mục nào.
fn convert(
    calendar: &Calendar,
    item: CalConvertItem,
    language: TextLanguage,
    last_year: &mut Option<i64>,
) -> Result<CalConverted, AppError> {
    match item {
        CalConvertItem::ToWorld { position } => {
            if position.is_empty() {
                return Err(invalid("position", "invalid"));
            }
            let position = position
                .into_iter()
                .map(|(level, value)| Ok((level, whole(&value, "position")?)))
                .collect::<Result<Position, AppError>>()?;
            let world_min = in_range(to_world_min(calendar, &position)?, "position")?;
            // Bậc bỏ trống ở giữa vẫn quy đổi được như trước, chỉ không rõ độ dài.
            let length_min = calendar
                .entered_length(&position, world_min)
                .and_then(|length| checked_length(length, "position"))
                .unwrap_or_default();
            Ok(CalConverted::World {
                world_min,
                length_min,
            })
        }
        CalConvertItem::FromWorld {
            world_min,
            min_level,
            length_min,
            style,
            omit_same_year,
        } => {
            let minute = world_min
                .as_f64()
                .ok_or_else(|| invalid("world_min", "invalid"))?;
            let minute = in_range(minute, "world_min")?;
            // Kiểm số trước khi dựng chữ: chữ của số bị làm tròn cũng không dùng được.
            let position = from_world_min(calendar, minute)?
                .into_iter()
                .map(|(level, value)| Ok((level, safe(value, "position")?)))
                .collect::<Result<BTreeMap<_, _>, AppError>>()?;
            let length_min = length_min
                .map(|length| {
                    length
                        .as_f64()
                        .ok_or_else(|| invalid("length_min", "invalid"))
                })
                .transpose()?;
            let year = position.get(YEAR_LEVEL).copied();
            let mut form = LabelForm::new(min_level, length_min, style)?;
            form.language = language;
            form.omit_year = omit_same_year == Some(true) && year.is_some() && year == *last_year;
            let label = calendar.label(minute, &form)?.0;
            *last_year = year;
            Ok(CalConverted::Position { position, label })
        }
    }
}

/// Số nguyên trong trần. Số lẻ hoặc không phải số trả `invalid`, vượt trần trả `out_of_range`,
/// đều tại `field`.
pub(super) fn whole(value: &Value, field: &str) -> Result<i128, AppError> {
    let number = value
        .as_f64()
        .filter(|number| number.fract() == 0.)
        .ok_or_else(|| invalid(field, "invalid"))?;
    // Ép kiểu bão hòa nên số rất lớn vẫn vượt trần.
    let number = value.as_i64().map_or(number as i128, i128::from);
    safe(number, field).map(i128::from)
}

fn safe(value: i128, field: &str) -> Result<i64, AppError> {
    let range = || invalid(field, "out_of_range");
    if value.abs() > MAX_NUMBER {
        return Err(range());
    }
    i64::try_from(value).map_err(|_| range())
}

/// Lỗi nhập thành kết quả của mốc; lỗi khác là lỗi của cả lượt.
fn item_error(error: AppError) -> Result<CalConverted, AppError> {
    match error.fields.as_deref() {
        Some([wrong, ..]) if error.code == "input.invalid" => Ok(CalConverted::Error {
            field: wrong.field.clone(),
            reason_key: wrong.reason_key.clone(),
        }),
        _ => Err(error),
    }
}
