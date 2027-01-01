//! Kiểu và lệnh IPC mục tiêu. Ngày địa phương luôn đến từ bên gọi.
use super::super::{
    CreateGoal, GoalDayStatus, GoalItem, GoalMeasure, GoalPeriod, GoalScope, GoalState,
    goals::load_goal, pins,
};
use super::*;
use crate::common::id::VolumeId;

// Giữ ánh xạ đầy đủ ở cả hai chiều khi lõi thêm biến thể.
macro_rules! goal_enum {
    ($wire:ident, $core:ident, $($name:ident),+) => {
        #[doc = concat!("Giá trị IPC của ", stringify!($core), ".")]
        #[derive(Debug, Serialize, Deserialize, TS)]
        #[ts(export)]
        #[serde(rename_all = "snake_case")]
        pub enum $wire { $($name),+ }
        impl From<$core> for $wire {
            fn from(value: $core) -> Self {
                match value { $($core::$name => Self::$name),+ }
            }
        }
        impl From<$wire> for $core {
            fn from(value: $wire) -> Self {
                match value { $($wire::$name => Self::$name),+ }
            }
        }
    };
}
goal_enum!(
    JourGoalMeasure,
    GoalMeasure,
    Words,
    Minutes,
    Sessions,
    Chapters
);
goal_enum!(JourGoalPeriod, GoalPeriod, Day, Week, Month, Custom);
goal_enum!(JourGoalState, GoalState, Active, Paused, Done, Archived);
goal_enum!(
    JourGoalDayStatus,
    GoalDayStatus,
    Measured,
    Paused,
    RecordingOff,
    PartiallyUnmeasured,
    Unmeasured
);

/// Đích đo, kể cả Quyển khi đo số Chương.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum JourGoalScope {
    All,
    Story(StoryId),
    Volume(VolumeId),
}

impl From<GoalScope> for JourGoalScope {
    fn from(value: GoalScope) -> Self {
        match value {
            GoalScope::All => Self::All,
            GoalScope::Story(id) => Self::Story(id),
            GoalScope::Volume(id) => Self::Volume(id),
        }
    }
}

impl From<JourGoalScope> for GoalScope {
    fn from(value: JourGoalScope) -> Self {
        match value {
            JourGoalScope::All => Self::All,
            JourGoalScope::Story(id) => Self::Story(id),
            JourGoalScope::Volume(id) => Self::Volume(id),
        }
    }
}

/// Lần đổi chưa áp dụng, kể cả khi trùng chỉ tiêu hôm nay.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourWaitingTarget {
    pub start_day: String,
    pub target: f64,
}

/// Mục tiêu và chỉ tiêu tại ngày đọc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoal {
    pub goal_id: Uuid,
    pub measure: JourGoalMeasure,
    pub scope: JourGoalScope,
    pub period: JourGoalPeriod,
    pub state: JourGoalState,
    pub target: f64,
    pub waiting: Option<JourWaitingTarget>,
    pub pinned: bool,
    pub created_utc_ms: UtcMs,
}
impl From<GoalItem> for JourGoal {
    fn from(item: GoalItem) -> Self {
        Self {
            goal_id: item.goal_id,
            measure: item.measure.into(),
            scope: item.scope.into(),
            period: item.period.into(),
            state: item.state.into(),
            target: item.target,
            waiting: item.waiting.map(|w| JourWaitingTarget {
                start_day: w.start_day,
                target: w.target,
            }),
            pinned: item.pinned,
            created_utc_ms: item.created_utc_ms,
        }
    }
}

/// Ghim đang hiện và thứ tự.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPin {
    pub goal: JourGoal,
    pub sort: i64,
}

/// Ngày không đo đủ giữ giá trị trống.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalDay {
    pub day: String,
    pub segment_target: f64,
    pub value: Option<f64>,
    pub status: JourGoalDayStatus,
}

/// Yêu cầu đọc mục tiêu theo Truyện hoặc cả kho.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalListReq {
    pub scope: Option<StoryId>,
    pub today: String,
    pub include_archived: bool,
}

/// Kết quả đọc mục tiêu theo Truyện hoặc cả kho.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalListRes {
    pub goals: Vec<JourGoal>,
}

/// Đọc mục tiêu theo Truyện hoặc cả kho. Giữ lỗi lõi, gồm input.invalid nếu ngày sai.
pub fn jour_goal_list(j: &Journey<'_>, req: JourGoalListReq) -> Result<JourGoalListRes, AppError> {
    Ok(JourGoalListRes {
        goals: j
            .list_goals(req.scope, &req.today, req.include_archived)?
            .into_iter()
            .map(Into::into)
            .collect(),
    })
}

/// Yêu cầu đọc kỳ chứa ngày đã chọn.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalProgressGetReq {
    pub goal_id: Uuid,
    pub day: String,
    pub tz_offset_min: i32,
}

/// Kết quả đọc kỳ chứa ngày đã chọn.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalProgressGetRes {
    pub start_day: String,
    pub end_day: String,
    pub target: f64,
    pub days: Vec<JourGoalDay>,
}

/// Đọc kỳ chứa ngày đã chọn. Giữ lỗi lõi, gồm input.invalid nếu ngày sai.
pub fn jour_goal_progress_get(
    j: &Journey<'_>,
    req: JourGoalProgressGetReq,
) -> Result<JourGoalProgressGetRes, AppError> {
    let p = j.read_goal_progress(req.goal_id, &req.day, req.tz_offset_min)?;
    Ok(JourGoalProgressGetRes {
        start_day: p.start_day,
        end_day: p.end_day,
        target: p.target,
        days: p
            .days
            .into_iter()
            .map(|d| JourGoalDay {
                day: d.day,
                segment_target: d.segment_target,
                value: d.value,
                status: d.status.into(),
            })
            .collect(),
    })
}

/// Yêu cầu tạo mục tiêu dùng op_id làm ID.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalCreateReq {
    pub op_id: OpId,
    pub measure: JourGoalMeasure,
    pub scope: JourGoalScope,
    pub period: JourGoalPeriod,
    pub start_day: String,
    pub target: f64,
    pub pin: bool,
}

/// Kết quả tạo mục tiêu dùng op_id làm ID.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalCreateRes {
    pub goal_id: Uuid,
}

/// Tạo mục tiêu dùng op_id làm ID. Giữ lỗi lõi, gồm module.off khi tắt.
pub fn jour_goal_create(
    j: &Journey<'_>,
    req: JourGoalCreateReq,
    now: UtcMs,
) -> Result<JourGoalCreateRes, AppError> {
    Ok(JourGoalCreateRes {
        goal_id: j.create_goal(CreateGoal {
            goal_id: req.op_id.0,
            measure: req.measure.into(),
            scope: req.scope.into(),
            period: req.period.into(),
            start_day: &req.start_day,
            target: req.target,
            pin: req.pin,
            created_utc_ms: now,
        })?,
    })
}

/// Yêu cầu đổi chỉ tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalTargetSetReq {
    pub op_id: OpId,
    pub goal_id: Uuid,
    pub today: String,
    pub effective_day: Option<String>,
    pub target: f64,
}

/// Kết quả đổi chỉ tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalTargetSetRes {}

/// Đổi chỉ tiêu. Giữ lỗi lõi, gồm module.off khi tắt.
pub fn jour_goal_target_set(
    j: &Journey<'_>,
    req: JourGoalTargetSetReq,
) -> Result<JourGoalTargetSetRes, AppError> {
    j.change_goal_target(
        req.goal_id,
        &req.today,
        req.effective_day.as_deref(),
        req.target,
    )?;
    Ok(JourGoalTargetSetRes {})
}

/// Yêu cầu tạm dừng hoặc tiếp tục.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPausedSetReq {
    pub op_id: OpId,
    pub goal_id: Uuid,
    pub today: String,
    pub paused: bool,
}

/// Kết quả tạm dừng hoặc tiếp tục.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPausedSetRes {}

/// Tạm dừng hoặc tiếp tục. Giữ lỗi lõi, gồm module.off khi tắt.
pub fn jour_goal_paused_set(
    j: &Journey<'_>,
    req: JourGoalPausedSetReq,
) -> Result<JourGoalPausedSetRes, AppError> {
    j.set_goal_paused(req.goal_id, &req.today, req.paused)?;
    Ok(JourGoalPausedSetRes {})
}

/// Yêu cầu bỏ mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalArchiveReq {
    pub op_id: OpId,
    pub goal_id: Uuid,
    pub today: String,
}

/// Kết quả bỏ mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalArchiveRes {}

/// Bỏ mục tiêu. Giữ lỗi lõi, gồm module.off khi tắt.
pub fn jour_goal_archive(
    j: &Journey<'_>,
    req: JourGoalArchiveReq,
) -> Result<JourGoalArchiveRes, AppError> {
    j.archive_goal(req.goal_id, &req.today)?;
    Ok(JourGoalArchiveRes {})
}

/// Yêu cầu lấy lại mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalRestoreReq {
    pub op_id: OpId,
    pub goal_id: Uuid,
    pub today: String,
}

/// Kết quả lấy lại mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalRestoreRes {}

/// Lấy lại mục tiêu. Giữ lỗi lõi, gồm module.off khi tắt.
pub fn jour_goal_restore(
    j: &Journey<'_>,
    req: JourGoalRestoreReq,
) -> Result<JourGoalRestoreRes, AppError> {
    j.restore_goal(req.goal_id, &req.today)?;
    Ok(JourGoalRestoreRes {})
}

/// Yêu cầu đọc ghim đang hiện.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinListReq {
    pub today: String,
}

/// Kết quả đọc ghim đang hiện.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinListRes {
    pub pins: Vec<JourGoalPin>,
}

/// Đọc ghim đang hiện. Giữ lỗi lõi, gồm input.invalid nếu ngày sai.
pub fn jour_goal_pin_list(
    j: &Journey<'_>,
    req: JourGoalPinListReq,
) -> Result<JourGoalPinListRes, AppError> {
    Ok(JourGoalPinListRes {
        pins: j
            .list_pinned_goals(&req.today)?
            .into_iter()
            .map(|p| JourGoalPin {
                goal: p.goal.into(),
                sort: p.sort,
            })
            .collect(),
    })
}

/// Yêu cầu ghim mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinAddReq {
    pub op_id: OpId,
    pub goal_id: Uuid,
}

/// Kết quả ghim mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinAddRes {}

/// Ghim mục tiêu. Giữ lỗi lõi, gồm module.off khi tắt.
pub fn jour_goal_pin_add(
    j: &Journey<'_>,
    req: JourGoalPinAddReq,
) -> Result<JourGoalPinAddRes, AppError> {
    j.pin_goal(req.goal_id)?;
    Ok(JourGoalPinAddRes {})
}

/// Yêu cầu bỏ ghim mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinRemoveReq {
    pub op_id: OpId,
    pub goal_id: Uuid,
}

/// Kết quả bỏ ghim mục tiêu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinRemoveRes {}

/// Bỏ ghim mục tiêu. Giữ lỗi lõi, gồm module.off khi tắt.
pub fn jour_goal_pin_remove(
    j: &Journey<'_>,
    req: JourGoalPinRemoveReq,
) -> Result<JourGoalPinRemoveRes, AppError> {
    j.unpin_goal(req.goal_id)?;
    Ok(JourGoalPinRemoveRes {})
}

/// Yêu cầu xếp lại toàn bộ ghim đang hiện.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinSortReq {
    pub op_id: OpId,
    pub goal_ids: Vec<Uuid>,
}

/// Kết quả xếp lại toàn bộ ghim đang hiện.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourGoalPinSortRes {}

/// Xếp lại toàn bộ ghim đang hiện. Giữ lỗi lõi, gồm module.off khi tắt, conflict.state nếu sai tập ghim.
pub fn jour_goal_pin_sort(
    j: &Journey<'_>,
    req: JourGoalPinSortReq,
) -> Result<JourGoalPinSortRes, AppError> {
    let stored = j.stored_scopes()?;
    j.write(|tx| {
        let mut stmt = tx.prepare(
            "SELECT p.target_id, g.state = 'archived' FROM journey_pins AS p
      JOIN journey_goals AS g ON g.goal_id = p.target_id
      WHERE p.pin_kind = 'goal' ORDER BY p.sort,p.target_id",
        )?;
        let slots = stmt
            .query_map([], |row| Ok((uuid_column(row, 0)?, row.get::<_, bool>(1)?)))?
            .map(|row| {
                // Ghim của Truyện ở Lưu trữ không hiện nên màn không gửi, và giữ nguyên chỗ.
                let (id, archived) = row?;
                Ok((id, archived || stored.hold(load_goal(tx, id)?.scope)))
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        sort_visible(slots, req.goal_ids, |id, sort| {
            pins::set_sort(tx, pins::PinKind::Goal, id, sort)
        })
    })?;
    Ok(JourGoalPinSortRes {})
}
