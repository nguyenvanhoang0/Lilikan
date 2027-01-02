//! Tạo, đọc và dời Chương theo thứ tự kể của Truyện trong một nhánh.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::{
    chapter_moves::stamp_of,
    empty_items::empty_last_chapter,
    narrative::Listeners,
    numbering::{chapter_no_sql, main_offset_sql},
    storage::{creation_recorded, require_active, require_volume, sort_key_between, story_context},
    structure::{Change, move_recorded, publish_creation, publish_move, record_changes},
    volume::{Volume, read_volumes},
    volume_lifecycle::invalidate_volume_undo_placement,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n3_editor::{DocKind, EdDocCreateReq, create_doc, default_doc_language},
    },
};

/// Chương và số tính trong Truyện, kể cả khi danh sách chỉ lấy một Quyển.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Chapter {
    pub chapter_id: ChapterId,
    pub volume_id: Option<VolumeId>,
    pub title: String,
    pub kind_id: String,
    pub position_no: Option<i64>,
    pub chapter_no: Option<i64>,
    /// Dãy của `chapter_no`: `main` là dãy chính, dãy riêng là mã loại Chương. Trống khi không đánh số.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    pub sort_key: String,
    /// Doc chính của Chương trong nhánh; rỗng với Chương tạo trước P-A12 chưa có Doc.
    pub doc_id: Option<DocId>,
}

/// Lệnh tạo Chương chính ở cuối Quyển được chọn; Quyển chưa có Chương thì theo thứ tự Quyển
/// (P-G74). Không chọn Quyển thì ở cuối mạch của Truyện.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterCreateReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    pub volume_id: Option<VolumeId>,
}

/// Định danh Chương và Doc chính đã tạo, giữ nguyên khi gửi lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterCreateRes {
    pub chapter_id: ChapterId,
    pub doc_id: DocId,
    pub reused: bool,
    /// Số của Chương lúc trả lời, trống khi loại Chương không đánh số.
    pub chapter_no: Option<i64>,
    /// Số Chương khác đổi số vì Chương này chen vào trước. Mở lại Chương trống thì là 0.
    pub renumbered_count: i64,
}

/// Phạm vi đọc Chương. Số Chương luôn được tính trên cả Truyện.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChapterListScope {
    Story,
    Volume,
    OutsideVolume,
}

/// Chọn phạm vi để đọc Chương. Ngữ cảnh trống chọn nhánh chính.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterListReq {
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    #[ts(inline)]
    pub scope: ChapterListScope,
    pub volume_id: Option<VolumeId>,
}

/// Các Chương theo thứ tự kể của nhánh.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterListRes {
    pub chapters: Vec<Chapter>,
    /// Dấu thứ tự kể đọc cùng lượt, để gửi lại cho `lib_chapters_move`. Chỉ có khi hỏi cả Truyện.
    pub stamp: Option<String>,
    /// Số của Chương đầu tiên trong dãy chính, để bước xem trước đánh số như lõi.
    pub first_chapter_no: i64,
}

/// Dời một Chương trong nhánh, trước Chương làm mốc hoặc xuống cuối khi không có mốc.
/// Quyển đích trống đưa Chương ra cấp Truyện.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterMoveReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    pub chapter_id: ChapterId,
    pub volume_id: Option<VolumeId>,
    pub before_chapter_id: Option<ChapterId>,
}

/// Định danh Chương đã dời, giữ nguyên khi gửi lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterMoveRes {
    pub chapter_id: ChapterId,
}

/// Mở lại Chương cuối còn trống của Quyển được chọn (không chọn Quyển thì của mạch), hoặc thêm
/// Chương cùng Doc trắng sau nó trong một giao dịch. Khóa thứ tự của các Chương đã có không đổi.
/// Trả `notfound.*` hoặc `input.invalid` nếu đích không hợp lệ, và `conflict.state`
/// nếu mã lượt đã dùng cho việc khác hoặc Chương cũ chưa có Doc chính.
pub fn lib_chapter_create(
    vault: &Vault,
    req: LibChapterCreateReq,
    now: UtcMs,
) -> Result<LibChapterCreateRes, AppError> {
    let chapter_id = ChapterId(req.op_id.0);
    vault.write(DbFile::Workspace, |tx| {
        let recorded = creation_recorded(tx, req.op_id, "chapter", req.story_id)?;
        let context_id = story_context(tx, req.story_id, req.context_id)?;
        if recorded {
            // Liên kết bền giữ đúng ID Doc khi gửi lại sau khi mở lại kho.
            let doc_id = tx
                .query_row(
                    "SELECT doc_id FROM chapter_docs
                 WHERE context_id = ?1 AND chapter_id = ?2 AND role_code = 'main'",
                    params![context_id.to_bytes(), chapter_id.to_bytes()],
                    |row| row.get(0).map(DocId::from_bytes),
                )
                .optional()?
                .ok_or_else(|| {
                    AppError::new("conflict.state").with_detail("Chapter has no main doc")
                })?;
            return creation_result(tx, req.story_id, context_id, (chapter_id, doc_id), false);
        }
        if let Some(volume_id) = req.volume_id {
            require_volume(tx, req.story_id, volume_id)?;
        }
        if let Some((chapter_id, doc_id)) = empty_last_chapter(tx, context_id, req.volume_id)? {
            return creation_result(tx, req.story_id, context_id, (chapter_id, doc_id), true);
        }
        let created = create_new_chapter(tx, req, context_id, now)?;
        creation_result(tx, req.story_id, context_id, created, false)
    })
}

/// Số của Chương vừa tạo hay mở lại, tính theo thứ tự hiện có nên gửi lại cũng dùng được.
/// Chương đã rời mạch sau lượt đầu thì không có số và không làm Chương nào đổi số.
fn creation_result(
    conn: &Connection,
    story_id: StoryId,
    context_id: ContextId,
    (chapter_id, doc_id): (ChapterId, DocId),
    reused: bool,
) -> Result<LibChapterCreateRes, AppError> {
    let chapters = read_chapters(conn, context_id)?;
    let index = chapters
        .iter()
        .position(|chapter| chapter.chapter_id == chapter_id);
    let mut result = LibChapterCreateRes {
        chapter_id,
        doc_id,
        reused,
        chapter_no: index
            .and_then(|index| chapters.get(index))
            .and_then(|chapter| chapter.chapter_no),
        renumbered_count: 0,
    };
    let (Some(index), false) = (index, reused) else {
        return Ok(result);
    };
    result.renumbered_count = renumbered_after(conn, story_id, &chapters, index)?;
    Ok(result)
}

/// Số Chương đứng sau và cùng dãy số với Chương ở `index`: thêm một Chương cùng loại ngay đó thì chỉ chúng
/// đổi số.
pub(super) fn renumbered_after(
    conn: &Connection,
    story_id: StoryId,
    chapters: &[Chapter],
    index: usize,
) -> Result<i64, AppError> {
    let sequences = conn
        .prepare("SELECT kind_id, numbering FROM chapter_kinds WHERE story_id = ?1")?
        .query_map([story_id.to_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<HashMap<String, String>, _>>()?;
    let sequence = |chapter: &Chapter| match sequences.get(&chapter.kind_id).map(String::as_str) {
        Some("main_seq") => Some(None),
        Some("own_seq") => Some(Some(chapter.kind_id.clone())),
        _ => None,
    };
    if let Some((created, later)) = chapters.get(index..).and_then(<[_]>::split_first)
        && let Some(own) = sequence(created)
    {
        let renumbered = later
            .iter()
            .filter(|chapter| sequence(chapter).as_ref() == Some(&own))
            .count();
        return i64::try_from(renumbered)
            .map_err(|_| AppError::new("internal.bug").with_detail("Chapter count overflow"));
    }
    Ok(0)
}

fn create_new_chapter(
    tx: &Transaction<'_>,
    req: LibChapterCreateReq,
    context_id: ContextId,
    now: UtcMs,
) -> Result<(ChapterId, DocId), AppError> {
    let chapter_id = ChapterId(req.op_id.0);
    let language_tag = default_doc_language(tx, context_id, req.volume_id)?;
    let sort_key = match req.volume_id {
        Some(volume_id) => key_at_volume_end(
            tx,
            (req.story_id, context_id),
            volume_id,
            &read_chapters(tx, context_id)?,
        )?,
        None => key_at_story_end(tx, context_id)?,
    };
    insert_chapter(tx, req, context_id, "", &sort_key, now)?;
    let doc = create_doc(
        tx,
        EdDocCreateReq {
            // N2 và N3 đều dùng mã lượt làm ID đối tượng. Sổ đối tượng dùng chung.
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: String::new(),
            doc_kind: DocKind::Prose,
            language_tag,
        },
    )?;
    link_main_doc(tx, context_id, chapter_id, doc.doc_id)?;
    Ok((chapter_id, doc.doc_id))
}

pub(super) fn insert_chapter(
    tx: &Transaction<'_>,
    req: LibChapterCreateReq,
    context_id: ContextId,
    title: &str,
    sort_key: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    let chapter_id = ChapterId(req.op_id.0);
    create_object(tx, chapter_id.0, "chapter", Some(req.story_id.0), now)?;
    tx.execute(
        "INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4)",
        params![chapter_id.to_bytes(), req.story_id.to_bytes(), title, now],
    )?;
    tx.execute(
        "INSERT INTO chapter_placements (context_id, chapter_id, story_id, volume_id, sort_key)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            context_id.to_bytes(),
            chapter_id.to_bytes(),
            req.story_id.to_bytes(),
            req.volume_id.map(|id| id.to_bytes()),
            sort_key
        ],
    )?;
    publish_creation(tx, req.op_id, req.story_id, context_id, "chapter", now)?;
    Ok(())
}

pub(super) fn link_main_doc(
    tx: &Transaction<'_>,
    context_id: ContextId,
    chapter_id: ChapterId,
    doc_id: DocId,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
             VALUES (?1, ?2, ?3, 'main')",
        params![
            context_id.to_bytes(),
            chapter_id.to_bytes(),
            doc_id.to_bytes()
        ],
    )?;
    Ok(())
}

// Dữ liệu của các bộ thử khác có thể cần nhiều Chương trắng trong cùng chỗ chứa.
#[cfg(test)]
pub(in crate::foundation) fn create_chapter_fixture(
    vault: &Vault,
    req: LibChapterCreateReq,
    now: UtcMs,
) -> Result<LibChapterCreateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let context = story_context(tx, req.story_id, req.context_id)?;
        if let Some(volume) = req.volume_id {
            require_volume(tx, req.story_id, volume)?;
        }
        let (chapter_id, doc_id) = create_new_chapter(tx, req, context, now)?;
        // Không đếm số để dựng hàng nghìn Chương vẫn nhanh.
        Ok(LibChapterCreateRes {
            chapter_id,
            doc_id,
            reused: false,
            chapter_no: None,
            renumbered_count: 0,
        })
    })
}

/// Đọc số kể và số Chương trên toàn Truyện trước khi lọc Quyển.
/// Trả `notfound.*` hoặc `input.invalid` nếu đích không hợp lệ.
pub fn lib_chapter_list(
    vault: &Vault,
    req: LibChapterListReq,
) -> Result<LibChapterListRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let context_id = story_context(conn, req.story_id, req.context_id)?;
        let mut chapters = read_chapters(conn, context_id)?;
        let mut stamp = None;
        match (req.scope, req.volume_id) {
            (ChapterListScope::Story, None) => stamp = Some(stamp_of(&chapters)),
            (ChapterListScope::OutsideVolume, None) => {
                chapters.retain(|chapter| chapter.volume_id.is_none());
            }
            (ChapterListScope::Volume, Some(volume_id)) => {
                require_volume(conn, req.story_id, volume_id)?;
                chapters.retain(|chapter| chapter.volume_id == Some(volume_id));
            }
            _ => {
                return Err(AppError::new("input.invalid")
                    .with_detail("Chapter scope and volume_id do not match"));
            }
        }
        Ok(LibChapterListRes {
            chapters,
            stamp,
            first_chapter_no: first_chapter_no(conn, req.story_id)?,
        })
    })
}

/// Dời một Chương, giữ ID và ghi vị trí cùng số Chương đã đổi trong giao dịch.
/// Trả `notfound.*` nếu mục không ở trong mạch, `input.invalid` nếu đích sai,
/// hoặc `conflict.state` khi mã lượt đã dùng cho việc khác.
pub fn lib_chapter_move(
    vault: &Vault,
    req: LibChapterMoveReq,
    now: UtcMs,
) -> Result<LibChapterMoveRes, AppError> {
    lib_chapter_move_with_hooks(vault, req, now, &[])
}

/// Dời Chương và báo khi thứ tự đổi. Lỗi điểm nối hủy cả lượt như lỗi ghi.
pub fn lib_chapter_move_with_hooks(
    vault: &Vault,
    req: LibChapterMoveReq,
    now: UtcMs,
    hooks: &[&dyn super::NarrativeChangeHook],
) -> Result<LibChapterMoveRes, AppError> {
    let res = LibChapterMoveRes {
        chapter_id: req.chapter_id,
    };
    vault.write(DbFile::Workspace, |tx| {
        if move_recorded(tx, req.op_id, req.chapter_id.0)? {
            return Ok(res);
        }
        let context_id = story_context(tx, req.story_id, req.context_id)?;
        if let Some(volume_id) = req.volume_id {
            require_volume(tx, req.story_id, volume_id)?;
        }
        if req.before_chapter_id == Some(req.chapter_id) {
            return Err(
                AppError::new("input.invalid").with_detail("Chapter cannot be its own anchor")
            );
        }
        let before = read_chapters(tx, context_id)?;
        let moved_before = find_chapter(tx, &before, req.chapter_id)?;
        let next = req
            .before_chapter_id
            .map(|id| find_chapter(tx, &before, id))
            .transpose()?
            .map(|chapter| chapter.sort_key.as_str());
        let moved = [req.chapter_id];
        let listeners = Listeners::before_move(tx, context_id, &before, &moved, hooks, || {
            order_after_steps(&before, &[(req.chapter_id, req.before_chapter_id)])
        })?;
        move_before(tx, context_id, moved_before, req.volume_id, next)?;
        let after = read_chapters(tx, context_id)?;
        let changes = move_changes(context_id, &before, &after, &moved)?;
        for target in changes.iter().take(1) {
            publish_move(tx, req.op_id, req.story_id, Some(context_id), target, now)?;
        }
        record_changes(tx, req.op_id, context_id, "move", &changes, now)?;
        if !same_order(&before, &after) {
            super::NarrativeChange {
                story_id: req.story_id,
                context_id,
                op_id: req.op_id,
                now,
                kind: super::NarrativeKind::Moved(moved.to_vec()),
            }
            .notify(tx, listeners)?;
        }
        Ok(res)
    })
}

/// Đặt Chương ngay trước khóa `next`, hoặc cuối mạch khi rỗng. Trả khóa mới.
pub(super) fn move_before(
    tx: &Transaction<'_>,
    context_id: ContextId,
    chapter: &Chapter,
    volume_id: Option<VolumeId>,
    next: Option<&str>,
) -> Result<String, AppError> {
    let sort_key = key_before(tx, context_id, chapter.chapter_id, next)?;
    place_chapter(tx, context_id, chapter, volume_id, &sort_key)?;
    Ok(sort_key)
}

/// Khóa cho Chương đứng ngay trước khóa `next`, hoặc cuối mạch khi rỗng.
pub(super) fn key_before(
    conn: &Connection,
    context_id: ContextId,
    chapter: ChapterId,
    next: Option<&str>,
) -> Result<String, AppError> {
    // Giữ cả khóa của mục đang lưu trữ để lần khôi phục vẫn có vị trí cũ.
    let previous = previous_key(conn, context_id, Some(chapter), next)?;
    sort_key_between(previous.as_deref(), next)
}

/// Ghi vị trí của Chương đang ở `chapter`, để hoàn tác xóa Quyển không kéo Chương đã dời tiếp.
pub(super) fn place_chapter(
    tx: &Transaction<'_>,
    context_id: ContextId,
    chapter: &Chapter,
    volume_id: Option<VolumeId>,
    sort_key: &str,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE chapter_placements SET volume_id = ?3, sort_key = ?4
         WHERE context_id = ?1 AND chapter_id = ?2",
        params![
            context_id.to_bytes(),
            chapter.chapter_id.to_bytes(),
            volume_id.map(|id| id.to_bytes()),
            sort_key
        ],
    )?;
    if chapter.volume_id.is_none() && (volume_id.is_some() || chapter.sort_key != sort_key) {
        invalidate_volume_undo_placement(tx, context_id, chapter.chapter_id.0)?;
    }
    Ok(())
}

/// Lịch sử của lượt dời: các Chương `moved` đứng đầu, kèm hàng xóm trước và sau, rồi các
/// Chương khác bị đổi số.
pub(super) fn move_changes(
    context_id: ContextId,
    before: &[Chapter],
    after: &[Chapter],
    moved: &[ChapterId],
) -> Result<Vec<Change>, AppError> {
    let index = |chapters: &[Chapter]| -> HashMap<ChapterId, usize> {
        chapters
            .iter()
            .enumerate()
            .map(|(index, chapter)| (chapter.chapter_id, index))
            .collect()
    };
    let (old_index, new_index) = (index(before), index(after));
    let find = |id: &ChapterId| {
        let old = *old_index.get(id)?;
        let new = *new_index.get(id)?;
        Some((old, before.get(old)?, new, after.get(new)?))
    };
    let mut changes = Vec::new();
    for id in moved {
        let (old, from, new, to) = find(id).ok_or_else(|| {
            AppError::new("internal.bug").with_detail("Moved chapter left the narrative")
        })?;
        let mut change = chapter_change(context_id, from, to);
        change.neighbors = Some(json!({
            "before": chapter_neighbors(before, old),
            "after": chapter_neighbors(after, new),
        }));
        changes.push(change);
    }
    let moved: HashSet<_> = moved.iter().collect();
    for id in before.iter().map(|chapter| &chapter.chapter_id) {
        if !moved.contains(id)
            && let Some((_, from, _, to)) = find(id)
            && (from.chapter_no != to.chapter_no || from.position_no != to.position_no)
        {
            changes.push(chapter_change(context_id, from, to));
        }
    }
    Ok(changes)
}

pub(super) fn same_order(before: &[Chapter], after: &[Chapter]) -> bool {
    before
        .iter()
        .map(|chapter| chapter.chapter_id)
        .eq(after.iter().map(|chapter| chapter.chapter_id))
}

/// Thứ tự kể sau các bước dời, đúng như [`move_before`] sẽ ghi. `None` khi có bước không hợp lệ.
pub(super) fn order_after_steps(
    before: &[Chapter],
    steps: &[(ChapterId, Option<ChapterId>)],
) -> Option<Vec<ChapterId>> {
    // Chương đã dời mang khóa mới, không trùng khóa nào, nên không cần biết khóa đó.
    let mut order: Vec<_> = before
        .iter()
        .map(|chapter| (chapter.chapter_id, Some(chapter.sort_key.as_str())))
        .collect();
    for (id, anchor) in steps {
        let from = order.iter().position(|(other, _)| other == id)?;
        order.remove(from);
        let to = match anchor {
            None => order.len(),
            Some(anchor) => {
                let mut to = order.iter().position(|(other, _)| other == anchor)?;
                // Khóa mới nhỏ hơn khóa của mốc, nên đứng trước cả các Chương trùng khóa với mốc.
                let key = order.get(to)?.1;
                while key.is_some() && to > 0 && order.get(to - 1).is_some_and(|c| c.1 == key) {
                    to -= 1;
                }
                to
            }
        };
        order.insert(to, (*id, None));
    }
    Some(order.into_iter().map(|(id, _)| id).collect())
}

pub(super) fn find_chapter<'a>(
    conn: &Connection,
    chapters: &'a [Chapter],
    id: ChapterId,
) -> Result<&'a Chapter, AppError> {
    if let Some(chapter) = chapters.iter().find(|chapter| chapter.chapter_id == id) {
        return Ok(chapter);
    }
    require_active(conn, id.0, "chapter")?;
    Err(AppError::new("notfound.object").with_detail("Chapter is not placed in this context"))
}

fn chapter_change(context_id: ContextId, before: &Chapter, after: &Chapter) -> Change {
    Change {
        object_id: before.chapter_id.0,
        kind: "chapter",
        before: Some(chapter_snapshot(context_id, before)),
        after: Some(chapter_snapshot(context_id, after)),
        neighbors: None,
    }
}

fn chapter_snapshot(context_id: ContextId, chapter: &Chapter) -> Value {
    json!({
        "context_id": context_id,
        "volume_id": chapter.volume_id,
        "sort_key": chapter.sort_key,
        "position_no": chapter.position_no,
        "chapter_no": chapter.chapter_no,
    })
}

fn chapter_neighbors(chapters: &[Chapter], index: usize) -> Value {
    let previous = index.checked_sub(1).and_then(|index| chapters.get(index));
    let next = chapters.get(index + 1);
    json!({
        "previous_chapter_id": previous.map(|chapter| chapter.chapter_id),
        "next_chapter_id": next.map(|chapter| chapter.chapter_id),
    })
}

/// Khóa ngay sau khóa `previous`, trước khóa kế của cả mạch: Chương kế có thể thuộc Quyển khác
/// hoặc đang Lưu trữ.
pub(super) fn key_after(
    conn: &Connection,
    context_id: ContextId,
    previous: Option<&str>,
) -> Result<String, AppError> {
    sort_key_between(previous, next_key(conn, context_id, previous)?.as_deref())
}

fn next_key(
    conn: &Connection,
    context_id: ContextId,
    previous: Option<&str>,
) -> Result<Option<String>, AppError> {
    Ok(conn.query_row(
        "SELECT MIN(sort_key) FROM chapter_placements
         WHERE context_id = ?1 AND (?2 IS NULL OR sort_key > ?2)",
        params![context_id.to_bytes(), previous],
        |row| row.get(0),
    )?)
}

/// Chỗ của Chương mới ở cuối một Quyển.
#[derive(Clone, Copy)]
enum VolumeEnd<'a> {
    After(&'a Chapter),
    Before(&'a Chapter),
    StoryEnd,
}

/// Cuối Quyển theo thứ tự Quyển (P-G74): sau Chương cuối của chính Quyển đó; Quyển trống thì sau
/// Chương cuối của Quyển gần nhất phía trước đã có Chương, không có thì ngay trước Chương đầu của
/// Quyển gần nhất phía sau, mọi Quyển đều trống thì cuối mạch. «Cuối», «đầu» tính theo thứ tự kể
/// của `chapters`. Giao diện có cùng luật ở `volumeOrderPlace`, hai bên đọc chung một bảng ca.
fn volume_end<'a>(
    volumes: &[Volume],
    chapters: &'a [Chapter],
    volume_id: VolumeId,
) -> VolumeEnd<'a> {
    let in_volume = |volume: &Volume| {
        let id = volume.volume_id;
        move |chapter: &&Chapter| chapter.volume_id == Some(id)
    };
    let at = volumes
        .iter()
        .position(|volume| volume.volume_id == volume_id)
        .map_or(0, |index| index + 1);
    let (through, later) = volumes.split_at(at);
    if let Some(last) = through
        .iter()
        .rev()
        .find_map(|volume| chapters.iter().rfind(in_volume(volume)))
    {
        return VolumeEnd::After(last);
    }
    later
        .iter()
        .find_map(|volume| chapters.iter().find(in_volume(volume)))
        .map_or(VolumeEnd::StoryEnd, VolumeEnd::Before)
}

/// Khóa cho Chương mới ở cuối Quyển `volume_id`, kể cả Quyển trống. `chapters` là kết quả
/// `read_chapters` của cùng ngữ cảnh, nên Chương ở Lưu trữ không làm mốc; khóa của chúng vẫn được
/// tính khi tìm khoảng trống và không đổi. Bên gọi đã kiểm Quyển còn hoạt động.
pub(super) fn key_at_volume_end(
    conn: &Connection,
    (story_id, context_id): (StoryId, ContextId),
    volume_id: VolumeId,
    chapters: &[Chapter],
) -> Result<String, AppError> {
    let (lower, upper) = gap_at_volume_end(conn, (story_id, context_id), volume_id, chapters)?;
    sort_key_between(lower.as_deref(), upper.as_deref())
}

/// Khoảng trống giữa hai khóa kề nhau.
type KeyGap = (Option<String>, Option<String>);

/// Khoảng trống mà [`key_at_volume_end`] lấy khóa, cho lượt chèn nhiều Chương một lúc.
pub(super) fn gap_at_volume_end(
    conn: &Connection,
    (story_id, context_id): (StoryId, ContextId),
    volume_id: VolumeId,
    chapters: &[Chapter],
) -> Result<KeyGap, AppError> {
    Ok(
        match volume_end(&read_volumes(conn, story_id)?, chapters, volume_id) {
            VolumeEnd::After(last) => (
                Some(last.sort_key.clone()),
                next_key(conn, context_id, Some(&last.sort_key))?,
            ),
            VolumeEnd::Before(first) => (
                previous_key(conn, context_id, None, Some(&first.sort_key))?,
                Some(first.sort_key.clone()),
            ),
            VolumeEnd::StoryEnd => (previous_key(conn, context_id, None, None)?, None),
        },
    )
}

/// Khóa sau mọi Chương của mạch, kể cả Chương đang ở Lưu trữ.
fn key_at_story_end(conn: &Connection, context_id: ContextId) -> Result<String, AppError> {
    sort_key_between(previous_key(conn, context_id, None, None)?.as_deref(), None)
}

pub(super) fn previous_key(
    conn: &Connection,
    context_id: ContextId,
    excluded: Option<ChapterId>,
    upper: Option<&str>,
) -> Result<Option<String>, AppError> {
    Ok(conn.query_row(
        "SELECT MAX(sort_key) FROM chapter_placements
         WHERE context_id = ?1 AND chapter_id IS NOT ?2 AND (?3 IS NULL OR sort_key < ?3)",
        params![
            context_id.to_bytes(),
            excluded.map(|id| id.to_bytes()),
            upper
        ],
        |row| row.get(0),
    )?)
}

/// Số của Chương đầu tiên trong dãy chính, đọc cùng chỗ với đoạn đánh số.
fn first_chapter_no(conn: &Connection, story_id: StoryId) -> Result<i64, AppError> {
    Ok(conn.query_row(
        concat!("SELECT 1 + ", main_offset_sql!("?1")),
        [story_id.to_bytes()],
        |row| row.get(0),
    )?)
}

pub(crate) fn read_chapters(
    conn: &Connection,
    context_id: ContextId,
) -> Result<Vec<Chapter>, AppError> {
    let mut stmt = conn.prepare(concat!(
        "SELECT c.chapter_id, p.volume_id, c.title, c.kind_id, p.sort_key,
                CASE WHEN k.counts_in_order THEN COUNT(*) FILTER (WHERE k.counts_in_order) OVER story END,
                ", chapter_no_sql!("(SELECT scope_id FROM contexts WHERE context_id = ?1)"), ",
                -- v0 mỗi Chương có một Doc chính do lib_chapter_create tạo; DDL không chặn
                -- hai dòng main nên chọn xác định theo position rồi doc_id.
                (SELECT d.doc_id FROM chapter_docs d
                 WHERE d.context_id = p.context_id AND d.chapter_id = c.chapter_id
                   AND d.role_code = 'main'
                 ORDER BY d.position, d.doc_id LIMIT 1),
                CASE k.numbering WHEN 'main_seq' THEN 'main' WHEN 'own_seq' THEN c.kind_id END
         FROM chapter_placements p
         JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
         JOIN objects o ON o.object_id = c.chapter_id
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         LEFT JOIN objects vo ON vo.object_id = v.volume_id
         WHERE p.context_id = ?1 AND c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
           AND (p.volume_id IS NULL OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
         WINDOW story AS (ORDER BY p.sort_key, c.chapter_id), kind AS (PARTITION BY c.kind_id ORDER BY p.sort_key, c.chapter_id)
         ORDER BY p.sort_key, c.chapter_id",
    ))?;
    Ok(stmt
        .query_map([context_id.to_bytes()], |row| {
            Ok(Chapter {
                chapter_id: ChapterId::from_bytes(row.get(0)?),
                volume_id: row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
                title: row.get(2)?,
                kind_id: row.get(3)?,
                sort_key: row.get(4)?,
                position_no: row.get(5)?,
                chapter_no: row.get(6)?,
                doc_id: row.get::<_, Option<[u8; 16]>>(7)?.map(DocId::from_bytes),
                series: row.get(8)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}
