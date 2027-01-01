//! Lệnh đọc và đặt hai mốc gốc, ngưỡng nhảy thời gian của Truyện.
use super::*;
use crate::modules::m05_cal::{self as cal, StoryOrigins};

/// Yêu cầu đọc mốc gốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalOriginGetReq {
    /// ID Truyện.
    pub story_id: StoryId,
}

/// Mốc gốc đang lưu, trường trống là chưa đặt. Màn giữ nguyên các trường này để Hoàn tác.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalOriginGetRes {
    /// Thế giới bắt đầu, luôn ở dạng `["w", phút]`.
    #[ts(as = "Option<Value>")]
    pub world_start: Option<MarkJson>,
    /// Truyện bắt đầu kể, luôn ở dạng `["w", phút]`.
    #[ts(as = "Option<Value>")]
    pub narrator: Option<MarkJson>,
    /// Ngưỡng nhảy thời gian, tính bằng phút.
    pub gap_threshold_min: Option<f64>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở mốc thế giới bắt đầu. Vắng là chính xác tới
    /// phút.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub world_start_length_min: Option<f64>,
    /// Như trên, cho mốc truyện bắt đầu kể.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub narrator_length_min: Option<f64>,
}

/// Đọc mốc gốc, được cả khi `tl.world` tắt. Lỗi như `story_origins`.
pub fn cal_origin_get(vault: &Vault, req: CalOriginGetReq) -> Result<CalOriginGetRes, AppError> {
    let saved = vault.read(DbFile::Workspace, |conn| {
        cal::story_origins(conn, req.story_id)
    })?;
    let json = |mark: Option<Mark>, field| mark.map(|mark| mark.to_json(field)).transpose();
    Ok(CalOriginGetRes {
        world_start: json(saved.world_start, "world_start")?,
        narrator: json(saved.narrator, "narrator")?,
        gap_threshold_min: saved.gap_threshold_min,
        world_start_length_min: saved.world_start_length_min,
        narrator_length_min: saved.narrator_length_min,
    })
}

/// Yêu cầu đặt mốc gốc, thay cả hai mốc và ngưỡng. Trường trống là xóa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalOriginSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID Truyện.
    pub story_id: StoryId,
    /// Thế giới bắt đầu: `["w", phút]` hoặc `["at", lịch, {bậc: số}]`.
    #[ts(as = "Option<Value>")]
    pub world_start: Option<MarkJson>,
    /// Truyện bắt đầu kể, cùng dạng.
    #[ts(as = "Option<Value>")]
    pub narrator: Option<MarkJson>,
    /// Ngưỡng nhảy thời gian, số phút lớn hơn 0.
    pub gap_threshold_min: Option<f64>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở mốc thế giới bắt đầu dạng `w`. Vắng là chính
    /// xác tới phút. Mốc theo lịch thì không gửi, lõi tự tính.
    #[ts(optional)]
    pub world_start_length_min: Option<f64>,
    /// Như trên, cho mốc truyện bắt đầu kể.
    #[ts(optional)]
    pub narrator_length_min: Option<f64>,
}

/// Kết quả đặt mốc gốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalOriginSetRes {
    /// ID Truyện.
    pub story_id: StoryId,
}

/// Đặt mốc gốc và ngưỡng, áp lại cùng giá trị thì không ghi. Lỗi như `set_story_origins`.
pub fn cal_origin_set(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: CalOriginSetReq,
    now: UtcMs,
) -> Result<CalOriginSetRes, AppError> {
    let origins = StoryOrigins {
        world_start: optional_mark(req.world_start.as_ref(), "world_start")?,
        narrator: optional_mark(req.narrator.as_ref(), "narrator")?,
        gap_threshold_min: req.gap_threshold_min,
        world_start_length_min: req.world_start_length_min,
        narrator_length_min: req.narrator_length_min,
    };
    vault.write(DbFile::Workspace, |tx| {
        cal::set_story_origins(tx, timeline, req.story_id, origins, now)
    })?;
    Ok(CalOriginSetRes {
        story_id: req.story_id,
    })
}
