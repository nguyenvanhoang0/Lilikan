//! Hợp đồng IPC của Hành trình viết. Kiểu truyền tách khỏi dữ liệu đọc từ kho.
mod goals;
mod output;
pub use goals::*;
pub use output::*;

use super::{Journey, Milestone, MilestoneScope, uuid_column};
use crate::common::{
    UtcMs,
    error::AppError,
    id::{DocId, OpId, StoryId},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use ts_rs::TS;
use uuid::Uuid;

/// Phạm vi cột mốc cần đọc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum JourMilestoneFilter {
    All,
    Personal,
    Story(StoryId),
}

/// Phạm vi của một cột mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum JourMilestoneScope {
    Personal,
    Story(StoryId),
}

/// Đích ghi nhận lúc viết.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourTarget {
    pub doc_id: DocId,
    pub version_id: Option<Uuid>,
    pub available: bool,
}

/// Phần của một bài trong phiên, theo nơi bài thuộc về lúc viết.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourSessionDoc {
    pub doc_id: DocId,
    /// Truyện lúc viết, trống là bản thảo độc lập.
    pub story_id: Option<StoryId>,
    /// Tiếng gõ thêm, cùng cách đếm với Sản lượng.
    pub words: i64,
    /// Trống khi quãng chi tiết đã hết hạn giữ hoặc phiên thiếu căn cứ thời lượng.
    pub active_ms: Option<i64>,
}

/// Phiên viết, giữ nguyên ngày địa phương lúc bắt đầu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourSession {
    pub session_id: Uuid,
    pub local_day: String,
    pub started_utc_ms: UtcMs,
    /// Trống khi phiên đang mở.
    pub ended_utc_ms: Option<UtcMs>,
    /// Tác giả còn đang viết phiên này; số của phiên còn tăng.
    pub open: bool,
    pub end_estimated: bool,
    /// Thời lượng trong phạm vi đang lọc.
    pub active_ms: Option<i64>,
    /// Thời lượng của cả phiên.
    pub total_active_ms: Option<i64>,
    pub scope_id: Option<Uuid>,
    pub doc_id: Option<DocId>,
    pub targets: Vec<JourTarget>,
    /// Mọi bài đã sửa trong phiên, bài viết lâu nhất trước.
    pub docs: Vec<JourSessionDoc>,
    pub note_count: i64,
}

/// Ghi chú đánh số trong một phiên.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNote {
    pub note_no: i64,
    pub body: String,
    pub created_utc_ms: UtcMs,
}

/// Cột mốc kể cả khi đã ẩn.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestone {
    pub milestone_id: Uuid,
    pub name: String,
    pub scope: JourMilestoneScope,
    pub reached_day: Option<String>,
    pub hidden: bool,
    pub created_utc_ms: UtcMs,
}

/// Cột mốc đang hiện và vị trí ghim.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPin {
    pub milestone: JourMilestone,
    pub sort: i64,
}

impl From<Milestone> for JourMilestone {
    fn from(m: Milestone) -> Self {
        Self {
            milestone_id: m.milestone_id,
            name: m.name,
            scope: match m.scope {
                MilestoneScope::Personal => JourMilestoneScope::Personal,
                MilestoneScope::Story(id) => JourMilestoneScope::Story(id),
            },
            reached_day: m.reached_day,
            hidden: m.hidden,
            created_utc_ms: m.created_utc_ms,
        }
    }
}

/// Yêu cầu đọc phiên viết, gồm cả hai ngày đầu và cuối.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourSessionListReq {
    pub from_day: String,
    pub through_day: String,
    pub filter: JourOutputScope,
}

/// Kết quả đọc phiên viết.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourSessionListRes {
    pub sessions: Vec<JourSession>,
    /// Ngày của phiên gần nhất trước kỳ trong phạm vi đang lọc; chỉ có khi kỳ không có phiên nào.
    pub nearest_before_day: Option<String>,
    /// Ngày của phiên gần nhất sau kỳ trong phạm vi đang lọc; chỉ có khi kỳ không có phiên nào.
    pub nearest_after_day: Option<String>,
}

/// Đọc phiên viết có sửa bài trong phạm vi, kể cả phiên đang mở. Giữ lỗi đọc của kho và ca dùng.
pub fn jour_session_list(
    j: &Journey<'_>,
    req: JourSessionListReq,
) -> Result<JourSessionListRes, AppError> {
    let report = j.list_sessions(&req.from_day, &req.through_day, req.filter.into())?;
    let sessions = report
        .sessions
        .into_iter()
        .map(|s| JourSession {
            session_id: s.session_id,
            local_day: s.local_day,
            started_utc_ms: s.started_utc_ms,
            ended_utc_ms: s.ended_utc_ms,
            open: s.open,
            end_estimated: s.end_estimated,
            active_ms: s.active_ms,
            total_active_ms: s.total_active_ms,
            scope_id: s.scope_id,
            doc_id: s.doc_id,
            note_count: s.note_count,
            targets: s
                .targets
                .into_iter()
                .map(|t| JourTarget {
                    doc_id: t.doc_id,
                    version_id: t.version_id,
                    available: t.available,
                })
                .collect(),
            docs: s
                .docs
                .into_iter()
                .map(|d| JourSessionDoc {
                    doc_id: d.doc_id,
                    story_id: d.story_id,
                    words: d.words,
                    active_ms: d.active_ms,
                })
                .collect(),
        })
        .collect();
    Ok(JourSessionListRes {
        sessions,
        nearest_before_day: report.nearest_before_day,
        nearest_after_day: report.nearest_after_day,
    })
}

/// Yêu cầu đọc ghi chú.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteListReq {
    pub session_id: Uuid,
}

/// Kết quả đọc ghi chú.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteListRes {
    pub notes: Vec<JourNote>,
}

/// Đọc ghi chú. Giữ lỗi đọc của kho và ca dùng.
pub fn jour_note_list(j: &Journey<'_>, req: JourNoteListReq) -> Result<JourNoteListRes, AppError> {
    Ok(JourNoteListRes {
        notes: j
            .list_session_notes(req.session_id)?
            .into_iter()
            .map(|n| {
                super::check_number(n.note_no, "note_no")?;
                Ok(JourNote {
                    note_no: n.note_no,
                    body: n.body,
                    created_utc_ms: n.created_utc_ms,
                })
            })
            .collect::<Result<_, AppError>>()?,
    })
}

/// Yêu cầu đọc ghi chú mới nhất ở một phiên có sửa bài.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteLatestGetReq {
    pub doc_id: DocId,
}

/// Ghi chú mới nhất kèm phiên và ngày bắt đầu của phiên.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourLatestNote {
    pub session_id: Uuid,
    pub note_no: i64,
    pub body: String,
    pub local_day: String,
    pub created_utc_ms: UtcMs,
}

/// Kết quả đọc ghi chú mới nhất; trống khi không phiên nào của bài có ghi chú.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteLatestGetRes {
    pub note: Option<JourLatestNote>,
}

/// Đọc ghi chú mới nhất ở một phiên có sửa bài. Không cần bật Hành trình viết.
pub fn jour_note_latest_get(
    j: &Journey<'_>,
    req: JourNoteLatestGetReq,
) -> Result<JourNoteLatestGetRes, AppError> {
    let note = j
        .latest_session_note(req.doc_id)?
        .map(|latest| {
            super::check_number(latest.note.note_no, "note_no")?;
            Ok::<_, AppError>(JourLatestNote {
                session_id: latest.session_id,
                note_no: latest.note.note_no,
                body: latest.note.body,
                local_day: latest.local_day,
                created_utc_ms: latest.note.created_utc_ms,
            })
        })
        .transpose()?;
    Ok(JourNoteLatestGetRes { note })
}

/// Yêu cầu thêm ghi chú một lần.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteAddReq {
    pub op_id: OpId,
    pub session_id: Uuid,
    pub body: String,
    /// Giờ tạo cũ của ghi chú vừa xóa, chỉ dùng khi Hoàn tác; vắng là lấy giờ lúc ghi.
    #[ts(optional)]
    pub created_utc_ms: Option<UtcMs>,
}

/// Kết quả thêm ghi chú một lần.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteAddRes {
    pub note_no: i64,
}

/// Thêm ghi chú một lần. Khi tắt trả `module.off`, giờ tạo ngoài miền số IPC trả `input.invalid`, giữ nguyên
/// lỗi ca dùng.
pub fn jour_note_add(
    j: &Journey<'_>,
    req: JourNoteAddReq,
    now: UtcMs,
) -> Result<JourNoteAddRes, AppError> {
    let created = req.created_utc_ms.unwrap_or(now);
    super::check_number(created, "created_utc_ms")?;
    Ok(JourNoteAddRes {
        note_no: j.add_note(Some(req.op_id.0), req.session_id, &req.body, created)?,
    })
}

/// Yêu cầu sửa ghi chú.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteEditReq {
    pub op_id: OpId,
    pub session_id: Uuid,
    pub note_no: i64,
    pub body: String,
}

/// Kết quả sửa ghi chú.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteEditRes {}

/// Sửa ghi chú. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_note_edit(j: &Journey<'_>, req: JourNoteEditReq) -> Result<JourNoteEditRes, AppError> {
    super::check_number(req.note_no, "note_no")?;
    j.edit_session_note(req.session_id, req.note_no, &req.body)?;
    Ok(JourNoteEditRes {})
}

/// Yêu cầu xóa ghi chú.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteDeleteReq {
    pub op_id: OpId,
    pub session_id: Uuid,
    pub note_no: i64,
}

/// Kết quả xóa ghi chú.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourNoteDeleteRes {}

/// Xóa ghi chú. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_note_delete(
    j: &Journey<'_>,
    req: JourNoteDeleteReq,
) -> Result<JourNoteDeleteRes, AppError> {
    super::check_number(req.note_no, "note_no")?;
    j.delete_session_note(req.session_id, req.note_no)?;
    Ok(JourNoteDeleteRes {})
}

/// Yêu cầu lọc cột mốc kể cả mục ẩn.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneListReq {
    pub filter: JourMilestoneFilter,
}

/// Kết quả lọc cột mốc kể cả mục ẩn.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneListRes {
    pub milestones: Vec<JourMilestone>,
}

/// Lọc cột mốc kể cả mục ẩn. Giữ lỗi đọc của kho và ca dùng.
pub fn jour_milestone_list(
    j: &Journey<'_>,
    req: JourMilestoneListReq,
) -> Result<JourMilestoneListRes, AppError> {
    Ok(JourMilestoneListRes {
        milestones: j
            .list_milestones()?
            .into_iter()
            .filter(|m| match req.filter {
                JourMilestoneFilter::All => true,
                JourMilestoneFilter::Personal => m.scope == MilestoneScope::Personal,
                JourMilestoneFilter::Story(id) => m.scope == MilestoneScope::Story(id),
            })
            .map(Into::into)
            .collect(),
    })
}

/// Yêu cầu tạo cột mốc theo mã thao tác.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneCreateReq {
    pub op_id: OpId,
    pub scope: JourMilestoneScope,
    pub name: String,
}

/// Kết quả tạo cột mốc theo mã thao tác.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneCreateRes {
    pub milestone_id: Uuid,
}

/// Tạo cột mốc theo mã thao tác. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_milestone_create(
    j: &Journey<'_>,
    req: JourMilestoneCreateReq,
    now: UtcMs,
) -> Result<JourMilestoneCreateRes, AppError> {
    let scope = match req.scope {
        JourMilestoneScope::Personal => MilestoneScope::Personal,
        JourMilestoneScope::Story(id) => MilestoneScope::Story(id),
    };
    Ok(JourMilestoneCreateRes {
        milestone_id: j.create_with_id(req.op_id.0, scope, &req.name, now)?,
    })
}

/// Yêu cầu đổi tên cột mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneRenameReq {
    pub op_id: OpId,
    pub milestone_id: Uuid,
    pub name: String,
}

/// Kết quả đổi tên cột mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneRenameRes {}

/// Đổi tên cột mốc. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_milestone_rename(
    j: &Journey<'_>,
    req: JourMilestoneRenameReq,
) -> Result<JourMilestoneRenameRes, AppError> {
    j.rename_milestone(req.milestone_id, &req.name)?;
    Ok(JourMilestoneRenameRes {})
}

/// Yêu cầu đặt hoặc bỏ ngày đạt.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneReachedSetReq {
    pub op_id: OpId,
    pub milestone_id: Uuid,
    pub reached_day: Option<String>,
}

/// Kết quả đặt hoặc bỏ ngày đạt.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneReachedSetRes {}

/// Đặt hoặc bỏ ngày đạt. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_milestone_reached_set(
    j: &Journey<'_>,
    req: JourMilestoneReachedSetReq,
) -> Result<JourMilestoneReachedSetRes, AppError> {
    j.set_milestone_reached_day(req.milestone_id, req.reached_day.as_deref())?;
    Ok(JourMilestoneReachedSetRes {})
}

/// Yêu cầu ẩn hoặc hiện cột mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneHiddenSetReq {
    pub op_id: OpId,
    pub milestone_id: Uuid,
    pub hidden: bool,
}

/// Kết quả ẩn hoặc hiện cột mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourMilestoneHiddenSetRes {}

/// Ẩn hoặc hiện cột mốc. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_milestone_hidden_set(
    j: &Journey<'_>,
    req: JourMilestoneHiddenSetReq,
) -> Result<JourMilestoneHiddenSetRes, AppError> {
    j.set_milestone_hidden(req.milestone_id, req.hidden)?;
    Ok(JourMilestoneHiddenSetRes {})
}

/// Yêu cầu đọc thứ tự ghim.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinListReq {}

/// Kết quả đọc thứ tự ghim.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinListRes {
    pub pins: Vec<JourPin>,
}

/// Đọc thứ tự ghim. Giữ lỗi đọc của kho và ca dùng.
pub fn jour_pin_list(j: &Journey<'_>, _req: JourPinListReq) -> Result<JourPinListRes, AppError> {
    Ok(JourPinListRes {
        pins: j
            .list_pinned_milestones()?
            .into_iter()
            .map(|p| {
                super::check_number(p.sort, "sort")?;
                Ok(JourPin {
                    milestone: p.milestone.into(),
                    sort: p.sort,
                })
            })
            .collect::<Result<_, AppError>>()?,
    })
}

/// Yêu cầu ghim cột mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinAddReq {
    pub op_id: OpId,
    pub milestone_id: Uuid,
}

/// Kết quả ghim cột mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinAddRes {}

/// Ghim cột mốc. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_pin_add(j: &Journey<'_>, req: JourPinAddReq) -> Result<JourPinAddRes, AppError> {
    j.pin_milestone(req.milestone_id)?;
    Ok(JourPinAddRes {})
}

/// Yêu cầu gỡ ghim.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinRemoveReq {
    pub op_id: OpId,
    pub milestone_id: Uuid,
}

/// Kết quả gỡ ghim.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinRemoveRes {}

/// Gỡ ghim. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_pin_remove(
    j: &Journey<'_>,
    req: JourPinRemoveReq,
) -> Result<JourPinRemoveRes, AppError> {
    j.unpin_milestone(req.milestone_id)?;
    Ok(JourPinRemoveRes {})
}

/// Yêu cầu sắp toàn bộ ghim đang hiện.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinSortReq {
    pub op_id: OpId,
    pub milestone_ids: Vec<Uuid>,
}

/// Kết quả sắp toàn bộ ghim đang hiện.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JourPinSortRes {}

/// Sắp toàn bộ ghim đang hiện. Khi tắt trả `module.off`, giữ nguyên lỗi ca dùng.
pub fn jour_pin_sort(j: &Journey<'_>, req: JourPinSortReq) -> Result<JourPinSortRes, AppError> {
    j.write(|tx| {
        // Chốt thứ tự cả ghim ẩn trước khi thay các ô đang hiện, kể cả khi trùng sort.
        let mut stmt = tx.prepare(
            "SELECT p.target_id, m.hidden FROM journey_pins AS p
             JOIN journey_milestones AS m ON m.milestone_id = p.target_id
             WHERE p.pin_kind = 'milestone' ORDER BY p.sort, p.target_id",
        )?;
        let slots = stmt
            .query_map([], |row| Ok((uuid_column(row, 0)?, row.get::<_, bool>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        sort_visible(slots, req.milestone_ids, |id, sort| {
            Journey::set_pin_sort(tx, id, sort)
        })
    })?;
    Ok(JourPinSortRes {})
}

// Cột mốc ẩn và mục tiêu đã bỏ cùng giữ ô, kể cả khi nhiều ghim trùng thứ tự.
fn sort_visible(
    slots: Vec<(Uuid, bool)>,
    ids: Vec<Uuid>,
    mut set_sort: impl FnMut(Uuid, i64) -> Result<(), AppError>,
) -> Result<(), AppError> {
    let mut visible: HashSet<_> = slots
        .iter()
        .filter_map(|&(id, hidden)| (!hidden).then_some(id))
        .collect();
    if visible.len() != ids.len() || !ids.iter().all(|id| visible.remove(id)) {
        return Err(AppError::new("conflict.state"));
    }
    let mut requested = ids.into_iter();
    for (sort, (id, hidden)) in (0_i64..).zip(slots) {
        let target = if hidden {
            id
        } else {
            requested
                .next()
                .ok_or_else(|| AppError::new("conflict.state"))?
        };
        set_sort(target, sort)?;
    }
    Ok(())
}
