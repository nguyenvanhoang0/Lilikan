//! Chỗ xếp hồ sơ theo Quyển trong ngữ cảnh chính của Truyện (17 §2.4). Quyển chỉ là chỗ xếp:
//! phạm vi sở hữu, ID, tên và liên kết của hồ sơ không đổi.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    PROFILE_KIND, invalid,
    profile::{editable_head, emit_profile_changed},
    require_wiki_at,
};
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
        n6_framework::configuration::ScopeTarget,
    },
};

/// Chỗ xếp ở Quyển đang dùng, thêm `AND …` để thu hẹp. Gói nhập có thể xếp hồ sơ vào Quyển máy đang
/// Lưu trữ: hồ sơ đó đọc như chưa xếp cho tới khi Quyển được khôi phục.
pub(super) const LIVE_PLACEMENTS: &str = "SELECT wp.volume_id FROM wiki_placements wp
 JOIN contexts c ON c.context_id = wp.context_id AND c.context_kind = 'main'
 JOIN volumes v ON v.volume_id = wp.volume_id AND v.story_id = c.scope_id AND v.detached = 0
 JOIN objects ov ON ov.object_id = v.volume_id
 WHERE ov.lifecycle = 'active' AND ov.presence = 'present'";

/// Đặt hồ sơ vào một Quyển của chính Truyện sở hữu nó, `None` là gỡ. Trả chỗ cũ để giao diện hoàn tác.
/// Hồ sơ Dùng chung, Quyển khác Truyện hay không còn dùng trả `input.invalid` ở `volume_id`. Hồ sơ ở
/// Lưu trữ trả `notfound.archived`. Truyện tắt Wiki, hoặc Quyển đích tắt Wiki, trả `module.off`.
/// Đặt lại đúng chỗ đang ở thì không ghi và không phát sự kiện.
pub fn place_profile(
    vault: &Vault,
    op_id: OpId,
    profile_id: Uuid,
    volume_id: Option<VolumeId>,
    now: UtcMs,
) -> Result<Option<VolumeId>, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, profile_id)?;
        let context = main_context(tx, head.scope)?;
        let previous = live_volume(tx, head.id)?;
        let changed = match volume_id {
            Some(volume) => put(tx, head.scope, context, head.id, volume)?,
            None => {
                tx.execute(
                    "DELETE FROM wiki_placements WHERE context_id = ?1 AND profile_id = ?2",
                    params![context.to_bytes(), head.id.as_bytes()],
                )? != 0
            }
        };
        if changed {
            invalidate_volume_undo_placement(tx, context, head.id)?;
            emit_profile_changed(tx, op_id, head.scope, head.id, now)?;
        }
        Ok(previous)
    })
}

/// Xếp hồ sơ vừa tạo, trong giao dịch và sự kiện của lượt tạo. Lỗi như [`place_profile`].
pub(super) fn place_created(
    tx: &Transaction<'_>,
    scope: Uuid,
    id: Uuid,
    volume: VolumeId,
) -> Result<(), AppError> {
    let context = main_context(tx, scope)?;
    put(tx, scope, context, id, volume).map(drop)
}

fn put(
    tx: &Transaction<'_>,
    scope: Uuid,
    context: ContextId,
    id: Uuid,
    volume: VolumeId,
) -> Result<bool, AppError> {
    require_story_volume(tx, scope, volume)?;
    require_wiki_at(tx, ScopeTarget::Volume(volume))?;
    Ok(tx.execute(
        "INSERT INTO wiki_placements (context_id, profile_id, volume_id) VALUES (?1, ?2, ?3)
         ON CONFLICT (context_id, profile_id) DO UPDATE SET volume_id = excluded.volume_id
         WHERE wiki_placements.volume_id <> excluded.volume_id",
        params![context.to_bytes(), id.as_bytes(), volume.to_bytes()],
    )? != 0)
}

// Phạm vi Thư viện không có ngữ cảnh chính, nên hồ sơ Dùng chung dừng ở đây, kể cả khi gỡ.
fn main_context(conn: &Connection, scope: Uuid) -> Result<ContextId, AppError> {
    conn.query_row(
        "SELECT c.context_id FROM contexts c JOIN objects o ON o.object_id = c.context_id
         WHERE c.scope_id = ?1 AND c.context_kind = 'main'
           AND o.lifecycle = 'active' AND o.presence = 'present'",
        [scope.as_bytes()],
        |row| row.get(0).map(ContextId::from_bytes),
    )
    .optional()?
    .ok_or_else(|| invalid("volume_id"))
}

/// Quyển phải thuộc Truyện và đang dùng, nếu không trả `input.invalid` ở `volume_id`.
pub(super) fn require_story_volume(
    conn: &Connection,
    story: Uuid,
    volume: VolumeId,
) -> Result<(), AppError> {
    let valid = conn
        .prepare(
            "SELECT 1 FROM volumes v JOIN objects o ON o.object_id = v.volume_id
             WHERE v.volume_id = ?1 AND v.story_id = ?2 AND v.detached = 0
               AND o.lifecycle = 'active' AND o.presence = 'present'",
        )?
        .exists(params![volume.to_bytes(), story.as_bytes()])?;
    if valid {
        Ok(())
    } else {
        Err(invalid("volume_id"))
    }
}

/// Quyển đang dùng mà hồ sơ được xếp vào.
pub(super) fn live_volume(conn: &Connection, id: Uuid) -> Result<Option<VolumeId>, AppError> {
    Ok(conn
        .query_row(
            &format!("{LIVE_PLACEMENTS} AND wp.profile_id = ?1"),
            [id.as_bytes()],
            |row| row.get(0).map(VolumeId::from_bytes),
        )
        .optional()?)
}

/// Trả hồ sơ về Truyện khi N2 xóa hay Lưu trữ Quyển, và xếp lại hồ sơ chưa dời tiếp khi hoàn tác xóa
/// hoặc khôi phục Quyển.
/// Hồ sơ đã gộp hay đang ở Lưu trữ đi cùng, để hoàn tác gộp và khôi phục không trỏ vào Quyển đã xóa.
pub struct WikiVolumeLifecycle;

impl VolumeLifecycleHook for WikiVolumeLifecycle {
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
                    "DELETE FROM wiki_placements WHERE context_id = ?1 AND volume_id = ?2
                     RETURNING profile_id, (SELECT owner_scope_id IS ?3 AND kind = ?4
                                            FROM objects WHERE object_id = wiki_placements.profile_id)",
                )?;
                let rows = release
                    .query_map(params![context, volume, story, PROFILE_KIND], |row| {
                        Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, bool>(1)?))
                    })?;
                for row in rows {
                    let (profile_id, belongs_to_story) = row?;
                    if !belongs_to_story {
                        return Err(AppError::new("db.integrity")
                            .with_detail("Volume Wiki profile belongs to another story"));
                    }
                    moved.push(profile_id);
                }
                moved.sort_unstable();
            }
            VolumeLifecycleAction::UndoDelete { placements }
            | VolumeLifecycleAction::Restore { placements } => {
                let mut restore = tx.prepare(
                    "INSERT INTO wiki_placements (context_id, profile_id, volume_id)
                     SELECT ?1, p.profile_id, ?3
                     FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
                     WHERE p.profile_id = ?2 AND o.owner_scope_id = ?4
                       AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'
                     ON CONFLICT (context_id, profile_id) DO NOTHING",
                )?;
                for item in placements
                    .iter()
                    .filter(|item| item.object_kind == PROFILE_KIND)
                {
                    if restore.execute(params![
                        context,
                        item.object_id.as_bytes(),
                        volume,
                        story
                    ])? != 0
                    {
                        moved.push(item.object_id);
                    }
                }
            }
        }
        Ok(moved
            .into_iter()
            .map(|object_id| VolumePlacement {
                object_id,
                object_kind: PROFILE_KIND,
            })
            .collect())
    }

    fn holds_items(&self, tx: &Transaction<'_>, volume_id: VolumeId) -> Result<bool, AppError> {
        Ok(tx
            .prepare("SELECT 1 FROM wiki_placements WHERE volume_id = ?1")?
            .exists([volume_id.to_bytes()])?)
    }
}
