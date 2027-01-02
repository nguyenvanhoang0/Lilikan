//! Dời nhiều Chương trong một lượt ghi và hoàn tác đúng lượt đó.
//!
//! Lượt dời ghi một hàng `structure_ops`: các Chương được dời đứng đầu và có `neighbors`, rồi
//! Quyển đổi chỗ trong lượt, rồi Chương chỉ đổi số, rồi Chương ở Lưu trữ đi theo Quyển (mang
//! `archived`, vì Hoàn tác không đòi chúng còn nguyên như Chương trong mạch). Hàng đầu là Chương, hoặc là Quyển mang
//! `before_volume_id` khi lượt dời Quyển không kéo theo Chương nào, nhờ đó không lẫn với lượt xóa
//! Quyển cùng `op_kind`. Quyển mới mang ID bằng mã lượt, như `lib_volume_create`.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use super::{
    Chapter, NarrativeChange, NarrativeChangeHook, NarrativeKind, VolumeLifecycleHook,
    chapter::{
        find_chapter, key_before, move_before, move_changes, order_after_steps, place_chapter,
        read_chapters, same_order,
    },
    empty_items::{empty_volume, held_by_modules, is_empty_volume},
    narrative::{Listeners, in_order},
    storage::{creation_recorded, require_volume, story_context},
    structure::{Change, publish_creation, publish_move, record_changes},
    volume::insert_volume,
    volume_order::{place_before, place_gathered_volume, return_gathered_volume},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        archive::{ArchiveOperation, purge_empty_volume},
        storage::{DbFile, Vault},
    },
};

/// Quyển nhận các Chương. `New` mở lại Quyển trống nếu Truyện đã có, rồi đặt Quyển theo chỗ kể của
/// nhóm; `Existing` giữ chỗ của Quyển; `None` đưa ra ngoài Quyển.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "volume_id", rename_all = "snake_case")]
#[ts(export)]
pub enum MoveVolume {
    Existing(VolumeId),
    New,
    None,
}

/// Lượt dời nhóm. Mỗi bước là Chương cần dời và Chương đứng ngay sau nó, rỗng thì về cuối mạch.
#[derive(Clone, Debug)]
pub struct MoveChapters {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: ContextId,
    /// Dấu từ [`narrative_stamp`] lúc người dùng xem trước.
    pub stamp: String,
    pub volume: MoveVolume,
    pub moves: Vec<(ChapterId, Option<ChapterId>)>,
}

/// Một bước dời: Chương và Chương đứng ngay sau nó, rỗng thì về cuối mạch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChapterMove {
    pub chapter_id: ChapterId,
    pub before_chapter_id: Option<ChapterId>,
}

/// Lệnh dời nhiều Chương trong một lượt. `stamp` là dấu đọc từ `lib_chapter_list` cả Truyện.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChaptersMoveReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: ContextId,
    pub stamp: String,
    pub volume: MoveVolume,
    pub moves: Vec<ChapterMove>,
}

/// Quyển đích và việc lượt này có tạo ra nó không.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChaptersMoveRes {
    pub volume_id: Option<VolumeId>,
    pub volume_created: bool,
}

/// Hoàn tác lượt `lib_chapters_move` hoặc `lib_volume_chapters_move` mang mã `move_op_id`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChaptersMoveUndoReq {
    pub op_id: OpId,
    pub move_op_id: OpId,
}

/// Mọi Chương của lượt đã về chỗ cũ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChaptersMoveUndoRes {}

/// Lệnh của [`move_chapters_with_hooks`], cùng lỗi.
pub fn lib_chapters_move(
    vault: &Vault,
    req: LibChaptersMoveReq,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
    volume_hooks: &[&dyn VolumeLifecycleHook],
) -> Result<LibChaptersMoveRes, AppError> {
    let moves = req.moves.iter();
    let request = MoveChapters {
        op_id: req.op_id,
        story_id: req.story_id,
        context_id: req.context_id,
        stamp: req.stamp,
        volume: req.volume,
        moves: moves
            .map(|step| (step.chapter_id, step.before_chapter_id))
            .collect(),
    };
    move_chapters_with_hooks(vault, request, now, hooks, volume_hooks)
}

/// Lệnh của [`undo_move_chapters`], cùng lỗi.
pub fn lib_chapters_move_undo(
    vault: &Vault,
    req: LibChaptersMoveUndoReq,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
    volume_hooks: &[&dyn VolumeLifecycleHook],
) -> Result<LibChaptersMoveUndoRes, AppError> {
    undo_move_chapters(vault, req.op_id, req.move_op_id, now, hooks, volume_hooks)?;
    Ok(LibChaptersMoveUndoRes {})
}

/// Dấu thứ tự kể của nhánh. Đổi khi có Chương đổi Quyển, đổi chỗ, thêm hoặc bớt, không đổi
/// khi sửa tên hay nội dung. Lỗi đọc theo kho.
pub fn narrative_stamp(conn: &Connection, context: ContextId) -> Result<String, AppError> {
    Ok(stamp_of(&read_chapters(conn, context)?))
}

/// Chạy lần lượt mọi bước dời trong một giao dịch, như chuỗi `lib_chapter_move`, rồi báo mô-đun
/// một lần nếu thứ tự kể đổi. Gửi lại cùng `op_id` trả kết quả cũ, trước khi so dấu.
/// Dấu cũ trả `conflict.stale`. Bước trống hoặc trùng Chương trả `input.invalid`, mục không có
/// trong nhánh trả `notfound.*`, mã lượt đã dùng cho việc khác trả `conflict.state`.
pub fn move_chapters(
    vault: &Vault,
    req: MoveChapters,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<LibChaptersMoveRes, AppError> {
    move_chapters_with_hooks(vault, req, now, hooks, &[])
}

/// Như [`move_chapters`]. `volume_hooks` cho biết Quyển nào còn giữ mục của mô-đun nên không được
/// mở lại như Quyển trống.
pub fn move_chapters_with_hooks(
    vault: &Vault,
    req: MoveChapters,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
    volume_hooks: &[&dyn VolumeLifecycleHook],
) -> Result<LibChaptersMoveRes, AppError> {
    let moved: Vec<_> = req.moves.iter().map(|(chapter, _)| *chapter).collect();
    let unique: HashSet<_> = moved.iter().collect();
    if moved.is_empty() || unique.len() != moved.len() {
        return Err(
            AppError::new("input.invalid").with_detail("Expected distinct chapters to move")
        );
    }
    let fingerprint = request_fingerprint(&req);
    vault.write(DbFile::Workspace, |tx| {
        if let Some(previous) = previous_move(tx, req.op_id, &fingerprint)? {
            return Ok(previous);
        }
        let before = previewed_chapters(tx, req.story_id, req.context_id, &req.stamp)?;
        let round = Round {
            req: &req,
            fingerprint: &fingerprint,
            before: &before,
            volume_place: VolumePlace::AsGathered,
            next_key: None,
            archived: &[],
            now,
        };
        write_round(tx, &round, hooks, volume_hooks)
    })
}

/// Mạch kể đang có, khi nó còn đúng như lúc xem trước. Khác thì trả `conflict.stale`.
pub(super) fn previewed_chapters(
    tx: &Transaction<'_>,
    story_id: StoryId,
    context_id: ContextId,
    stamp: &str,
) -> Result<Vec<Chapter>, AppError> {
    let context_id = story_context(tx, story_id, Some(context_id))?;
    let chapters = read_chapters(tx, context_id)?;
    if stamp_of(&chapters) != stamp {
        return Err(AppError::new("conflict.stale")
            .with_detail("Narrative order changed since the preview"));
    }
    Ok(chapters)
}

/// Chỗ của Quyển nhận trong danh sách Quyển sau lượt dời.
pub(super) enum VolumePlace {
    /// Quyển mới hoặc mở lại đứng theo chỗ kể của nhóm, Quyển có sẵn giữ chỗ.
    AsGathered,
    /// Tác giả dời Quyển tới ngay trước Quyển này, rỗng thì xuống cuối.
    Before(Option<VolumeId>),
}

/// Chương đang ở Lưu trữ đi theo Quyển. Không đứng trong mạch kể nên không tính là Chương được dời.
pub(super) struct ArchivedStep {
    pub chapter_id: ChapterId,
    /// Khóa trước lượt dời.
    pub sort_key: String,
    /// Chương của nhóm đứng ngay sau nó khi lượt xong, rỗng khi nó đứng cuối nhóm.
    pub before: Option<ChapterId>,
}

/// Lượt dời đã qua kiểm gửi lại và kiểm dấu.
pub(super) struct Round<'a> {
    pub req: &'a MoveChapters,
    /// Dấu nhận ra lượt gửi lại, do bên gọi tính từ yêu cầu của mình.
    pub fingerprint: &'a str,
    /// Mạch kể trước lượt.
    pub before: &'a [Chapter],
    pub volume_place: VolumePlace,
    /// Khóa đứng ngay sau cả nhóm, có thể của Chương đang ở Lưu trữ nên các bước của `req` không
    /// nêu được. Rỗng thì theo mốc của từng bước.
    pub next_key: Option<&'a str>,
    /// Theo thứ tự cũ, đặt sau khi các bước của `req` đã xong.
    pub archived: &'a [ArchivedStep],
    pub now: UtcMs,
}

/// Ghi mọi bước dời, chỗ mới của Quyển và lịch sử trong giao dịch của bên gọi, rồi báo mô-đun một
/// lần nếu thứ tự kể đổi. Không bước nào thì chỉ Quyển đổi chỗ.
pub(super) fn write_round(
    tx: &Transaction<'_>,
    round: &Round<'_>,
    hooks: &[&dyn NarrativeChangeHook],
    volume_hooks: &[&dyn VolumeLifecycleHook],
) -> Result<LibChaptersMoveRes, AppError> {
    let &Round {
        req, before, now, ..
    } = round;
    let context_id = req.context_id;
    let moved: Vec<_> = req.moves.iter().map(|(chapter, _)| *chapter).collect();
    let listeners = Listeners::before_move(tx, context_id, before, &moved, hooks, || {
        order_after_steps(before, &req.moves)
    })?;
    let (volume_id, volume_created) = target_volume(tx, req, now, volume_hooks)?;

    // Tập Chương thấy được không đổi trong lượt. Chỉ khóa đổi, nên không đọc lại sau mỗi bước.
    let mut keys: HashMap<ChapterId, String> = HashMap::new();
    for (chapter_id, before_id) in &req.moves {
        if *before_id == Some(*chapter_id) {
            return Err(
                AppError::new("input.invalid").with_detail("Chapter cannot be its own anchor")
            );
        }
        let chapter = find_chapter(tx, before, *chapter_id)?;
        let next = before_id
            .map(|id| find_chapter(tx, before, id))
            .transpose()?
            .map(|anchor| keys.get(&anchor.chapter_id).unwrap_or(&anchor.sort_key));
        let next = round.next_key.or(next.map(String::as_str));
        let key = move_before(tx, context_id, chapter, volume_id, next)?;
        keys.insert(*chapter_id, key);
    }

    let mut archived = Vec::with_capacity(round.archived.len());
    for step in round.archived {
        let next = step
            .before
            .map(|id| find_chapter(tx, before, id))
            .transpose()?
            .map(|anchor| keys.get(&anchor.chapter_id).unwrap_or(&anchor.sort_key));
        let next = next.map(String::as_str).or(round.next_key);
        let key = key_before(tx, context_id, step.chapter_id, next)?;
        set_archived_key(tx, context_id, step.chapter_id, &key)?;
        archived.push(archived_change(
            step.chapter_id,
            volume_id,
            (&step.sort_key, &key),
        ));
    }

    let after = read_chapters(tx, context_id)?;
    let mut changes = move_changes(context_id, before, &after, &moved)?;
    for change in &changes[..moved.len()] {
        publish_move(tx, req.op_id, req.story_id, Some(context_id), change, now)?;
    }
    match (volume_id, &round.volume_place) {
        (Some(volume), VolumePlace::Before(next)) => {
            let (from, to) = place_before(tx, req.story_id, volume, *next)?;
            let mut change = volume_change(volume, Some(json!({ "sort_key": from })), &to);
            if let Some(after) = change.after.as_mut() {
                after["before_volume_id"] = json!(next);
            }
            publish_move(tx, req.op_id, req.story_id, None, &change, now)?;
            changes.insert(moved.len(), change);
        }
        (Some(volume), VolumePlace::AsGathered) if req.volume == MoveVolume::New => {
            // Tính sau khi dời xong: rút Chương khỏi Quyển khác có thể đổi Chương đầu của Quyển đó.
            let (from, to) = place_gathered_volume(tx, req.story_id, volume, &after)?;
            if volume_created || from != to {
                let before = (!volume_created).then(|| json!({ "sort_key": from }));
                changes.insert(moved.len(), volume_change(volume, before, &to));
            }
        }
        _ => {}
    }
    changes.extend(archived);
    // Sau khi chèn Quyển, vì hàng đầu có thể chính là Quyển.
    if let Some(first) = changes.first_mut().and_then(|first| first.after.as_mut()) {
        first["request"] = json!(round.fingerprint);
    }
    let kind = if volume_created {
        "gather"
    } else {
        "group_move"
    };
    record_changes(tx, req.op_id, context_id, kind, &changes, now)?;
    notify_moved(
        tx,
        (req.op_id, req.story_id, context_id, now),
        (before, &after),
        &moved,
        listeners,
    )?;
    Ok(LibChaptersMoveRes {
        volume_id,
        volume_created,
    })
}

/// Đưa mọi Chương của lượt `move_op_id` về đúng Quyển và khóa cũ, rồi bỏ Quyển mà lượt đó đã
/// tạo nếu nó còn trống. Khóa cũ đang do Chương ngoài nhóm giữ (kể cả Lưu trữ, tách rời và
/// `purged_stub`) thì đặt ngay trước khóa cũ đó để không trùng khóa. Truyền `volume_hooks` của các
/// mô-đun có mục đặt trong Quyển. Quyển đổi chỗ trong lượt đó cũng về chỗ cũ, trừ khi nó đã
/// được đổi chỗ tiếp.
/// Chương đi theo Quyển lúc còn ở Lưu trữ cũng về khóa cũ, dù đã được lấy lại hay chưa, trừ khi
/// nó đã được dời tiếp.
/// Gửi lại cùng `op_id` không ghi thêm. Trả `conflict.state` khi lượt không phải lượt dời, đã
/// được hoàn tác, có Chương đã dời tiếp, Lưu trữ hay xóa, hoặc Quyển cũ không còn.
pub fn undo_move_chapters(
    vault: &Vault,
    op_id: OpId,
    move_op_id: OpId,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
    volume_hooks: &[&dyn VolumeLifecycleHook],
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        if undo_recorded(tx, op_id, move_op_id)? {
            return Ok(());
        }
        let origin = read_move(tx, move_op_id)?;
        let context_id = story_context(tx, origin.story_id, Some(origin.context_id))?;
        let before = read_chapters(tx, context_id)?;
        let current: HashMap<_, _> = before.iter().map(|c| (c.chapter_id, c)).collect();
        let mut checked = HashSet::new();
        // Chương lấy lại từ Lưu trữ đã vào mạch kể, nên về chỗ cũ cùng nhóm và mô-đun nghe tên nó.
        let (returned, hidden): (Vec<_>, Vec<_>) = origin
            .archived
            .into_iter()
            .partition(|(id, ..)| current.contains_key(id));
        let mut group = origin.chapters;
        group.extend(
            returned
                .into_iter()
                .filter(|(id, _, to)| current.get(id).is_some_and(|c| to.holds(c))),
        );
        let hidden = still_archived(tx, context_id, hidden)?;
        let mut planned = Vec::with_capacity(group.len());
        for (id, from, to) in &group {
            let chapter = current
                .get(id)
                .filter(|c| to.holds(c))
                .ok_or_else(|| conflict("A chapter has changed place since the move"))?;
            if let Some(volume) = from.volume_id
                && checked.insert(volume)
            {
                require_volume(tx, origin.story_id, volume).map_err(former_volume_gone)?;
            }
            planned.push((chapter, from));
        }
        if let Some(placed) = &origin.placed_volume
            && checked.insert(placed.volume_id)
        {
            require_volume(tx, origin.story_id, placed.volume_id).map_err(former_volume_gone)?;
        }

        let leaving = group.iter().chain(&hidden).map(|(id, ..)| *id).collect();
        let occupied = occupied_keys(tx, context_id, &leaving)?;
        let moved: Vec<_> = group.iter().map(|(id, ..)| *id).collect();
        let listeners = Listeners::before_move(tx, context_id, &before, &moved, hooks, || {
            Some(order_after_undo(&before, &group, &occupied))
        })?;
        let (blocked, free): (Vec<_>, Vec<_>) = hidden
            .iter()
            .partition(|(_, from, _)| occupied.contains(&from.sort_key));
        let mut archived = Vec::with_capacity(hidden.len());
        for (id, from, to) in free {
            set_archived_key(tx, context_id, *id, &from.sort_key)?;
            archived.push(archived_change(
                *id,
                to.volume_id,
                (&to.sort_key, &from.sort_key),
            ));
        }
        let mut deferred = Vec::new();
        for (chapter, from) in planned {
            if occupied.contains(&from.sort_key) {
                deferred.push((chapter, from));
            } else {
                place_chapter(tx, context_id, chapter, from.volume_id, &from.sort_key)?;
            }
        }
        // Đặt sau khi mọi khóa trống đã về chỗ, tránh chọn trúng khóa cũ của Chương lượt 1.
        for (chapter, from) in deferred {
            move_before(
                tx,
                context_id,
                chapter,
                from.volume_id,
                Some(&from.sort_key),
            )?;
        }
        for (id, from, to) in blocked {
            let key = key_before(tx, context_id, *id, Some(&from.sort_key))?;
            set_archived_key(tx, context_id, *id, &key)?;
            archived.push(archived_change(*id, to.volume_id, (&to.sort_key, &key)));
        }

        let after = read_chapters(tx, context_id)?;
        let mut changes = move_changes(context_id, &before, &after, &moved)?;
        for change in &changes[..moved.len()] {
            publish_move(tx, op_id, origin.story_id, Some(context_id), change, now)?;
        }
        if let Some(placed) = &origin.placed_volume
            && let Some(key) = return_gathered_volume(
                tx,
                origin.story_id,
                placed.volume_id,
                (&placed.from, &placed.to),
            )?
        {
            let before = json!({ "sort_key": placed.to });
            let change = volume_change(placed.volume_id, Some(before), &key);
            if placed.by_author {
                publish_move(tx, op_id, origin.story_id, None, &change, now)?;
            }
            changes.insert(moved.len(), change);
        }
        let unused = match origin.created_volume {
            Some(volume) if still_empty(tx, volume, volume_hooks)? => Some(volume),
            _ => None,
        };
        if let Some(volume) = unused {
            let volume = Change {
                object_id: volume.0,
                kind: "volume",
                before: Some(json!({ "lifecycle": "active" })),
                after: Some(json!({ "lifecycle": "purged_stub" })),
                neighbors: None,
            };
            changes.insert(moved.len(), volume);
        }
        changes.extend(archived);
        record_changes(tx, op_id, context_id, "group_move", &changes, now)?;
        tx.execute(
            "UPDATE structure_ops SET undo_of_op_id = ?2 WHERE op_id = ?1",
            params![op_id.to_bytes(), move_op_id.to_bytes()],
        )?;
        if let Some(volume) = unused {
            remove_volume(tx, op_id, volume, now)?;
        }
        notify_moved(
            tx,
            (op_id, origin.story_id, context_id, now),
            (&before, &after),
            &moved,
            listeners,
        )
    })
}

/// Đổi khóa của Chương đang ở Lưu trữ, giữ Quyển.
fn set_archived_key(
    tx: &Transaction<'_>,
    context_id: ContextId,
    chapter: ChapterId,
    sort_key: &str,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE chapter_placements SET sort_key = ?3 WHERE context_id = ?1 AND chapter_id = ?2",
        params![context_id.to_bytes(), chapter.to_bytes(), sort_key],
    )?;
    Ok(())
}

fn archived_change(
    chapter: ChapterId,
    volume: Option<VolumeId>,
    (from, to): (&str, &str),
) -> Change {
    Change {
        object_id: chapter.0,
        kind: "chapter",
        before: Some(json!({ "volume_id": volume, "sort_key": from })),
        after: Some(json!({ "volume_id": volume, "sort_key": to, "archived": true })),
        neighbors: None,
    }
}

/// Các Chương còn ở Lưu trữ và còn đúng chỗ lượt dời đã đặt.
fn still_archived(
    tx: &Transaction<'_>,
    context_id: ContextId,
    chapters: Vec<RecordedChapter>,
) -> Result<Vec<RecordedChapter>, AppError> {
    let mut stmt = tx.prepare(
        "SELECT EXISTS (SELECT 1 FROM chapter_placements p
         JOIN objects o ON o.object_id = p.chapter_id
         WHERE p.context_id = ?1 AND p.chapter_id = ?2 AND p.volume_id IS ?3 AND p.sort_key = ?4
           AND o.lifecycle = 'archived')",
    )?;
    let mut kept = Vec::new();
    for (id, from, to) in chapters {
        let volume = to.volume_id.map(|id| id.to_bytes());
        let values = params![context_id.to_bytes(), id.to_bytes(), volume, to.sort_key];
        if stmt.query_row(values, |row| row.get(0))? {
            kept.push((id, from, to));
        }
    }
    Ok(kept)
}

fn volume_change(volume: VolumeId, before: Option<Value>, sort_key: &str) -> Change {
    Change {
        object_id: volume.0,
        kind: "volume",
        before,
        after: Some(json!({ "sort_key": sort_key })),
        neighbors: None,
    }
}

/// Trả Quyển đích và việc lượt này có vừa tạo Quyển không.
fn target_volume(
    tx: &Transaction<'_>,
    req: &MoveChapters,
    now: UtcMs,
    volume_hooks: &[&dyn VolumeLifecycleHook],
) -> Result<(Option<VolumeId>, bool), AppError> {
    match req.volume {
        MoveVolume::None => Ok((None, false)),
        MoveVolume::Existing(volume) => {
            require_volume(tx, req.story_id, volume)?;
            Ok((Some(volume), false))
        }
        MoveVolume::New => {
            if let Some(volume) = empty_volume(tx, req.story_id, volume_hooks)? {
                return Ok((Some(volume), false));
            }
            if creation_recorded(tx, req.op_id, "volume", req.story_id)? {
                return Err(conflict("op_id already used"));
            }
            let volume = VolumeId(req.op_id.0);
            insert_volume(tx, volume, req.story_id, now)?;
            publish_creation(tx, req.op_id, req.story_id, req.context_id, "volume", now)?;
            Ok((Some(volume), true))
        }
    }
}

fn notify_moved(
    tx: &Transaction<'_>,
    (op_id, story_id, context_id, now): (OpId, StoryId, ContextId, UtcMs),
    (before, after): (&[Chapter], &[Chapter]),
    moved: &[ChapterId],
    listeners: Listeners,
) -> Result<(), AppError> {
    if same_order(before, after) {
        return Ok(());
    }
    let told = in_order(after.iter().map(|chapter| chapter.chapter_id), moved);
    NarrativeChange {
        op_id,
        story_id,
        context_id,
        now,
        kind: NarrativeKind::Moved(told),
    }
    .notify(tx, listeners)
}

/// Thứ tự kể sau khi mọi Chương của lượt về khóa cũ. Khóa cũ đang bị giữ thì đứng ngay trước khóa đó.
fn order_after_undo(
    before: &[Chapter],
    group: &[RecordedChapter],
    occupied: &HashSet<String>,
) -> Vec<ChapterId> {
    let former: HashMap<_, _> = group.iter().map(|(id, from, _)| (*id, from)).collect();
    let mut order: Vec<_> = before
        .iter()
        .map(|chapter| match former.get(&chapter.chapter_id) {
            Some(from) => (
                &from.sort_key,
                !occupied.contains(&from.sort_key),
                chapter.chapter_id,
            ),
            None => (&chapter.sort_key, true, chapter.chapter_id),
        })
        .collect();
    order.sort_unstable();
    order.into_iter().map(|(_, _, id)| id).collect()
}

fn still_empty(
    tx: &Transaction<'_>,
    volume: VolumeId,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<bool, AppError> {
    Ok(is_empty_volume(tx, volume)? && !held_by_modules(tx, volume, hooks)?)
}

fn remove_volume(
    tx: &Transaction<'_>,
    op_id: OpId,
    volume: VolumeId,
    now: UtcMs,
) -> Result<(), AppError> {
    let operation = ArchiveOperation {
        op_id,
        root_object_id: volume.0,
        reason: None,
        now,
    };
    // Đã kiểm trống ở still_empty trong cùng giao dịch.
    purge_empty_volume(
        tx,
        &operation,
        |_, _| Ok(()),
        &[&|tx, _| {
            tx.execute(
                "DELETE FROM volumes WHERE volume_id = ?1",
                [volume.to_bytes()],
            )?;
            Ok(())
        }],
    )
}

#[derive(Deserialize)]
struct Place {
    volume_id: Option<VolumeId>,
    sort_key: String,
}

impl Place {
    fn holds(&self, chapter: &Chapter) -> bool {
        chapter.volume_id == self.volume_id && chapter.sort_key == self.sort_key
    }
}

/// Chương, vị trí trước và sau lượt dời.
type RecordedChapter = (ChapterId, Place, Place);

/// Quyển có sẵn đã đổi chỗ trong lượt dời, khóa trước và sau.
struct PlacedVolume {
    volume_id: VolumeId,
    from: String,
    to: String,
    /// Chính Quyển được dời nên chỗ của nó có sự kiện riêng, khác Quyển trống mở lại để nhận nhóm.
    by_author: bool,
}

struct RecordedMove {
    story_id: StoryId,
    context_id: ContextId,
    created_volume: Option<VolumeId>,
    placed_volume: Option<PlacedVolume>,
    chapters: Vec<RecordedChapter>,
    /// Chương đi theo Quyển lúc đang ở Lưu trữ.
    archived: Vec<RecordedChapter>,
}

fn read_move(tx: &Transaction<'_>, op_id: OpId) -> Result<RecordedMove, AppError> {
    let (context_id, story_id, created) = tx
        .query_row(
            "SELECT op.context_id, c.scope_id, op.op_kind = 'gather'
             FROM structure_ops op JOIN contexts c USING (context_id)
             JOIN structure_op_items item ON item.op_id = op.op_id AND item.item_no = 0
             WHERE op.op_id = ?1 AND op.op_kind IN ('gather', 'group_move')
               AND op.undo_of_op_id IS NULL
               AND (item.object_kind = 'chapter'
                    OR (item.object_kind = 'volume'
                        AND json_type(item.after, '$.before_volume_id') IS NOT NULL))
               AND NOT EXISTS (SELECT 1 FROM structure_ops undo WHERE undo.undo_of_op_id = op.op_id)",
            [op_id.to_bytes()],
            |row| {
                Ok((
                    ContextId::from_bytes(row.get(0)?),
                    StoryId::from_bytes(row.get(1)?),
                    row.get::<_, bool>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| conflict("Expected a group move that has not been undone"))?;
    let mut stmt = tx.prepare(
        "SELECT object_id, before, after, neighbors IS NULL FROM structure_op_items
         WHERE op_id = ?1 AND object_kind = 'chapter'
           AND (neighbors IS NOT NULL OR json_extract(after, '$.archived') IS TRUE)
         ORDER BY item_no",
    )?;
    let rows = stmt.query_map([op_id.to_bytes()], |row| {
        Ok((
            ChapterId::from_bytes(row.get(0)?),
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, bool>(3)?,
        ))
    })?;
    let (mut chapters, mut archived) = (Vec::new(), Vec::new());
    for row in rows {
        let (id, before, after, hidden) = row?;
        let list = if hidden { &mut archived } else { &mut chapters };
        list.push((id, parse_place(&before)?, parse_place(&after)?));
    }
    let placed_volume = tx
        .query_row(
            "SELECT object_id, json_extract(before, '$.sort_key'), json_extract(after, '$.sort_key'),
                    json_type(after, '$.before_volume_id') IS NOT NULL
             FROM structure_op_items
             WHERE op_id = ?1 AND object_kind = 'volume' AND before IS NOT NULL",
            [op_id.to_bytes()],
            |row| {
                Ok(PlacedVolume {
                    volume_id: VolumeId::from_bytes(row.get(0)?),
                    from: row.get(1)?,
                    to: row.get(2)?,
                    by_author: row.get(3)?,
                })
            },
        )
        .optional()?;
    Ok(RecordedMove {
        story_id,
        context_id,
        created_volume: created.then_some(VolumeId(op_id.0)),
        placed_volume,
        chapters,
        archived,
    })
}

fn parse_place(snapshot: &str) -> Result<Place, AppError> {
    serde_json::from_str(snapshot)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}

pub(super) fn previous_move(
    tx: &Transaction<'_>,
    op_id: OpId,
    fingerprint: &str,
) -> Result<Option<LibChaptersMoveRes>, AppError> {
    // Chỉ hàng đầu của lượt dời mang `request`, nên mọi lượt loại khác đều cho kết quả sai.
    let previous = tx
        .query_row(
            "SELECT coalesce(json_extract(item.after, '$.request') = ?2, 0), op.op_kind = 'gather',
                    json_extract(item.after, '$.volume_id')
             FROM structure_ops op
             LEFT JOIN structure_op_items item ON item.op_id = op.op_id AND item.item_no = 0
             WHERE op.op_id = ?1 OR op.operation_id = ?1",
            params![op_id.to_bytes(), fingerprint],
            |row| {
                Ok((
                    row.get::<_, bool>(0)?,
                    row.get::<_, bool>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((same, volume_created, volume_id)) = previous else {
        return Ok(None);
    };
    if !same {
        return Err(conflict("op_id already used"));
    }
    let volume_id = volume_id
        .map(|id| id.parse().map(VolumeId))
        .transpose()
        .map_err(|_| AppError::new("db.integrity").with_detail("Invalid volume ID in history"))?;
    Ok(Some(LibChaptersMoveRes {
        volume_id,
        volume_created,
    }))
}

pub(super) fn undo_recorded(
    tx: &Transaction<'_>,
    op_id: OpId,
    move_op_id: OpId,
) -> Result<bool, AppError> {
    let previous: Option<bool> = tx
        .query_row(
            "SELECT op_kind = 'group_move' AND undo_of_op_id IS ?2
             FROM structure_ops WHERE op_id = ?1 OR operation_id = ?1",
            params![op_id.to_bytes(), move_op_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    match previous {
        Some(true) => Ok(true),
        Some(false) => Err(conflict("op_id already used")),
        None => Ok(false),
    }
}

/// Mọi khóa trong `chapter_placements` của nhánh trừ nhóm `group` (gồm cả Lưu trữ, tách rời và
/// `purged_stub`) để khớp cách chọn chỗ của `previous_key`.
fn occupied_keys(
    tx: &Transaction<'_>,
    context_id: ContextId,
    group: &HashSet<ChapterId>,
) -> Result<HashSet<String>, AppError> {
    let mut stmt =
        tx.prepare("SELECT chapter_id, sort_key FROM chapter_placements WHERE context_id = ?1")?;
    let rows = stmt.query_map([context_id.to_bytes()], |row| {
        Ok((ChapterId::from_bytes(row.get(0)?), row.get::<_, String>(1)?))
    })?;
    let mut keys = HashSet::new();
    for row in rows {
        let (id, key) = row?;
        if !group.contains(&id) {
            keys.insert(key);
        }
    }
    Ok(keys)
}

pub(super) fn stamp_of(chapters: &[Chapter]) -> String {
    let mut hash = Sha256::new();
    for chapter in chapters {
        update_field(&mut hash, &chapter.chapter_id.to_bytes());
        update_optional(&mut hash, chapter.volume_id.map(|id| id.to_bytes()));
        update_field(&mut hash, chapter.sort_key.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

/// Nội dung lượt để phân biệt gửi lại với dùng nhầm mã. Không gồm dấu, vì bên gọi có thể đọc
/// lại dấu trước khi gửi lại cùng một lượt.
fn request_fingerprint(req: &MoveChapters) -> String {
    let mut hash = Sha256::new();
    update_field(&mut hash, &req.story_id.to_bytes());
    update_field(&mut hash, &req.context_id.to_bytes());
    let (target, volume) = match req.volume {
        MoveVolume::Existing(volume) => ("existing", Some(volume.to_bytes())),
        MoveVolume::New => ("new", None),
        MoveVolume::None => ("none", None),
    };
    update_field(&mut hash, target.as_bytes());
    update_optional(&mut hash, volume);
    for (chapter, before) in &req.moves {
        update_field(&mut hash, &chapter.to_bytes());
        update_optional(&mut hash, before.map(|id| id.to_bytes()));
    }
    format!("{:x}", hash.finalize())
}

/// Ghi độ dài trước giá trị để hai dãy khác nhau không ra cùng chuỗi.
pub(super) fn update_field(hash: &mut Sha256, value: &[u8]) {
    hash.update(value.len().to_string());
    hash.update(b":");
    hash.update(value);
}

pub(super) fn update_optional(hash: &mut Sha256, id: Option<[u8; 16]>) {
    update_field(hash, id.as_ref().map_or(&[], |id| id.as_slice()));
}

fn former_volume_gone(error: AppError) -> AppError {
    if error.code.starts_with("notfound.") {
        conflict("The former volume is no longer available")
    } else {
        error
    }
}

pub(super) fn conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}
