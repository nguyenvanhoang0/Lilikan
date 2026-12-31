//! Lệnh đọc, gắn, xóa và hoàn tác giờ của cảnh.
use super::*;
use crate::modules::m05_cal::{self as cal, SceneTimeInput, SceneTimeRow, scene_times::load_rows};

/// Hàng giờ đang lưu của một cảnh. Màn giữ nguyên hàng này để Hoàn tác.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeRow {
    /// Mốc đầu như tác giả nhập, dạng `moc.schema.json`.
    #[ts(as = "Value")]
    pub start_mark: MarkJson,
    /// Mốc cuối như tác giả nhập.
    #[ts(as = "Option<Value>")]
    pub end_mark: Option<MarkJson>,
    /// Phút thế giới của mốc đầu.
    pub start_world_min: Option<f64>,
    /// Phút thế giới của mốc cuối đã gắn.
    pub end_world_min: Option<f64>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở mốc đầu. Trống là chính xác tới phút.
    pub start_length_min: Option<f64>,
    /// Như trên, cho mốc cuối đã gắn.
    pub end_length_min: Option<f64>,
    /// Lịch dùng để hiện.
    pub shown_calendar_id: Option<Uuid>,
    /// Lịch đó đang ở Lưu trữ.
    pub calendar_link_hidden: bool,
}

impl From<SceneTimeRow> for CalSceneTimeRow {
    fn from(row: SceneTimeRow) -> Self {
        Self {
            start_mark: row.start_mark,
            end_mark: row.end_mark,
            start_world_min: row.start_world_min,
            end_world_min: row.end_world_min,
            start_length_min: row.start_length_min,
            end_length_min: row.end_length_min,
            shown_calendar_id: row.shown_calendar_id,
            calendar_link_hidden: row.calendar_link_hidden,
        }
    }
}

impl CalSceneTimeRow {
    fn into_row(self, scene_id: Uuid, now: UtcMs) -> SceneTimeRow {
        SceneTimeRow {
            scene_id,
            start_mark: self.start_mark,
            end_mark: self.end_mark,
            start_world_min: self.start_world_min,
            end_world_min: self.end_world_min,
            start_length_min: self.start_length_min,
            end_length_min: self.end_length_min,
            shown_calendar_id: self.shown_calendar_id,
            calendar_link_hidden: self.calendar_link_hidden,
            place_id: None,
            line_id: None,
            updated_utc_ms: now,
        }
    }
}

/// Vì sao giờ cuối có hoặc trống.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CalEndReason {
    /// Tác giả đã gắn.
    Set,
    /// Lấy từ giờ đầu của cảnh kế.
    Inferred,
    /// Cảnh kế chưa có giờ đầu.
    NextMissing,
    /// Cảnh kế sớm hơn.
    NextEarlier,
    /// Cảnh kế xa hơn ngưỡng của Truyện.
    NextTooFar,
    /// Một trong hai cảnh chưa ghi đủ bậc nên không biết cảnh nào sớm hơn.
    NextUnclear,
    /// Không có cảnh kế.
    NoNext,
    /// Cảnh chưa có bản văn.
    NotWritten,
}

impl From<EndReason> for CalEndReason {
    fn from(reason: EndReason) -> Self {
        match reason {
            EndReason::Set => Self::Set,
            EndReason::Inferred => Self::Inferred,
            EndReason::NextMissing => Self::NextMissing,
            EndReason::NextEarlier => Self::NextEarlier,
            EndReason::NextTooFar => Self::NextTooFar,
            EndReason::NextUnclear => Self::NextUnclear,
            EndReason::NoNext => Self::NoNext,
            EndReason::NotWritten => Self::NotWritten,
        }
    }
}

/// Giờ của một cảnh để hiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTime {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Hàng đang lưu, trống khi cảnh chưa gắn giờ.
    pub saved: Option<CalSceneTimeRow>,
    /// Giờ cuối đã gắn hoặc suy từ cảnh kế.
    pub end_world_min: Option<f64>,
    /// Độ dài của giờ cuối đó. Trống là chính xác tới phút.
    pub end_length_min: Option<f64>,
    /// Điểm xếp trên trục thế giới, trống khi chưa có giờ. Xếp theo điểm này rồi theo thứ tự kể.
    pub axis_world_min: Option<f64>,
    /// Giờ cuối là suy ra.
    pub end_inferred: bool,
    /// Giờ cuối sớm hơn giờ đầu.
    pub end_before_start: bool,
    /// Cảnh kế trong mạch kể.
    pub next_scene_id: Option<Uuid>,
    /// Vì sao giờ cuối có hoặc trống.
    pub end_reason: Option<CalEndReason>,
}

/// Yêu cầu đọc giờ của nhiều cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeListReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// 1 đến 500 ID cảnh.
    pub scene_ids: Vec<Uuid>,
}

/// Giờ đúng thứ tự hỏi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeListRes {
    /// Mỗi cảnh một mục, kể cả cảnh chưa gắn giờ.
    pub times: Vec<CalSceneTime>,
}

/// Đọc giờ, được cả khi tắt hai công tắc. Lỗi như `scene_times`.
pub fn cal_scene_time_list(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: CalSceneTimeListReq,
) -> Result<CalSceneTimeListRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let views = cal::scene_times(tx, timeline, req.context_id, &req.scene_ids)?;
        let rows = load_rows(tx, req.context_id, &req.scene_ids)?;
        let times = views
            .into_iter()
            .map(|view| CalSceneTime {
                scene_id: view.scene_id,
                saved: rows.get(&view.scene_id).cloned().map(Into::into),
                end_world_min: view.end_world_min,
                end_length_min: view.end_length_min,
                axis_world_min: view.axis_world_min,
                end_inferred: view.end_inferred,
                end_before_start: view.end_before_start,
                next_scene_id: view.next_scene_id,
                end_reason: view.end_reason.map(Into::into),
            })
            .collect();
        Ok(CalSceneTimeListRes { times })
    })
}

/// Yêu cầu gắn giờ, thay cả hàng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Mốc đầu: `["w", phút]` hoặc `["at", lịch, {bậc: số}]`.
    #[ts(as = "Value")]
    pub start: MarkJson,
    /// Mốc cuối, trống thì suy từ cảnh kế.
    #[ts(as = "Option<Value>")]
    pub end: Option<MarkJson>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở mốc đầu `w`: chỉ có ngày thì 1.440. Trống là
    /// chính xác tới phút. Mốc theo lịch thì để trống, lõi tự tính.
    pub start_length_min: Option<f64>,
    /// Như trên, cho mốc cuối.
    pub end_length_min: Option<f64>,
    /// Lịch dùng để hiện, trống thì lấy lịch của mốc.
    pub shown_calendar_id: Option<Uuid>,
}

/// Kết quả gắn giờ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeSetRes {
    /// Hàng sau lượt ghi, dùng làm `seen` khi Hoàn tác.
    pub saved: Option<CalSceneTimeRow>,
}

/// Gắn hoặc thay giờ của cảnh, áp lại cùng giờ thì không ghi. Lỗi như `set_scene_time`.
pub fn cal_scene_time_set(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: CalSceneTimeSetReq,
    now: UtcMs,
) -> Result<CalSceneTimeSetRes, AppError> {
    let input = SceneTimeInput {
        start: Some(req.start),
        end: req.end,
        start_length_min: req.start_length_min,
        end_length_min: req.end_length_min,
        shown_calendar_id: req.shown_calendar_id,
    };
    vault.write(DbFile::Workspace, |tx| {
        cal::set_scene_time(tx, timeline, req.context_id, req.scene_id, Some(input), now)?;
        let saved = load_rows(tx, req.context_id, &[req.scene_id])?.remove(&req.scene_id);
        Ok(CalSceneTimeSetRes {
            saved: saved.map(Into::into),
        })
    })
}

/// Yêu cầu xóa giờ của cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeClearReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Kết quả xóa giờ. Trạng thái sau lượt xóa là trống, nên `seen` khi Hoàn tác là `null`.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeClearRes {
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Xóa giờ của cảnh, cảnh chưa có giờ thì không ghi. Lỗi như `set_scene_time`.
pub fn cal_scene_time_clear(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: CalSceneTimeClearReq,
    now: UtcMs,
) -> Result<CalSceneTimeClearRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::set_scene_time(tx, timeline, req.context_id, req.scene_id, None, now)
    })?;
    Ok(CalSceneTimeClearRes {
        scene_id: req.scene_id,
    })
}

/// Yêu cầu Hoàn tác giờ của cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Hàng đọc được trước thao tác, trống khi cảnh chưa có giờ.
    pub previous: Option<CalSceneTimeRow>,
    /// Hàng sau thao tác, trống khi thao tác là xóa.
    pub seen: Option<CalSceneTimeRow>,
}

/// Kết quả Hoàn tác giờ của cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimeRestoreRes {
    /// Hàng sau lượt ghi; cờ ẩn theo trạng thái hiện tại của lịch.
    pub saved: Option<CalSceneTimeRow>,
}

/// Đặt lại nguyên hàng cũ, không quy đổi lại mốc. Lỗi và quy tắc gửi lại như `restore_scene_time`.
pub fn cal_scene_time_restore(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: CalSceneTimeRestoreReq,
    now: UtcMs,
) -> Result<CalSceneTimeRestoreRes, AppError> {
    let previous = req.previous.map(|row| row.into_row(req.scene_id, now));
    let seen = req.seen.map(|row| row.into_row(req.scene_id, now));
    vault.write(DbFile::Workspace, |tx| {
        cal::restore_scene_time(
            tx,
            timeline,
            req.context_id,
            req.scene_id,
            previous,
            seen.as_ref(),
            now,
        )?;
        let saved = load_rows(tx, req.context_id, &[req.scene_id])?.remove(&req.scene_id);
        Ok(CalSceneTimeRestoreRes {
            saved: saved.map(Into::into),
        })
    })
}

/// Yêu cầu xem trước giờ cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimePreviewReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Giờ đầu định gắn, phút thế giới.
    pub start_world_min: f64,
    /// Độ dài của bậc nhỏ nhất đã nhập ở giờ đầu đó. Trống là chính xác tới phút.
    pub start_length_min: Option<f64>,
}

/// Giờ cuối sẽ có nếu để trống giờ cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSceneTimePreviewRes {
    /// Phút cuối, trống khi không suy được.
    pub end_world_min: Option<f64>,
    /// Độ dài của giờ cuối đó. Trống là chính xác tới phút.
    pub end_length_min: Option<f64>,
    /// Cảnh kế trong mạch kể.
    pub next_scene_id: Option<Uuid>,
    /// Vì sao có hoặc trống.
    pub end_reason: CalEndReason,
}

/// Xem trước giờ cuối, không ghi. Lỗi như `preview_scene_end`.
pub fn cal_scene_time_preview(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: CalSceneTimePreviewReq,
) -> Result<CalSceneTimePreviewRes, AppError> {
    let preview = vault.read_transaction(DbFile::Workspace, |tx| {
        cal::preview_scene_end(
            tx,
            timeline,
            req.context_id,
            req.scene_id,
            req.start_world_min,
            req.start_length_min,
        )
    })?;
    Ok(CalSceneTimePreviewRes {
        end_world_min: preview.end_world_min,
        end_length_min: preview.end_length_min,
        next_scene_id: preview.next_scene_id,
        end_reason: preview.end_reason.into(),
    })
}
