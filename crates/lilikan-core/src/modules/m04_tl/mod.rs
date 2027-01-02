//! M4 · Timeline. Ca dùng tuyến kể, cảnh dự kiến và lớp phủ Arc.

use rusqlite::{Connection, OptionalExtension};

use crate::{
    common::{
        error::{AppError, FieldError},
        id::{ContextId, LibraryId, StoryId},
    },
    foundation::n6_framework::configuration::{ScopeTarget, read_scope_features},
};

mod arc;
mod chapter_scenes;
pub mod commands;
mod draft_references;
pub use draft_references::TimelineReferences;
mod exchange;
pub use exchange::TimelineCodec;
pub mod parts;
mod reader;
pub use reader::TimelineReadProvider;
mod scene;
mod scene_change;
mod scene_moves;
mod timeline;
mod view;

pub use arc::{
    Arc, ArcChange, ArcSaved, ArcTarget, VolumeArc, add_arc_member, archive_arc, create_arc,
    list_volume_arcs, remove_arc_member, restore_arc, save_arc, update_arc,
};
pub use chapter_scenes::{
    ChapterScene, ChapterScenePart, ChapterScenes, PartPlace, create_scene_from_text,
    create_scene_from_text_with_hooks, read_chapter_scenes,
};
pub use parts::{TimelineAnchorSave, TimelineTextMove};
pub use scene::{
    PlannedScene, SceneFields, ScenePosition, archive_scene, archive_scene_with_hooks,
    create_scene, create_story_scene, move_scene, move_scene_with_hooks, restore_scene,
    restore_scene_with_hooks, update_scene,
};
pub use scene_change::with_scene_hooks;
pub use scene_moves::{SceneMove, move_scenes_with_hooks};
pub use timeline::{
    SceneType, Timeline, TimelineKey, TimelineKind, create_timeline, list_timelines,
    rename_timeline, update_scene_type,
};
pub use view::{TimelineChapter, TimelineView, TimelineVolume, read_timeline};
pub use volume_lifecycle::TimelineVolumeLifecycle;

mod volume_lifecycle;

const LINEAR_FEATURE: &str = "tl.lin";
const SCENE_KIND: &str = "tl_scene";

fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}

fn not_found() -> AppError {
    AppError::new("notfound.object")
}

fn require_present(lifecycle: &str, presence: &str) -> Result<(), AppError> {
    match (lifecycle, presence) {
        ("active", "present") => Ok(()),
        ("archived", "present") => Err(AppError::new("notfound.archived")),
        _ => Err(not_found()),
    }
}

fn context_scope(conn: &Connection, context_id: ContextId) -> Result<ScopeTarget, AppError> {
    let (scope, kind, lifecycle, presence, scope_lifecycle, scope_presence): (
        [u8; 16],
        String,
        String,
        String,
        String,
        String,
    ) = conn
        .query_row(
            "SELECT c.scope_id, c.context_kind, o.lifecycle, o.presence, s.lifecycle, s.presence
             FROM contexts c
             JOIN objects o ON o.object_id = c.context_id
             JOIN objects s ON s.object_id = c.scope_id
             WHERE c.context_id = ?1",
            [context_id.to_bytes()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(not_found)?;
    require_present(&scope_lifecycle, &scope_presence)?;
    require_present(&lifecycle, &presence)?;
    match kind.as_str() {
        "main" => Ok(ScopeTarget::Story(StoryId::from_bytes(scope))),
        "library" => Ok(ScopeTarget::Library(LibraryId::from_bytes(scope))),
        _ => Err(invalid("context_id")),
    }
}

fn write_scope(conn: &Connection, context_id: ContextId) -> Result<ScopeTarget, AppError> {
    let target = context_scope(conn, context_id)?;
    require_linear_feature(conn, target)?;
    Ok(target)
}

fn linear_enabled(conn: &Connection, target: ScopeTarget) -> Result<bool, AppError> {
    Ok(read_scope_features(conn, target)?
        .get(LINEAR_FEATURE)
        .is_some_and(|feature| feature.value))
}

fn require_linear_feature(conn: &Connection, target: ScopeTarget) -> Result<(), AppError> {
    if linear_enabled(conn, target)? {
        Ok(())
    } else {
        Err(AppError::new("module.off").with_detail(LINEAR_FEATURE))
    }
}

mod review_places;
#[cfg(test)]
mod tests;

/// Đọc theo lô tên đích Cần xử lý trong giao dịch của N2.
pub struct TimelineReviewNames;

impl crate::foundation::n2_library::ReviewTargetNames for TimelineReviewNames {
    fn kind(&self) -> &str {
        "tl_scene"
    }
    fn titles(
        &self,
        conn: &rusqlite::Connection,
        targets: &[crate::foundation::n2_library::ReviewTarget],
    ) -> Result<crate::foundation::n2_library::ReviewTitles, crate::common::error::AppError> {
        crate::foundation::n2_library::review_titles(
            conn,
            targets,
            "SELECT ctx,id,title FROM targets JOIN tl_scenes ON scene_id=id AND context_id=ctx",
        )
    }
    fn archived_scenes(
        &self,
        conn: &rusqlite::Connection,
        targets: &[crate::foundation::n2_library::ReviewTarget],
    ) -> Result<
        std::collections::HashMap<
            crate::foundation::n2_library::ReviewTarget,
            crate::foundation::n2_library::ArchivedScene,
        >,
        crate::common::error::AppError,
    > {
        self.read_archived_scenes(conn, targets)
    }
}

/// Arc trong danh sách Lưu trữ: tên và số thành viên (phiếu P-G30). Đọc được cả khi Timeline tắt.
pub struct TimelineArcReviewNames;

impl crate::foundation::n2_library::ReviewTargetNames for TimelineArcReviewNames {
    fn kind(&self) -> &str {
        arc::ARC_KIND
    }
    fn titles(
        &self,
        conn: &rusqlite::Connection,
        targets: &[crate::foundation::n2_library::ReviewTarget],
    ) -> Result<crate::foundation::n2_library::ReviewTitles, crate::common::error::AppError> {
        crate::foundation::n2_library::review_titles(
            conn,
            targets,
            "SELECT ctx,id,title FROM targets JOIN tl_arcs ON arc_id=id AND context_id=ctx",
        )
    }
    fn members(
        &self,
        conn: &rusqlite::Connection,
        targets: &[crate::foundation::n2_library::ReviewTarget],
    ) -> Result<
        std::collections::HashMap<
            crate::foundation::n2_library::ReviewTarget,
            crate::foundation::n2_library::ArchiveMembers,
        >,
        crate::common::error::AppError,
    > {
        crate::foundation::n2_library::review_values(
            conn,
            targets,
            "SELECT ctx,id,count(chapter_id),count(scene_id) FROM targets
             LEFT JOIN tl_arc_members ON arc_id=id AND context_id=ctx GROUP BY ctx,id",
            |row| {
                Ok(crate::foundation::n2_library::ArchiveMembers {
                    chapters: row.get(2)?,
                    scenes: row.get(3)?,
                })
            },
        )
    }
}
