//! Vòng đời Lưu trữ của N1. Nghiệp vụ từng loại vẫn do phần sở hữu kiểm tra.

use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::core_events::{NewCoreEvent, append_core_event};
use super::object_registry::{Object, read_object, uuid_at};
use crate::common::{UtcMs, error::AppError, id::OpId};

/// Dữ liệu chung của một lượt Lưu trữ. Gửi lại cùng `op_id` để giữ nguyên kết quả.
pub struct ArchiveOperation<'a> {
    pub op_id: OpId,
    pub root_object_id: Uuid,
    pub reason: Option<&'a str>,
    pub now: UtcMs,
}

/// Bộ dọn của phần sở hữu, gọi với các mục xóa trong cùng giao dịch kho.
pub type PurgeCleanup<'a> = dyn Fn(&Transaction<'_>, &[Object]) -> Result<(), AppError> + 'a;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Archive,
    Restore,
    Purge,
}

impl Action {
    fn code(self) -> &'static str {
        match self {
            Self::Archive => "archive",
            Self::Restore => "restore",
            Self::Purge => "purge",
        }
    }

    fn event_kind(self) -> &'static str {
        match self {
            Self::Archive => "object.archived",
            Self::Restore => "object.restored",
            Self::Purge => "object.purged",
        }
    }

    fn lifecycle(self) -> &'static str {
        match self {
            Self::Archive => "archived",
            Self::Restore => "active",
            Self::Purge => "purged_stub",
        }
    }
}

/// Lưu trữ gốc và các mục đi cùng do phần sở hữu chọn trong cùng giao dịch ghi kho.
/// Bỏ qua mục đi cùng đã lưu trữ riêng, các mục còn lại phải hiện diện và cùng phạm vi.
/// Sai trạng thái hoặc phạm vi trả `conflict.state`, gốc đã lưu trữ trả `notfound.archived`,
/// ID không còn trả `notfound.object`.
pub fn archive(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    child_ids: &[Uuid],
) -> Result<(), AppError> {
    archive_with_undo(tx, request, child_ids, None)
}

/// Ghi đích hoàn tác ngay trên biên nhận. N2 kiểm tra vị trí trước khi gọi.
/// Gửi lại khác đích trả `conflict.state`, kể cả đổi sang Lưu trữ thường.
pub(in crate::foundation) fn archive_with_undo(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    child_ids: &[Uuid],
    undo: Option<OpId>,
) -> Result<(), AppError> {
    let mut ids = BTreeSet::from([request.root_object_id]);
    for child_id in child_ids {
        if !ids.insert(*child_id) {
            return Err(conflict("Duplicate object in archive operation"));
        }
    }
    if already_done(tx, Action::Archive, request)? {
        let same: bool = tx.query_row(
            "SELECT undo_of_op_id IS ?2 FROM archive_ops WHERE op_id=?1",
            params![request.op_id.to_bytes(), undo.map(|id| id.to_bytes())],
            |r| r.get(0),
        )?;
        if !same {
            return Err(conflict("Archive undo target changed"));
        }
        let recorded = operation_items(tx, request.op_id)?;
        // Yêu cầu thử lại có thể còn các mục đã được bỏ qua. Lượt đã ghi
        // luôn giữ nguyên tập mục thực sự lưu trữ.
        return if recorded.iter().all(|id| ids.contains(id)) {
            Ok(())
        } else {
            Err(conflict("Archive items differ for the same op_id"))
        };
    }

    let root = require_object(tx, request.root_object_id)?;
    if root.lifecycle == "archived" {
        return Err(AppError::new("notfound.archived"));
    }
    let root_scope_id = root.owner_scope_id;
    let mut items = vec![root];
    for id in child_ids {
        let child = require_object(tx, *id)?;
        if root_scope_id.is_none() || child.owner_scope_id != root_scope_id {
            return Err(conflict("Archive items must share the root scope"));
        }
        if child.lifecycle != "archived" {
            items.push(child);
        }
    }
    for item in &items {
        if item.presence != "present" {
            return Err(conflict("Archive item is not present"));
        }
    }
    record_operation(tx, Action::Archive, request, undo, &items)
}

/// Khôi phục cả lượt của gốc, sau khi bên gọi kiểm phạm vi, quyền và khóa nghiệp vụ
/// trong cùng giao dịch. Trả `conflict.state` nếu nhóm không còn ở lượt đó,
/// `notfound.object` nếu gốc không còn, hoặc lỗi từ ca kiểm của bên sở hữu.
pub fn restore(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    validate: impl FnOnce(&Transaction<'_>, &[Object]) -> Result<(), AppError>,
) -> Result<(), AppError> {
    if already_done(tx, Action::Restore, request)? {
        return Ok(());
    }
    let (archive_op_id, items) = archived_items(tx, request.root_object_id)?;
    validate(tx, &items)?;
    record_operation(tx, Action::Restore, request, Some(archive_op_id), &items)
}

/// Mở lại đúng ID Quyển đã xóa trực tiếp trong lượt cấu trúc do N2 chỉ định.
/// Gửi lại cùng hai mã lượt giữ nguyên kết quả. Trả `conflict.state` khi lượt
/// xóa hoặc trạng thái không còn khớp, `notfound.object` khi thiếu đối tượng.
pub(in crate::foundation) fn restore_deleted_volume(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    deletion_op_id: OpId,
) -> Result<(), AppError> {
    if already_done(tx, Action::Restore, request)? {
        let matches: bool = tx.query_row(
            "SELECT undo_of_op_id IS ?2 FROM archive_ops WHERE op_id = ?1",
            params![request.op_id.to_bytes(), deletion_op_id.to_bytes()],
            |row| row.get(0),
        )?;
        return if matches {
            Ok(())
        } else {
            Err(conflict("Restore receipt belongs to another deletion"))
        };
    }
    let volume =
        read_object(tx, request.root_object_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
    if volume.kind != "volume" || volume.lifecycle != "purged_stub" || volume.presence != "present"
    {
        return Err(conflict("Expected the stub of a directly deleted volume"));
    }
    let can_restore: bool = tx.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM archive_ops op JOIN archive_op_items item USING (op_id)
             WHERE op.op_id = ?1 AND op.op_kind = 'purge' AND op.done_utc_ms IS NOT NULL
               AND op.root_object_id = ?2 AND item.object_id = ?2
               AND item.item_role = 'root' AND item.prev_lifecycle = 'active'
               AND NOT EXISTS (SELECT 1 FROM archive_ops undo WHERE undo.undo_of_op_id = op.op_id)
         )",
        params![deletion_op_id.to_bytes(), request.root_object_id.as_bytes()],
        |row| row.get(0),
    )?;
    if !can_restore {
        return Err(conflict(
            "Volume deletion is not available for structural undo",
        ));
    }
    record_operation(
        tx,
        Action::Restore,
        request,
        Some(deletion_op_id),
        &[volume],
    )
}

/// Xóa vĩnh viễn cả lượt của gốc đã lưu trữ, giữ ID và loại dưới dạng `purged_stub`.
/// Gốc phải ở Lưu trữ (`conflict.state`) và chưa bị xóa vĩnh viễn (`notfound.object`).
/// Bên gọi cung cấp bộ dọn của mọi phần đã cài, kể cả đang tắt. Trả lỗi bộ dọn cho
/// `Vault::write` để hoàn tác toàn bộ. Sự kiện chỉ công bố kết quả sau khi ghi bền.
pub fn purge(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    cleanups: &[&PurgeCleanup<'_>],
) -> Result<(), AppError> {
    if already_done(tx, Action::Purge, request)? {
        return Ok(());
    }
    let (_, items) = archived_items(tx, request.root_object_id)?;
    record_purge(tx, request, &items, cleanups)
}

/// Xóa ngay Quyển rỗng theo quyết định Chia nhóm §6. N2 kiểm Quyển rỗng qua
/// `validate_empty` trong cùng giao dịch; lỗi bộ kiểm hoặc bộ dọn làm hủy lượt.
/// Đối tượng phải là Quyển đang hoạt động và hiện diện, sai trạng thái trả `conflict.state`.
pub fn purge_empty_volume(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    validate_empty: impl FnOnce(&Transaction<'_>, &Object) -> Result<(), AppError>,
    cleanups: &[&PurgeCleanup<'_>],
) -> Result<(), AppError> {
    if already_done(tx, Action::Purge, request)? {
        return Ok(());
    }
    let volume = require_object(tx, request.root_object_id)?;
    if volume.kind != "volume" || volume.lifecycle != "active" || volume.presence != "present" {
        return Err(conflict("Expected a present, active volume"));
    }
    validate_empty(tx, &volume)?;
    record_purge(tx, request, std::slice::from_ref(&volume), cleanups)
}

fn record_purge(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    items: &[Object],
    cleanups: &[&PurgeCleanup<'_>],
) -> Result<(), AppError> {
    for cleanup in cleanups {
        cleanup(tx, items)?;
    }
    record_operation(tx, Action::Purge, request, None, items)
}

fn require_object(tx: &Transaction<'_>, object_id: Uuid) -> Result<Object, AppError> {
    read_object(tx, object_id)?
        .filter(|object| object.lifecycle != "purged_stub")
        .ok_or_else(|| AppError::new("notfound.object"))
}

fn archived_items(tx: &Transaction<'_>, root_id: Uuid) -> Result<(OpId, Vec<Object>), AppError> {
    let root = require_object(tx, root_id)?;
    let archive_op_id = root
        .archive_op_id
        .map(OpId)
        .ok_or_else(|| conflict("Root is not archived"))?;
    let is_root: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM archive_ops
                        WHERE op_id = ?1 AND root_object_id = ?2 AND op_kind = 'archive')",
        params![archive_op_id.0.as_bytes(), root_id.as_bytes()],
        |row| row.get(0),
    )?;
    if !is_root {
        return Err(conflict("Operation must start at the archived root"));
    }
    let mut ids = operation_items(tx, archive_op_id)?;
    if let Ok(root_index) = ids.binary_search(&root_id) {
        ids.remove(root_index);
    } else {
        return Err(
            AppError::new("db.integrity").with_detail("Archive root is absent from its operation")
        );
    }
    let mut items = vec![root];
    for id in ids {
        let item = require_object(tx, id)?;
        if item.archive_op_id != Some(archive_op_id.0) {
            return Err(conflict(
                "Object no longer belongs to the archive operation",
            ));
        }
        items.push(item);
    }
    Ok((archive_op_id, items))
}

fn operation_items(tx: &Transaction<'_>, op_id: OpId) -> Result<Vec<Uuid>, AppError> {
    let mut stmt =
        tx.prepare("SELECT object_id FROM archive_op_items WHERE op_id = ?1 ORDER BY object_id")?;
    let ids = stmt
        .query_map([op_id.0.as_bytes()], |row| uuid_at(row, 0))?
        .collect::<Result<_, _>>()?;
    Ok(ids)
}

fn already_done(
    tx: &Transaction<'_>,
    action: Action,
    request: &ArchiveOperation<'_>,
) -> Result<bool, AppError> {
    let matches: Option<bool> = tx
        .query_row(
            "SELECT op_kind = ?2 AND root_object_id = ?3 AND reason IS ?4
                    AND done_utc_ms IS NOT NULL
             FROM archive_ops WHERE op_id = ?1",
            params![
                request.op_id.0.as_bytes(),
                action.code(),
                request.root_object_id.as_bytes(),
                request.reason
            ],
            |row| row.get(0),
        )
        .optional()?;
    match matches {
        None => Ok(false),
        Some(true) => Ok(true),
        Some(false) => Err(conflict(
            "op_id already belongs to another archive operation",
        )),
    }
}

fn record_operation(
    tx: &Transaction<'_>,
    action: Action,
    request: &ArchiveOperation<'_>,
    undo_of: Option<OpId>,
    items: &[Object],
) -> Result<(), AppError> {
    let Some(root) = items.first() else {
        return Err(AppError::new("internal.bug").with_detail("Archive operation has no root"));
    };
    let op_id = request.op_id.0.as_bytes();
    tx.execute(
        "INSERT INTO archive_ops
            (op_id, op_kind, root_object_id, undo_of_op_id, reason, requested_utc_ms, done_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![
            op_id,
            action.code(),
            request.root_object_id.as_bytes(),
            undo_of.as_ref().map(|id| id.0.as_bytes()),
            request.reason,
            request.now
        ],
    )?;
    let mut item_insert = tx.prepare(
        "INSERT INTO archive_op_items (op_id, object_id, item_role, prev_lifecycle)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for item in items {
        let role = if item.object_id == request.root_object_id {
            "root"
        } else {
            "child"
        };
        item_insert.execute(params![
            op_id,
            item.object_id.as_bytes(),
            role,
            item.lifecycle
        ])?;
    }
    tx.execute(
        "UPDATE objects SET lifecycle = ?2, archive_op_id = ?3, updated_utc_ms = ?4
         WHERE object_id IN (SELECT object_id FROM archive_op_items WHERE op_id = ?1)",
        params![
            op_id,
            action.lifecycle(),
            (action == Action::Archive).then_some(op_id),
            request.now
        ],
    )?;
    let payload = json!({
        "op_id": request.op_id,
        "items": items.iter().map(|item| item.object_id).collect::<Vec<_>>(),
    });
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: action.event_kind(),
            scope_id: root.owner_scope_id,
            context_id: None,
            object_id: Some(root.object_id),
            object_kind: Some(&root.kind),
            payload: Some(&payload),
        },
        request.now,
    )?;
    Ok(())
}

/// Từ chối vì cả Truyện đang ở Lưu trữ. `detail` nêu ID Truyện để màn mời khôi phục đúng Truyện đó.
pub(in crate::foundation) fn story_archived(story: Uuid) -> AppError {
    AppError::new("notfound.archived").with_detail(json!({ "story_id": story }).to_string())
}

fn conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}
