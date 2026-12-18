//! Vị trí Ý tưởng theo Quyển trong ngữ cảnh chính của Truyện.

use rusqlite::{OptionalExtension, params};
use uuid::Uuid;

use super::{idea_target, invalid, record_idea_changed, require_active_idea, require_quick};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Đặt hoặc dời ý tới một Quyển trong cùng Truyện và ngữ cảnh chính.
/// Sai phạm vi trả `input.invalid`; ý Lưu trữ hoặc tắt tính năng trả `conflict.state`.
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
