//! Dời một Quyển trong danh sách và đưa các Chương bên trong đi theo (phiếu P-G80).
//! Hoàn tác là `lib_chapters_move_undo`, vì lượt ghi chung một dạng với lượt dời nhóm.

use std::borrow::Cow;

use rusqlite::{Connection, Transaction};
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
    let told = with_archived(tx, req.context_id, &before)?;
    let seat = group_seat(&volumes, &told, req.volume_id, req.before_volume_id);
    let (moves, archived) = match &seat {
        Some(seat) => (
            chapter_steps(&before, req.volume_id, seat),
            archived_steps(&told, req.volume_id),
        ),
        None => (Vec::new(), Vec::new()),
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
        next_key: seat.and_then(|seat| seat.next_key),
        archived: &archived,
        now,
    };
    write_round(tx, &round, hooks, &[])?;
    Ok(())
}

/// Một Chương theo thứ tự kể, tính cả Chương đang ở Lưu trữ.
struct Told<'a> {
    chapter_id: ChapterId,
    volume_id: Option<VolumeId>,
    sort_key: Cow<'a, str>,
    archived: bool,
}

/// Chỗ đặt nhóm: ngay trước khóa này, rỗng thì về cuối mạch.
struct Seat<'a> {
    next_key: Option<&'a str>,
}

/// Mạch kể `chapters` cùng các Chương đang ở Lưu trữ, mỗi Chương ở chỗ nó sẽ về khi lấy lại.
fn with_archived<'a>(
    conn: &Connection,
    context_id: ContextId,
    chapters: &'a [Chapter],
) -> Result<Vec<Told<'a>>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT p.chapter_id, p.volume_id, p.sort_key FROM chapter_placements p
         JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN objects o ON o.object_id = p.chapter_id
         WHERE p.context_id = ?1 AND c.detached = 0
           AND o.lifecycle = 'archived' AND o.presence = 'present'",
    )?;
    let rows = stmt.query_map([context_id.to_bytes()], |row| {
        Ok(Told {
            chapter_id: ChapterId::from_bytes(row.get(0)?),
            volume_id: row.get::<_, Option<_>>(1)?.map(VolumeId::from_bytes),
            sort_key: Cow::Owned(row.get(2)?),
            archived: true,
        })
    })?;
    let mut told = rows.collect::<Result<Vec<_>, _>>()?;
    told.extend(chapters.iter().map(|chapter| Told {
        chapter_id: chapter.chapter_id,
        volume_id: chapter.volume_id,
        sort_key: Cow::Borrowed(&chapter.sort_key),
        archived: false,
    }));
    told.sort_unstable_by(|a, b| (&a.sort_key, a.chapter_id).cmp(&(&b.sort_key, b.chapter_id)));
    Ok(told)
}

/// Chỗ kể mới của các Chương thuộc `volume`. Đi lên thì đứng ngay trước Chương đầu của Quyển có
/// Chương gần nhất sau chỗ mới, đi xuống thì ngay sau Chương cuối của Quyển có Chương gần nhất
/// trước chỗ mới. Phía đó không có Quyển nào như vậy thì theo phía kia, cả hai phía đều không có
/// thì không Chương nào phải dời. Chương đang ở Lưu trữ cũng làm mốc, để lấy lại thì nó vẫn đứng
/// cùng phía với Quyển của nó.
fn group_seat<'a>(
    volumes: &[Volume],
    told: &'a [Told<'_>],
    volume: VolumeId,
    before: Option<VolumeId>,
) -> Option<Seat<'a>> {
    let place = |id| volumes.iter().position(|item| item.volume_id == id);
    let target = before.and_then(place).unwrap_or(volumes.len());
    let (earlier, later) = volumes.split_at(target);
    // `rest` không có Chương của nhóm, nên chính Quyển được dời không bao giờ thành mốc.
    let rest: Vec<_> = told
        .iter()
        .filter(|chapter| chapter.volume_id != Some(volume))
        .collect();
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
    let index = if goes_up {
        first.or(last)
    } else {
        last.or(first)
    }?;
    Some(Seat {
        next_key: rest.get(index).map(|chapter| chapter.sort_key.as_ref()),
    })
}

/// Các bước đưa Chương đang dùng của `volume` tới `seat`, liền nhau theo thứ tự cũ. Mốc trong bước
/// là Chương đang dùng đầu tiên từ `seat` trở đi, để báo trước thứ tự kể mới cho mô-đun.
fn chapter_steps(
    chapters: &[Chapter],
    volume: VolumeId,
    seat: &Seat<'_>,
) -> Vec<(ChapterId, Option<ChapterId>)> {
    let (group, rest): (Vec<_>, Vec<_>) = chapters
        .iter()
        .partition(|chapter| chapter.volume_id == Some(volume));
    let next = seat.next_key.and_then(|key| {
        rest.iter()
            .find(|chapter| chapter.sort_key.as_str() >= key)
            .map(|chapter| chapter.chapter_id)
    });
    group
        .into_iter()
        .map(|chapter| (chapter.chapter_id, next))
        .collect()
}

/// Chương đang ở Lưu trữ của Quyển, mỗi Chương đứng ngay trước Chương đang dùng kế nó trong nhóm.
fn archived_steps(told: &[Told<'_>], volume: VolumeId) -> Vec<ArchivedStep> {
    let mut steps = Vec::new();
    let mut before = None;
    for chapter in told.iter().rev() {
        if chapter.volume_id != Some(volume) {
            continue;
        }
        if chapter.archived {
            steps.push(ArchivedStep {
                chapter_id: chapter.chapter_id,
                sort_key: chapter.sort_key.to_string(),
                before,
            });
        } else {
            before = Some(chapter.chapter_id);
        }
    }
    steps.reverse();
    steps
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
