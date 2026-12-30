//! Hợp đồng IPC cho cảnh ở nơi đang viết: đọc cảnh của Chương, tạo cảnh từ vùng đang chọn.
use super::super::{self as timeline, ChapterScene, ChapterScenePart, PartPlace, SceneFields};
use super::{TlPlannedScene, TlSceneFields, TlSceneType, TlTimeline, convert};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId},
    },
    contracts::scene_change::SceneChangeHook,
    foundation::{
        n1_vault::storage::Vault,
        n3_editor::{
            DocTarget,
            anchor::{AnchorRange, Boundary},
        },
    },
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Yêu cầu đọc cảnh của một Chương.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlChapterScenesGetReq {
    /// Ngữ cảnh chứa Chương.
    pub context_id: ContextId,
    /// ID Chương.
    pub chapter_id: ChapterId,
}

/// Cảnh của một Chương và cảnh dự kiến cùng Quyển, đọc ở một ảnh chụp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlChapterScenesGetRes {
    /// Timeline đang bật ở Quyển của Chương, hoặc ở Truyện khi Chương ngoài Quyển.
    pub enabled: bool,
    /// Trống khi Truyện chưa có Timeline.
    pub timeline: Option<TlTimeline>,
    /// Danh mục loại cảnh.
    pub scene_types: Vec<TlSceneType>,
    /// Cảnh có bản văn trong Chương, theo thứ tự kể.
    pub scenes: Vec<TlChapterScene>,
    /// Cảnh dự kiến chưa có phần bản văn, chung cho các Chương cùng Quyển.
    pub planned: Vec<TlPlannedScene>,
}

/// Cảnh có phần bản văn trong Chương.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlChapterScene {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Tiêu đề.
    pub title: String,
    /// Tóm tắt.
    pub summary: Option<String>,
    /// Mã loại cảnh.
    pub type_code: Option<String>,
    /// Các phần nằm trong Chương này, theo thứ tự phần của cảnh.
    pub parts: Vec<TlScenePart>,
}

impl From<ChapterScene> for TlChapterScene {
    fn from(scene: ChapterScene) -> Self {
        Self {
            scene_id: scene.scene_id,
            title: scene.title,
            summary: scene.summary,
            type_code: scene.type_code,
            parts: convert(scene.parts),
        }
    }
}

/// Một phần bản văn của cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenePart {
    /// ID phần.
    pub part_id: Uuid,
    /// Doc chứa phần.
    pub doc_id: DocId,
    /// Trống khi cần gắn lại vào bản văn.
    pub place: Option<TlPartPlace>,
}

impl From<ChapterScenePart> for TlScenePart {
    fn from(part: ChapterScenePart) -> Self {
        Self {
            part_id: part.part_id,
            doc_id: part.doc_id,
            place: part.place.map(Into::into),
        }
    }
}

/// Đoạn đầu và đoạn cuối của phần trên bản đang làm việc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlPartPlace {
    /// ID đoạn đầu.
    pub first_paragraph: String,
    /// ID đoạn cuối.
    pub last_paragraph: String,
}

impl From<PartPlace> for TlPartPlace {
    fn from(place: PartPlace) -> Self {
        Self {
            first_paragraph: place.first_paragraph,
            last_paragraph: place.last_paragraph,
        }
    }
}

/// Đọc cảnh của Chương, kể cả khi tính năng tắt. Chuyển nguyên lỗi từ ca dùng đọc.
pub fn tl_chapter_scenes_get(
    vault: &Vault,
    req: TlChapterScenesGetReq,
) -> Result<TlChapterScenesGetRes, AppError> {
    let found = timeline::read_chapter_scenes(vault, req.context_id, req.chapter_id)?;
    Ok(TlChapterScenesGetRes {
        enabled: found.enabled,
        timeline: found.timeline.map(Into::into),
        scene_types: convert(found.scene_types),
        scenes: convert(found.scenes),
        planned: convert(found.planned),
    })
}

/// Một biên của vùng chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlTextBoundary {
    /// ID đoạn.
    pub paragraph_id: String,
    /// Số Unicode scalar tính từ đầu đoạn.
    #[ts(type = "number")]
    pub offset: i64,
}

impl From<TlTextBoundary> for Boundary {
    fn from(boundary: TlTextBoundary) -> Self {
        Self {
            paragraph_id: boundary.paragraph_id,
            offset: boundary.offset,
        }
    }
}

/// Yêu cầu tạo cảnh từ vùng đang chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneCreateFromTextReq {
    /// ID lượt ghi, đồng thời là ID cảnh.
    pub op_id: OpId,
    /// Ngữ cảnh chứa Doc.
    pub context_id: ContextId,
    /// Doc chính của Chương.
    pub doc_id: DocId,
    /// Bản đã lưu mà vùng chọn được tính trên đó.
    pub revision_id: Uuid,
    /// Biên đầu.
    pub start: TlTextBoundary,
    /// Biên cuối, không gồm chữ tại biên.
    pub end: TlTextBoundary,
    /// Tên cho Timeline chính khi Truyện chưa có.
    pub timeline_name: String,
    /// Nội dung cảnh.
    pub fields: TlSceneFields,
}

/// Kết quả tạo cảnh từ vùng đang chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneCreateFromTextRes {
    /// ID cảnh.
    pub scene_id: Uuid,
}

/// Tạo cảnh kèm phần và neo, báo `hooks` một lần cho mỗi lượt. Chuyển nguyên lỗi từ ca dùng cảnh.
pub fn tl_scene_create_from_text(
    vault: &Vault,
    req: TlSceneCreateFromTextReq,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<TlSceneCreateFromTextRes, AppError> {
    let scene_id = timeline::create_scene_from_text_with_hooks(
        vault,
        req.context_id,
        req.op_id,
        &req.timeline_name,
        SceneFields {
            title: &req.fields.title,
            summary: req.fields.summary.as_deref(),
            type_code: req.fields.type_code.as_deref(),
        },
        DocTarget {
            context_id: req.context_id,
            doc_id: req.doc_id,
        },
        AnchorRange {
            revision_id: req.revision_id,
            start: req.start.into(),
            end: req.end.into(),
        },
        now,
        hooks,
    )?;
    Ok(TlSceneCreateFromTextRes { scene_id })
}
