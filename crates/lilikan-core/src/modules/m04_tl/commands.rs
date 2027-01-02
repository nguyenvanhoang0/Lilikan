//! Hợp đồng IPC của Timeline. Giữ nguyên lỗi và quy tắc gửi lại của M4.
use super::{
    Arc, ArcChange, ArcTarget, PlannedScene, SceneFields, ScenePosition, SceneType, Timeline,
    TimelineChapter, TimelineKey, TimelineKind, TimelineReviewNames, TimelineVolume, invalid,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId, VolumeId},
    },
    contracts::scene_change::SceneChangeHook,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{ArchiveChapter, ReviewScenePlaces, archived_chapter},
    },
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

mod chapter_scenes;
pub use chapter_scenes::*;
mod last_scenes;
mod narrative_list;
pub use last_scenes::*;
pub use narrative_list::*;
mod scenes_move;
pub use scenes_move::*;

/// Loại Timeline.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum TlTimelineKind {
    /// Timeline chính của Truyện.
    Story,
    /// Timeline độc lập trong Thư viện.
    Standalone,
}

/// Thông tin nhận diện Timeline.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimeline {
    /// Ngữ cảnh chứa Timeline.
    pub context_id: ContextId,
    /// ID Timeline.
    pub timeline_id: Uuid,
    /// Loại Timeline.
    pub kind: TlTimelineKind,
    /// Tên Timeline.
    pub name: String,
}

impl From<Timeline> for TlTimeline {
    fn from(timeline: Timeline) -> Self {
        Self {
            context_id: timeline.key.context_id,
            timeline_id: timeline.key.timeline_id,
            kind: match timeline.kind {
                TimelineKind::Story => TlTimelineKind::Story,
                TimelineKind::Standalone => TlTimelineKind::Standalone,
            },
            name: timeline.name,
        }
    }
}

/// Loại cảnh trong danh mục của phạm vi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneType {
    /// Mã loại.
    pub type_code: String,
    /// Tên hiển thị.
    pub name: String,
    /// Màu của loại.
    pub color: Option<String>,
    /// Loại có sẵn.
    pub builtin: bool,
}

impl From<SceneType> for TlSceneType {
    fn from(scene_type: SceneType) -> Self {
        Self {
            type_code: scene_type.type_code,
            name: scene_type.name,
            color: scene_type.color,
            builtin: scene_type.builtin,
        }
    }
}

/// Cảnh dự kiến. Danh sách chứa cảnh đã xếp theo thứ tự dự kiến.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlPlannedScene {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Tiêu đề.
    pub title: String,
    /// Tóm tắt.
    pub summary: Option<String>,
    /// Mã loại cảnh.
    pub type_code: Option<String>,
    /// Các Arc chứa cảnh.
    pub arc_ids: Vec<Uuid>,
}

impl From<PlannedScene> for TlPlannedScene {
    fn from(scene: PlannedScene) -> Self {
        Self {
            scene_id: scene.scene_id,
            title: scene.title,
            summary: scene.summary,
            type_code: scene.type_code,
            arc_ids: scene.arc_ids,
        }
    }
}

/// Quyển và các cảnh dự kiến ở Quyển đó.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlVolume {
    /// ID Quyển.
    pub volume_id: VolumeId,
    /// Tên Quyển.
    pub title: String,
    /// Cảnh dự kiến theo thứ tự.
    pub planned_scenes: Vec<TlPlannedScene>,
}

impl From<TimelineVolume> for TlVolume {
    fn from(volume: TimelineVolume) -> Self {
        Self {
            volume_id: volume.volume_id,
            title: volume.title,
            planned_scenes: convert(volume.planned_scenes),
        }
    }
}

/// Chương trong thứ tự kể của Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlChapter {
    /// ID Chương.
    pub chapter_id: ChapterId,
    /// Quyển chứa Chương, trống khi Chương nằm ngoài Quyển.
    pub volume_id: Option<VolumeId>,
    /// Tên Chương.
    pub title: String,
    /// Các Arc chứa Chương.
    pub arc_ids: Vec<Uuid>,
}

impl From<TimelineChapter> for TlChapter {
    fn from(chapter: TimelineChapter) -> Self {
        Self {
            chapter_id: chapter.chapter_id,
            volume_id: chapter.volume_id,
            title: chapter.title,
            arc_ids: chapter.arc_ids,
        }
    }
}

/// Arc trong ngữ cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArc {
    /// ID Arc.
    pub arc_id: Uuid,
    /// Tên Arc.
    pub title: String,
    /// Màu của Arc.
    pub color: Option<String>,
}

impl From<Arc> for TlArc {
    fn from(arc: Arc) -> Self {
        Self {
            arc_id: arc.arc_id,
            title: arc.title,
            color: arc.color,
        }
    }
}

/// Đích của thành viên Arc: `{scene: id}` hoặc `{chapter: id}`.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum TlArcTarget {
    /// Cảnh dự kiến.
    Scene(Uuid),
    /// Chương.
    Chapter(ChapterId),
}

impl From<TlArcTarget> for ArcTarget {
    fn from(target: TlArcTarget) -> Self {
        match target {
            TlArcTarget::Scene(id) => Self::Scene(id),
            TlArcTarget::Chapter(id) => Self::Chapter(id),
        }
    }
}

impl From<ArcTarget> for TlArcTarget {
    fn from(target: ArcTarget) -> Self {
        match target {
            ArcTarget::Scene(id) => Self::Scene(id),
            ArcTarget::Chapter(id) => Self::Chapter(id),
        }
    }
}

/// Nội dung của cảnh mới.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneFields {
    /// Tiêu đề.
    pub title: String,
    /// Tóm tắt.
    #[ts(optional)]
    pub summary: Option<String>,
    /// Mã loại cảnh trong danh mục của phạm vi.
    #[ts(optional)]
    pub type_code: Option<String>,
}

/// Nơi đặt cảnh. Cả hai trường phải có mặt, kể cả khi trống.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenePosition {
    /// Quyển đích, trống là Chưa phân bổ.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub volume_id: Option<VolumeId>,
    /// Đặt trước cảnh này, trống là cuối nhóm.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub before_scene_id: Option<Uuid>,
}

impl From<TlScenePosition> for ScenePosition {
    fn from(position: TlScenePosition) -> Self {
        Self {
            volume_id: position.volume_id,
            before_scene_id: position.before_scene_id,
        }
    }
}

fn convert<T, U: From<T>>(items: Vec<T>) -> Vec<U> {
    items.into_iter().map(U::from).collect()
}

/// Yêu cầu đọc bảng Timeline.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlViewGetReq {
    /// Ngữ cảnh chứa Timeline.
    pub context_id: ContextId,
    /// ID Timeline.
    pub timeline_id: Uuid,
}

/// Bảng Timeline tại một ảnh chụp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlViewGetRes {
    /// Timeline đang đọc.
    pub timeline: TlTimeline,
    /// Các Quyển và cảnh dự kiến của từng Quyển.
    pub volumes: Vec<TlVolume>,
    /// Chương theo thứ tự kể của toàn Truyện.
    pub chapters: Vec<TlChapter>,
    /// Cảnh trong Chưa phân bổ.
    pub unallocated: Vec<TlPlannedScene>,
    /// Các Arc.
    pub arcs: Vec<TlArc>,
    /// Danh mục loại cảnh.
    pub scene_types: Vec<TlSceneType>,
}

/// Đọc bảng Timeline, kể cả khi tính năng tắt. Chuyển nguyên lỗi từ ca dùng đọc.
pub fn tl_view_get(vault: &Vault, req: TlViewGetReq) -> Result<TlViewGetRes, AppError> {
    let view = super::read_timeline(
        vault,
        TimelineKey {
            context_id: req.context_id,
            timeline_id: req.timeline_id,
        },
    )?;
    Ok(TlViewGetRes {
        timeline: view.timeline.into(),
        volumes: convert(view.volumes),
        chapters: convert(view.chapters),
        unallocated: convert(view.unallocated),
        arcs: convert(view.arcs),
        scene_types: convert(view.scene_types),
    })
}

/// Yêu cầu liệt kê Timeline.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineListReq {
    /// Ngữ cảnh cần đọc.
    pub context_id: ContextId,
}

/// Kết quả liệt kê Timeline.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineListRes {
    /// Các Timeline của ngữ cảnh, rỗng khi chưa tạo.
    pub timelines: Vec<TlTimeline>,
}

/// Liệt kê Timeline, kể cả khi tính năng tắt. Chuyển nguyên lỗi từ ca dùng đọc.
pub fn tl_timeline_list(
    vault: &Vault,
    req: TlTimelineListReq,
) -> Result<TlTimelineListRes, AppError> {
    Ok(TlTimelineListRes {
        timelines: convert(super::list_timelines(vault, req.context_id)?),
    })
}

/// Yêu cầu tạo cảnh dự kiến.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneCreateReq {
    /// ID lượt ghi, đồng thời là ID cảnh.
    pub op_id: OpId,
    /// Ngữ cảnh chứa cảnh.
    pub context_id: ContextId,
    /// Timeline đích. Thiếu thì dùng Timeline chính của Truyện, tạo nếu chưa có.
    #[ts(optional)]
    pub timeline_id: Option<Uuid>,
    /// Tên cho Timeline chính, bắt buộc khi thiếu `timeline_id`.
    #[ts(optional)]
    pub timeline_name: Option<String>,
    /// Nội dung cảnh.
    pub fields: TlSceneFields,
    /// Nơi đặt cảnh.
    pub position: TlScenePosition,
}

/// Kết quả tạo cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneCreateRes {
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Tạo cảnh dự kiến. Trả `input.invalid` khi thiếu cả Timeline lẫn tên Timeline;
/// lỗi khác chuyển nguyên từ ca dùng cảnh. Có `timeline_id` thì bỏ qua tên.
pub fn tl_scene_create(
    vault: &Vault,
    req: TlSceneCreateReq,
    now: UtcMs,
) -> Result<TlSceneCreateRes, AppError> {
    let fields = SceneFields {
        title: &req.fields.title,
        summary: req.fields.summary.as_deref(),
        type_code: req.fields.type_code.as_deref(),
    };
    let position = req.position.into();
    let scene_id = if let Some(timeline_id) = req.timeline_id {
        let key = TimelineKey {
            context_id: req.context_id,
            timeline_id,
        };
        super::create_scene(vault, key, req.op_id, fields, position, now)?
    } else {
        let name = req
            .timeline_name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| invalid("timeline_name"))?;
        super::create_story_scene(
            vault,
            req.context_id,
            name,
            req.op_id,
            fields,
            position,
            now,
        )?
    };
    Ok(TlSceneCreateRes { scene_id })
}

/// Yêu cầu thay cả tiêu đề, tóm tắt và loại của cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chứa cảnh.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Tiêu đề mới.
    pub title: String,
    /// Tóm tắt mới. Phải có mặt, trống là xóa.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub summary: Option<String>,
    /// Mã loại mới. Phải có mặt, trống là xóa.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub type_code: Option<String>,
}

/// Kết quả sửa cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneUpdateRes {}

/// Sửa cảnh dự kiến. Chuyển nguyên lỗi từ ca dùng cảnh.
pub fn tl_scene_update(vault: &Vault, req: TlSceneUpdateReq) -> Result<TlSceneUpdateRes, AppError> {
    super::update_scene(
        vault,
        req.context_id,
        req.scene_id,
        SceneFields {
            title: &req.title,
            summary: req.summary.as_deref(),
            type_code: req.type_code.as_deref(),
        },
    )?;
    Ok(TlSceneUpdateRes {})
}

/// Yêu cầu dời cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneMoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chứa cảnh.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Nơi đến.
    pub position: TlScenePosition,
}

/// Kết quả dời cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneMoveRes {}

/// Dời cảnh dự kiến và báo `hooks` khi mạch kể đổi. Chuyển nguyên lỗi từ ca dùng cảnh.
pub fn tl_scene_move(
    vault: &Vault,
    req: TlSceneMoveReq,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<TlSceneMoveRes, AppError> {
    super::move_scene_with_hooks(
        vault,
        req.context_id,
        req.scene_id,
        req.position.into(),
        now,
        hooks,
    )?;
    Ok(TlSceneMoveRes {})
}

/// Yêu cầu lưu trữ cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chứa cảnh.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Kết quả lưu trữ cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneArchiveRes {}

/// Lưu trữ cảnh và báo `hooks` khi mạch kể đổi. Chuyển nguyên lỗi từ ca dùng cảnh.
pub fn tl_scene_archive(
    vault: &Vault,
    req: TlSceneArchiveReq,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<TlSceneArchiveRes, AppError> {
    super::archive_scene_with_hooks(vault, req.context_id, req.scene_id, req.op_id, now, hooks)?;
    Ok(TlSceneArchiveRes {})
}

/// Yêu cầu khôi phục cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneRestoreReq {
    /// ID lượt ghi mới, khác ID của lượt lưu trữ.
    pub op_id: OpId,
    /// Ngữ cảnh chứa cảnh.
    pub context_id: ContextId,
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Kết quả khôi phục cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneRestoreRes {
    /// Chương chứa cảnh khi Chương đó còn ở Lưu trữ: cảnh đã về nhưng chưa thấy trong mạch kể.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub archived_chapter: Option<ArchiveChapter>,
}

/// Khôi phục cảnh và báo `hooks` khi mạch kể đổi. Chuyển nguyên lỗi từ ca dùng cảnh.
pub fn tl_scene_restore(
    vault: &Vault,
    req: TlSceneRestoreReq,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<TlSceneRestoreRes, AppError> {
    super::restore_scene_with_hooks(vault, req.context_id, req.scene_id, req.op_id, now, hooks)?;
    // Đọc sau khi ghi xong. Đọc hỏng thì gửi lại cùng `op_id` vẫn ra đúng kết quả này.
    let archived_chapter = vault.read(DbFile::Workspace, |conn| {
        let place = TimelineReviewNames
            .scene_places(conn, &[(req.context_id, req.scene_id)])?
            .remove(&(req.context_id, req.scene_id));
        match place.and_then(|place| place.chapter_id) {
            Some(chapter) => archived_chapter(conn, req.context_id, chapter),
            None => Ok(None),
        }
    })?;
    Ok(TlSceneRestoreRes { archived_chapter })
}

/// Yêu cầu tạo Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcCreateReq {
    /// ID lượt ghi, đồng thời là ID Arc.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Arc.
    pub context_id: ContextId,
    /// Tên Arc.
    pub title: String,
    /// Màu của Arc.
    #[ts(optional)]
    pub color: Option<String>,
}

/// Kết quả tạo Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcCreateRes {
    /// ID Arc.
    pub arc_id: Uuid,
}

/// Tạo Arc. Chuyển nguyên lỗi từ ca dùng Arc.
pub fn tl_arc_create(
    vault: &Vault,
    req: TlArcCreateReq,
    now: UtcMs,
) -> Result<TlArcCreateRes, AppError> {
    let arc_id = super::create_arc(
        vault,
        req.context_id,
        req.op_id,
        &req.title,
        req.color.as_deref(),
        now,
    )?;
    Ok(TlArcCreateRes { arc_id })
}

/// Yêu cầu thay cả tên và màu của Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Arc.
    pub context_id: ContextId,
    /// ID Arc.
    pub arc_id: Uuid,
    /// Tên mới.
    pub title: String,
    /// Màu mới. Phải có mặt, trống là xóa.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub color: Option<String>,
}

/// Kết quả sửa Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcUpdateRes {}

/// Sửa Arc. Chuyển nguyên lỗi từ ca dùng Arc.
pub fn tl_arc_update(vault: &Vault, req: TlArcUpdateReq) -> Result<TlArcUpdateRes, AppError> {
    super::update_arc(
        vault,
        req.context_id,
        req.arc_id,
        &req.title,
        req.color.as_deref(),
    )?;
    Ok(TlArcUpdateRes {})
}

/// Yêu cầu thêm thành viên Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcMemberAddReq {
    /// ID lượt ghi, đồng thời là ID thành viên.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Arc.
    pub context_id: ContextId,
    /// ID Arc.
    pub arc_id: Uuid,
    /// Cảnh hoặc Chương cần thêm.
    pub target: TlArcTarget,
}

/// Kết quả thêm thành viên Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcMemberAddRes {}

/// Thêm cảnh hoặc Chương vào Arc. Chuyển nguyên lỗi từ ca dùng Arc.
pub fn tl_arc_member_add(
    vault: &Vault,
    req: TlArcMemberAddReq,
) -> Result<TlArcMemberAddRes, AppError> {
    super::add_arc_member(
        vault,
        req.context_id,
        req.arc_id,
        req.op_id,
        req.target.into(),
    )?;
    Ok(TlArcMemberAddRes {})
}

/// Yêu cầu gỡ thành viên Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcMemberRemoveReq {
    /// ID lượt ghi. Ca dùng không lưu, gửi lại cho cùng kết quả.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Arc.
    pub context_id: ContextId,
    /// ID Arc.
    pub arc_id: Uuid,
    /// Cảnh hoặc Chương cần gỡ.
    pub target: TlArcTarget,
}

/// Kết quả gỡ thành viên Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcMemberRemoveRes {}

/// Gỡ cảnh hoặc Chương khỏi Arc. Chuyển nguyên lỗi từ ca dùng Arc.
pub fn tl_arc_member_remove(
    vault: &Vault,
    req: TlArcMemberRemoveReq,
) -> Result<TlArcMemberRemoveRes, AppError> {
    super::remove_arc_member(vault, req.context_id, req.arc_id, req.target.into())?;
    Ok(TlArcMemberRemoveRes {})
}

/// Yêu cầu lưu Arc trong một lượt: tên, màu, phần thêm và phần gỡ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcSaveReq {
    /// ID lượt ghi, đồng thời là ID Arc khi tạo mới.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Arc.
    pub context_id: ContextId,
    /// ID Arc. Phải có mặt, trống là tạo mới.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub arc_id: Option<Uuid>,
    /// Tên.
    pub title: String,
    /// Màu. Phải có mặt, trống là không màu.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub color: Option<String>,
    /// Đích cần thêm.
    pub add: Vec<TlArcTarget>,
    /// Đích cần gỡ.
    pub remove: Vec<TlArcTarget>,
}

/// Kết quả lưu Arc, chỉ gồm phần thật sự ghi ở lượt này.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcSaveRes {
    /// ID Arc.
    pub arc_id: Uuid,
    /// Đích vừa thành thành viên. Gửi lại cùng `op_id` vẫn trả đủ.
    pub added: Vec<TlArcTarget>,
    /// Đích vừa bị gỡ. Lượt gửi lại có thể trống.
    pub removed: Vec<TlArcTarget>,
}

/// Lưu Arc. Chuyển nguyên lỗi từ ca dùng Arc.
pub fn tl_arc_save(vault: &Vault, req: TlArcSaveReq, now: UtcMs) -> Result<TlArcSaveRes, AppError> {
    let targets = |list: Vec<TlArcTarget>| list.into_iter().map(Into::into).collect::<Vec<_>>();
    let saved = super::save_arc(
        vault,
        req.context_id,
        req.op_id,
        ArcChange {
            arc_id: req.arc_id,
            title: &req.title,
            color: req.color.as_deref(),
            add: &targets(req.add),
            remove: &targets(req.remove),
        },
        now,
    )?;
    let written = |list: Vec<ArcTarget>| list.into_iter().map(Into::into).collect();
    Ok(TlArcSaveRes {
        arc_id: saved.arc_id,
        added: written(saved.added),
        removed: written(saved.removed),
    })
}

/// Yêu cầu lưu trữ Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Arc.
    pub context_id: ContextId,
    /// ID Arc.
    pub arc_id: Uuid,
}

/// Kết quả lưu trữ Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcArchiveRes {}

/// Lưu trữ Arc, giữ thành viên. Chuyển nguyên lỗi từ ca dùng Arc.
pub fn tl_arc_archive(
    vault: &Vault,
    req: TlArcArchiveReq,
    now: UtcMs,
) -> Result<TlArcArchiveRes, AppError> {
    super::archive_arc(vault, req.context_id, req.arc_id, req.op_id, now)?;
    Ok(TlArcArchiveRes {})
}

/// Yêu cầu khôi phục Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcRestoreReq {
    /// ID lượt ghi mới, khác ID của lượt lưu trữ.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Arc.
    pub context_id: ContextId,
    /// ID Arc.
    pub arc_id: Uuid,
}

/// Kết quả khôi phục Arc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlArcRestoreRes {}

/// Khôi phục Arc. Chuyển nguyên lỗi từ ca dùng Arc.
pub fn tl_arc_restore(
    vault: &Vault,
    req: TlArcRestoreReq,
    now: UtcMs,
) -> Result<TlArcRestoreRes, AppError> {
    super::restore_arc(vault, req.context_id, req.arc_id, req.op_id, now)?;
    Ok(TlArcRestoreRes {})
}

/// Đọc toàn Thư viện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineAllListReq {}

/// Truyện có thể chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineStory {
    /// Truyện.
    pub story_id: StoryId,
    /// Nhánh chính.
    pub context_id: ContextId,
    /// Tên gốc.
    pub title: String,
}

/// Timeline trong danh sách.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineRow {
    /// Ngữ cảnh.
    pub context_id: ContextId,
    /// Timeline.
    pub timeline_id: Uuid,
    /// Phạm vi.
    pub kind: TlTimelineKind,
    /// Tên.
    pub name: String,
    /// Truyện nếu có.
    pub story_id: Option<StoryId>,
    /// Tên Truyện nếu có.
    pub story_title: Option<String>,
    /// Số cảnh đang dùng.
    pub scene_count: u32,
}

/// Danh sách trong cùng giao dịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineAllListRes {
    /// Tính năng ở Thư viện.
    pub enabled: bool,
    /// Gốc Thư viện nếu có.
    pub library_context_id: Option<ContextId>,
    /// Các Timeline.
    pub timelines: Vec<TlTimelineRow>,
    /// Các Truyện.
    pub stories: Vec<TlTimelineStory>,
}

/// Tạo Timeline.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineCreateReq {
    /// Khóa gửi lại.
    pub op_id: OpId,
    /// Ngữ cảnh.
    pub context_id: ContextId,
    /// Tên.
    pub name: String,
}

/// Kết quả tạo.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineCreateRes {
    /// Dòng mới hoặc dòng đã có.
    pub timeline: TlTimeline,
}

/// Tạo hoặc lấy lại dòng cũ, giữ lỗi module.off và notfound.* của lõi.
pub fn tl_timeline_create(
    vault: &Vault,
    req: TlTimelineCreateReq,
) -> Result<TlTimelineCreateRes, AppError> {
    Ok(TlTimelineCreateRes {
        timeline: super::create_timeline(vault, req.context_id, req.op_id, &req.name)?.into(),
    })
}

/// Đổi tên Timeline.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineRenameReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh.
    pub context_id: ContextId,
    /// ID Timeline.
    pub timeline_id: Uuid,
    /// Tên mới.
    pub name: String,
}

/// Kết quả đổi tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTimelineRenameRes {}

/// Đổi tên Timeline; gửi lại thì ghi đúng tên đó lần nữa. Trả `input.invalid` khi tên trống sau khi bỏ khoảng trắng,
/// còn lại chuyển nguyên lỗi của `rename_timeline`.
pub fn tl_timeline_rename(
    vault: &Vault,
    req: TlTimelineRenameReq,
) -> Result<TlTimelineRenameRes, AppError> {
    if req.name.trim().is_empty() {
        return Err(invalid("name"));
    }
    super::rename_timeline(
        vault,
        TimelineKey {
            context_id: req.context_id,
            timeline_id: req.timeline_id,
        },
        &req.name,
    )?;
    Ok(TlTimelineRenameRes {})
}

/// Đọc cả khi tắt, chuyển nguyên lỗi kho.
pub fn tl_timeline_all_list(
    vault: &Vault,
    _req: TlTimelineAllListReq,
) -> Result<TlTimelineAllListRes, AppError> {
    vault.read(
        crate::foundation::n1_vault::storage::DbFile::Workspace,
        read_shelf,
    )
}

pub(super) fn read_shelf(conn: &rusqlite::Connection) -> Result<TlTimelineAllListRes, AppError> {
    use crate::foundation::n5_search::fold_accents;
    let mut result = TlTimelineAllListRes {
        enabled: false,
        library_context_id: None,
        stories: vec![],
        timelines: vec![],
    };
    // Giữ cả Truyện chưa có Timeline. Gom cảnh trước để không quét lại theo từng Timeline độc lập.
    let mut stmt = conn.prepare(
        "WITH counts AS (
 SELECT s.context_id,s.timeline_id,count(*) AS n FROM tl_scenes s
 JOIN contexts c ON c.context_id=s.context_id
 JOIN objects o ON o.object_id=s.scene_id AND o.owner_scope_id=c.scope_id
 WHERE o.lifecycle='active' AND o.presence='present' AND s.planning_code!='cut'
 GROUP BY s.context_id,s.timeline_id)
 SELECT c.context_id,c.scope_id,c.context_kind,b.title,t.timeline_id,t.name,
 coalesce(a.n,0)+coalesce(u.n,0)
 FROM contexts c JOIN objects o ON o.object_id=c.context_id
 JOIN objects p ON p.object_id=c.scope_id
 LEFT JOIN stories b ON b.story_id=c.scope_id
 LEFT JOIN tl_timelines t ON t.context_id=c.context_id
 LEFT JOIN counts a ON a.context_id=c.context_id AND a.timeline_id=t.timeline_id
 LEFT JOIN counts u ON u.context_id=c.context_id AND u.timeline_id IS NULL AND c.context_kind='main'
 WHERE c.context_kind IN ('main','library')
 AND o.lifecycle='active' AND o.presence='present'
 AND p.lifecycle='active' AND p.presence='present'",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let context_id = ContextId::from_bytes(row.get(0)?);
        let library = row.get::<_, String>(2)? == "library";
        let story_id = if library {
            if result.library_context_id.is_none() {
                result.library_context_id = Some(context_id);
                result.enabled = super::linear_enabled(
                    conn,
                    super::ScopeTarget::Library(super::LibraryId::from_bytes(row.get(1)?)),
                )?;
            }
            None
        } else {
            let story_id = StoryId::from_bytes(row.get(1)?);
            result.stories.push(TlTimelineStory {
                story_id,
                context_id,
                title: row.get(3)?,
            });
            Some(story_id)
        };
        if let Some(id) = row.get::<_, Option<[u8; 16]>>(4)? {
            result.timelines.push(TlTimelineRow {
                context_id,
                timeline_id: Uuid::from_bytes(id),
                kind: if library {
                    TlTimelineKind::Standalone
                } else {
                    TlTimelineKind::Story
                },
                name: row.get(5)?,
                story_id,
                story_title: row.get(3)?,
                scene_count: row.get(6)?,
            });
        }
    }
    let title_key = |s: &str| (s.is_empty(), fold_accents(s).to_lowercase());
    result
        .stories
        .sort_by_cached_key(|s| (title_key(&s.title), s.story_id.to_bytes()));
    result
        .timelines
        .sort_by_cached_key(|t| (t.story_title.as_deref().map(title_key), t.timeline_id));
    Ok(result)
}
