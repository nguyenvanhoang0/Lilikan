//! Tên mệnh đề và chỗ của lượt cho việc Cần xử lý.
use crate::{
    common::{error::AppError, id::ChapterId},
    foundation::n2_library::{
        ReviewItemPlaces, ReviewItemRef, ReviewPlace, ReviewScenePlaces, ReviewTarget,
        ReviewTargetNames, ReviewTitles, optional_id, review_rows, review_titles,
    },
};
use rusqlite::Connection;
use std::collections::HashMap;
use uuid::Uuid;

/// Đọc theo lô câu hỏi của mệnh đề trong giao dịch của N2.
pub struct PropositionReviewNames;

impl ReviewTargetNames for PropositionReviewNames {
    fn kind(&self) -> &str {
        "prop_proposition"
    }
    fn titles(
        &self,
        conn: &Connection,
        targets: &[ReviewTarget],
    ) -> Result<ReviewTitles, AppError> {
        review_titles(
            conn,
            targets,
            "SELECT ctx,id,question FROM targets
             JOIN prop_propositions ON proposition_id=id AND context_id=ctx",
        )
    }
}

/// Chỗ của lượt mất cảnh và của lượt đầu tiên đổi nhãn sau khi dời. Cảnh do Timeline trả lời qua N2.
pub struct PropositionReviewPlaces<'a>(pub &'a dyn ReviewScenePlaces);

impl ReviewItemPlaces for PropositionReviewPlaces<'_> {
    fn kinds(&self) -> &[&str] {
        &["turn_orphaned", "prop_shift_impact"]
    }
    fn places(
        &self,
        conn: &Connection,
        items: &[&ReviewItemRef],
    ) -> Result<HashMap<Uuid, ReviewPlace>, AppError> {
        let turns = items.iter().filter_map(|i| {
            // Việc gom nhiều mệnh đề thì đứng ở mệnh đề đầu, cũng là đích mở của nó.
            let source = i.payload.pointer("/propositions/0").unwrap_or(&i.payload);
            let turn = Uuid::parse_str(source.get("turn_id")?.as_str()?).ok()?;
            Some((i.item_id, i.scope_id, i.context_id, turn))
        });
        let turns = review_rows(
            conn,
            turns,
            "SELECT t.item,p.chapter_id,p.scene_id FROM targets t
             JOIN prop_turns p ON p.turn_id=t.id AND p.context_id=t.ctx",
            |r| {
                Ok((
                    Uuid::from_bytes(r.get(0)?),
                    (optional_id(r, 1)?.map(ChapterId), optional_id(r, 2)?),
                ))
            },
        )?
        .into_iter()
        .collect::<HashMap<_, _>>();
        let scene_of = |i: &ReviewItemRef| Some((i.context_id?, turns.get(&i.item_id)?.1?));
        let scenes: Vec<_> = items.iter().filter_map(|i| scene_of(i)).collect();
        let scenes = self.0.scene_places(conn, &scenes)?;
        Ok(items
            .iter()
            .filter_map(|i| {
                let (stored, _) = turns.get(&i.item_id)?;
                let scene = scene_of(i).and_then(|key| scenes.get(&key));
                let place = ReviewPlace {
                    // Cảnh đã xóa hẳn thì còn Chương lưu ở lượt.
                    chapter_id: scene.and_then(|s| s.chapter_id).or(*stored),
                    volume_id: scene.and_then(|s| s.volume_id),
                    record_label: scene.map(|s| s.title.clone()),
                    reason_code: None,
                };
                Some((i.item_id, place))
            })
            .collect())
    }
}
