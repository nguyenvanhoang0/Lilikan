//! Hợp đồng IPC cho cảnh ở nơi đang viết: đọc cảnh của Chương, tạo cảnh từ vùng đang chọn.
use super::super::{
    self as timeline, ChapterScene, ChapterScenePart, ContinuedChapterScene, FirstChapter,
    PartPlace, PartSplit, SceneFields,
};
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
    /// Cảnh bắt đầu ở Chương khác mà còn phần ở Chương này, theo chỗ trong bài. Không tính là cảnh của Chương.
    pub continued: Vec<TlChapterContinuedScene>,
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

/// Nơi có phần đầu của một cảnh còn tiếp ở Chương khác.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlSceneOrigin {
    /// Chương có phần đầu. Trống khi Chương đó, hoặc Quyển của nó, đang ở Lưu trữ.
    pub first_chapter: Option<TlFirstChapter>,
    /// Phần đầu ở Chương đứng trước. Sai khi phần đầu đã sang Chương đứng sau.
    pub follows: bool,
}

/// Chương có phần đầu của một cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlFirstChapter {
    /// ID Chương.
    pub chapter_id: ChapterId,
    /// Loại Chương. Ngoại truyện có dãy số riêng.
    pub kind_id: String,
    /// Số Chương, trống khi loại Chương không đánh số.
    pub number: Option<i64>,
    /// Tên Chương.
    pub title: String,
}

impl From<FirstChapter> for TlFirstChapter {
    fn from(chapter: FirstChapter) -> Self {
        Self {
            chapter_id: chapter.chapter_id,
            kind_id: chapter.kind_id,
            number: chapter.number,
            title: chapter.title,
        }
    }
}

/// Cảnh còn tiếp ở Chương đang đọc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlChapterContinuedScene {
    /// Cảnh, với các phần nằm trong Chương này.
    #[serde(flatten)]
    pub scene: TlChapterScene,
    /// Nơi có phần đầu.
    #[serde(flatten)]
    pub origin: TlSceneOrigin,
}

impl From<ContinuedChapterScene> for TlChapterContinuedScene {
    fn from(found: ContinuedChapterScene) -> Self {
        Self {
            scene: found.scene.into(),
            origin: TlSceneOrigin {
                first_chapter: found.first_chapter.map(Into::into),
                follows: found.follows,
            },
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
        continued: convert(found.continued),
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

/// Yêu cầu tách phần của cảnh đã nằm ở Chương sau thành cảnh riêng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenePartSplitReq {
    /// ID lượt ghi, đồng thời là ID cảnh mới.
    pub op_id: OpId,
    /// Ngữ cảnh chứa cảnh.
    pub context_id: ContextId,
    /// Cảnh còn tiếp ở Chương.
    pub scene_id: Uuid,
    /// Chương mà từ đó các phần sang cảnh mới.
    pub chapter_id: ChapterId,
}

/// Kết quả tách phần của cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenePartSplitRes {
    /// ID cảnh mới, chưa có tên.
    pub scene_id: Uuid,
}

/// Tách phần của cảnh, báo `hooks` một lần. Chuyển nguyên lỗi từ ca dùng.
pub fn tl_scene_part_split(
    vault: &Vault,
    req: TlScenePartSplitReq,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<TlScenePartSplitRes, AppError> {
    let request = PartSplit {
        context_id: req.context_id,
        scene_id: req.scene_id,
        chapter_id: req.chapter_id,
    };
    let scene_id = timeline::split_scene_parts(vault, req.op_id, request, now, hooks)?;
    Ok(TlScenePartSplitRes { scene_id })
}

/// Yêu cầu hoàn tác một lượt tách phần của cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenePartSplitUndoReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Lượt tách cần hoàn tác.
    pub target_op_id: OpId,
}

/// Kết quả hoàn tác lượt tách.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlScenePartSplitUndoRes {
    /// Cảnh đã nhận lại các phần.
    pub scene_id: Uuid,
}

/// Hoàn tác lượt tách, báo `hooks` một lần. Chuyển nguyên lỗi từ ca dùng.
pub fn tl_scene_part_split_undo(
    vault: &Vault,
    req: TlScenePartSplitUndoReq,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<TlScenePartSplitUndoRes, AppError> {
    let scene_id =
        timeline::undo_split_scene_parts(vault, req.op_id, req.target_op_id, now, hooks)?;
    Ok(TlScenePartSplitUndoRes { scene_id })
}
