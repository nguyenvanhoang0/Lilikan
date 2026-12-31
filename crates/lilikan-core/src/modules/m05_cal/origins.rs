//! Mốc gốc của Truyện và ngưỡng nhảy thời gian.
use super::event_time::time_changed;
use super::marks::{read_world, stored_world, world_min};
use super::*;
use crate::contracts::timeline::v1::TimelineProvider;

/// Hai mốc gốc và ngưỡng nhảy thời gian của một Truyện. Trường trống là chưa đặt.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoryOrigins {
    /// Thế giới bắt đầu.
    pub world_start: Option<Mark>,
    /// Truyện bắt đầu kể. `before_story` của sự kiện so với mốc này.
    pub narrator: Option<Mark>,
    /// Hai cảnh cách xa hơn số phút này thì không suy giờ cuối của cảnh trước.
    pub gap_threshold_min: Option<f64>,
}

/// Thay cả hai mốc gốc và ngưỡng; mọi trường trống thì xóa hàng. Mốc lưu theo phút thế giới
/// nên sửa lịch không làm mốc dời. Ghi lại đúng giá trị cũ thì không phát sự kiện.
/// Trả `module.off` khi `tl.world` tắt hoặc mốc theo lịch mà `tl.cal` tắt, `input.invalid`
/// khi mốc ngoài miền hoặc ngưỡng không phải số hữu hạn lớn hơn 0, `notfound.object` khi
/// thiếu Truyện hay lịch. Đổi ngưỡng thì xét lại việc thiếu giờ của cảnh trong cùng giao dịch,
/// lỗi đọc mạch kể trả nguyên để bên gọi quay lui.
pub fn set_story_origins<'db>(
    t: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    story_id: StoryId,
    origins: StoryOrigins,
    now: UtcMs,
) -> Result<()> {
    require_feature(t, story_id.0, "tl.world")?;
    let stored = |mark: &Option<Mark>, field| {
        mark.as_ref()
            .map(|mark| world_min(t, story_id.0, mark, field).map(stored_world))
            .transpose()
    };
    let gap = origins.gap_threshold_min;
    if gap.is_some_and(|gap| !gap.is_finite() || gap <= 0.) {
        return Err(invalid("gap_threshold_min", "out_of_range"));
    }
    let new = (
        stored(&origins.world_start, "world_start")?,
        stored(&origins.narrator, "narrator")?,
        gap,
    );
    let old = t
        .query_row(
            "SELECT world_start_mark,narrator_mark,gap_threshold_min
             FROM cal_story_origins WHERE story_id=?",
            [story_id.to_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .unwrap_or_default();
    if new == old {
        return Ok(());
    }
    let gap_changed = new.2 != old.2;
    if new == Default::default() {
        t.execute(
            "DELETE FROM cal_story_origins WHERE story_id=?",
            [story_id.to_bytes()],
        )?;
    } else {
        t.execute(
            "INSERT INTO cal_story_origins(story_id,world_start_mark,narrator_mark,
             gap_threshold_min) VALUES(?,?,?,?) ON CONFLICT(story_id) DO UPDATE SET
             world_start_mark=excluded.world_start_mark,narrator_mark=excluded.narrator_mark,
             gap_threshold_min=excluded.gap_threshold_min",
            params![story_id.to_bytes(), new.0, new.1, new.2],
        )?;
    }
    let context = t.query_row(
        "SELECT context_id FROM contexts WHERE scope_id=? AND context_kind='main'",
        [story_id.to_bytes()],
        |r| r.get(0).map(ContextId::from_bytes),
    )?;
    time_changed(t, story_id, context, None, now)?;
    if gap_changed {
        refresh_scene_time_reviews(t, timeline, context, now)?;
    }
    Ok(())
}

/// Đọc hai mốc gốc và ngưỡng, kể cả khi `tl.world` tắt; mốc trả theo phút thế giới. Trả
/// `notfound.object` khi thiếu Truyện, `input.invalid` khi phạm vi không phải Truyện.
pub fn story_origins(t: &Connection, story_id: StoryId) -> Result<StoryOrigins> {
    require_story(t, story_id.0)?;
    let (world_start, narrator, gap_threshold_min): (Option<String>, Option<String>, _) = t
        .query_row(
            "SELECT world_start_mark,narrator_mark,gap_threshold_min
             FROM cal_story_origins WHERE story_id=?",
            [story_id.to_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .unwrap_or_default();
    let mark = |stored: Option<String>| {
        stored
            .map(|text| read_world(text).map(Mark::World))
            .transpose()
    };
    Ok(StoryOrigins {
        world_start: mark(world_start)?,
        narrator: mark(narrator)?,
        gap_threshold_min,
    })
}

/// Phút của mốc truyện bắt đầu kể, trống khi chưa đặt.
pub(super) fn narrator(t: &Connection, story: StoryId) -> Result<Option<f64>> {
    let stored: Option<String> = t
        .query_row(
            "SELECT narrator_mark FROM cal_story_origins WHERE story_id=?",
            [story.to_bytes()],
            |r| r.get(0),
        )
        .optional()?
        .flatten();
    stored.map(read_world).transpose()
}
