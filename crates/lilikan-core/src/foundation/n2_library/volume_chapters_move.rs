//! Dời một Quyển trong danh sách và đưa các Chương bên trong đi theo (phiếu P-G80).
//! Hoàn tác là `lib_chapters_move_undo`, vì lượt ghi chung một dạng với lượt dời nhóm.

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use super::{
    Chapter, MoveChapters, MoveVolume, NarrativeChangeHook, Volume,
    chapter::read_chapters,
    chapter_moves::{
        ArchivedStep, Round, VolumePlace, previewed_chapters, previous_move, stamp_of,
        update_field, update_optional, write_round,
    },
    storage::require_volume,
    update::invalid_field,
    volume::read_volumes,
    volume_order::require_new_place,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Đưa Quyển cùng mọi Chương của nó, kể cả Chương đang ở Lưu trữ, tới trước `before_volume_id`,
/// trống thì xuống cuối danh sách. `stamp` là dấu đọc từ `lib_chapter_list` cả Truyện.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeChaptersMoveReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: ContextId,
    pub stamp: String,
    pub volume_id: VolumeId,
    pub before_volume_id: Option<VolumeId>,
}

/// Các Quyển và Chương của Truyện theo thứ tự mới, kèm dấu thứ tự kể mới.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeChaptersMoveRes {
    pub volumes: Vec<Volume>,
    pub chapters: Vec<Chapter>,
    pub stamp: String,
}

/// Dời Quyển và các Chương của nó trong một giao dịch, rồi báo mô-đun một lần nếu thứ tự kể đổi.
/// Chương của Quyển đang ở Lưu trữ đi theo nhóm mà vẫn ở Lưu trữ. Gửi lại cùng `op_id` không ghi thêm, trả thứ tự hiện có.
/// Dấu cũ trả `conflict.stale`. Quyển không có Chương đang dùng trả `input.invalid` ở `volume_id`,
/// Quyển đã ở đúng chỗ trả `input.invalid`, Quyển không còn trả `notfound.*`, mã lượt đã dùng cho
/// việc khác trả `conflict.state`.
pub fn lib_volume_chapters_move(
    vault: &Vault,
    req: LibVolumeChaptersMoveReq,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<LibVolumeChaptersMoveRes, AppError> {
    let fingerprint = request_fingerprint(&req);
    vault.write(DbFile::Workspace, |tx| {
        if previous_move(tx, req.op_id, &fingerprint)?.is_none() {
            move_with_chapters(tx, &req, &fingerprint, now, hooks)?;
        }
        let chapters = read_chapters(tx, req.context_id)?;
        Ok(LibVolumeChaptersMoveRes {
            volumes: read_volumes(tx, req.story_id)?,
            stamp: stamp_of(&chapters),
            chapters,
        })
    })
}

fn move_with_chapters(
    tx: &Transaction<'_>,
    req: &LibVolumeChaptersMoveReq,
    fingerprint: &str,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    let before = previewed_chapters(tx, req.story_id, req.context_id, &req.stamp)?;
    require_volume(tx, req.story_id, req.volume_id)?;
    if let Some(next) = req.before_volume_id {
        require_volume(tx, req.story_id, next)?;
    }
    if !before.iter().any(|c| c.volume_id == Some(req.volume_id)) {
        return Err(invalid_field("volume_id").with_detail("Volume has no active chapters"));
    }
    let volumes = read_volumes(tx, req.story_id)?;
    require_new_place(&volumes, req.volume_id, req.before_volume_id)?;
    let moves = chapter_steps(&volumes, &before, req.volume_id, req.before_volume_id);
    // Không Chương nào trong mạch phải dời thì Chương ở Lưu trữ cũng đang đúng chỗ.
    let archived = match moves.first() {
        Some((_, next)) => archived_steps(tx, req, &before, *next)?,
        None => Vec::new(),
    };
    let request = MoveChapters {
        op_id: req.op_id,
        story_id: req.story_id,
        context_id: req.context_id,
        stamp: req.stamp.clone(),
        volume: MoveVolume::Existing(req.volume_id),
        moves,
    };
    let round = Round {
        req: &request,
        fingerprint,
        before: &before,
        volume_place: VolumePlace::Before(req.before_volume_id),
        archived: &archived,
        now,
    };
    write_round(tx, &round, hooks, &[])?;
    Ok(())
}

/// Các bước đưa Chương của `volume` tới chỗ kể mới, liền nhau theo thứ tự cũ.
/// Đi lên thì đứng ngay trước Chương đầu của Quyển có Chương gần nhất sau chỗ mới, đi xuống thì
/// ngay sau Chương cuối của Quyển có Chương gần nhất trước chỗ mới. Phía đó không có Quyển nào
/// như vậy thì theo phía kia, cả hai phía đều không có thì không Chương nào phải dời.
fn chapter_steps(
    volumes: &[Volume],
    chapters: &[Chapter],
    volume: VolumeId,
    before: Option<VolumeId>,
) -> Vec<(ChapterId, Option<ChapterId>)> {
    let place = |id| volumes.iter().position(|item| item.volume_id == id);
    let target = before.and_then(place).unwrap_or(volumes.len());
    let (earlier, later) = volumes.split_at(target);
    let (group, rest): (Vec<_>, Vec<_>) = chapters
        .iter()
        .partition(|chapter| chapter.volume_id == Some(volume));
    // `rest` không có Chương của nhóm, nên chính Quyển được dời không bao giờ thành mốc.
    let first = later.iter().find_map(|item| {
        rest.iter()
            .position(|chapter| chapter.volume_id == Some(item.volume_id))
    });
    let last = earlier.iter().rev().find_map(|item| {
        rest.iter()
            .rposition(|chapter| chapter.volume_id == Some(item.volume_id))
            .map(|index| index + 1)
    });
    let goes_up = place(volume).is_some_and(|current| target < current);
    let Some(index) = (if goes_up {
        first.or(last)
    } else {
        last.or(first)
    }) else {
        return Vec::new();
    };
    let next = rest.get(index).map(|chapter| chapter.chapter_id);
    group
        .into_iter()
        .map(|chapter| (chapter.chapter_id, next))
        .collect()
}

/// Chương đang ở Lưu trữ của Quyển, mỗi Chương đứng ngay trước Chương trong mạch kế nó ở thứ tự cũ.
/// Sau Chương cuối của nhóm thì đứng trước `next`, Chương ngay sau cả nhóm ở chỗ mới.
fn archived_steps(
    conn: &Connection,
    req: &LibVolumeChaptersMoveReq,
    chapters: &[Chapter],
    next: Option<ChapterId>,
) -> Result<Vec<ArchivedStep>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT p.chapter_id, p.sort_key FROM chapter_placements p
         JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN objects o ON o.object_id = p.chapter_id
         WHERE p.context_id = ?1 AND p.volume_id = ?2 AND c.detached = 0
           AND o.lifecycle = 'archived' AND o.presence = 'present'
         ORDER BY p.sort_key, p.chapter_id",
    )?;
    let rows = stmt.query_map(
        params![req.context_id.to_bytes(), req.volume_id.to_bytes()],
        |row| Ok((ChapterId::from_bytes(row.get(0)?), row.get::<_, String>(1)?)),
    )?;
    let mut steps = Vec::new();
    for row in rows {
        let (chapter_id, sort_key) = row?;
        let later = chapters.iter().find(|chapter| {
            chapter.volume_id == Some(req.volume_id)
                && (&chapter.sort_key, chapter.chapter_id) > (&sort_key, chapter_id)
        });
        steps.push(ArchivedStep {
            chapter_id,
            sort_key,
            before: later.map(|chapter| chapter.chapter_id).or(next),
        });
    }
    Ok(steps)
}

/// Nội dung lượt để phân biệt gửi lại với dùng nhầm mã. Chỉ gồm điều tác giả xin, không gồm các
/// bước dời Chương, vì gửi lại khi thứ tự kể đã đổi vẫn là cùng một lượt.
fn request_fingerprint(req: &LibVolumeChaptersMoveReq) -> String {
    let mut hash = Sha256::new();
    update_field(&mut hash, b"volume_chapters");
    update_field(&mut hash, &req.story_id.to_bytes());
    update_field(&mut hash, &req.context_id.to_bytes());
    update_field(&mut hash, &req.volume_id.to_bytes());
    update_optional(&mut hash, req.before_volume_id.map(|id| id.to_bytes()));
    format!("{:x}", hash.finalize())
}
