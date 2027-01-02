//! Bỏ một lượt nhập tệp: đưa đúng các mục nó tạo vào Lưu trữ trong một giao dịch.

use std::collections::HashSet;

use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;
use uuid::Uuid;

use super::write::{ImportedItems, read_receipt};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId},
    },
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n2_library::{
            LibVolumeDeleteReq, NarrativeChangeHook, VolumeDeleteMode, VolumeLifecycleHook,
            narrative::Sequence,
            storage::story_context,
            structure::{Change, record_changes},
            volume::{EmptyVolume, delete_volume},
        },
        n3_editor::Editor,
    },
};

/// Bỏ lượt nhập `import_id` (`op_id` của `vault_file_import`).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultFileImportDiscardReq {
    pub op_id: OpId,
    pub import_id: OpId,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultFileImportDiscardRes {}

/// Đưa các Quyển, Chương, bản thảo của lượt nhập vào Lưu trữ; mục tác giả đã tự cất thì để nguyên.
/// Mỗi Quyển, mỗi Chương và bản thảo ngoài Quyển là một mục riêng, nên khôi phục được từng mục.
/// Không xóa gì: Quyển không có Chương cũng vào Lưu trữ.
///
/// Lỗi: không có lượt đó thì `notfound.object`; mục nào đã sửa chữ, hay Quyển của lượt có thêm
/// Chương, bản thảo khác thì `conflict.state`; bản thảo đang mở để viết thì `conflict.edit_rights`;
/// mọi mục đã cất từ trước thì `notfound.archived`.
pub fn vault_file_import_discard(
    editor: &Editor,
    req: VaultFileImportDiscardReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn NarrativeChangeHook],
) -> Result<VaultFileImportDiscardRes, AppError> {
    editor.with_drafts_move(|tx, editing| {
        let items =
            read_receipt(tx, req.import_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
        if recorded(tx, req.op_id, &items)? {
            return Ok(VaultFileImportDiscardRes {});
        }
        require_untouched(tx, &items)?;
        // Xét trước khi cất mục nào, kể cả bản thảo sẽ đi theo Quyển của nó.
        if let Some(doc_id) = editing
            && items.draft_ids.contains(&doc_id.0)
            && is_active(tx, doc_id.0)?
        {
            return Err(AppError::new("conflict.edit_rights"));
        }
        let story_id = items.story_id;
        let context_id = story_context(tx, story_id, None)?;
        // Mã lượt của tác giả đứng ở mục đầu, để lần gửi lại nhận ra.
        let mut op_id = Some(req.op_id);
        let mut next_op = move || op_id.take().unwrap_or_default();
        for volume_id in &items.volume_ids {
            if is_active(tx, volume_id.0)? {
                let req = LibVolumeDeleteReq {
                    op_id: next_op(),
                    story_id,
                    context_id: None,
                    volume_id: *volume_id,
                    mode: Some(VolumeDeleteMode::Archive),
                    hide_turns: None,
                };
                delete_volume(tx, &req, EmptyVolume::Archive, now, (hooks, narrative))?;
            }
        }
        // Quyển đã mang các mục của nó theo; còn lại là mục ngoài Quyển hoặc ở Quyển có sẵn.
        let mut chapters = Vec::new();
        for chapter_id in &items.chapter_ids {
            if is_active(tx, chapter_id.0)? {
                chapters.push((next_op(), chapter_id.0));
            }
        }
        if let Some((op_id, _)) = chapters.first() {
            let sequence = Sequence::capture(tx, story_id, context_id, *op_id, now, narrative)?;
            for (op_id, chapter) in &chapters {
                archive_chapter(tx, (*op_id, *chapter), context_id, now)?;
            }
            sequence.finish(tx, false)?;
        }
        for draft_id in &items.draft_ids {
            if is_active(tx, *draft_id)? {
                archive(tx, &operation(next_op(), *draft_id, now), &[])?;
            }
        }
        // Chưa mục nào nhận mã của tác giả thì lượt này không cất gì.
        if next_op() == req.op_id {
            return Err(AppError::new("notfound.archived"));
        }
        Ok(VaultFileImportDiscardRes {})
    })
}

fn operation(op_id: OpId, root_object_id: Uuid, now: UtcMs) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id,
        root_object_id,
        reason: None,
        now,
    }
}

// Cùng dấu vết với `archive_chapter` của mạch kể, để khôi phục và hoàn tác khôi phục chạy như thường.
fn archive_chapter(
    tx: &Transaction<'_>,
    (op_id, chapter): (OpId, Uuid),
    context_id: ContextId,
    now: UtcMs,
) -> Result<(), AppError> {
    let shared: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM chapter_placements WHERE chapter_id = ?1 AND context_id <> ?2)",
        params![chapter.as_bytes(), context_id.to_bytes()],
        |row| row.get(0),
    )?;
    if shared {
        return Err(changed("Imported chapter is placed in another context"));
    }
    archive(tx, &operation(op_id, chapter, now), &[])?;
    let change = Change {
        object_id: chapter,
        kind: "chapter",
        before: Some(json!({ "lifecycle": "active" })),
        after: Some(json!({ "lifecycle": "archived" })),
        neighbors: None,
    };
    record_changes(tx, op_id, context_id, "chapter_archive", &[change], now)
}

fn recorded(tx: &Transaction<'_>, op_id: OpId, items: &ImportedItems) -> Result<bool, AppError> {
    let root: Option<(Uuid, bool)> = tx
        .query_row(
            "SELECT root_object_id, op_kind = 'archive' FROM archive_ops WHERE op_id = ?1",
            [op_id.to_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
        )
        .optional()?;
    let Some((root, is_archive)) = root else {
        return Ok(false);
    };
    let ours = items.volume_ids.iter().any(|id| id.0 == root)
        || items.chapter_ids.iter().any(|id| id.0 == root)
        || items.draft_ids.contains(&root);
    if is_archive && ours {
        Ok(true)
    } else {
        Err(changed("op_id already used"))
    }
}

fn is_active(tx: &Transaction<'_>, id: Uuid) -> Result<bool, AppError> {
    Ok(tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM objects WHERE object_id = ?1 AND lifecycle = 'active')",
        [id.as_bytes()],
        |row| row.get(0),
    )?)
}

fn require_untouched(tx: &Transaction<'_>, items: &ImportedItems) -> Result<(), AppError> {
    // Chữ đã sửa thì đầu làm việc rời mốc nhập, kể cả khi mốc nhập vẫn còn.
    let mut edited = tx.prepare(
        "SELECT NOT EXISTS (
             SELECT 1 FROM doc_revisions r JOIN doc_heads h ON h.doc_id = r.doc_id
             WHERE r.revision_id = ?1 AND h.working_revision_id = r.revision_id)",
    )?;
    for revision in &items.initial_revision_ids {
        if edited.query_row([revision.as_bytes()], |row| row.get::<_, bool>(0))? {
            return Err(changed("Imported text was edited"));
        }
    }
    let mut used = tx.prepare("SELECT EXISTS (SELECT 1 FROM chapter_docs WHERE doc_id = ?1)")?;
    for draft in &items.draft_ids {
        if used.query_row([draft.as_bytes()], |row| row.get::<_, bool>(0))? {
            return Err(changed("Imported draft became a chapter"));
        }
    }
    let ours: HashSet<Uuid> = items
        .chapter_ids
        .iter()
        .map(|id| id.0)
        .chain(items.draft_ids.iter().copied())
        .collect();
    let mut inside = tx.prepare(
        "SELECT object_id FROM (
             SELECT chapter_id AS object_id FROM chapter_placements WHERE volume_id = ?1
             UNION SELECT doc_id FROM doc_placements WHERE volume_id = ?1)
         JOIN objects USING (object_id) WHERE lifecycle = 'active'",
    )?;
    for volume in &items.volume_ids {
        let mut rows = inside.query([volume.to_bytes()])?;
        while let Some(row) = rows.next()? {
            if !ours.contains(&Uuid::from_bytes(row.get(0)?)) {
                return Err(changed("Imported volume has other items"));
            }
        }
    }
    Ok(())
}

fn changed(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}
