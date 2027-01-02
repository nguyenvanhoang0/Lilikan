//! Điểm nối vị trí cảnh dự kiến vào vòng đời Quyển của N2.

use rusqlite::{OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    SCENE_KIND, context_scope,
    scene::{queue_after_unallocated, require_volume},
};
use crate::{
    common::{error::AppError, id::VolumeId},
    foundation::{
        n2_library::{
            PreviousVolumePlacement, VolumeLifecycleAction, VolumeLifecycleHook,
            VolumeLifecycleOperation, VolumePlacement,
        },
        n6_framework::configuration::ScopeTarget,
    },
};

/// M4 dời cảnh theo Quyển trong cùng giao dịch của N2, giữ nguyên Arc. Cảnh rời Quyển đứng sau các cảnh
/// «Chưa phân bổ» sẵn có và giữ thứ tự với nhau, nên lúc về lại Quyển vẫn đúng thứ tự.
pub struct TimelineVolumeLifecycle;

impl VolumeLifecycleHook for TimelineVolumeLifecycle {
    fn apply(
        &self,
        tx: &Transaction<'_>,
        operation: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        let scope = ScopeTarget::Story(operation.story_id);
        if context_scope(tx, operation.context_id)? != scope {
            return Err(AppError::new("input.invalid")
                .with_detail("Volume context belongs to another story"));
        }
        // Vòng đời Quyển giữ toàn vẹn vị trí kể cả khi tính năng bị tắt.
        require_volume(tx, scope, Some(operation.volume_id))?;
        let scenes = match operation.action {
            VolumeLifecycleAction::Delete | VolumeLifecycleAction::Archive => {
                release_scenes(tx, operation)?
            }
            VolumeLifecycleAction::UndoDelete { placements }
            | VolumeLifecycleAction::Restore { placements } => {
                restore_scenes(tx, operation, placements)?
            }
        };
        Ok(scenes
            .into_iter()
            .map(|id| VolumePlacement {
                object_id: id,
                object_kind: SCENE_KIND,
            })
            .collect())
    }

    fn holds_items(&self, tx: &Transaction<'_>, volume_id: VolumeId) -> Result<bool, AppError> {
        Ok(tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM tl_scenes WHERE volume_id = ?1)",
            [volume_id.to_bytes()],
            |row| row.get(0),
        )?)
    }
}

fn release_scenes(
    tx: &Transaction<'_>,
    operation: &VolumeLifecycleOperation<'_>,
) -> Result<Vec<Uuid>, AppError> {
    let context = operation.context_id.to_bytes();
    let volume = operation.volume_id.to_bytes();
    let mut stmt = tx.prepare(
        "SELECT s.scene_id, o.owner_scope_id IS ?3 AND o.kind = 'tl_scene'
         FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
         WHERE s.context_id = ?1 AND s.volume_id = ?2 ORDER BY s.scene_id",
    )?;
    let rows = stmt.query_map(
        params![context, volume, operation.story_id.to_bytes()],
        |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, bool>(1)?)),
    )?;
    let mut scenes = Vec::new();
    for row in rows {
        let (id, belongs_to_story) = row?;
        if !belongs_to_story {
            return Err(scene_owner_mismatch());
        }
        scenes.push(id);
    }
    if !scenes.is_empty() {
        queue_after_unallocated(tx, operation.context_id, operation.volume_id)?;
        tx.execute(
            "UPDATE tl_scenes SET volume_id = NULL WHERE context_id = ?1 AND volume_id = ?2",
            params![context, volume],
        )?;
    }
    Ok(scenes)
}

fn restore_scenes(
    tx: &Transaction<'_>,
    operation: &VolumeLifecycleOperation<'_>,
    placements: &[PreviousVolumePlacement],
) -> Result<Vec<Uuid>, AppError> {
    let context = operation.context_id.to_bytes();
    let volume = operation.volume_id.to_bytes();
    let mut scenes = Vec::new();
    for placement in placements
        .iter()
        .filter(|item| item.object_kind == SCENE_KIND)
    {
        let scene = placement.object_id.as_bytes();
        // Khôi phục chỉ trả cảnh còn dự kiến: trong lúc Quyển ở Lưu trữ cảnh có thể đã được viết.
        let belongs_to_story: Option<bool> = tx
            .query_row(
                "SELECT o.owner_scope_id IS ?3 AND o.kind = 'tl_scene'
             FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
             WHERE s.context_id = ?1 AND s.scene_id = ?2 AND s.volume_id IS NULL
               AND (NOT ?4 OR s.planning_code = 'planned')",
                params![
                    context,
                    scene,
                    operation.story_id.to_bytes(),
                    matches!(operation.action, VolumeLifecycleAction::Restore { .. })
                ],
                |row| row.get(0),
            )
            .optional()?;
        match belongs_to_story {
            None => continue,
            Some(false) => return Err(scene_owner_mismatch()),
            Some(true) => {}
        }
        tx.execute(
            "UPDATE tl_scenes SET volume_id = ?3 WHERE context_id = ?1 AND scene_id = ?2",
            params![context, scene, volume],
        )?;
        scenes.push(placement.object_id);
    }
    Ok(scenes)
}

fn scene_owner_mismatch() -> AppError {
    AppError::new("db.integrity").with_detail("Volume scene belongs to another story")
}
