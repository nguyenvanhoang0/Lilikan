//! Ca dùng Quyển. Vòng đời và sự kiện Lưu trữ đi qua N1 trong giao dịch N2.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    empty_items::empty_volume,
    storage::{creation_recorded, require_volume, story_context},
    structure::{Change, publish_creation, publish_move, record_changes},
    volume_lifecycle::{
        VolumeLifecycleAction, VolumeLifecycleHook, VolumeLifecycleOperation, move_placements,
    },
    volume_order::volume_key_before,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        archive::{ArchiveOperation, archive, purge_empty_volume},
        object_registry::create_object,
        storage::{DbFile, Vault},
    },
};

/// Quyển còn trong mạch của Truyện. Bìa trống dùng bìa mặc định.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Volume {
    pub volume_id: VolumeId,
    pub title: String,
    pub cover_asset_id: Option<Uuid>,
}

/// Lệnh thêm Quyển trống vào Truyện.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeCreateReq {
    pub op_id: OpId,
    pub story_id: StoryId,
}

/// Định danh Quyển đã tạo, giữ nguyên khi gửi lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeCreateRes {
    pub volume_id: VolumeId,
    pub reused: bool,
}

/// Cách xử lý Chương và bản thảo khi bỏ một Quyển có nội dung.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum VolumeDeleteMode {
    MoveToStory,
    Archive,
}

/// Lệnh xóa Quyển. Cách mặc định đưa Chương và bản thảo lên Truyện.
/// Ngữ cảnh rỗng chọn nhánh chính. Lưu trữ cả Quyển chỉ thực hiện từ nhánh chính.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeDeleteReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub volume_id: VolumeId,
    pub context_id: Option<ContextId>,
    pub mode: Option<VolumeDeleteMode>,
    /// Ẩn luôn các lượt mệnh đề vừa mất chỗ (P-E42). Bỏ trống thì theo thiết lập của Truyện.
    /// Adapter chuyển cho điểm nối của Mệnh đề, N2 không đọc.
    #[ts(optional)]
    pub hide_turns: Option<bool>,
}

/// Quyển đã được xử lý và trạng thái Lưu trữ của lượt này.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeDeleteRes {
    pub volume_id: VolumeId,
    pub archived: bool,
}

/// Mở lại Quyển còn trống, hoặc tạo cuối danh sách, giữ nguyên vị trí Chương.
/// Trả `notfound.*` nếu Truyện không mở được hoặc `conflict.state` khi trùng lượt.
pub fn lib_volume_create(
    vault: &Vault,
    req: LibVolumeCreateReq,
    now: UtcMs,
) -> Result<LibVolumeCreateRes, AppError> {
    lib_volume_create_with_hooks(vault, req, now, &[])
}

/// Như [`lib_volume_create`], nhưng Quyển mà một điểm nối còn giữ mục thì không phải Quyển trống.
pub fn lib_volume_create_with_hooks(
    vault: &Vault,
    req: LibVolumeCreateReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<LibVolumeCreateRes, AppError> {
    let volume_id = VolumeId(req.op_id.0);
    vault.write(DbFile::Workspace, |tx| {
        if creation_recorded(tx, req.op_id, "volume", req.story_id)? {
            return Ok(LibVolumeCreateRes {
                volume_id,
                reused: false,
            });
        }
        let context_id = story_context(tx, req.story_id, None)?;
        if let Some(volume_id) = empty_volume(tx, req.story_id, hooks)? {
            return Ok(LibVolumeCreateRes {
                volume_id,
                reused: true,
            });
        }
        add_volume(tx, req.op_id, (req.story_id, context_id), now)?;
        Ok(LibVolumeCreateRes {
            volume_id,
            reused: false,
        })
    })
}

/// Thêm Quyển trống ở cuối, kèm lịch sử và sự kiện; mã lượt là ID Quyển.
pub(super) fn add_volume(
    tx: &Transaction<'_>,
    op_id: OpId,
    (story_id, context_id): (StoryId, ContextId),
    now: UtcMs,
) -> Result<VolumeId, AppError> {
    let volume_id = VolumeId(op_id.0);
    let sort_key = insert_volume(tx, volume_id, story_id, now)?;
    let change = Change {
        object_id: volume_id.0,
        kind: "volume",
        before: None,
        after: Some(json!({ "sort_key": sort_key })),
        neighbors: None,
    };
    record_changes(tx, op_id, context_id, "volume_add", &[change], now)?;
    publish_creation(tx, op_id, story_id, context_id, "volume", now)?;
    Ok(volume_id)
}

/// Tạo Quyển trống ở cuối danh sách, trả khóa thứ tự để bên gọi ghi lịch sử.
pub(super) fn insert_volume(
    tx: &Transaction<'_>,
    volume_id: VolumeId,
    story_id: StoryId,
    now: UtcMs,
) -> Result<String, AppError> {
    let sort_key = volume_key_before(tx, story_id, None, None)?;
    create_object(tx, volume_id.0, "volume", Some(story_id.0), now)?;
    tx.execute(
        "INSERT INTO volumes (volume_id, story_id, title, sort_key, created_utc_ms)
         VALUES (?1, ?2, '', ?3, ?4)",
        params![volume_id.to_bytes(), story_id.to_bytes(), sort_key, now],
    )?;
    Ok(sort_key)
}

/// Xóa Quyển rỗng qua N1, hoặc đưa Chương và bản thảo lên Truyện mà giữ nguyên khóa thứ tự.
/// Lựa chọn Lưu trữ giữ nguyên vị trí đã lưu. Trả `notfound.*`, `input.invalid`
/// với ID sai hoặc khác Truyện, và `conflict.state` với dữ liệu ngoài miền đã chốt.
pub fn lib_volume_delete(
    vault: &Vault,
    req: LibVolumeDeleteReq,
    now: UtcMs,
) -> Result<LibVolumeDeleteRes, AppError> {
    lib_volume_delete_with_hooks(vault, req, now, &[])
}

/// Xóa hoặc Lưu trữ Quyển cùng các điểm nối do lớp hợp thành truyền vào.
/// Gửi lại cùng `op_id` dùng biên nhận cũ, lỗi của điểm nối hủy cả lượt.
pub fn lib_volume_delete_with_hooks(
    vault: &Vault,
    req: LibVolumeDeleteReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<LibVolumeDeleteRes, AppError> {
    lib_volume_delete_with_narrative_hooks(vault, req, now, hooks, &[])
}

/// Xử lý vị trí trước khi báo mạch kể. Lỗi của một trong hai nhóm hủy cả lượt.
pub fn lib_volume_delete_with_narrative_hooks(
    vault: &Vault,
    req: LibVolumeDeleteReq,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn super::NarrativeChangeHook],
) -> Result<LibVolumeDeleteRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let archived = if let Some(archived) = previous_delete(tx, &req)? {
            archived
        } else {
            delete_volume(tx, &req, EmptyVolume::Purge, now, (hooks, narrative))?
        };
        Ok(LibVolumeDeleteRes {
            volume_id: req.volume_id,
            archived,
        })
    })
}

fn previous_delete(
    tx: &Transaction<'_>,
    req: &LibVolumeDeleteReq,
) -> Result<Option<bool>, AppError> {
    // Quyển rỗng luôn bị xóa. Giữ ý định ban đầu để phân biệt gửi lại
    // với đổi lệnh, kể cả khi cả hai đường đều dẫn tới purge.
    let requested = matches!(req.mode, Some(VolumeDeleteMode::Archive));
    let previous = tx
        .query_row(
            "SELECT a.op_kind, a.root_object_id = ?2 AND o.owner_scope_id = ?3
                AND ((a.op_kind = 'archive' AND s.op_kind = 'volume_archive' AND ?4)
                  OR (a.op_kind = 'purge' AND s.op_kind = 'group_move' AND i.object_kind = 'volume'
                      AND coalesce(json_extract(i.after, '$.archive_requested'), 0) = ?4))
         FROM archive_ops a JOIN objects o ON o.object_id = a.root_object_id
         LEFT JOIN structure_ops s ON s.op_id = a.op_id
         LEFT JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
         WHERE a.op_id = ?1 AND a.done_utc_ms IS NOT NULL",
            params![
                req.op_id.to_bytes(),
                req.volume_id.to_bytes(),
                req.story_id.to_bytes(),
                requested
            ],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<bool>>(1)?)),
        )
        .optional()?;
    if let Some((kind, Some(true))) = &previous {
        return Ok(Some(kind == "archive"));
    }
    if previous.is_some()
        || tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM structure_ops WHERE op_id = ?1 OR operation_id = ?1)",
            [req.op_id.to_bytes()],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Err(AppError::new("conflict.state").with_detail("op_id already used"));
    }
    Ok(None)
}

/// Cách xử lý Quyển không còn gì bên trong khi lượt xóa chọn Lưu trữ.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EmptyVolume {
    /// Xóa hẳn, như lệnh xóa Quyển.
    Purge,
    /// Vào Lưu trữ như Quyển có nội dung, cho lượt hứa không xóa gì.
    Archive,
}

/// Điểm nối vòng đời Quyển và điểm nối mạch kể của một lượt xóa.
pub(super) type DeleteHooks<'a> = (
    &'a [&'a dyn VolumeLifecycleHook],
    &'a [&'a dyn super::NarrativeChangeHook],
);

/// Xóa hoặc Lưu trữ một Quyển trong giao dịch của bên gọi; trả `true` khi Quyển vào Lưu trữ.
pub(super) fn delete_volume(
    tx: &Transaction<'_>,
    req: &LibVolumeDeleteReq,
    empty: EmptyVolume,
    now: UtcMs,
    (hooks, narrative): DeleteHooks<'_>,
) -> Result<bool, AppError> {
    let context_id = story_context(tx, req.story_id, None)?;
    let archive_requested = matches!(req.mode, Some(VolumeDeleteMode::Archive));
    if let Some(requested) = req.context_id {
        let requested = story_context(tx, req.story_id, Some(requested))?;
        if requested != context_id && archive_requested {
            return Err(AppError::new("conflict.state")
                .with_detail("Archiving a volume requires its main context"));
        }
    }
    require_volume(tx, req.story_id, req.volume_id)?;
    let volume_id = req.volume_id.to_bytes();
    let operation = ArchiveOperation {
        op_id: req.op_id,
        root_object_id: req.volume_id.0,
        reason: None,
        now,
    };
    let mut stmt = tx.prepare(
        "SELECT p.context_id, p.chapter_id, p.sort_key, o.lifecycle != 'purged_stub'
         FROM chapter_placements p JOIN objects o ON o.object_id = p.chapter_id
         WHERE p.volume_id = ?1 ORDER BY p.context_id, p.sort_key, p.chapter_id",
    )?;
    let placements = stmt
        .query_map([volume_id], |row| {
            Ok((
                ContextId::from_bytes(row.get(0)?),
                ChapterId::from_bytes(row.get(1)?),
                row.get::<_, String>(2)?,
                row.get::<_, bool>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut doc_stmt = tx.prepare(
        "SELECT p.context_id, p.doc_id, p.sort_key, o.lifecycle != 'purged_stub'
         FROM doc_placements p JOIN objects o ON o.object_id = p.doc_id
         WHERE p.volume_id = ?1 ORDER BY p.context_id, p.sort_key, p.doc_id",
    )?;
    let doc_placements = doc_stmt
        .query_map([volume_id], |row| {
            Ok((
                ContextId::from_bytes(row.get(0)?),
                DocId::from_bytes(row.get(1)?),
                row.get::<_, String>(2)?,
                row.get::<_, bool>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let lifecycle = VolumeLifecycleOperation {
        story_id: req.story_id,
        volume_id: req.volume_id,
        context_id,
        op_id: req.op_id,
        action: if archive_requested {
            VolumeLifecycleAction::Archive
        } else {
            VolumeLifecycleAction::Delete
        },
    };
    let sequence = if archive_requested && !narrative.is_empty() {
        Some(super::narrative::Sequence::capture(
            tx,
            req.story_id,
            context_id,
            req.op_id,
            now,
            narrative,
        )?)
    } else {
        None
    };
    let moved = move_placements(tx, &lifecycle, hooks)?;

    // Cảnh dự kiến hoặc bản thảo chưa xóa vĩnh viễn cũng làm Quyển có nội dung.
    if archive_requested
        && (empty == EmptyVolume::Archive
            || placements.iter().any(|entry| entry.3)
            || doc_placements.iter().any(|entry| entry.3)
            || !moved.is_empty())
    {
        let children = archive_children(tx, req.volume_id)?;
        archive(tx, &operation, &children)?;
        let mut changes = vec![Change {
            object_id: req.volume_id.0,
            kind: "volume",
            before: Some(json!({ "lifecycle": "active" })),
            after: Some(json!({ "lifecycle": "archived" })),
            neighbors: None,
        }];
        changes.extend(moved);
        record_changes(tx, req.op_id, context_id, "volume_archive", &changes, now)?;
        if let Some(sequence) = sequence {
            sequence.finish(tx, false)?;
        }
        return Ok(true);
    }

    let before = tx.query_row(
        "SELECT title, sort_key, cover_asset_id, created_utc_ms FROM volumes WHERE volume_id = ?1",
        [volume_id],
        |row| {
            Ok(json!({
                "story_id": req.story_id,
                "lifecycle": "active",
                "title": row.get::<_, String>(0)?,
                "sort_key": row.get::<_, String>(1)?,
                "cover_asset_id": row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
                "created_utc_ms": row.get::<_, UtcMs>(3)?,
            }))
        },
    )?;
    let volume_change = Change {
        object_id: req.volume_id.0,
        kind: "volume",
        before: Some(before),
        after: Some(json!({ "lifecycle": "purged_stub", "archive_requested": archive_requested })),
        neighbors: None,
    };
    if !placements.is_empty() || !doc_placements.is_empty() || !moved.is_empty() {
        publish_move(tx, req.op_id, req.story_id, None, &volume_change, now)?;
    }
    let mut changes = vec![volume_change];
    changes.extend(placements.iter().map(|(context_id, chapter_id, sort_key, _)| Change {
        object_id: chapter_id.0,
        kind: "chapter",
        before: Some(json!({ "context_id": context_id, "volume_id": req.volume_id, "sort_key": sort_key })),
        after: Some(json!({ "context_id": context_id, "volume_id": null, "sort_key": sort_key })),
        neighbors: None,
    }));
    changes.extend(doc_placements.iter().map(|(context_id, doc_id, sort_key, _)| Change {
        object_id: doc_id.0,
        kind: "doc",
        before: Some(json!({ "context_id": context_id, "volume_id": req.volume_id, "sort_key": sort_key })),
        after: Some(json!({ "context_id": context_id, "volume_id": null, "sort_key": sort_key })),
        neighbors: None,
    }));
    changes.extend(moved);
    if !placements.is_empty() {
        tx.execute(
            "UPDATE chapter_placements SET volume_id = NULL WHERE volume_id = ?1",
            [volume_id],
        )?;
    }
    if !doc_placements.is_empty() {
        tx.execute(
            "UPDATE doc_placements SET volume_id = NULL WHERE volume_id = ?1",
            [volume_id],
        )?;
    }
    // Dùng cùng dạng lượt bỏ nhóm cho Quyển rỗng để lưu ảnh chụp Quyển trước khi N1 xóa.
    record_changes(tx, req.op_id, context_id, "group_move", &changes, now)?;

    purge_empty_volume(
        tx,
        &operation,
        |tx, _| {
            let empty = tx.query_row(
                "SELECT NOT EXISTS (SELECT 1 FROM chapter_placements WHERE volume_id = ?1)
                    AND NOT EXISTS (SELECT 1 FROM doc_placements WHERE volume_id = ?1)",
                [volume_id],
                |row| row.get::<_, bool>(0),
            )?;
            if !empty {
                return Err(AppError::new("conflict.state")
                    .with_detail("Volume still has chapters or drafts"));
            }
            Ok(())
        },
        &[&|tx, _| {
            tx.execute("DELETE FROM volumes WHERE volume_id = ?1", [volume_id])?;
            Ok(())
        }],
    )?;
    Ok(false)
}

/// Chương và bản thảo thuộc Quyển, kể cả mục đã ở Lưu trữ riêng (N1 tự bỏ khi lưu trữ).
/// Mục còn đặt ở chỗ khác trong nhánh khác trả `conflict.state`.
pub(super) fn archive_children(
    conn: &Connection,
    volume_id: VolumeId,
) -> Result<Vec<Uuid>, AppError> {
    let volume_id = volume_id.to_bytes();
    // Vòng đời của N1 áp dụng cho cả đối tượng. Không làm ẩn Chương còn được kể ở nơi khác.
    let shared = conn.query_row(
        "SELECT EXISTS (
            SELECT 1 FROM chapter_placements p
            JOIN objects o ON o.object_id = p.chapter_id
            JOIN chapter_placements other ON other.chapter_id = p.chapter_id
            WHERE p.volume_id = ?1 AND other.volume_id IS NOT ?1 AND o.lifecycle = 'active'
         )",
        [volume_id],
        |row| row.get::<_, bool>(0),
    )?;
    if shared {
        return Err(AppError::new("conflict.state")
            .with_detail("Volume has chapters placed elsewhere in another context"));
    }
    // Không làm ẩn bản thảo đang đặt chỗ khác hoặc đang là Doc của Chương ở nhánh khác.
    let shared_doc = conn.query_row(
        "SELECT EXISTS (
            SELECT 1 FROM doc_placements p
            JOIN objects o ON o.object_id = p.doc_id
            WHERE p.volume_id = ?1 AND o.lifecycle = 'active'
              AND (
                  EXISTS (
                      SELECT 1 FROM doc_placements other
                      WHERE other.doc_id = p.doc_id AND other.volume_id IS NOT ?1
                  )
                  OR EXISTS (
                      SELECT 1 FROM chapter_docs cd
                      WHERE cd.doc_id = p.doc_id AND cd.context_id != p.context_id
                  )
              )
         )",
        [volume_id],
        |row| row.get::<_, bool>(0),
    )?;
    if shared_doc {
        return Err(AppError::new("conflict.state")
            .with_detail("Volume has drafts placed elsewhere in another context"));
    }
    let mut chapter_stmt = conn.prepare(
        "SELECT DISTINCT p.chapter_id FROM chapter_placements p
         JOIN objects o ON o.object_id = p.chapter_id
         WHERE p.volume_id = ?1 AND o.lifecycle != 'purged_stub' ORDER BY p.chapter_id",
    )?;
    let mut children = chapter_stmt
        .query_map([volume_id], |row| row.get(0).map(Uuid::from_bytes))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut doc_stmt = conn.prepare(
        "SELECT DISTINCT p.doc_id FROM doc_placements p
         JOIN objects o ON o.object_id = p.doc_id
         WHERE p.volume_id = ?1 AND o.lifecycle != 'purged_stub' ORDER BY p.doc_id",
    )?;
    children.extend(
        doc_stmt
            .query_map([volume_id], |row| row.get(0).map(Uuid::from_bytes))?
            .collect::<Result<Vec<_>, _>>()?,
    );
    Ok(children)
}

pub(crate) fn read_volumes(conn: &Connection, story_id: StoryId) -> Result<Vec<Volume>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT v.volume_id, v.title, v.cover_asset_id FROM volumes v
         JOIN objects o ON o.object_id = v.volume_id
         WHERE v.story_id = ?1 AND v.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
         ORDER BY v.sort_key, v.volume_id",
    )?;
    Ok(stmt
        .query_map([story_id.to_bytes()], |row| {
            Ok(Volume {
                volume_id: VolumeId::from_bytes(row.get(0)?),
                title: row.get(1)?,
                cover_asset_id: row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
            })
        })?
        .collect::<Result<_, _>>()?)
}
