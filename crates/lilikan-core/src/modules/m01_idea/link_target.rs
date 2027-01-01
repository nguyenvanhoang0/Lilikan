//! Đích của lượt dùng khi đọc theo Chương (P-G75).
//!
//! Chương và Doc chính của nó là một đích: bản thảo gắn ý rồi «Tạo Chương» thì lượt dùng vẫn ghi theo
//! Doc. Chỉ đổi cách đọc, không ghi lại dòng nào. Lọc theo Chương thì tính cả cảnh của Chương đó.

use std::collections::{BTreeMap, HashMap};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::{commands::IdeaSummary, root_context, use_targets::scene_titles};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId},
    },
    contracts::timeline::v1::{NarrativeUnitsRequest, TimelineProvider},
};

/// Doc chính của mỗi Chương: Doc `main` đứng đầu, như chỗ mở của nơi dùng. Bảng không chặn hai Doc
/// `main` ở một Chương.
pub(super) const MAIN_DOCS: &str = "main_docs AS (
    SELECT m.context_id, m.chapter_id, m.doc_id FROM chapter_docs m
    WHERE m.role_code = 'main' AND NOT EXISTS (
        SELECT 1 FROM chapter_docs e
        WHERE e.context_id = m.context_id AND e.chapter_id = m.chapter_id AND e.role_code = 'main'
          AND (e.position, e.doc_id) < (m.position, m.doc_id)))";

/// Mọi ID chỉ cùng một đích với `target_id`: chính nó, rồi Chương hoặc Doc chính tương ứng.
pub(super) fn same_target(conn: &Connection, target_id: Uuid) -> Result<Vec<Uuid>, AppError> {
    let mut ids = vec![target_id];
    let mut pairs = conn.prepare(&format!(
        "WITH {MAIN_DOCS}
         SELECT CASE WHEN chapter_id = ?1 THEN doc_id ELSE chapter_id END
         FROM main_docs WHERE chapter_id = ?1 OR doc_id = ?1"
    ))?;
    for id in pairs.query_map([target_id.as_bytes()], |row| {
        row.get(0).map(Uuid::from_bytes)
    })? {
        ids.push(id?);
    }
    Ok(ids)
}

/// Danh sách ID để so trong SQL: `cột IN (SELECT unhex(value) FROM json_each(?))`.
pub(super) fn id_list(ids: &[Uuid]) -> String {
    json!(
        ids.iter()
            .map(|id| id.simple().to_string())
            .collect::<Vec<_>>()
    )
    .to_string()
}

/// Đích của một lượt lọc danh sách ý.
pub(super) struct ListTarget {
    /// Mọi đích được tính, gồm cả cảnh của Chương.
    pub(super) ids: Vec<Uuid>,
    /// Số ID đầu tiên của `ids` là chính đích, phần sau là cảnh.
    direct: usize,
    chapter: Option<(ContextId, ChapterId)>,
}

impl ListTarget {
    /// Timeline tắt thì chỉ còn chính đích.
    pub(super) fn read<'tx>(
        tx: &Transaction<'tx>,
        timeline: &impl TimelineProvider<Transaction<'tx>>,
        target_id: Uuid,
    ) -> Result<Self, AppError> {
        let mut ids = same_target(tx, target_id)?;
        let direct = ids.len();
        let mut chapter = None;
        let mut find = tx.prepare("SELECT story_id FROM chapters WHERE chapter_id = ?1")?;
        for id in &ids {
            let story = find
                .query_row([id.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))
                .optional()?;
            if let Some(story) = story {
                chapter = root_context(tx, story)?.map(|context| (context, ChapterId(*id)));
                break;
            }
        }
        if let Some((context, chapter_id)) = chapter {
            match timeline.scenes_of_chapters(tx, context, &[chapter_id]) {
                Ok(scenes) => ids.extend(scenes),
                Err(error) if error.code == "contract.provider_off" => {}
                Err(error) => return Err(error),
            }
        }
        Ok(Self {
            ids,
            direct,
            chapter,
        })
    }

    /// Ghi tên cảnh vào những ý chỉ gắn qua cảnh. Gắn nhiều cảnh thì lấy cảnh được kể trước.
    pub(super) fn name_scenes<'tx>(
        &self,
        tx: &Transaction<'tx>,
        timeline: &impl TimelineProvider<Transaction<'tx>>,
        items: &mut [IdeaSummary],
    ) -> Result<(), AppError> {
        let (own, scenes) = self.ids.split_at(self.direct);
        let Some((context_id, chapter_id)) = self.chapter.filter(|_| !scenes.is_empty()) else {
            return Ok(());
        };
        let ideas: Vec<_> = items.iter().map(|item| item.id).collect();
        let mut linked = tx.prepare(
            "SELECT DISTINCT idea_id, target_id FROM idea_uses
             WHERE detached_utc_ms IS NULL
               AND idea_id IN (SELECT unhex(value) FROM json_each(?1))
               AND target_id IN (SELECT unhex(value) FROM json_each(?2))",
        )?;
        let mut targets: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for row in linked.query_map(params![id_list(&ideas), id_list(&self.ids)], |row| {
            Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?)))
        })? {
            let (idea, target) = row?;
            targets.entry(idea).or_default().push(target);
        }
        targets.retain(|_, found| !found.iter().any(|id| own.contains(id)));

        let mut order = HashMap::new();
        if targets.values().any(|found| found.len() > 1) {
            let request = NarrativeUnitsRequest {
                context_id,
                from_chapter_id: Some(chapter_id),
                to_chapter_id: Some(chapter_id),
            };
            for unit in timeline.narrative_units(tx, request)? {
                if let Some(scene) = unit.scene_id {
                    order.insert(scene, unit.index);
                }
            }
        }
        // Cảnh không còn trong mạch kể (đã cắt, ở Lưu trữ) đứng sau mọi cảnh còn kể.
        let first: BTreeMap<_, _> = targets
            .into_iter()
            .filter_map(|(idea, found)| {
                let place = |id: &Uuid| (!order.contains_key(id), order.get(id).copied(), *id);
                found
                    .into_iter()
                    .min_by_key(place)
                    .map(|scene| (idea, scene))
            })
            .collect();
        let titles = scene_titles(tx, timeline, context_id, first.values().copied().collect())?;
        for item in items {
            item.via_scene_title = first.get(&item.id).and_then(|id| titles.get(id).cloned());
        }
        Ok(())
    }
}
