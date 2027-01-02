//! M4 · Tách phần của cảnh đã nằm ở Chương sau thành cảnh riêng, và hoàn tác đúng lượt đó (phiếu P-K46 ca 8).
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    SCENE_KIND,
    chapter_scenes::{chapter_volume, story_scope},
    invalid,
    parts::{PartKey, ScenePart, list, require_closed},
    scene::{
        SceneFields, ScenePosition, find_scene, insert_scene, part_scene, require_placement_write,
    },
    scene_change::with_scene_hooks,
    timeline::{TimelineKey, find_story_timeline, read_timeline_row, scope_id},
};
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::AppError,
        id::{ChapterId, ContextId, OpId},
    },
    contracts::scene_change::SceneChangeHook,
    foundation::n1_vault::{
        archive::{self, ArchiveOperation},
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};

/// Mã sự kiện của cả lượt tách lẫn lượt hoàn tác.
const PART_SPLIT: &str = "tl.scene_part_split";

/// Cảnh và Chương mà từ đó các phần sang cảnh mới.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartSplit {
    pub context_id: ContextId,
    pub scene_id: Uuid,
    pub chapter_id: ChapterId,
}

/// Payload của lượt tách. Cảnh mới mang ID là `op_id`.
#[derive(Serialize, Deserialize)]
struct Recorded {
    op_id: Uuid,
    request: PartSplit,
    /// Số phần ở lại cảnh cũ.
    kept: i64,
    /// Các phần đã sang cảnh mới, theo thứ tự.
    parts: Vec<Uuid>,
    /// Lượt nhắc ở lại cảnh cũ nên không còn chỉ vào phần đã đi: lượt nhắc và phần cũ.
    mentions: Vec<(Uuid, Uuid)>,
}

/// Payload của lượt hoàn tác.
#[derive(Serialize, Deserialize)]
struct Undone {
    op_id: Uuid,
    undo_of: Uuid,
    scene_id: Uuid,
}

fn state_conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}

/// Tách phần ở `chapter_id` cùng mọi phần sau nó thành một cảnh mới chưa có tên, loại và Arc. Tóm tắt,
/// hồ sơ, ý và giờ ở lại cảnh cũ. Trả ID cảnh mới, bằng `op_id`. Gửi lại cùng `op_id` trả kết quả cũ.
///
/// Trả `input.invalid` (`chapter_id`) khi cảnh không có phần ở Chương đó hoặc phần đầu không ở Chương
/// đứng trước, `conflict.state` khi một phần sắp tách đang cần gắn lại, hoặc `op_id` đã dùng cho việc
/// khác hay lượt tách đã hoàn tác, `module.off` khi `tl.lin` tắt, `notfound.*` khi cảnh hay Chương không
/// còn dùng. Lỗi của điểm nối quay lui cả lượt.
pub fn split_scene_parts(
    vault: &Vault,
    op_id: OpId,
    request: PartSplit,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let PartSplit {
            context_id: context,
            scene_id,
            chapter_id,
        } = request;
        let scope = story_scope(tx, context)?;
        if let Some(payload) = event(tx, op_id.0)? {
            let same = serde_json::from_str::<Recorded>(&payload)
                .is_ok_and(|done| done.request == request);
            return if same && !is_undone(tx, op_id.0)? {
                Ok(op_id.0)
            } else {
                Err(state_conflict("Operation id was used for another request"))
            };
        }
        if find_scene(tx, context, op_id.0)?.is_some() {
            return Err(state_conflict("Scene op_id already used"));
        }
        let timeline = part_scene(tx, context, scene_id)?;
        let volume_id = chapter_volume(tx, context, chapter_id)?;
        require_placement_write(tx, scope, volume_id)?;
        let parts = list(tx, context, scene_id)?;
        let (stay, moved) = parts.split_at(parts_before(tx, context, &parts, chapter_id)?);
        for part in moved {
            require_closed(tx, part.key)?;
        }
        let timeline = match timeline {
            Some(timeline_id) => read_timeline_row(
                tx,
                TimelineKey {
                    context_id: context,
                    timeline_id,
                },
            )?,
            // Cảnh cũ của Truyện có thể chưa mang `timeline_id`.
            None => find_story_timeline(tx, context)?.ok_or_else(super::not_found)?,
        };
        with_scene_hooks(
            tx,
            context,
            now,
            hooks,
            |tx| {
                let fields = SceneFields {
                    title: "",
                    summary: None,
                    type_code: None,
                };
                let position = ScenePosition {
                    volume_id,
                    before_scene_id: None,
                };
                let scene = insert_scene(tx, timeline, scope, op_id, fields, position, now)?;
                let mentions = release_mentions(tx, context, moved)?;
                for (part, order) in moved.iter().zip(1_i64..) {
                    place_part(tx, part.key, scene, order)?;
                }
                breakpoint!("m4.part_split.before_event");
                let recorded = Recorded {
                    op_id: op_id.0,
                    request,
                    kept: part_count(stay)?,
                    parts: moved.iter().map(|part| part.key.part_id).collect(),
                    mentions,
                };
                record(tx, scope_id(scope), context, scene, &recorded, now)?;
                Ok(scene)
            },
            |_, &scene| Ok(vec![scene, scene_id]),
        )
    })
}

/// Hoàn tác lượt tách `target`: các phần và lượt nhắc về cảnh cũ, cảnh mới vào Lưu trữ với `op_id` là
/// lượt cất, kèm mọi điều tác giả đã ghi thêm vào nó. Trả ID cảnh cũ. Gửi lại cùng `op_id` trả kết quả cũ.
///
/// `target` không phải lượt tách, đã hoàn tác, hoặc một trong hai cảnh đã thêm, bớt phần, đã vào Lưu trữ
/// hay có phần đang cần gắn lại trả `conflict.state`.
pub fn undo_split_scene_parts(
    vault: &Vault,
    op_id: OpId,
    target: OpId,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        if let Some(payload) = event(tx, op_id.0)? {
            return match serde_json::from_str::<Undone>(&payload) {
                Ok(done) if done.undo_of == target.0 => Ok(done.scene_id),
                _ => Err(state_conflict("Operation id was used for another request")),
            };
        }
        let recorded = event(tx, target.0)?
            .and_then(|payload| serde_json::from_str::<Recorded>(&payload).ok())
            .ok_or_else(|| state_conflict("Operation is not a scene part split"))?;
        if is_undone(tx, target.0)? {
            return Err(state_conflict("Scene part split is already undone"));
        }
        let PartSplit {
            context_id: context,
            scene_id,
            ..
        } = recorded.request;
        let scope = story_scope(tx, context)?;
        for scene in [scene_id, target.0] {
            part_scene(tx, context, scene).map_err(|error| {
                if error.code.starts_with("notfound.") {
                    state_conflict("Scene is no longer in use")
                } else {
                    error
                }
            })?;
        }
        let moved = list(tx, context, target.0)?;
        if part_count(&list(tx, context, scene_id)?)? != recorded.kept
            || !moved
                .iter()
                .map(|part| part.key.part_id)
                .eq(recorded.parts.iter().copied())
        {
            return Err(state_conflict("Scene parts changed after the split"));
        }
        for part in &moved {
            require_closed(tx, part.key)?;
        }
        with_scene_hooks(
            tx,
            context,
            now,
            hooks,
            |tx| {
                release_mentions(tx, context, &moved)?;
                for (part, order) in moved.iter().zip(recorded.kept + 1..) {
                    place_part(tx, part.key, scene_id, order)?;
                }
                let mut back = tx.prepare(
                    "UPDATE tl_mentions SET scene_part_id = ?2
                     WHERE mention_id = ?1 AND scene_id = ?3 AND scene_part_id IS NULL",
                )?;
                for (mention, part) in &recorded.mentions {
                    back.execute([mention, part, &scene_id].map(Uuid::as_bytes))?;
                }
                archive::archive(
                    tx,
                    &ArchiveOperation {
                        op_id,
                        root_object_id: target.0,
                        reason: None,
                        now,
                    },
                    &[],
                )?;
                let done = Undone {
                    op_id: op_id.0,
                    undo_of: target.0,
                    scene_id,
                };
                record(tx, scope_id(scope), context, target.0, &done, now)?;
                Ok(scene_id)
            },
            |_, &scene| Ok(vec![target.0, scene]),
        )
    })
}

fn part_count(parts: &[ScenePart]) -> Result<i64, AppError> {
    i64::try_from(parts.len()).map_err(|_| AppError::new("internal.bug"))
}

/// Số phần đứng trước phần đầu tiên ở `chapter`. Chỉ nhận khi phần đầu của cảnh ở Chương đứng trước.
fn parts_before(
    conn: &Connection,
    context: ContextId,
    parts: &[ScenePart],
    chapter: ChapterId,
) -> Result<usize, AppError> {
    let mut place = conn.prepare(
        "SELECT d.chapter_id = ?3, (p.sort_key, p.chapter_id) < (c.sort_key, c.chapter_id)
         FROM text_anchors a
         JOIN chapter_docs d ON d.context_id = ?1 AND d.doc_id = a.doc_id AND d.role_code IN ('main', 'part')
         JOIN chapter_placements p ON p.context_id = ?1 AND p.chapter_id = d.chapter_id
         JOIN chapter_placements c ON c.context_id = ?1 AND c.chapter_id = ?3
         WHERE a.anchor_id = ?2",
    )?;
    let mut follows = None;
    for (index, part) in parts.iter().enumerate() {
        let Some((anchor, _)) = part.prose else {
            continue;
        };
        let found: Option<(bool, bool)> = place
            .query_row(
                params![context.to_bytes(), anchor.as_bytes(), chapter.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        // Phần đầu không còn Chương nào thì không đứng sau Chương đang xét.
        let (here, before) = found.unwrap_or((false, true));
        if !*follows.get_or_insert(before) {
            break;
        }
        if here {
            return Ok(index);
        }
    }
    Err(invalid("chapter_id"))
}

fn place_part(tx: &Transaction<'_>, key: PartKey, scene: Uuid, order: i64) -> Result<(), AppError> {
    tx.prepare_cached(
        "UPDATE tl_scene_parts SET scene_id = ?3, part_order = ?4
         WHERE context_id = ?1 AND scene_part_id = ?2",
    )?
    .execute(params![
        key.context_id.to_bytes(),
        key.part_id.as_bytes(),
        scene.as_bytes(),
        order
    ])?;
    Ok(())
}

/// Lượt nhắc ở lại cảnh đang giữ nó, nên thôi chỉ vào phần sắp đi. Trả từng lượt nhắc và phần cũ.
fn release_mentions(
    tx: &Transaction<'_>,
    context: ContextId,
    parts: &[ScenePart],
) -> Result<Vec<(Uuid, Uuid)>, AppError> {
    let mut release = tx.prepare(
        "UPDATE tl_mentions SET scene_part_id = NULL
         WHERE context_id = ?1 AND scene_id = ?2 AND scene_part_id = ?3 RETURNING mention_id",
    )?;
    let mut released = Vec::new();
    for part in parts {
        let part_id = part.key.part_id;
        let args = params![
            context.to_bytes(),
            part.scene_id.as_bytes(),
            part_id.as_bytes()
        ];
        for mention in release.query_map(args, |row| row.get(0).map(Uuid::from_bytes))? {
            released.push((mention?, part_id));
        }
    }
    Ok(released)
}

fn event(conn: &Connection, op_id: Uuid) -> Result<Option<String>, AppError> {
    Ok(conn
        .query_row(
            "SELECT payload FROM core_events
             WHERE event_kind = ?1 AND json_extract(payload, '$.op_id') = ?2",
            params![PART_SPLIT, op_id.to_string()],
            |row| row.get(0),
        )
        .optional()?)
}

fn is_undone(conn: &Connection, op_id: Uuid) -> Result<bool, AppError> {
    Ok(conn
        .prepare(
            "SELECT 1 FROM core_events
             WHERE event_kind = ?1 AND json_extract(payload, '$.undo_of') = ?2",
        )?
        .exists(params![PART_SPLIT, op_id.to_string()])?)
}

fn record(
    tx: &Transaction<'_>,
    scope: Uuid,
    context: ContextId,
    scene: Uuid,
    payload: &impl Serialize,
    now: UtcMs,
) -> Result<(), AppError> {
    let payload = serde_json::to_value(payload).map_err(|_| AppError::new("internal.bug"))?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: PART_SPLIT,
            scope_id: Some(scope),
            context_id: Some(context.0),
            object_id: Some(scene),
            object_kind: Some(SCENE_KIND),
            payload: Some(&payload),
        },
        now,
    )?;
    Ok(())
}
