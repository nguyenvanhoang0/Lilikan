//! Lệnh đọc và sửa Sự kiện: vòng đời, giờ, thứ tự, cảnh kể.
use super::*;
use crate::modules::m05_cal::{
    self as cal, EventConflict, EventOrder, EventTime, ListedEvent, event_time::event_span,
};

/// Trần số cặp trái giờ trong một gói tin; đủ số nằm ở `total_conflicts`.
const MAX_CONFLICTS: usize = 200;

/// Quan hệ của sự kiện bên trái với sự kiện bên phải.
#[derive(Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CalEventOrder {
    /// Bên trái xảy ra trước.
    Before,
    /// Bên trái xảy ra sau.
    After,
    /// Hai bên xảy ra cùng lúc.
    Same,
}

impl From<EventOrder> for CalEventOrder {
    fn from(order: EventOrder) -> Self {
        match order {
            EventOrder::Before => Self::Before,
            EventOrder::After => Self::After,
            EventOrder::Same => Self::Same,
        }
    }
}

impl From<CalEventOrder> for EventOrder {
    fn from(order: CalEventOrder) -> Self {
        match order {
            CalEventOrder::Before => Self::Before,
            CalEventOrder::After => Self::After,
            CalEventOrder::Same => Self::Same,
        }
    }
}

/// Quan hệ trực tiếp nhìn từ một sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventRelation {
    /// `before` là sự kiện đang xem xảy ra trước `event_id`.
    pub order: CalEventOrder,
    /// Sự kiện ở đầu kia.
    pub event_id: Uuid,
}

/// Một sự kiện trong danh sách.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEvent {
    /// ID sự kiện.
    pub event_id: Uuid,
    /// Tên.
    pub title: String,
    /// Tóm tắt.
    pub summary: Option<String>,
    /// Phút đầu, trống khi chưa biết giờ.
    pub start_world_min: Option<f64>,
    /// Phút cuối, trống khi chưa biết.
    pub end_world_min: Option<f64>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở giờ đầu: chỉ biết năm thì là cả năm đó. Vắng
    /// là chính xác tới phút.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub start_length_min: Option<f64>,
    /// Như trên, cho giờ cuối.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub end_length_min: Option<f64>,
    /// Các cảnh đang dùng kể sự kiện này, theo thứ tự gắn.
    pub told_in: Vec<Uuid>,
    /// Quan hệ trực tiếp với sự kiện đang dùng khác.
    pub relations: Vec<CalEventRelation>,
    /// Xảy ra trước mốc truyện bắt đầu, trống khi chưa biết.
    pub before_story: Option<bool>,
}

impl From<ListedEvent> for CalEvent {
    fn from(event: ListedEvent) -> Self {
        Self {
            event_id: event.event_id,
            title: event.title,
            summary: event.summary,
            start_world_min: event.start_world_min,
            end_world_min: event.end_world_min,
            start_length_min: event.start_length_min,
            end_length_min: event.end_length_min,
            told_in: event.told_in,
            relations: event
                .relations
                .into_iter()
                .map(|(order, event_id)| CalEventRelation {
                    order: order.into(),
                    event_id,
                })
                .collect(),
            before_story: event.before_story,
        }
    }
}

/// Hai sự kiện có giờ trái với thứ tự giữa chúng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventConflict {
    /// Sự kiện bên trái.
    pub left_event_id: Uuid,
    /// Sự kiện bên phải.
    pub right_event_id: Uuid,
    /// `before`: bên trái phải trước mà giờ đầu không sớm hơn. `same`: phải cùng lúc mà hai
    /// khoảng không chạm nhau.
    pub order: CalEventOrder,
}

impl From<&EventConflict> for CalEventConflict {
    fn from(conflict: &EventConflict) -> Self {
        Self {
            left_event_id: conflict.left,
            right_event_id: conflict.right,
            order: conflict.order.into(),
        }
    }
}

/// Yêu cầu liệt kê sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventListReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// `false` chỉ sự kiện đang dùng, `true` chỉ sự kiện ở Lưu trữ.
    pub archived: bool,
}

/// Danh sách sự kiện. Danh sách Lưu trữ không có quan hệ và cặp trái giờ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventListRes {
    /// Có giờ, xếp theo phút đầu.
    pub timed: Vec<CalEvent>,
    /// Chưa có giờ, xếp theo lúc tạo.
    pub untimed: Vec<CalEvent>,
    /// Tối đa 200 cặp trái giờ đầu tiên theo phút đầu của bên trái.
    pub conflicts: Vec<CalEventConflict>,
    /// Số cặp trái giờ của cả Truyện.
    pub total_conflicts: usize,
}

/// Liệt kê sự kiện, được cả khi `tl.world` tắt. Lỗi như `list_events`.
pub fn cal_event_list(vault: &Vault, req: CalEventListReq) -> Result<CalEventListRes, AppError> {
    let list = vault.read_transaction(DbFile::Workspace, |tx| {
        if req.archived {
            cal::list_archived_events(tx, req.context_id)
        } else {
            cal::list_events(tx, req.context_id)
        }
    })?;
    Ok(CalEventListRes {
        timed: list.timed.into_iter().map(Into::into).collect(),
        untimed: list.untimed.into_iter().map(Into::into).collect(),
        conflicts: list
            .conflicts
            .iter()
            .take(MAX_CONFLICTS)
            .map(Into::into)
            .collect(),
        total_conflicts: list.conflicts.len(),
    })
}

/// Yêu cầu đọc riêng một cặp trái giờ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventConflictGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Sự kiện bên trái.
    pub left_event_id: Uuid,
    /// Sự kiện bên phải.
    pub right_event_id: Uuid,
}

/// Một cặp trái giờ kèm đường đi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventConflictDetail {
    /// `before` hoặc `same`, như ở danh sách.
    pub order: CalEventOrder,
    /// Các sự kiện nối bên trái tới bên phải theo thứ tự, kể cả hai đầu.
    pub path: Vec<Uuid>,
}

/// Kết quả đọc một cặp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventConflictGetRes {
    /// Trống khi cặp không trái giờ hoặc một bên không còn dùng.
    pub conflict: Option<CalEventConflictDetail>,
}

/// Đọc một cặp trái giờ, được cả khi `tl.world` tắt. Cặp «cùng lúc» đọc được cả hai chiều, cặp
/// «trước» chỉ đọc theo chiều của nó. Lỗi như `event_conflict`.
pub fn cal_event_conflict_get(
    vault: &Vault,
    req: CalEventConflictGetReq,
) -> Result<CalEventConflictGetRes, AppError> {
    let found = vault.read_transaction(DbFile::Workspace, |tx| {
        cal::event_conflict(tx, req.context_id, req.left_event_id, req.right_event_id)
    })?;
    Ok(CalEventConflictGetRes {
        conflict: found.map(|conflict| CalEventConflictDetail {
            order: conflict.order.into(),
            path: conflict.path(),
        }),
    })
}

/// Yêu cầu tạo sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventCreateReq {
    /// ID lượt ghi, cũng là ID sự kiện.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Tên.
    pub title: String,
    /// Tóm tắt, trống là chưa có.
    pub summary: Option<String>,
}

/// Kết quả tạo sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventCreateRes {
    /// ID sự kiện.
    pub event_id: Uuid,
}

/// Tạo sự kiện. Lỗi và quy tắc gửi lại như `create_event`.
pub fn cal_event_create(
    vault: &Vault,
    req: CalEventCreateReq,
    now: UtcMs,
) -> Result<CalEventCreateRes, AppError> {
    let event_id = vault.write(DbFile::Workspace, |tx| {
        let summary = req.summary.as_deref();
        cal::create_event(tx, req.op_id, req.context_id, &req.title, summary, now)
    })?;
    Ok(CalEventCreateRes { event_id })
}

/// Yêu cầu đổi tên và tóm tắt, thay cả hai.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID sự kiện.
    pub event_id: Uuid,
    /// Tên.
    pub title: String,
    /// Tóm tắt, trống là xóa.
    pub summary: Option<String>,
}

/// Kết quả đổi tên và tóm tắt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventUpdateRes {
    /// ID sự kiện.
    pub event_id: Uuid,
}

/// Đổi tên và tóm tắt. Lỗi như `update_event`.
pub fn cal_event_update(
    vault: &Vault,
    req: CalEventUpdateReq,
) -> Result<CalEventUpdateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let summary = req.summary.as_deref();
        cal::update_event(tx, req.context_id, req.event_id, &req.title, summary)
    })?;
    Ok(CalEventUpdateRes {
        event_id: req.event_id,
    })
}

/// Yêu cầu Lưu trữ sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID sự kiện.
    pub event_id: Uuid,
}

/// Kết quả Lưu trữ sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventArchiveRes {
    /// ID sự kiện.
    pub event_id: Uuid,
}

/// Đưa sự kiện vào Lưu trữ, giữ giờ, thứ tự và cảnh kể. Lỗi như `archive_event`.
pub fn cal_event_archive(
    vault: &Vault,
    req: CalEventArchiveReq,
    now: UtcMs,
) -> Result<CalEventArchiveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::archive_event(tx, req.context_id, req.event_id, req.op_id, now)
    })?;
    Ok(CalEventArchiveRes {
        event_id: req.event_id,
    })
}

/// Yêu cầu lấy lại sự kiện từ Lưu trữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID sự kiện.
    pub event_id: Uuid,
}

/// Kết quả lấy lại sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventRestoreRes {
    /// ID sự kiện.
    pub event_id: Uuid,
}

/// Lấy lại sự kiện cùng giờ, thứ tự và cảnh kể. Lỗi như `restore_event`.
pub fn cal_event_restore(
    vault: &Vault,
    req: CalEventRestoreReq,
    now: UtcMs,
) -> Result<CalEventRestoreRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::restore_event(tx, req.context_id, req.event_id, req.op_id, now)
    })?;
    Ok(CalEventRestoreRes {
        event_id: req.event_id,
    })
}

/// Giờ tác giả gắn cho sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventTime {
    /// Mốc đầu: `["w", phút]` hoặc `["at", lịch, {bậc: số}]`.
    #[ts(as = "Value")]
    pub start: MarkJson,
    /// Mốc cuối, trống khi chưa biết.
    #[ts(as = "Option<Value>")]
    pub end: Option<MarkJson>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở mốc đầu `w`: chỉ có ngày thì 1.440. Vắng là
    /// chính xác tới phút. Mốc theo lịch thì không gửi, lõi tự tính.
    #[ts(optional)]
    pub start_length_min: Option<f64>,
    /// Như trên, cho mốc cuối.
    #[ts(optional)]
    pub end_length_min: Option<f64>,
}

/// Yêu cầu đặt giờ của sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventTimeSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID sự kiện.
    pub event_id: Uuid,
    /// Giờ mới, trống là xóa giờ.
    pub time: Option<CalEventTime>,
}

/// Giờ đang lưu sau lượt ghi. Giờ cũ để Hoàn tác thì màn đọc ở danh sách trước khi ghi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventTimeSetRes {
    /// Phút đầu, trống khi đã xóa giờ.
    pub start_world_min: Option<f64>,
    /// Phút cuối, trống khi chưa biết.
    pub end_world_min: Option<f64>,
    /// Độ dài của giờ đầu, lõi tự tính khi mốc theo lịch. Vắng là chính xác tới phút.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub start_length_min: Option<f64>,
    /// Độ dài của giờ cuối.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub end_length_min: Option<f64>,
}

/// Đặt, đổi hoặc xóa giờ, áp lại cùng giờ thì không ghi. Lỗi như `set_event_time`.
pub fn cal_event_time_set(
    vault: &Vault,
    req: CalEventTimeSetReq,
    now: UtcMs,
) -> Result<CalEventTimeSetRes, AppError> {
    let time = match &req.time {
        None => None,
        Some(time) => Some(EventTime {
            start: checked_mark(&time.start, "start")?,
            start_length_min: time.start_length_min,
            end: optional_mark(time.end.as_ref(), "end")?,
            end_length_min: time.end_length_min,
        }),
    };
    let saved = vault.write(DbFile::Workspace, |tx| {
        cal::set_event_time(tx, req.context_id, req.event_id, time, now)?;
        event_span(tx, req.context_id, req.event_id)
    })?;
    let (start, end) = (saved.map(|s| s.start), saved.and_then(|s| s.end));
    Ok(CalEventTimeSetRes {
        start_world_min: start.map(|mark| mark.start),
        end_world_min: end.map(|mark| mark.start),
        start_length_min: start.and_then(|mark| mark.length),
        end_length_min: end.and_then(|mark| mark.length),
    })
}

/// Yêu cầu đặt thứ tự của một cặp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventOrderSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Sự kiện bên trái.
    pub left_event_id: Uuid,
    /// Sự kiện bên phải.
    pub right_event_id: Uuid,
    /// Quan hệ mới thay quan hệ cũ của cặp, trống là gỡ.
    pub order: Option<CalEventOrder>,
}

/// Kết quả đặt thứ tự.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventOrderSetRes {
    /// Sự kiện bên trái.
    pub left_event_id: Uuid,
    /// Sự kiện bên phải.
    pub right_event_id: Uuid,
}

/// Đặt hoặc gỡ thứ tự của một cặp. Khép vòng trả `input.invalid`, `cycle`, các ID của vòng ở
/// `detail`. Lỗi khác như `set_event_order`.
pub fn cal_event_order_set(
    vault: &Vault,
    req: CalEventOrderSetReq,
    now: UtcMs,
) -> Result<CalEventOrderSetRes, AppError> {
    let (left_event_id, right_event_id) = (req.left_event_id, req.right_event_id);
    let order = req.order.map(Into::into);
    vault.write(DbFile::Workspace, |tx| {
        cal::set_event_order(
            tx,
            req.context_id,
            left_event_id,
            right_event_id,
            order,
            now,
        )
    })?;
    Ok(CalEventOrderSetRes {
        left_event_id,
        right_event_id,
    })
}

/// Yêu cầu ghi rằng cảnh kể sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventSceneLinkReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID sự kiện.
    pub event_id: Uuid,
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Kết quả nối cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventSceneLinkRes {
    /// ID sự kiện.
    pub event_id: Uuid,
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Nối cảnh với sự kiện, nối lại cặp đã có thì giữ nguyên. Lỗi như `link_event_scene`.
pub fn cal_event_scene_link(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: CalEventSceneLinkReq,
) -> Result<CalEventSceneLinkRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::link_event_scene(tx, timeline, req.context_id, req.event_id, req.scene_id)
    })?;
    Ok(CalEventSceneLinkRes {
        event_id: req.event_id,
        scene_id: req.scene_id,
    })
}

/// Yêu cầu gỡ cảnh khỏi sự kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventSceneUnlinkReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID sự kiện.
    pub event_id: Uuid,
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Kết quả gỡ cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalEventSceneUnlinkRes {
    /// ID sự kiện.
    pub event_id: Uuid,
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Gỡ cảnh khỏi sự kiện, cặp chưa nối thì không đổi gì. Lỗi như `unlink_event_scene`.
pub fn cal_event_scene_unlink(
    vault: &Vault,
    req: CalEventSceneUnlinkReq,
) -> Result<CalEventSceneUnlinkRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::unlink_event_scene(tx, req.context_id, req.event_id, req.scene_id)
    })?;
    Ok(CalEventSceneUnlinkRes {
        event_id: req.event_id,
        scene_id: req.scene_id,
    })
}
