//! Hoàn tác xóa Quyển từ lịch sử cấu trúc, tách khỏi khôi phục Lưu trữ.

use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    storage::story_context,
    structure::{Change, publish_move, record_changes},
    volume_lifecycle::{
        PreviousVolumePlacement, VolumeLifecycleAction, VolumeLifecycleHook,
        VolumeLifecycleOperation, move_placements,
    },
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        archive::{ArchiveOperation, restore_deleted_volume},
        storage::{DbFile, Vault},
    },
};

#[derive(Deserialize)]
struct VolumeSnapshot {
    story_id: StoryId,
    title: String,
    sort_key: String,
    cover_asset_id: Option<Uuid>,
    created_utc_ms: UtcMs,
}

/// Hoàn tác đúng lượt `lib_volume_delete` đã xóa hẳn Quyển.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeDeleteUndoReq {
    pub op_id: OpId,
    pub undo_of_op_id: OpId,
}
/// Quyển đã trở lại, cùng ID như trước khi xóa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeDeleteUndoRes {
    pub volume_id: VolumeId,
}

/// Lệnh hoàn tác xóa Quyển; `hooks` là cùng danh sách điểm nối với lượt xóa.
pub fn lib_volume_delete_undo(
    vault: &Vault,
    req: LibVolumeDeleteUndoReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<LibVolumeDeleteUndoRes, AppError> {
    let volume_id = undo_volume_delete(vault, req.op_id, req.undo_of_op_id, now, hooks)?;
    Ok(LibVolumeDeleteUndoRes { volume_id })
}

/// Hoàn tác lượt xóa Quyển trên nhánh chính bằng `op_id` của lượt xóa gốc.
/// Truyền các điểm nối như lượt xóa để chỉ trả về những mục chưa dời tiếp.
/// Lượt trùng trả cùng ID. Sai lượt, nhánh hay vị trí đã dùng trả `conflict.state`.
pub fn undo_volume_delete(
    vault: &Vault,
    op_id: OpId,
    deletion_op_id: OpId,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<VolumeId, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (context_id, volume_id, snapshot) = read_deletion(tx, deletion_op_id)?;
        if undo_recorded(tx, op_id, deletion_op_id)? {
            return Ok(volume_id);
        }
        if story_context(tx, snapshot.story_id, None)? != context_id {
            return Err(conflict(
                "Only volume deletions in the main context can be undone",
            ));
        }
        let placements = previous_placements(tx, deletion_op_id, context_id, None)?;
        restore_volume_row(tx, volume_id, &snapshot, op_id, deletion_op_id, now)?;
        let operation = VolumeLifecycleOperation {
            story_id: snapshot.story_id,
            volume_id,
            context_id,
            op_id,
            action: VolumeLifecycleAction::UndoDelete {
                placements: &placements,
            },
        };
        let volume = Change {
            object_id: volume_id.0,
            kind: "volume",
            before: Some(json!({ "lifecycle": "purged_stub" })),
            after: Some(json!({ "lifecycle": "active", "story_id": snapshot.story_id })),
            neighbors: None,
        };
        let chapters = restore_chapters(tx, &operation, &placements)?;
        let docs = restore_docs(tx, &operation, deletion_op_id, &placements)?;
        let other = move_placements(tx, &operation, hooks)?;
        if !chapters.is_empty() || !docs.is_empty() || !other.is_empty() {
            publish_move(tx, op_id, snapshot.story_id, None, &volume, now)?;
        }
        let mut changes = vec![volume];
        changes.extend(chapters);
        changes.extend(docs);
        changes.extend(other);
        record_changes(tx, op_id, context_id, "volume_restore", &changes, now)?;
        tx.execute(
            "UPDATE structure_ops SET undo_of_op_id = ?2 WHERE op_id = ?1",
            params![op_id.to_bytes(), deletion_op_id.to_bytes()],
        )?;
        Ok(volume_id)
    })
}

fn read_deletion(
    tx: &Transaction<'_>,
    deletion_op_id: OpId,
) -> Result<(ContextId, VolumeId, VolumeSnapshot), AppError> {
    let (context, volume, snapshot) = tx
        .query_row(
            "SELECT op.context_id, item.object_id, item.before
             FROM structure_ops op JOIN structure_op_items item USING (op_id)
             WHERE op.op_id = ?1 AND op.op_kind = 'group_move' AND op.undo_of_op_id IS NULL
               AND item.item_no = 0 AND item.object_kind = 'volume'
               AND json_extract(item.after, '$.lifecycle') = 'purged_stub'",
            [deletion_op_id.to_bytes()],
            |row| {
                Ok((
                    ContextId::from_bytes(row.get(0)?),
                    VolumeId::from_bytes(row.get(1)?),
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| conflict("Expected a structural volume deletion"))?;
    let snapshot = serde_json::from_str(&snapshot)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
    Ok((context, volume, snapshot))
}

fn undo_recorded(
    tx: &Transaction<'_>,
    op_id: OpId,
    deletion_op_id: OpId,
) -> Result<bool, AppError> {
    let previous: Option<bool> = tx
        .query_row(
            "SELECT op_kind = 'volume_restore' AND undo_of_op_id IS ?2
             FROM structure_ops WHERE op_id = ?1",
            params![op_id.to_bytes(), deletion_op_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    match previous {
        Some(true) => Ok(true),
        Some(false) => Err(conflict("op_id already used")),
        None => Ok(false),
    }
}

/// Mục lượt `op_id` đã dời khỏi Quyển và chưa bị dời tiếp. `untouched` là kiểu JSON của dấu dời tiếp
/// khi mục còn nguyên: lượt xóa không ghi khóa (`None`), lượt cất ghi sẵn `false`.
/// Không còn dòng lịch sử, hoặc lượt cất cũ thiếu khóa, thì trả rỗng.
pub(super) fn previous_placements(
    tx: &Transaction<'_>,
    op_id: OpId,
    context_id: ContextId,
    untouched: Option<&str>,
) -> Result<Vec<PreviousVolumePlacement>, AppError> {
    let mut stmt = tx.prepare(
        "SELECT object_id, object_kind, json_extract(after, '$.sort_key'),
                json_extract(after, '$.context_id') IS ?2
         FROM structure_op_items
         WHERE op_id = ?1 AND item_no > 0 AND json_type(after, '$.volume_id') = 'null'
           AND json_type(after, '$.moved_again') IS ?3
         ORDER BY item_no",
    )?;
    let rows = stmt.query_map(
        params![op_id.to_bytes(), context_id.0.to_string(), untouched],
        |row| {
            Ok((
                PreviousVolumePlacement {
                    object_id: Uuid::from_bytes(row.get(0)?),
                    object_kind: row.get(1)?,
                    sort_key: row.get(2)?,
                },
                row.get::<_, bool>(3)?,
            ))
        },
    )?;
    let mut placements = Vec::new();
    for row in rows {
        let (placement, in_context) = row?;
        if !in_context {
            return Err(conflict("The operation affected another context"));
        }
        placements.push(placement);
    }
    Ok(placements)
}

fn restore_volume_row(
    tx: &Transaction<'_>,
    volume_id: VolumeId,
    snapshot: &VolumeSnapshot,
    op_id: OpId,
    deletion_op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    if tx
        .prepare("SELECT 1 FROM volumes WHERE story_id = ?1 AND sort_key = ?2")?
        .exists(params![snapshot.story_id.to_bytes(), snapshot.sort_key])?
    {
        return Err(conflict("The former volume position is occupied"));
    }
    let request = ArchiveOperation {
        op_id,
        root_object_id: volume_id.0,
        reason: None,
        now,
    };
    restore_deleted_volume(tx, &request, deletion_op_id)?;
    tx.execute(
        "INSERT INTO volumes (volume_id, story_id, title, sort_key, cover_asset_id, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            volume_id.to_bytes(),
            snapshot.story_id.to_bytes(),
            snapshot.title,
            snapshot.sort_key,
            snapshot.cover_asset_id.map(Uuid::into_bytes),
            snapshot.created_utc_ms,
        ],
    )?;
    Ok(())
}

fn restore_chapters(
    tx: &Transaction<'_>,
    operation: &VolumeLifecycleOperation<'_>,
    placements: &[PreviousVolumePlacement],
) -> Result<Vec<Change>, AppError> {
    let mut changes = Vec::new();
    for placement in placements
        .iter()
        .filter(|item| item.object_kind == "chapter")
    {
        let changed = tx.execute(
            "UPDATE chapter_placements SET volume_id = ?3
             WHERE context_id = ?1 AND chapter_id = ?2 AND volume_id IS NULL AND sort_key = ?4",
            params![
                operation.context_id.to_bytes(),
                placement.object_id.as_bytes(),
                operation.volume_id.to_bytes(),
                placement.sort_key,
            ],
        )?;
        if changed != 0 {
            changes.push(Change {
                object_id: placement.object_id,
                kind: "chapter",
                before: Some(json!({ "context_id": operation.context_id, "volume_id": null, "sort_key": placement.sort_key })),
                after: Some(json!({ "context_id": operation.context_id, "volume_id": operation.volume_id, "sort_key": placement.sort_key })),
                neighbors: None,
            });
        }
    }
    Ok(changes)
}

fn restore_docs(
    tx: &Transaction<'_>,
    operation: &VolumeLifecycleOperation<'_>,
    deletion_op_id: OpId,
    placements: &[PreviousVolumePlacement],
) -> Result<Vec<Change>, AppError> {
    let mut changes = Vec::new();
    for placement in placements.iter().filter(|item| item.object_kind == "doc") {
        // Khóa ngoài Quyển có thể đã được cấp lại (P-A97), nên trả đúng khóa của dãy trong Quyển.
        let sort_key: Option<String> = tx
            .query_row(
                "UPDATE doc_placements
             SET volume_id = ?3, sort_key = (
                 SELECT json_extract(before, '$.sort_key') FROM structure_op_items
                 WHERE op_id = ?5 AND object_id = ?2 AND object_kind = 'doc'
                   AND json_extract(before, '$.context_id') = ?6)
             WHERE context_id = ?1 AND doc_id = ?2 AND volume_id IS NULL AND sort_key = ?4
               AND NOT EXISTS (
                   SELECT 1 FROM chapter_docs cd
                   WHERE cd.context_id = ?1 AND cd.doc_id = ?2
               )
               AND EXISTS (
                   SELECT 1 FROM objects o
                   WHERE o.object_id = ?2 AND o.lifecycle != 'purged_stub'
               )
             RETURNING sort_key",
                params![
                    operation.context_id.to_bytes(),
                    placement.object_id.as_bytes(),
                    operation.volume_id.to_bytes(),
                    placement.sort_key,
                    deletion_op_id.to_bytes(),
                    operation.context_id.0.to_string(),
                ],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(sort_key) = sort_key {
            changes.push(Change {
                object_id: placement.object_id,
                kind: "doc",
                before: Some(json!({ "context_id": operation.context_id, "volume_id": null, "sort_key": placement.sort_key })),
                after: Some(json!({ "context_id": operation.context_id, "volume_id": operation.volume_id, "sort_key": sort_key })),
                neighbors: None,
            });
        }
    }
    Ok(changes)
}

fn conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}
