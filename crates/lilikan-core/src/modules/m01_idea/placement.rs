//! Vị trí Ý tưởng theo Quyển trong ngữ cảnh chính của Truyện.

use rusqlite::{OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{idea_target, invalid, record_idea_changed, require_active_idea, require_quick};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            VolumeLifecycleAction, VolumeLifecycleHook, VolumeLifecycleOperation, VolumePlacement,
            invalidate_volume_undo_placement,
        },
    },
};

/// Đặt hoặc dời ý tới một Quyển trong cùng Truyện và ngữ cảnh chính.
/// Sai phạm vi trả `input.invalid`. Ý Lưu trữ trả `conflict.state`, tắt tính năng trả `module.off`.
pub fn place_idea_in_volume(
    vault: &Vault,
    op_id: OpId,
    idea_id: Uuid,
    context: ContextId,
    volume: VolumeId,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let idea = idea_target(tx, idea_id)?;
        require_active_idea(&idea)?;
        let valid: bool = tx.query_row(
            "SELECT EXISTS (
                SELECT 1 FROM volumes v
                JOIN contexts c ON c.scope_id = v.story_id AND c.context_kind = 'main'
                JOIN objects ov ON ov.object_id = v.volume_id
                JOIN objects oc ON oc.object_id = c.context_id
                WHERE v.volume_id = ?1 AND v.story_id = ?2 AND c.context_id = ?3
                  AND v.detached = 0 AND ov.lifecycle = 'active' AND ov.presence = 'present'
                  AND oc.lifecycle = 'active' AND oc.presence = 'present'
            )",
            params![
                volume.to_bytes(),
                idea.scope_id.as_bytes(),
                context.to_bytes()
            ],
            |row| row.get(0),
        )?;
        if !valid {
            return Err(invalid("volume_id", "invalid"));
        }
        require_quick(tx, idea.scope_id)?;
        if tx.execute(
            "INSERT INTO idea_placements (context_id, idea_id, volume_id) VALUES (?1, ?2, ?3)
             ON CONFLICT (context_id, idea_id) DO UPDATE SET volume_id = excluded.volume_id
             WHERE idea_placements.volume_id <> excluded.volume_id",
            params![context.to_bytes(), idea_id.as_bytes(), volume.to_bytes()],
        )? != 0
        {
            invalidate_volume_undo_placement(tx, context, idea_id)?;
            record_idea_changed(tx, idea_id, idea.scope_id, op_id, now)?;
        }
        Ok(())
    })
}

/// Đọc vị trí đã ghi của ý trong ngữ cảnh. Ý không tồn tại trả `notfound.object`.
pub fn idea_volume(
    vault: &Vault,
    idea_id: Uuid,
    context: ContextId,
) -> Result<Option<VolumeId>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        idea_target(conn, idea_id)?;
        Ok(conn
            .query_row(
                "SELECT volume_id FROM idea_placements WHERE context_id = ?1 AND idea_id = ?2",
                params![context.to_bytes(), idea_id.as_bytes()],
                |row| row.get(0).map(VolumeId::from_bytes),
            )
            .optional()?)
    })
}

/// Dời vị trí Ý tưởng trong lượt xóa, Lưu trữ, khôi phục hoặc hoàn tác xóa Quyển của N2.
/// Thay đổi vị trí và lịch sử cấu trúc thuộc cùng giao dịch.
pub struct IdeaVolumeLifecycle;

impl VolumeLifecycleHook for IdeaVolumeLifecycle {
    fn apply(
        &self,
        tx: &Transaction<'_>,
        operation: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        let context = operation.context_id.to_bytes();
        let volume = operation.volume_id.to_bytes();
        let story = operation.story_id.to_bytes();
        let mut moved = Vec::new();
        match operation.action {
            VolumeLifecycleAction::Delete | VolumeLifecycleAction::Archive => {
                let mut release = tx.prepare(
                    "DELETE FROM idea_placements WHERE context_id = ?1 AND volume_id = ?2
                     RETURNING idea_id, (SELECT owner_scope_id IS ?3 AND kind = 'idea'
                                       FROM objects WHERE object_id = idea_placements.idea_id)",
                )?;
                let rows = release.query_map(params![context, volume, story], |row| {
                    Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, bool>(1)?))
                })?;
                for row in rows {
                    let (idea_id, belongs_to_story) = row?;
                    if !belongs_to_story {
                        return Err(AppError::new("db.integrity")
                            .with_detail("Volume idea belongs to another story"));
                    }
                    moved.push(idea_id);
                }
                moved.sort_unstable();
            }
            VolumeLifecycleAction::UndoDelete { placements }
            | VolumeLifecycleAction::Restore { placements } => {
                let mut restore = tx.prepare(
                    "INSERT INTO idea_placements (context_id, idea_id, volume_id)
                     SELECT ?1, i.idea_id, ?3
                     FROM ideas i JOIN objects o ON o.object_id = i.idea_id
                     WHERE i.idea_id = ?2 AND o.owner_scope_id = ?4
                       AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'
                     ON CONFLICT (context_id, idea_id) DO NOTHING",
                )?;
                for placement in placements.iter().filter(|item| item.object_kind == "idea") {
                    if restore.execute(params![
                        context,
                        placement.object_id.as_bytes(),
                        volume,
                        story
                    ])? != 0
                    {
                        moved.push(placement.object_id);
                    }
                }
            }
        }
        Ok(moved
            .into_iter()
            .map(|object_id| VolumePlacement {
                object_id,
                object_kind: "idea",
            })
            .collect())
    }

    fn holds_items(&self, tx: &Transaction<'_>, volume_id: VolumeId) -> Result<bool, AppError> {
        Ok(tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM idea_placements WHERE volume_id = ?1)",
            [volume_id.to_bytes()],
            |row| row.get(0),
        )?)
    }
}
