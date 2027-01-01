//! Chỗ của cảnh cho việc Cần xử lý, đọc cả khi Timeline tắt vì việc của nó vẫn còn trong danh sách.
use super::TimelineReviewNames;
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, VolumeId},
    },
    foundation::n2_library::{
        ArchivedScene, ReviewItemPlaces, ReviewItemRef, ReviewPlace, ReviewScenePlaces,
        ReviewTarget, ScenePlace, ScenePlaces, optional_id, review_rows, review_values,
    },
};
use rusqlite::Connection;
use std::collections::HashMap;
use uuid::Uuid;

impl ReviewScenePlaces for TimelineReviewNames {
    fn scene_places(
        &self,
        conn: &Connection,
        scenes: &[(ContextId, Uuid)],
    ) -> Result<ScenePlaces, AppError> {
        let keys = scenes.iter().map(|&(ctx, id)| (id, id, Some(ctx), id));
        // Chương theo phần bản văn đầu, như thứ tự kể ở `reader.rs`.
        let rows = review_rows(
            conn,
            keys,
            "SELECT DISTINCT t.ctx,t.id,s.title,d.chapter_id,coalesce(dp.volume_id,s.volume_id),
               s.planning_code<>'cut' AND o.lifecycle='active' AND o.presence='present'
             FROM targets t JOIN tl_scenes s ON s.context_id=t.ctx AND s.scene_id=t.id
             JOIN objects o ON o.object_id=s.scene_id
             LEFT JOIN text_anchors a ON a.anchor_id=(
               SELECT prose_anchor_id FROM tl_scene_parts
               WHERE context_id=t.ctx AND scene_id=t.id AND prose_anchor_id IS NOT NULL
               ORDER BY part_order,scene_part_id LIMIT 1)
             LEFT JOIN chapter_docs d ON d.context_id=t.ctx AND d.doc_id=a.doc_id
               AND d.role_code IN ('main','part')
             LEFT JOIN doc_placements dp ON dp.context_id=t.ctx AND dp.doc_id=a.doc_id",
            |r| {
                let key = (
                    ContextId::from_bytes(r.get(0)?),
                    Uuid::from_bytes(r.get(1)?),
                );
                let place = ScenePlace {
                    title: r.get(2)?,
                    chapter_id: optional_id(r, 3)?.map(ChapterId),
                    volume_id: optional_id(r, 4)?.map(VolumeId),
                    active: r.get(5)?,
                };
                Ok((key, place))
            },
        )?;
        Ok(rows.into_iter().collect())
    }
}

impl TimelineReviewNames {
    /// Tóm tắt, chỗ cũ và Timeline độc lập của các cảnh ở Lưu trữ (P-G31 ca 14).
    pub(super) fn read_archived_scenes(
        &self,
        conn: &Connection,
        targets: &[ReviewTarget],
    ) -> Result<HashMap<ReviewTarget, ArchivedScene>, AppError> {
        let keys: Vec<_> = targets
            .iter()
            .filter_map(|&(ctx, id)| Some((ctx?, id)))
            .collect();
        let places = self.scene_places(conn, &keys)?;
        review_values(
            conn,
            targets,
            "SELECT ctx,id,nullif(trim(s.summary),''),
               CASE WHEN t.timeline_kind='standalone' THEN t.name END
             FROM targets JOIN tl_scenes s ON s.scene_id=id AND s.context_id=ctx
             LEFT JOIN tl_timelines t ON t.context_id=s.context_id AND t.timeline_id=s.timeline_id",
            |r| {
                let key = (
                    ContextId::from_bytes(r.get(0)?),
                    Uuid::from_bytes(r.get(1)?),
                );
                let place = places.get(&key);
                Ok(ArchivedScene {
                    summary: r.get(2)?,
                    chapter_id: place.and_then(|place| place.chapter_id),
                    volume_id: place.and_then(|place| place.volume_id),
                    timeline: r.get(3)?,
                })
            },
        )
    }
}

impl ReviewItemPlaces for TimelineReviewNames {
    fn kinds(&self) -> &[&str] {
        &["scene_missing_time", "anchor_relink"]
    }
    fn places(
        &self,
        conn: &Connection,
        items: &[&ReviewItemRef],
    ) -> Result<HashMap<Uuid, ReviewPlace>, AppError> {
        let scenes: Vec<_> = items
            .iter()
            .filter_map(|i| Some((i.context_id?, i.target_id?)))
            .collect();
        let scenes = self.scene_places(conn, &scenes)?;
        let mut places: HashMap<_, _> = items
            .iter()
            .filter_map(|i| {
                let scene = scenes.get(&(i.context_id?, i.target_id?))?;
                let place = ReviewPlace {
                    chapter_id: scene.chapter_id,
                    volume_id: scene.volume_id,
                    record_label: Some(scene.title.clone()),
                    reason_code: None,
                };
                Some((i.item_id, place))
            })
            .collect();
        // Cảnh có thể nằm ở nhiều Chương: việc gắn lại theo Doc của chính neo bị mất.
        // Doc không còn chỗ thì giữ chỗ của cảnh.
        let anchors = items.iter().filter_map(|i| {
            let anchor = i.dedupe_key.strip_prefix("anchor:")?;
            Some((
                i.item_id,
                i.scope_id,
                i.context_id,
                Uuid::parse_str(anchor).ok()?,
            ))
        });
        let lost = review_rows(
            conn,
            anchors,
            "SELECT t.item,d.chapter_id,dp.volume_id,
               (SELECT i.issue_code FROM review_queue q
                JOIN tl_scene_parts p ON p.context_id=t.ctx AND p.scene_id=q.target_id
                JOIN tl_anchor_issues i ON i.context_id=t.ctx AND i.scene_part_id=p.scene_part_id
                WHERE q.item_id=t.item AND i.original_anchor_id=t.id
                ORDER BY i.resolved_utc_ms IS NULL DESC,i.created_utc_ms DESC,i.issue_id LIMIT 1)
             FROM targets t LEFT JOIN text_anchors a ON a.anchor_id=t.id
             LEFT JOIN chapter_docs d ON d.context_id=t.ctx AND d.doc_id=a.doc_id
             LEFT JOIN doc_placements dp ON dp.context_id=t.ctx AND dp.doc_id=a.doc_id",
            |r| {
                Ok((
                    Uuid::from_bytes(r.get(0)?),
                    optional_id(r, 1)?.map(ChapterId),
                    optional_id(r, 2)?.map(VolumeId),
                    r.get::<_, Option<String>>(3)?,
                ))
            },
        )?;
        for (item, chapter, volume, reason) in lost {
            let place = places.entry(item).or_default();
            place.reason_code = reason;
            if chapter.is_some() || volume.is_some() {
                (place.chapter_id, place.volume_id) = (chapter, volume);
            }
        }
        Ok(places)
    }
}
