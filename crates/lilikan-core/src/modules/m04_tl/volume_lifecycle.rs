//! Điểm nối vị trí cảnh dự kiến vào vòng đời Quyển của N2.

use rusqlite::{Transaction, params};
use uuid::Uuid;

use super::{SCENE_KIND, scene::require_placement_write};
use crate::{
    common::error::AppError,
    foundation::{
        n2_library::{VolumeLifecycleHook, VolumeLifecycleOperation, VolumePlacement},
        n6_framework::configuration::ScopeTarget,
    },
};

/// M4 dời cảnh theo Quyển trong cùng giao dịch của N2, giữ nguyên khóa và Arc.
pub struct TimelineVolumeLifecycle;

impl VolumeLifecycleHook for TimelineVolumeLifecycle {
    fn apply(
        &self,
        tx: &Transaction<'_>,
        operation: &VolumeLifecycleOperation,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        let context = operation.context_id.to_bytes();
        let volume = operation.volume_id.to_bytes();
        let mut stmt = tx.prepare(
            "SELECT scene_id FROM tl_scenes WHERE context_id = ?1 AND volume_id = ?2
             ORDER BY scene_id",
        )?;
        let scenes = stmt
            .query_map(params![context, volume], |row| row.get::<_, [u8; 16]>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        if scenes.is_empty() {
            return Ok(Vec::new());
        }
        let scope = ScopeTarget::Story(operation.story_id);
        require_placement_write(tx, scope, Some(operation.volume_id))?;
        require_placement_write(tx, scope, None)?;
        tx.execute(
            "UPDATE tl_scenes SET volume_id = NULL WHERE context_id = ?1 AND volume_id = ?2",
            params![context, volume],
        )?;
        Ok(scenes
            .into_iter()
            .map(|id| VolumePlacement {
                object_id: Uuid::from_bytes(id),
                object_kind: SCENE_KIND,
            })
            .collect())
    }
}
