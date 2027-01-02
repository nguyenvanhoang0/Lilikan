//! Kiểu và lệnh IPC đọc Sản lượng theo ngày.
use super::super::{OutputAmounts, OutputDayStatus, OutputQuery, OutputScope};
use super::*;
use crate::common::id::VolumeId;

/// Phạm vi đọc Sản lượng và danh sách phiên viết.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum JourOutputScope {
    All,
    Story(StoryId),
    Volume(VolumeId),
    Standalone,
}

impl From<JourOutputScope> for OutputScope {
    fn from(value: JourOutputScope) -> Self {
        match value {
            JourOutputScope::All => Self::All,
            JourOutputScope::Story(id) => Self::Story(id),
            JourOutputScope::Volume(id) => Self::Volume(id),
            JourOutputScope::Standalone => Self::Standalone,
        }
    }
}

/// Độ phủ của phép đo trong một ngày.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum JourOutputDayStatus {
    Measured,
    PartiallyMeasured,
    Unmeasured,
    Upcoming,
}

impl From<OutputDayStatus> for JourOutputDayStatus {
    fn from(value: OutputDayStatus) -> Self {
        match value {
            OutputDayStatus::Measured => Self::Measured,
            OutputDayStatus::PartiallyMeasured => Self::PartiallyMeasured,
            OutputDayStatus::Unmeasured => Self::Unmeasured,
            OutputDayStatus::Upcoming => Self::Upcoming,
        }
    }
}

/// Các số đo, mỗi số trống riêng khi thiếu căn cứ. Đọc gồm Wiki thì `words`, `minutes` là tổng của
/// Truyện và Wiki; `sessions` chỉ gồm phiên viết Truyện ở cả hai cách đọc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourOutputAmounts {
    pub words: Option<i64>,
    pub minutes: Option<f64>,
    pub sessions: Option<i64>,
    /// Phần của `words` ở hồ sơ Wiki, chỉ có khi đọc gồm Wiki.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub wiki_words: Option<i64>,
    /// Phần của `minutes` ở hồ sơ Wiki, chỉ có khi đọc gồm Wiki và đủ căn cứ.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub wiki_minutes: Option<f64>,
    /// `true` khi `minutes` chưa gồm phút viết lúc bài còn là bản thảo độc lập, vắng khi đủ.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub drafts_untimed: Option<bool>,
}

impl From<OutputAmounts> for JourOutputAmounts {
    fn from(value: OutputAmounts) -> Self {
        Self {
            words: value.words,
            minutes: value.minutes,
            sessions: value.sessions,
            wiki_words: value.wiki_words,
            wiki_minutes: value.wiki_minutes,
            drafts_untimed: value.drafts_untimed.then_some(true),
        }
    }
}

/// Sản lượng một ngày địa phương.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourOutputDay {
    pub day: String,
    pub amounts: JourOutputAmounts,
    pub status: JourOutputDayStatus,
}

/// Yêu cầu đọc Sản lượng, gồm cả hai ngày đầu và cuối.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourOutputGetReq {
    pub scope: JourOutputScope,
    pub from: String,
    pub to: String,
    pub tz_offset_min: i32,
    /// Cộng thêm chữ và phút ở hồ sơ Wiki, vắng là không. Quyển và bản thảo độc lập không nhận.
    #[ts(optional)]
    pub include_wiki: Option<bool>,
}

/// Kết quả đọc Sản lượng, tổng do lõi tính.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourOutputGetRes {
    pub days: Vec<JourOutputDay>,
    pub total: JourOutputAmounts,
}

/// Đọc Sản lượng tới mốc `now`. Giữ lỗi lõi, gồm input.invalid nếu khoảng ngày sai
/// hoặc phạm vi không đọc gồm Wiki được.
pub fn jour_output_get(
    j: &Journey<'_>,
    req: JourOutputGetReq,
    now: UtcMs,
) -> Result<JourOutputGetRes, AppError> {
    let query = OutputQuery {
        scope: req.scope.into(),
        include_wiki: req.include_wiki.unwrap_or(false),
        from: &req.from,
        to: &req.to,
        tz_offset_min: req.tz_offset_min,
    };
    let report = j.output_by_day(query, now)?;
    Ok(JourOutputGetRes {
        days: report
            .days
            .into_iter()
            .map(|day| JourOutputDay {
                day: day.day,
                amounts: day.amounts.into(),
                status: day.status.into(),
            })
            .collect(),
        total: report.total.into(),
    })
}
