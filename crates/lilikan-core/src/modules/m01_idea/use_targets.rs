//! Đọc nơi dùng đang gắn kèm tên đích và chỗ mở, trong một ảnh chụp.
use std::collections::HashMap;

use rusqlite::Transaction;
use uuid::Uuid;

use super::{commands::IdeaUseItem, idea_target, link_target::MAIN_DOCS, uses::IdeaUseTargetState};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId, StoryId},
    },
    contracts::timeline::v1::{SceneGetRequest, TimelineProvider},
};

/// Trần một lô của `scene_get` (hợp đồng timeline.v1).
const SCENE_BATCH: usize = 500;

/// Các lượt đang gắn theo lúc gắn. Ý không tồn tại trả `notfound.object`.
pub(super) fn read_linked(
    tx: &Transaction<'_>,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    idea_id: Uuid,
) -> Result<Vec<IdeaUseItem>, AppError> {
    idea_target(tx, idea_id)?;
    // Số Chương và Doc chính theo cùng điều kiện với N2 `read_chapters`. Doc đã dời sang
    // ngữ cảnh khác không còn ở `doc_heads` của lượt dùng nên không có chỗ mở. Lượt ghi theo Doc
    // chính của một Chương đọc ra là lượt ở Chương đó.
    let mut statement = tx.prepare(&format!(
        "WITH {MAIN_DOCS}, linked AS (
            SELECT w.use_id, w.context_id, w.use_code, w.created_utc_ms,
                   coalesce(m.chapter_id, w.target_id) AS target_id,
                   iif(m.chapter_id IS NULL, w.target_kind, 'chapter') AS target_kind
            FROM idea_uses w
            LEFT JOIN main_docs m ON w.target_kind = 'doc' AND m.context_id = w.context_id
                                 AND m.doc_id = w.target_id
            WHERE w.idea_id = ?1 AND w.detached_utc_ms IS NULL
         ), numbered AS MATERIALIZED (
            SELECT p.context_id, c.chapter_id,
                   CASE k.numbering
                     WHEN 'main_seq' THEN COUNT(*) FILTER (WHERE k.numbering = 'main_seq') OVER story
                     WHEN 'own_seq' THEN COUNT(*) OVER kind
                   END AS chapter_no
            FROM chapter_placements p
            JOIN chapters c ON c.chapter_id = p.chapter_id
            JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
            JOIN objects o ON o.object_id = c.chapter_id
            LEFT JOIN volumes v ON v.volume_id = p.volume_id
            LEFT JOIN objects vo ON vo.object_id = v.volume_id
            WHERE p.context_id IN (SELECT context_id FROM linked WHERE target_kind = 'chapter')
              AND c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
              AND (p.volume_id IS NULL
                   OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
            WINDOW story AS (PARTITION BY p.context_id ORDER BY p.sort_key, c.chapter_id),
                   kind AS (PARTITION BY p.context_id, c.kind_id ORDER BY p.sort_key, c.chapter_id)
         )
         SELECT u.use_id, u.target_id, u.target_kind, u.use_code, o.presence,
                -- Cất cả Truyện không đổi trạng thái của Chương, cảnh bên trong (P-G31).
                CASE WHEN scope.lifecycle = 'archived' THEN 'archived' ELSE o.lifecycle END,
                COALESCE(c.title, d.title), n.chapter_no, s.story_id, s.title, u.context_id,
                CASE u.target_kind
                  WHEN 'chapter' THEN (
                    SELECT m.doc_id FROM chapter_docs m
                    WHERE m.context_id = u.context_id AND m.chapter_id = u.target_id
                      AND m.role_code = 'main'
                    ORDER BY m.position, m.doc_id LIMIT 1)
                  WHEN 'doc' THEN (
                    SELECT h.doc_id FROM doc_heads h
                    WHERE h.context_id = u.context_id AND h.doc_id = u.target_id)
                END,
                u.created_utc_ms
         FROM linked u
         JOIN contexts x ON x.context_id = u.context_id
         LEFT JOIN stories s ON s.story_id = x.scope_id
         LEFT JOIN objects scope ON scope.object_id = x.scope_id
         LEFT JOIN objects o ON o.object_id = u.target_id AND o.kind = u.target_kind
         LEFT JOIN chapters c ON u.target_kind = 'chapter' AND c.chapter_id = u.target_id
         LEFT JOIN docs d ON u.target_kind = 'doc' AND d.doc_id = u.target_id
         LEFT JOIN numbered n ON n.context_id = u.context_id AND n.chapter_id = u.target_id
         ORDER BY u.created_utc_ms, u.use_id"
    ))?;
    let mut items = statement
        .query_map([idea_id.as_bytes()], |row| {
            let presence: Option<String> = row.get(4)?;
            let lifecycle: Option<String> = row.get(5)?;
            let target_state =
                IdeaUseTargetState::from_registry(presence.as_deref(), lifecycle.as_deref());
            let doc: Option<[u8; 16]> = row.get(11)?;
            Ok(IdeaUseItem {
                use_id: Uuid::from_bytes(row.get(0)?),
                target_id: Uuid::from_bytes(row.get(1)?),
                target_kind: row.get(2)?,
                use_code: row.get(3)?,
                target_state,
                target_title: row.get(6)?,
                chapter_no: row.get(7)?,
                story_id: row.get::<_, Option<_>>(8)?.map(StoryId::from_bytes),
                story_title: row.get(9)?,
                context_id: ContextId::from_bytes(row.get(10)?),
                open_doc_id: doc
                    .filter(|_| target_state == IdeaUseTargetState::Available)
                    .map(DocId::from_bytes),
                created_utc_ms: row.get(12)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    name_scenes(tx, timeline, &mut items)?;
    Ok(items)
}

/// Tên các cảnh của một ngữ cảnh qua `timeline.v1`. Timeline tắt không làm mất lượt dùng, chỉ không
/// đọc được tên cảnh; cảnh không còn thì không có trong kết quả.
pub(super) fn scene_titles<'tx>(
    tx: &Transaction<'tx>,
    timeline: &impl TimelineProvider<Transaction<'tx>>,
    context_id: ContextId,
    ids: Vec<Uuid>,
) -> Result<HashMap<Uuid, String>, AppError> {
    let mut titles = HashMap::new();
    for batch in ids.chunks(SCENE_BATCH) {
        let request = SceneGetRequest {
            context_id,
            ids: batch.to_vec(),
        };
        match timeline.scene_get(tx, request) {
            Ok(found) => {
                titles.extend(
                    found
                        .scenes
                        .into_iter()
                        .map(|scene| (scene.id, scene.title)),
                );
            }
            Err(error) if error.code == "contract.provider_off" => break,
            Err(error) => return Err(error),
        }
    }
    Ok(titles)
}

/// Điền tên cảnh qua `timeline.v1`, một lô cho mỗi ngữ cảnh.
fn name_scenes(
    tx: &Transaction<'_>,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    items: &mut [IdeaUseItem],
) -> Result<(), AppError> {
    let mut wanted: HashMap<ContextId, Vec<Uuid>> = HashMap::new();
    for item in items.iter().filter(|item| item.target_kind == "tl_scene") {
        wanted
            .entry(item.context_id)
            .or_default()
            .push(item.target_id);
    }
    let mut titles = HashMap::new();
    for (context_id, ids) in wanted {
        titles.extend(
            scene_titles(tx, timeline, context_id, ids)?
                .into_iter()
                .map(|(id, title)| ((context_id, id), title)),
        );
    }
    for item in items.iter_mut() {
        if let Some(title) = titles.remove(&(item.context_id, item.target_id)) {
            item.target_title = Some(title);
        }
    }
    Ok(())
}
