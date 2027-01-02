//! N2 · Phân luồng theo sổ đối tượng. Chỉ lượt đặt ngoài Quyển cần lịch sử vị trí.
use super::{
    DraftMoveHook, JoinedTranslation, LifecycleReq, NarrativeChangeHook, VolumeLifecycleHook,
    archive_chapter,
    draft_companions::companions,
    draft_order::{Shelf, place},
    draft_placement::read_placement,
    invalidate_volume_undo_placement, restore_chapter, restore_volume,
    storage::require_scope_in_use,
    structure::{Change, record_changes},
    translation_places::chapter_of_doc,
    undo_restore_chapter, undo_restore_volume,
    update::invalid_field,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive_with_undo, restore},
            object_registry::{Object, read_object},
            storage::{DbFile, Vault},
        },
        n3_editor::Editor,
    },
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;
use uuid::Uuid;

/// Lưu trữ riêng hoặc hoàn tác lượt khôi phục đã chỉ ra.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchiveReq {
    pub op_id: OpId,
    pub object_id: Uuid,
    pub undo_of_op_id: Option<OpId>,
    /// Ẩn luôn các lượt mệnh đề vừa mất chỗ (P-E42). Bỏ trống thì theo thiết lập của Truyện.
    /// Adapter chuyển cho điểm nối của Mệnh đề, N2 không đọc.
    #[ts(optional)]
    pub hide_turns: Option<bool>,
}
/// Lượt Lưu trữ đã ghi bền.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchiveRes {}
/// Chỉ cho phép bỏ liên kết khi Quyển cũ đang ở Lưu trữ.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultRestoreReq {
    pub op_id: OpId,
    pub object_id: Uuid,
    pub outside_volume: bool,
}
/// Lượt khôi phục đã ghi bền.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultRestoreRes {}

fn conflict() -> AppError {
    AppError::new("conflict.state")
}
fn target(v: &Vault, id: Uuid, op: OpId, kind: &str) -> Result<Object, AppError> {
    v.read(DbFile::Workspace, |db| {
        let mismatch: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM archive_ops
             WHERE op_id=?1 AND (root_object_id<>?2 OR op_kind<>?3))",
            params![op.to_bytes(), id.as_bytes(), kind],
            |r| r.get(0),
        )?;
        if mismatch {
            return Err(conflict());
        }
        existing(db, id)
    })
}
/// Đối tượng còn trong kho, kể cả đang ở Lưu trữ. ID lạ hoặc đã xóa vĩnh viễn trả `notfound.object`.
pub(super) fn existing(db: &Connection, id: Uuid) -> Result<Object, AppError> {
    read_object(db, id)?
        .filter(|o| o.lifecycle != "purged_stub" && o.presence == "present")
        .ok_or_else(|| AppError::new("notfound.object"))
}

fn scope(o: &Object) -> Result<Uuid, AppError> {
    o.owner_scope_id.ok_or_else(conflict)
}
fn operation(op_id: OpId, root_object_id: Uuid, now: UtcMs) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id,
        root_object_id,
        reason: None,
        now,
    }
}

fn request<T>(o: &Object, op_id: OpId, id: T) -> Result<LifecycleReq<T>, AppError> {
    Ok(LifecycleReq {
        op_id,
        story_id: StoryId(scope(o)?),
        context_id: None,
        id,
    })
}
/// Lưu trữ Truyện, Chương hoặc bản thảo độc lập. Từ chối sai loại, sai lượt và khung giữ quyền sửa.
/// Cất Truyện chỉ đổi trạng thái của chính Truyện, để khôi phục trả đúng trạng thái từng mục lúc cất (P-G31).
/// Quyển chỉ nhận khi hoàn tác lượt khôi phục; Lưu trữ Quyển vẫn đi qua `lib_volume_delete`.
/// `hooks` là cùng danh sách điểm nối Quyển với `lib_volume_delete`, `narrative` nghe mạch kể đổi.
/// Lỗi của điểm nối quay lui cả lượt và trả nguyên. Không hỏi mô-đun bài nào đi cùng bản thảo.
pub fn vault_archive(
    v: &Vault,
    editor: &Editor,
    req: VaultArchiveReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn NarrativeChangeHook],
) -> Result<VaultArchiveRes, AppError> {
    vault_archive_with_hooks(v, editor, req, now, hooks, narrative, &[])
}

/// Như [`vault_archive`], kèm `drafts` là danh sách điểm nối của `lib_drafts_move`: các bài đi theo bản thảo
/// vào Lưu trữ cùng lượt và được lấy lại cùng lượt (P-G90). Bài đi theo đang mở để viết thì từ chối cả lượt.
pub fn vault_archive_with_hooks(
    v: &Vault,
    editor: &Editor,
    req: VaultArchiveReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn NarrativeChangeHook],
    drafts: &[&dyn DraftMoveHook],
) -> Result<VaultArchiveRes, AppError> {
    let id = req.object_id;
    let o = target(v, id, req.op_id, "archive")?;
    match o.kind.as_str() {
        "chapter" => {
            let r = request(&o, req.op_id, ChapterId(id))?;
            if let Some(undo) = req.undo_of_op_id {
                undo_restore_chapter(v, r, undo, now, narrative)?
            } else {
                archive_chapter(v, r, now, narrative)?
            }
        }
        "volume" => {
            let undo = req
                .undo_of_op_id
                .ok_or_else(|| invalid_field("object_id"))?;
            let r = request(&o, req.op_id, VolumeId(id))?;
            undo_restore_volume(v, r, undo, now, hooks, narrative)?
        }
        "story" => editor.with_drafts_move(|tx, editing| {
            let op = operation(req.op_id, id, now);
            if recorded(tx, req.op_id)? {
                return archive_with_undo(tx, &op, &[], req.undo_of_op_id);
            }
            if let Some(undo) = req.undo_of_op_id {
                require_latest_restore(tx, id, undo)?;
            }
            if let Some(doc) = editing
                && read_object(tx, doc.0)?.is_some_and(|held| held.owner_scope_id == Some(id))
            {
                return Err(AppError::new("conflict.edit_rights")
                    .with_detail(json!({ "doc_id": doc }).to_string()));
            }
            archive_with_undo(tx, &op, &[], req.undo_of_op_id)
        })?,
        "doc" => editor.with_drafts_move(|tx, editing| {
            let op = operation(req.op_id, id, now);
            if recorded(tx, req.op_id)? {
                let children = recorded_children(tx, req.op_id)?;
                return archive_with_undo(tx, &op, &children, req.undo_of_op_id);
            }
            if let Some(undo) = req.undo_of_op_id {
                leave_chapters(tx, scope(&o)?, undo)?;
                require_unchanged_restore(tx, DocId(id), undo)?;
            }
            require_scope_in_use(tx, scope(&o)?)?;
            let ctx = draft_context(tx, id)?;
            let children = companions(tx, ctx, DocId(id), drafts)?;
            if let Some(doc) = editing.filter(|doc| doc.0 == id || children.contains(doc)) {
                return Err(AppError::new("conflict.edit_rights")
                    .with_detail(json!({ "doc_id": doc }).to_string()));
            }
            if let Some(undo) = req.undo_of_op_id {
                undo_position(tx, ctx, DocId(id), undo)?;
                for child in &children {
                    undo_position(tx, ctx, *child, undo)?;
                }
            }
            let children: Vec<_> = children.iter().map(|doc| doc.0).collect();
            archive_with_undo(tx, &op, &children, req.undo_of_op_id)
        })?,
        _ => return Err(invalid_field("object_id")),
    }
    Ok(VaultArchiveRes {})
}
/// Khôi phục gốc. Trả conflict.state nếu mục đi theo Quyển hoặc chưa cho đặt ngoài, `notfound.archived` kèm ID
/// Truyện khi khôi phục riêng một mục lúc cả Truyện còn ở Lưu trữ.
/// `hooks` là cùng danh sách điểm nối Quyển với `lib_volume_delete`, để mục đã lên Truyện về lại Quyển.
/// Báo `narrative` khi có Chương trở lại mạch kể. Lỗi của điểm nối quay lui cả lượt.
pub fn vault_restore(
    v: &Vault,
    req: VaultRestoreReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn NarrativeChangeHook],
) -> Result<VaultRestoreRes, AppError> {
    vault_restore_with_hooks(v, req, now, hooks, narrative, &[])
}

/// Như [`vault_restore`], kèm `drafts` là danh sách điểm nối của `lib_drafts_move`, để bài đi theo một bài nay
/// đã thành Chương thì vào Chương đó (P-G90). Chương đó đang ở Lưu trữ thì trả `notfound.archived`.
pub fn vault_restore_with_hooks(
    v: &Vault,
    req: VaultRestoreReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn NarrativeChangeHook],
    drafts: &[&dyn DraftMoveHook],
) -> Result<VaultRestoreRes, AppError> {
    let id = req.object_id;
    let o = target(v, id, req.op_id, "restore")?;
    match o.kind.as_str() {
        "chapter" => restore_chapter(
            v,
            request(&o, req.op_id, ChapterId(id))?,
            req.outside_volume,
            now,
            narrative,
        )?,
        "volume" => restore_volume(
            v,
            request(&o, req.op_id, VolumeId(id))?,
            now,
            hooks,
            narrative,
        )?,
        "story" => v.write(DbFile::Workspace, |tx| {
            recorded(tx, req.op_id)?;
            restore(tx, &operation(req.op_id, id, now), |_, _| Ok(()))
        })?,
        "doc" => v.write(DbFile::Workspace, |tx| {
            let op = operation(req.op_id, id, now);
            if recorded(tx, req.op_id)? {
                // Chỉ lượt thật sự đặt ngoài Quyển có biên nhận move chứng minh cờ đã bật.
                if !req.outside_volume && tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM structure_ops JOIN structure_op_items USING(op_id)
                       WHERE op_id=?1 AND op_kind='move' AND json_extract(after,'$.chapter_id') IS NULL)",
                    [req.op_id.to_bytes()],
                    |r| r.get::<_, bool>(0),
                )? {
                    return Err(conflict());
                }
                return restore(tx, &op, |_, _| Ok(()));
            }
            require_scope_in_use(tx, scope(&o)?)?;
            let ctx = draft_context(tx, id)?;
            let mut docs = Vec::new();
            let mut changes = Vec::new();
            restore(tx, &op, |tx, items| {
                for item in items.iter().filter(|item| item.kind == "doc") {
                    docs.push(DocId(item.object_id));
                    changes.extend(restore_position(tx, ctx, item.object_id, req.outside_volume)?);
                }
                Ok(())
            })?;
            for doc in docs {
                for hook in drafts {
                    for joined in hook.restored(tx, req.op_id, ctx, doc, now)? {
                        record_joined(tx, ctx, joined, &mut changes)?;
                    }
                }
            }
            if changes.is_empty() {
                return Ok(());
            }
            record_changes(tx, req.op_id, ctx, "move", &changes, now)
        })?,
        _ => return Err(invalid_field("object_id")),
    }
    Ok(VaultRestoreRes {})
}
// N1 đối chiếu loại lượt, gốc và đích hoàn tác trước khi xác nhận gửi lại.
fn recorded(tx: &Transaction<'_>, op: OpId) -> Result<bool, AppError> {
    let (receipt, structure): (bool, bool) = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM archive_ops WHERE op_id=?1),
                EXISTS(SELECT 1 FROM structure_ops WHERE operation_id=?1 OR op_id=?1)",
        [op.to_bytes()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if structure && !receipt {
        return Err(conflict());
    }
    Ok(receipt)
}
/// Ngữ cảnh của bản thảo độc lập. Doc của Chương hay nội dung ý tưởng trả `input.invalid`.
pub(super) fn draft_context(db: &Connection, id: Uuid) -> Result<ContextId, AppError> {
    db.query_row(
        "SELECT h.context_id FROM docs d JOIN doc_heads h USING(doc_id)
         JOIN contexts c USING(context_id) JOIN objects o ON o.object_id=d.doc_id AND o.owner_scope_id=c.scope_id
         WHERE d.doc_id=?1 AND d.doc_kind='prose' AND c.context_kind IN ('library','main')
           AND NOT EXISTS(SELECT 1 FROM chapter_docs WHERE doc_id=d.doc_id)",
        [id.as_bytes()], |r|r.get(0).map(ContextId::from_bytes),
    ).optional()?.ok_or_else(||invalid_field("object_id"))
}
// Trả thay đổi khi phải đặt bản thảo ngoài Quyển, để bên gọi ghi một lượt cấu trúc cho mọi bài.
fn restore_position(
    tx: &Transaction<'_>,
    ctx: ContextId,
    doc: Uuid,
    outside_volume: bool,
) -> Result<Option<Change>, AppError> {
    let Some((Some(volume), key)) = read_placement(tx, ctx, DocId(doc))? else {
        return Ok(None);
    };
    let archived: bool = tx.query_row(
        "SELECT lifecycle='archived' FROM objects WHERE object_id=?1",
        [volume.to_bytes()],
        |r| r.get(0),
    )?;
    if !archived {
        return Ok(None);
    }
    if !outside_volume {
        return Err(conflict());
    }
    tx.execute(
        "UPDATE doc_placements SET volume_id=NULL WHERE context_id=?1 AND doc_id=?2",
        params![ctx.to_bytes(), doc.as_bytes()],
    )?;
    invalidate_volume_undo_placement(tx, ctx, doc)?;
    Ok(Some(Change {
        object_id: doc,
        kind: "doc",
        before: Some(json!({"context_id":ctx,"volume_id":volume,"sort_key":key})),
        after: Some(json!({"context_id":ctx,"volume_id":null,"sort_key":key})),
        neighbors: None,
    }))
}

/// Ghi bài vừa vào Chương ngay khi lấy lại. Bài vừa được đặt ngoài Quyển thì giữ chỗ cũ đã ghi.
fn record_joined(
    tx: &Transaction<'_>,
    ctx: ContextId,
    joined: JoinedTranslation,
    changes: &mut Vec<Change>,
) -> Result<(), AppError> {
    let id = joined.doc_id.0;
    let chapter = chapter_of_doc(tx, ctx, joined.doc_id)?.map(|(chapter, _)| chapter);
    let after = Some(json!({"context_id":ctx,"chapter_id":chapter}));
    match changes.iter_mut().find(|change| change.object_id == id) {
        Some(change) => change.after = after,
        None => changes.push(Change {
            object_id: id,
            kind: "doc",
            before: Some(json!({
                "context_id":ctx,"volume_id":joined.volume_id,"sort_key":joined.sort_key
            })),
            after,
            neighbors: None,
        }),
    }
    Ok(())
}

/// Hoàn tác phần vào Chương của một lượt lấy lại: trả bài về chỗ bản thảo cũ trước khi cất. Bài đã sang Chương
/// khác thì từ chối.
fn leave_chapters(tx: &Transaction<'_>, story: Uuid, undo: OpId) -> Result<(), AppError> {
    let mut stmt = tx.prepare(
        "SELECT i.object_id,s.context_id,json_extract(i.after,'$.chapter_id'),i.before
         FROM structure_ops s JOIN structure_op_items i USING(op_id)
         WHERE s.op_id=?1 AND s.op_kind='move' AND json_extract(i.after,'$.chapter_id') IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([undo.to_bytes()], |r| {
            Ok((
                DocId::from_bytes(r.get(0)?),
                ContextId::from_bytes(r.get(1)?),
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (doc, context, chapter, before) in rows {
        let is_there = matches!(chapter_of_doc(tx, context, doc)?,
            Some((current, true)) if current.0.to_string() == chapter);
        if !is_there {
            return Err(conflict());
        }
        let before: OldPlace = serde_json::from_str(&before)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
        tx.execute(
            "DELETE FROM chapter_docs WHERE context_id=?1 AND doc_id=?2",
            params![context.to_bytes(), doc.to_bytes()],
        )?;
        let shelf = Shelf {
            context,
            story: StoryId(story),
            volume: before.volume_id,
        };
        if let Some(key) = before.sort_key {
            place(tx, shelf, doc, &key)?;
        }
    }
    Ok(())
}

#[derive(Deserialize)]
struct OldPlace {
    volume_id: Option<VolumeId>,
    sort_key: Option<String>,
}

/// Các bài đã vào Lưu trữ cùng gốc ở một lượt đã ghi, để nhận lại lượt gửi hai lần.
fn recorded_children(tx: &Transaction<'_>, op: OpId) -> Result<Vec<Uuid>, AppError> {
    Ok(tx
        .prepare("SELECT object_id FROM archive_op_items WHERE op_id=?1 AND item_role='child'")?
        .query_map([op.to_bytes()], |r| r.get(0).map(Uuid::from_bytes))?
        .collect::<Result<_, _>>()?)
}

// Lượt chỉ định phải là lượt cuối đã chạm tới gốc. Một lượt Lưu trữ hay khôi phục sau đó,
// kể cả khi gốc chỉ đi cùng, làm lượt này cũ.
pub(super) fn require_latest_restore(
    tx: &Transaction<'_>,
    object: Uuid,
    undo: OpId,
) -> Result<(), AppError> {
    let latest: bool = tx.query_row(
        "SELECT EXISTS(
          SELECT 1 FROM archive_ops a
          WHERE a.op_id=?1 AND a.root_object_id=?2 AND a.op_kind='restore'
            AND a.done_utc_ms IS NOT NULL
            AND NOT EXISTS(SELECT 1 FROM archive_op_items i JOIN archive_ops b USING(op_id)
                           WHERE i.object_id=?2 AND b.rowid>a.rowid))",
        params![undo.to_bytes(), object.as_bytes()],
        |r| r.get(0),
    )?;
    if !latest {
        return Err(conflict());
    }
    Ok(())
}

// Kiểm trước khi phân loại bản thảo: Doc vừa chuyển thành Chương đã đổi vị trí.
// Lượt dời nhiều bản có mục đầu là bản thảo; lượt xóa Quyển cũng ghi group_move nhưng không phải dời.
// Lượt đặt ngoài Quyển cũng ghi move nhưng thuộc chính lượt khôi phục.
// Với lượt dời độc lập, ưu tiên thứ tự sự kiện. Khi đã dọn sự kiện,
// hai mốc thời gian bằng nhau không đủ để cho phép hoàn tác.
fn require_unchanged_restore(tx: &Transaction<'_>, doc: DocId, undo: OpId) -> Result<(), AppError> {
    require_latest_restore(tx, doc.0, undo)?;
    let valid: bool = tx.query_row(
        "SELECT EXISTS(
          SELECT 1 FROM archive_ops a
          WHERE a.op_id=?1
            AND NOT EXISTS(SELECT 1 FROM chapter_docs WHERE doc_id=?2)
            AND NOT EXISTS(
              SELECT 1 FROM structure_op_items i JOIN structure_ops s USING(op_id)
              LEFT JOIN core_events restored ON restored.object_id=?2
                AND restored.event_kind='object.restored' AND json_extract(restored.payload,'$.op_id')=?3
              LEFT JOIN core_events moved ON moved.object_id=?2 AND moved.event_kind='structure.moved'
                AND replace(json_extract(moved.payload,'$.op_id'),'-','')=lower(hex(s.op_id))
              WHERE i.object_id=?2 AND i.object_kind='doc'
                AND (s.op_kind='move' OR (s.op_kind='group_move' AND EXISTS(
                  SELECT 1 FROM structure_op_items first
                  WHERE first.op_id=s.op_id AND first.item_no=0 AND first.object_kind='doc')))
                AND NOT EXISTS(SELECT 1 FROM archive_ops r WHERE r.op_id=s.op_id AND r.op_kind='restore')
                AND coalesce(moved.seq>restored.seq,s.recorded_utc_ms>=a.done_utc_ms)
            ))",
        params![undo.to_bytes(), doc.to_bytes(), undo.0.to_string()],
        |r| r.get(0),
    )?;
    if !valid {
        return Err(conflict());
    }
    Ok(())
}

fn undo_position(
    tx: &Transaction<'_>,
    ctx: ContextId,
    doc: DocId,
    undo: OpId,
) -> Result<(), AppError> {
    let moved = tx
        .query_row(
            "SELECT json_extract(i.before,'$.volume_id'),json_extract(i.after,'$.sort_key'),
                s.context_id,json_extract(i.after,'$.moved_again') IS TRUE,
                json_extract(i.before,'$.sort_key')
         FROM structure_ops s JOIN structure_op_items i USING(op_id)
         WHERE s.op_id=?1 AND s.op_kind='move' AND i.object_id=?2
           AND json_extract(i.after,'$.chapter_id') IS NULL",
            params![undo.to_bytes(), doc.to_bytes()],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, [u8; 16]>(2)?,
                    r.get::<_, bool>(3)?,
                    r.get::<_, String>(4)?,
                ))
            },
        )
        .optional()?;
    if let Some((volume, key, context, again, old_key)) = moved {
        if again || context != ctx.to_bytes() {
            return Err(conflict());
        }
        let volume = Uuid::parse_str(&volume).map_err(|_| conflict())?;
        // Khóa ngoài Quyển có thể đã được cấp lại (P-A97), nên trả đúng khóa của dãy trong Quyển.
        let changed = tx.execute(
            "UPDATE doc_placements
             SET volume_id=(SELECT volume_id FROM volumes WHERE volume_id=?1),sort_key=?5
             WHERE context_id=?2 AND doc_id=?3 AND volume_id IS NULL AND sort_key=?4",
            params![volume.as_bytes(), context, doc.to_bytes(), key, old_key],
        )?;
        if changed != 1 {
            return Err(conflict());
        }
    }
    Ok(())
}
