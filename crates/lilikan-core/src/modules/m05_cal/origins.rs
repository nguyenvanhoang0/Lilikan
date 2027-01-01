//! Mốc gốc của Truyện và ngưỡng nhảy thời gian.
use super::event_time::time_changed;
use super::extent::Extent;
use super::marks::{BY_CALENDAR, PlacedMark, read_world, stored_world};
use super::*;
use crate::contracts::timeline::v1::TimelineProvider;

/// Hai mốc gốc và ngưỡng nhảy thời gian của một Truyện. Trường trống là chưa đặt. Độ dài của mốc
/// như ở `EventTime`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoryOrigins {
    /// Thế giới bắt đầu.
    pub world_start: Option<Mark>,
    /// Độ dài của mốc thế giới bắt đầu.
    pub world_start_length_min: Option<f64>,
    /// Truyện bắt đầu kể. `before_story` của sự kiện so với mốc này.
    pub narrator: Option<Mark>,
    /// Độ dài của mốc truyện bắt đầu kể.
    pub narrator_length_min: Option<f64>,
    /// Hai cảnh cách xa hơn số phút này thì không suy giờ cuối của cảnh trước.
    pub gap_threshold_min: Option<f64>,
}

/// Hàng đang lưu; mặc định là chưa có hàng.
#[derive(Default, PartialEq)]
struct Saved {
    world_start: Option<PlacedMark>,
    narrator: Option<PlacedMark>,
    gap_threshold_min: Option<f64>,
}

/// Thay cả hai mốc gốc và ngưỡng; mọi trường trống thì xóa hàng. Mốc lưu theo phút thế giới
/// nên sửa lịch không làm mốc dời. Ghi lại đúng giá trị cũ thì không phát sự kiện.
/// Trả `module.off` khi `tl.world` tắt hoặc mốc theo lịch mà `tl.cal` tắt, `input.invalid`
/// khi mốc ngoài miền, bậc đã nhập không liền nhau, gửi độ dài kèm mốc theo lịch, hoặc ngưỡng không
/// phải số hữu hạn lớn hơn 0, `notfound.object` khi thiếu Truyện hay lịch. Đổi ngưỡng thì xét lại
/// việc thiếu giờ của cảnh trong cùng giao dịch, lỗi đọc mạch kể trả nguyên để bên gọi quay lui.
pub fn set_story_origins<'db>(
    t: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    story_id: StoryId,
    origins: StoryOrigins,
    now: UtcMs,
) -> Result<()> {
    require_feature(t, story_id.0, "tl.world")?;
    let gap_threshold_min = origins.gap_threshold_min;
    if gap_threshold_min.is_some_and(|gap| !gap.is_finite() || gap <= 0.) {
        return Err(invalid("gap_threshold_min", "out_of_range"));
    }
    let old = saved(t, story_id)?;
    let mark = |mark: &Option<Mark>, length, field, saved| {
        PlacedMark::resolve_optional(t, story_id.0, mark.as_ref(), length, field, saved)
    };
    let new = Saved {
        world_start: mark(
            &origins.world_start,
            origins.world_start_length_min,
            "world_start",
            old.world_start,
        )?,
        narrator: mark(
            &origins.narrator,
            origins.narrator_length_min,
            "narrator",
            old.narrator,
        )?,
        gap_threshold_min,
    };
    if new == old {
        return Ok(());
    }
    if new == Saved::default() {
        t.execute(
            "DELETE FROM cal_story_origins WHERE story_id=?",
            [story_id.to_bytes()],
        )?;
    } else {
        let text = |mark: Option<PlacedMark>| mark.map(|mark| stored_world(mark.extent.start));
        let length = |mark: Option<PlacedMark>| mark.and_then(|mark| mark.extent.length);
        let kind =
            |mark: Option<PlacedMark>| mark.filter(|mark| mark.by_calendar).map(|_| BY_CALENDAR);
        t.execute(
            "INSERT INTO cal_story_origins(story_id,world_start_mark,narrator_mark,
             gap_threshold_min,world_start_length_min,narrator_length_min,
             world_start_coordinate_kind,narrator_coordinate_kind) VALUES(?,?,?,?,?,?,?,?)
             ON CONFLICT(story_id) DO UPDATE SET
             world_start_mark=excluded.world_start_mark,narrator_mark=excluded.narrator_mark,
             gap_threshold_min=excluded.gap_threshold_min,
             world_start_length_min=excluded.world_start_length_min,
             narrator_length_min=excluded.narrator_length_min,
             world_start_coordinate_kind=excluded.world_start_coordinate_kind,
             narrator_coordinate_kind=excluded.narrator_coordinate_kind",
            params![
                story_id.to_bytes(),
                text(new.world_start),
                text(new.narrator),
                gap_threshold_min,
                length(new.world_start),
                length(new.narrator),
                kind(new.world_start),
                kind(new.narrator)
            ],
        )?;
    }
    let context = t.query_row(
        "SELECT context_id FROM contexts WHERE scope_id=? AND context_kind='main'",
        [story_id.to_bytes()],
        |r| r.get(0).map(ContextId::from_bytes),
    )?;
    time_changed(t, story_id, context, None, now)?;
    if new.gap_threshold_min != old.gap_threshold_min {
        refresh_scene_time_reviews(t, timeline, context, now)?;
    }
    Ok(())
}

/// Đọc hai mốc gốc và ngưỡng, kể cả khi `tl.world` tắt; mốc trả theo phút thế giới kèm độ dài. Trả
/// `notfound.object` khi thiếu Truyện, `input.invalid` khi phạm vi không phải Truyện.
pub fn story_origins(t: &Connection, story_id: StoryId) -> Result<StoryOrigins> {
    require_story(t, story_id.0)?;
    let saved = saved(t, story_id)?;
    let (world_start, world_start_length_min) = saved.world_start.map(PlacedMark::to_world).unzip();
    let (narrator, narrator_length_min) = saved.narrator.map(PlacedMark::to_world).unzip();
    Ok(StoryOrigins {
        world_start,
        world_start_length_min: world_start_length_min.flatten(),
        narrator,
        narrator_length_min: narrator_length_min.flatten(),
        gap_threshold_min: saved.gap_threshold_min,
    })
}

/// Khoảng mà mốc truyện bắt đầu kể phủ, trống khi chưa đặt.
pub(super) fn narrator(t: &Connection, story: StoryId) -> Result<Option<Extent>> {
    Ok(saved(t, story)?.narrator.map(|mark| mark.extent))
}

fn saved(t: &Connection, story: StoryId) -> Result<Saved> {
    type Columns = (Option<String>, Option<f64>, bool);
    let columns = |r: &rusqlite::Row, i: usize| -> rusqlite::Result<Columns> {
        Ok((r.get(i)?, r.get(i + 1)?, r.get(i + 2)?))
    };
    let Some((world_start, narrator, gap_threshold_min)) = t
        .query_row(
            "SELECT world_start_mark,world_start_length_min,
                    world_start_coordinate_kind IS 'calendar',
                    narrator_mark,narrator_length_min,narrator_coordinate_kind IS 'calendar',
                    gap_threshold_min
             FROM cal_story_origins WHERE story_id=?",
            [story.to_bytes()],
            |r| Ok((columns(r, 0)?, columns(r, 3)?, r.get(6)?)),
        )
        .optional()?
    else {
        return Ok(Saved::default());
    };
    let mark = |(text, length, by_calendar): Columns| -> Result<Option<PlacedMark>> {
        let Some(text) = text else {
            return Ok(None);
        };
        let start = read_world(text)?;
        Ok(Some(PlacedMark {
            extent: Extent { start, length },
            by_calendar,
        }))
    };
    Ok(Saved {
        world_start: mark(world_start)?,
        narrator: mark(narrator)?,
        gap_threshold_min,
    })
}
