//! Đổi điểm bắt đầu của mệnh đề đã có (P-K03).
use super::closings::{ClosingMap, ClosingRecord, stored_record};
use super::turn_read::start_of;
use super::*;

/// Đổi điểm bắt đầu. Đang ở đúng chỗ đích thì thành công, không ghi, kể cả khi `seen` đã cũ, nên
/// gửi lại không cần `op_id`. `seen` là chỗ bên gọi đang thấy, khác hiện trạng trả `conflict.state`.
/// Đã có lượt, kể cả đang tắt, hoặc chỗ đóng đứng trước chỗ mới cũng trả `conflict.state`; lượt
/// hay chỗ đóng không còn vị trí kể thì không chặn. Ghi xong thì tính lại lượt mất cảnh.
/// Chỗ sai trả `input.invalid`, trường `start_chapter_id` hoặc `start_scene_id`. Timeline tắt thì
/// không biết thứ tự cảnh nên đổi sang cảnh khác trả `module.off` (`tl.lin`).
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn set_proposition_start(
    v: &Vault,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
    seen: NarrativePlace,
    place: NarrativePlace,
    now: UtcMs,
) -> Result<(), AppError> {
    change(v, ctx, id, |tx, story| {
        let stored = start_of(tx, ctx, id)?;
        let map = ClosingMap::load(tx, timeline, ctx)?;
        let chapter = map.order.current_chapter(stored.chapter(), stored.scene());
        // Sai Chương của chính cảnh đang lưu là dữ liệu sai, để bước kiểm bên dưới báo.
        if stored.same(place) && (place == stored || place.chapter() == chapter) {
            return Ok(());
        }
        if !stored.same(seen) {
            return Err(conflict(id));
        }
        if place.scene().is_some() && map.order.scenes.is_none() {
            return Err(AppError::new("module.off").with_detail("tl.lin"));
        }
        check_start(tx, timeline, story, ctx, place)?;
        let target = map
            .order
            .position_of(place)
            .ok_or_else(|| invalid("start_chapter_id"))?;
        let mut stmt = tx.prepare_cached(
            "SELECT before_story, chapter_id, scene_id
             FROM prop_turns
             WHERE context_id=?1
             AND proposition_id=?2",
        )?;
        let mut rows = stmt.query(params![ctx.to_bytes(), id.as_bytes()])?;
        while let Some(r) = rows.next()? {
            let turn = map.order.standing(NarrativePlace::read(r, 0)?, &map.active);
            if turn.is_some_and(|turn| turn < target) {
                return Err(conflict(id));
            }
        }
        if let Some(ClosingRecord::Placed(closing)) = stored_record(tx, ctx, id)?
            && map
                .limit(closing.chapter, closing.scene)
                .is_some_and(|limit| limit < target)
        {
            return Err(conflict(id));
        }
        tx.execute(
            "UPDATE prop_propositions
             SET start_chapter_id=?3, start_scene_id=?4, start_scene_kind=?5,
                 start_before_story=?6
             WHERE context_id=?1
             AND proposition_id=?2",
            params![
                ctx.to_bytes(),
                id.as_bytes(),
                place.chapter().map(|c| c.to_bytes()),
                place.scene().map(Uuid::into_bytes),
                place.scene().map(|_| "tl_scene"),
                place.is_before_story()
            ],
        )?;
        shift::forget(tx, ctx, id)?;
        PropositionPlaces {
            timeline,
            hide: None,
        }
        .recalculate(tx, ctx, Some(id), now)
    })
}
