//! Thứ tự Quyển trong danh sách của Truyện (phiếu P-A96). Chỉ đổi khóa của Quyển: khóa, số và
//! Quyển của mọi Chương giữ nguyên.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use super::{
    Chapter, Volume,
    storage::{require_volume, sort_key_between, story_context},
    structure::{Change, publish_move, record_changes},
    volume::read_volumes,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Đưa Quyển tới ngay trước `before_volume_id`, trống thì xuống cuối danh sách.
/// Hoàn tác là gọi lại với Quyển từng đứng ngay sau nó.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeMoveReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub volume_id: VolumeId,
    pub before_volume_id: Option<VolumeId>,
}

/// Các Quyển của Truyện theo thứ tự mới.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeMoveRes {
    pub volumes: Vec<Volume>,
}

/// Đổi chỗ một Quyển trong danh sách. Gửi lại cùng `op_id` không ghi thêm, trả thứ tự hiện có.
/// Đích là chính nó hay đúng chỗ đang đứng trả `input.invalid`, Quyển không còn trả `notfound.*`,
/// mã lượt đã dùng cho việc khác trả `conflict.state`.
pub fn lib_volume_move(
    vault: &Vault,
    req: LibVolumeMoveReq,
    now: UtcMs,
) -> Result<LibVolumeMoveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        if !move_recorded(tx, &req)? {
            move_volume(tx, &req, now)?;
        }
        let volumes = read_volumes(tx, req.story_id)?;
        Ok(LibVolumeMoveRes { volumes })
    })
}

fn move_volume(tx: &Transaction<'_>, req: &LibVolumeMoveReq, now: UtcMs) -> Result<(), AppError> {
    let context_id = story_context(tx, req.story_id, None)?;
    require_volume(tx, req.story_id, req.volume_id)?;
    if let Some(before) = req.before_volume_id {
        require_volume(tx, req.story_id, before)?;
    }
    let volumes = read_volumes(tx, req.story_id)?;
    require_new_place(&volumes, req.volume_id, req.before_volume_id)?;
    let (from, to) = place_before(tx, req.story_id, req.volume_id, req.before_volume_id)?;
    let change = Change {
        object_id: req.volume_id.0,
        kind: "volume",
        before: Some(json!({ "sort_key": from })),
        after: Some(json!({ "sort_key": to, "before_volume_id": req.before_volume_id })),
        neighbors: None,
    };
    publish_move(tx, req.op_id, req.story_id, None, &change, now)?;
    record_changes(tx, req.op_id, context_id, "move", &[change], now)
}

/// Lượt dời Chương cũng mang mã `move`, nên phân biệt theo loại hàng.
fn move_recorded(tx: &Transaction<'_>, req: &LibVolumeMoveReq) -> Result<bool, AppError> {
    let previous = tx
        .query_row(
            "SELECT coalesce(op.op_kind = 'move' AND item.object_kind = 'volume'
                    AND item.object_id = ?2
                    AND json_extract(item.after, '$.before_volume_id') IS ?3, 0)
             FROM structure_ops op
             LEFT JOIN structure_op_items item ON item.op_id = op.op_id AND item.item_no = 0
             WHERE op.op_id = ?1 OR op.operation_id = ?1",
            params![
                req.op_id.to_bytes(),
                req.volume_id.to_bytes(),
                req.before_volume_id.map(|id| id.0.to_string())
            ],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    match previous {
        Some(false) => Err(AppError::new("conflict.state").with_detail("op_id already used")),
        found => Ok(found.is_some()),
    }
}

/// Trả `input.invalid` khi Quyển đã đứng ngay trước `before`, hoặc `before` là chính nó.
pub(super) fn require_new_place(
    volumes: &[Volume],
    volume: VolumeId,
    before: Option<VolumeId>,
) -> Result<(), AppError> {
    if before == Some(volume) || next_volume(volumes, volume) == before {
        return Err(AppError::new("input.invalid").with_detail("Volume is already in that place"));
    }
    Ok(())
}

fn next_volume(volumes: &[Volume], volume: VolumeId) -> Option<VolumeId> {
    volumes
        .iter()
        .skip_while(|item| item.volume_id != volume)
        .nth(1)
        .map(|item| item.volume_id)
}

/// Khóa ngay trước `next`, hoặc cuối danh sách khi rỗng. Tính cả khóa của Quyển đang Lưu trữ, để
/// không trùng và lần khôi phục vẫn về đúng chỗ tương đối.
pub(super) fn volume_key_before(
    conn: &Connection,
    story: StoryId,
    excluded: Option<VolumeId>,
    next: Option<&str>,
) -> Result<String, AppError> {
    let previous: Option<String> = conn.query_row(
        "SELECT MAX(sort_key) FROM volumes
         WHERE story_id = ?1 AND volume_id IS NOT ?2 AND (?3 IS NULL OR sort_key < ?3)",
        params![story.to_bytes(), excluded.map(|id| id.to_bytes()), next],
        |row| row.get(0),
    )?;
    sort_key_between(previous.as_deref(), next)
}

/// Khóa `key`, hoặc khóa ngay trước nó khi Quyển khác đang giữ (kể cả Quyển ở Lưu trữ).
pub(super) fn free_volume_key(
    conn: &Connection,
    story: StoryId,
    volume: VolumeId,
    key: &str,
) -> Result<String, AppError> {
    let occupied = conn
        .prepare("SELECT 1 FROM volumes WHERE story_id = ?1 AND sort_key = ?2 AND volume_id <> ?3")?
        .exists(params![story.to_bytes(), key, volume.to_bytes()])?;
    if occupied {
        volume_key_before(conn, story, Some(volume), Some(key))
    } else {
        Ok(key.to_owned())
    }
}

fn volume_key(conn: &Connection, volume: VolumeId) -> Result<String, AppError> {
    Ok(conn.query_row(
        "SELECT sort_key FROM volumes WHERE volume_id = ?1",
        [volume.to_bytes()],
        |row| row.get(0),
    )?)
}

fn set_volume_key(tx: &Transaction<'_>, volume: VolumeId, key: &str) -> Result<(), AppError> {
    tx.execute(
        "UPDATE volumes SET sort_key = ?2 WHERE volume_id = ?1",
        params![volume.to_bytes(), key],
    )?;
    Ok(())
}

/// Đặt Quyển trước `next`. Trả khóa cũ và khóa mới.
pub(super) fn place_before(
    tx: &Transaction<'_>,
    story: StoryId,
    volume: VolumeId,
    next: Option<VolumeId>,
) -> Result<(String, String), AppError> {
    let from = volume_key(tx, volume)?;
    let next = next.map(|id| volume_key(tx, id)).transpose()?;
    let to = volume_key_before(tx, story, Some(volume), next.as_deref())?;
    set_volume_key(tx, volume, &to)?;
    Ok((from, to))
}

/// Đặt Quyển vừa nhận nhóm Chương ngay trước Quyển đầu tiên có Chương đầu kể sau Chương đầu của
/// nhóm, không có thì cuối danh sách. `chapters` là mạch kể sau khi đã dời xong cả nhóm. Quyển
/// trống không làm mốc. Trả khóa trước và sau; đã đúng chỗ thì giữ khóa.
pub(super) fn place_gathered_volume(
    tx: &Transaction<'_>,
    story: StoryId,
    volume: VolumeId,
    chapters: &[Chapter],
) -> Result<(String, String), AppError> {
    let mut first = HashMap::new();
    for (index, chapter) in chapters.iter().enumerate() {
        if let Some(id) = chapter.volume_id {
            first.entry(id).or_insert(index);
        }
    }
    let volumes = read_volumes(tx, story)?;
    let own = first.get(&volume);
    let next = volumes
        .iter()
        .map(|item| item.volume_id)
        .find(|id| *id != volume && first.get(id) > own);
    if next_volume(&volumes, volume) == next {
        let key = volume_key(tx, volume)?;
        return Ok((key.clone(), key));
    }
    place_before(tx, story, volume, next)
}

/// Trả Quyển về khóa trước lượt gom, chỉ khi nó còn ở đúng khóa lượt gom đã đặt. Khóa cũ đã có
/// Quyển khác thì đặt ngay trước, như Chương. Trả khóa mới nếu có ghi.
pub(super) fn return_gathered_volume(
    tx: &Transaction<'_>,
    story: StoryId,
    volume: VolumeId,
    (from, placed): (&str, &str),
) -> Result<Option<String>, AppError> {
    if volume_key(tx, volume)? != placed {
        return Ok(None);
    }
    let key = free_volume_key(tx, story, volume, from)?;
    set_volume_key(tx, volume, &key)?;
    Ok(Some(key))
}
