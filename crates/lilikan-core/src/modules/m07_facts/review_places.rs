//! Chỗ của dữ kiện bị lượt dời mốc làm lệch: Chương của biên gây ra việc và tên thuộc tính.
use super::{Bound, storage};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId},
    },
    contracts::wiki::v1::{AttributeDefinitionsRequest, WikiProvider},
    foundation::n2_library::{
        ReviewItemPlaces, ReviewItemRef, ReviewPlace, ReviewScenePlaces, live_chapters, review_rows,
    },
};
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use uuid::Uuid;

/// Mã trường do tác giả tạo mở đầu như vậy. Trường có sẵn thì màn tự ghép chữ từ mã.
const CUSTOM_CODE: &str = "u_";
/// Cỡ lô của cổng Wiki.
const CODES: usize = 200;

/// Cảnh do Timeline, tên thuộc tính do Wiki trả lời.
pub struct FactReviewPlaces<'a> {
    pub scenes: &'a dyn ReviewScenePlaces,
    pub wiki: &'a dyn WikiProvider<Connection>,
}

impl FactReviewPlaces<'_> {
    // Wiki tắt hay thiếu định nghĩa thì vắng, bên gọi dùng mã.
    fn labels(
        &self,
        conn: &Connection,
        items: &[&ReviewItemRef],
    ) -> HashMap<(Uuid, String), String> {
        let mut codes = BTreeMap::<_, BTreeSet<_>>::new();
        for item in items {
            if let Some(code) = code(item).filter(|code| code.starts_with(CUSTOM_CODE)) {
                codes
                    .entry(item.scope_id)
                    .or_default()
                    .insert(code.to_owned());
            }
        }
        let mut labels = HashMap::new();
        for (scope_id, codes) in codes {
            for batch in codes.into_iter().collect::<Vec<_>>().chunks(CODES) {
                let request = AttributeDefinitionsRequest {
                    scope_id,
                    codes: batch.to_vec(),
                };
                let Ok(found) = self.wiki.attribute_definitions(conn, request) else {
                    break;
                };
                labels.extend(
                    found
                        .items
                        .into_iter()
                        .map(|d| ((scope_id, d.code), d.label)),
                );
            }
        }
        labels
    }
}

fn code(item: &ReviewItemRef) -> Option<&str> {
    item.payload.get("attribute_code")?.as_str()
}

impl ReviewItemPlaces for FactReviewPlaces<'_> {
    fn kinds(&self) -> &[&str] {
        &["moc_shift_impact"]
    }
    fn places(
        &self,
        conn: &Connection,
        items: &[&ReviewItemRef],
    ) -> Result<HashMap<Uuid, ReviewPlace>, AppError> {
        let facts = items.iter().filter_map(|i| {
            let fact = Uuid::parse_str(i.payload.get("fact_id")?.as_str()?).ok()?;
            Some((i.item_id, i.scope_id, i.context_id, fact))
        });
        let bounds: HashMap<_, _> = review_rows(
            conn,
            facts,
            &format!(
                "SELECT t.item,f.start_mode,f.start_chapter_id,f.start_scene_id,
                   f.end_mode,f.end_chapter_id,f.end_scene_id
                 FROM targets t CROSS JOIN moc_fact_states f ON f.fact_id=t.id AND f.context_id=t.ctx
                 WHERE {}",
                storage::READABLE
            ),
            |r| {
                let bounds = [storage::decode(r, 1)?, storage::decode(r, 4)?];
                Ok((Uuid::from_bytes(r.get(0)?), bounds))
            },
        )?
        .into_iter()
        .collect();
        let on_bounds = |i: &ReviewItemRef| {
            let ctx = i.context_id;
            let bounds = bounds.get(&i.item_id).copied().into_iter().flatten();
            bounds.filter_map(move |b| Some((ctx?, b)))
        };
        let scenes: Vec<_> = items
            .iter()
            .flat_map(|i| on_bounds(i))
            .filter_map(|(ctx, b)| match b {
                Bound::Scene(scene) => Some((ctx, scene)),
                _ => None,
            })
            .collect();
        let scenes = self.scenes.scene_places(conn, &scenes)?;
        let chapter = |ctx: ContextId, b: Bound| -> Option<ChapterId> {
            match b {
                Bound::Chapter(chapter) => Some(chapter),
                Bound::Scene(scene) => scenes.get(&(ctx, scene))?.chapter_id,
                _ => None,
            }
        };
        let chapters: HashSet<_> = items
            .iter()
            .flat_map(|i| on_bounds(i))
            .filter_map(|(ctx, b)| Some((ctx, chapter(ctx, b)?)))
            .collect();
        let live = live_chapters(conn, &chapters)?;
        // Cùng nghĩa với `boundary_missing` ở `shift.rs`: Chương hay cảnh không còn trong mạch.
        let missing = |ctx: ContextId, b: Bound| match b {
            Bound::Chapter(_) | Bound::Scene(_) => {
                let cut = matches!(b, Bound::Scene(scene)
                    if scenes.get(&(ctx, scene)).is_none_or(|s| !s.active));
                cut || chapter(ctx, b).is_none_or(|c| !live.contains(&(ctx, c)))
            }
            _ => false,
        };
        let labels = self.labels(conn, items);
        Ok(items
            .iter()
            .map(|i| {
                let known: Vec<_> = on_bounds(i)
                    .filter(|(_, b)| matches!(b, Bound::Chapter(_) | Bound::Scene(_)))
                    .collect();
                // Lý do khác thì do cả hai biên, lấy biên đầu.
                let lost = i.payload["reason"] == "boundary_missing";
                let cause = known
                    .iter()
                    .find(|(ctx, b)| lost && missing(*ctx, *b))
                    .or(known.first());
                let code = code(i);
                let label = code.and_then(|code| labels.get(&(i.scope_id, code.to_owned())));
                let place = ReviewPlace {
                    chapter_id: cause.and_then(|(ctx, b)| chapter(*ctx, *b)),
                    volume_id: cause.and_then(|(ctx, b)| match b {
                        Bound::Scene(scene) => scenes.get(&(*ctx, *scene))?.volume_id,
                        _ => None,
                    }),
                    record_label: label.map(String::as_str).or(code).map(str::to_owned),
                    reason_code: None,
                };
                (i.item_id, place)
            })
            .collect())
    }
}
