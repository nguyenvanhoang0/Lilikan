//! Giờ đầu, giờ cuối của cảnh. Phút thế giới là gốc, mốc chỉ nhớ cách nhập.
//! Giờ cuối suy ra tính lúc đọc, không ghi vào kho (phiếu P-M89).
use super::{
    extent::{Extent, axis_points, checked_length},
    marks::{Mark, MarkJson, calendar_in_use, in_range, is_calendar_active, mark_extent},
    *,
};
use crate::{
    contracts::{
        scene_change::{SceneChange, SceneChangeHook},
        timeline::v1::{NarrativeUnitsRequest, SceneGetRequest, ScenePlanning, TimelineProvider},
    },
    foundation::n2_library::{
        NarrativeChange, NarrativeChangeHook,
        review::{SceneTimeReview, sync_scene_time_reviews},
    },
};
use std::collections::{HashMap, HashSet};

/// Giờ của cảnh dùng được khi Truyện bật một trong hai: phút thế giới dùng với cả hai, mốc theo
/// lịch cần `tl.cal`.
pub(super) const SWITCHES: [&str; 2] = ["tl.world", "tl.cal"];

/// Giờ tác giả gắn cho cảnh. Có giờ cuối thì phải có giờ đầu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneTimeInput {
    pub start: Option<MarkJson>,
    pub end: Option<MarkJson>,
    /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở mốc đầu `w`: chỉ có ngày thì 1.440. Trống là
    /// chính xác. Mốc theo lịch thì lõi tự tính, gửi kèm là `input.invalid`.
    pub start_length_min: Option<f64>,
    /// Như trên, cho mốc cuối.
    pub end_length_min: Option<f64>,
    /// Lịch dùng để hiện, phải đang dùng. Trống thì lấy lịch của mốc `at`; lịch đó ở Lưu trữ
    /// thì cảnh giữ liên kết ẩn.
    pub shown_calendar_id: Option<Uuid>,
}

/// Hàng đã lưu của một cảnh, đủ để phiếu lệnh dựng lại trạng thái cũ.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneTimeRow {
    pub scene_id: Uuid,
    pub start_mark: MarkJson,
    pub end_mark: Option<MarkJson>,
    pub start_world_min: Option<f64>,
    /// Chỉ có giá trị khi tác giả gắn giờ cuối.
    pub end_world_min: Option<f64>,
    /// Độ dài của bậc nhỏ nhất đã nhập ở mốc đầu. Trống là chính xác tới phút.
    pub start_length_min: Option<f64>,
    /// Như trên, cho mốc cuối đã gắn.
    pub end_length_min: Option<f64>,
    pub shown_calendar_id: Option<Uuid>,
    pub calendar_link_hidden: bool,
    pub place_id: Option<Uuid>,
    /// Trống là dòng chính. Lượt ghi luôn để trống.
    pub line_id: Option<Uuid>,
    pub updated_utc_ms: UtcMs,
}

/// Vì sao giờ cuối có hoặc trống, để màn nói được mà không viết lại luật suy cuối.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    /// Tác giả đã gắn.
    Set,
    /// Lấy từ giờ đầu của cảnh kế.
    Inferred,
    /// Cảnh kế chưa có giờ đầu.
    NextMissing,
    /// Cảnh kế sớm hơn, ví dụ hồi tưởng.
    NextEarlier,
    /// Cảnh kế xa hơn ngưỡng của Truyện.
    NextTooFar,
    /// Một trong hai cảnh chưa ghi đủ bậc nên không biết cảnh nào sớm hơn. Không phải việc phải làm.
    NextUnclear,
    /// Không có cảnh kế.
    NoNext,
    /// Cảnh chưa có bản văn nên chưa có vị trí để tìm cảnh kế.
    NotWritten,
}

/// Giờ cuối sẽ có nếu gắn giờ đầu này và để trống giờ cuối.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneEndPreview {
    pub end_world_min: Option<f64>,
    /// Độ dài của giờ cuối đó, bằng độ dài đầu của cảnh kế.
    pub end_length_min: Option<f64>,
    pub next_scene_id: Option<Uuid>,
    pub end_reason: EndReason,
}

/// Giờ của một cảnh lúc đọc. Các trường đầu khớp `SceneTime` của `lich.v1`.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneTimeView {
    pub scene_id: Uuid,
    /// Như trong kho, trống là dòng chính. `CalendarReader` giải ra ID.
    pub line_id: Option<Uuid>,
    pub start_world_min: Option<f64>,
    pub end_world_min: Option<f64>,
    /// Độ dài của bậc nhỏ nhất đã nhập ở mốc đầu. Trống là chính xác tới phút.
    pub start_length_min: Option<f64>,
    /// Như trên, cho giờ cuối đã gắn hoặc suy ra.
    pub end_length_min: Option<f64>,
    /// Điểm xếp trên trục thế giới. Xếp cảnh theo điểm này rồi theo thứ tự kể.
    pub axis_world_min: Option<f64>,
    pub end_inferred: bool,
    pub calendar_id: Option<Uuid>,
    /// Lịch của cảnh đã bỏ, khác với cảnh chưa từng theo lịch nào.
    pub calendar_link_hidden: bool,
    pub start_mark: Option<MarkJson>,
    pub end_mark: Option<MarkJson>,
    pub end_before_start: bool,
    pub next_scene_id: Option<Uuid>,
    /// Trống khi cảnh chưa có giờ đầu, hoặc chưa có giờ cuối mà Timeline đang tắt.
    pub end_reason: Option<EndReason>,
}

/// Khoảng của mốc đầu, và cảnh đã gắn giờ cuối hay chưa.
type SavedTime = (Option<Extent>, bool);

/// Ghi, thay hoặc xóa (`None`) giờ của cảnh, trả hàng cũ. Giữ `place_id`.
/// Mốc gửi lên đúng như mốc đang lưu thì giữ cả phút cũ và không đòi `tl.cal`.
///
/// Trả `module.off` khi tắt cả hai công tắc hoặc dùng mốc `at` lúc tắt `tl.cal`,
/// `contract.provider_off` khi Timeline tắt, `notfound.*` khi cảnh hoặc lịch không dùng được,
/// `input.invalid` khi cảnh đã bỏ, ngữ cảnh ngoài miền, mốc hoặc độ dài sai. Lỗi kiểm đều xảy ra trước khi ghi.
pub fn set_scene_time<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
    scene_id: Uuid,
    input: Option<SceneTimeInput>,
    now: UtcMs,
) -> Result<Option<SceneTimeRow>> {
    let scope = writable_scene(tx, timeline, context_id, scene_id)?;
    let old = load_rows(tx, context_id, &[scene_id])?.remove(&scene_id);
    let new = input
        .map(|input| resolve(tx, scope, scene_id, input, old.as_ref(), now))
        .transpose()?;
    if match (&old, &new) {
        (None, None) => true,
        (Some(old), Some(new)) => same_time(old, new),
        _ => false,
    } {
        return Ok(old);
    }
    replace_row(tx, timeline, context_id, scope, scene_id, new.as_ref(), now)?;
    Ok(old)
}

/// Đặt lại đúng hàng cũ của cảnh, hoặc xóa giờ khi `previous` trống. Không quy đổi lại mốc, nên
/// lịch đã sửa vẫn về đúng phút cũ. Đã đúng `previous` thì không ghi; hàng hiện tại khác `seen` trả
/// `conflict.stale`. Lịch ở Lưu trữ vẫn ghi được, liên kết ẩn. Hàng sai trả `input.invalid`, lỗi
/// khác như `set_scene_time`. `place_id`, `line_id` và lúc sửa của hai hàng gửi lên không dùng.
pub fn restore_scene_time<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
    scene_id: Uuid,
    previous: Option<SceneTimeRow>,
    seen: Option<&SceneTimeRow>,
    now: UtcMs,
) -> Result<()> {
    let scope = writable_scene(tx, timeline, context_id, scene_id)?;
    let previous = previous
        .map(|row| checked_row(tx, scope, scene_id, row, now))
        .transpose()?;
    let current = load_rows(tx, context_id, &[scene_id])?.remove(&scene_id);
    if match (&current, &previous) {
        (None, None) => true,
        (Some(current), Some(previous)) => same_time(current, previous),
        _ => false,
    } {
        return Ok(());
    }
    // Bỏ hay khôi phục lịch chỉ đổi cờ ẩn, không phải tác giả đổi giờ.
    let unchanged = match (&current, seen) {
        (None, None) => true,
        (Some(current), Some(seen)) => {
            let seen = SceneTimeRow {
                calendar_link_hidden: current.calendar_link_hidden,
                ..normal_row(seen.clone())?
            };
            same_time(current, &seen)
        }
        _ => false,
    };
    if !unchanged {
        return Err(AppError::new("conflict.stale").with_detail(scene_id.to_string()));
    }
    replace_row(
        tx,
        timeline,
        context_id,
        scope,
        scene_id,
        previous.as_ref(),
        now,
    )
}

/// Hàng cũ ghi lại được: mốc đọc được, phút trong miền, lịch thuộc Truyện. Cờ ẩn theo trạng thái
/// hiện tại của lịch, vì hàng chỉ ẩn khi lịch ở Lưu trữ.
fn checked_row(
    t: &Connection,
    scope: Uuid,
    scene_id: Uuid,
    row: SceneTimeRow,
    now: UtcMs,
) -> Result<SceneTimeRow> {
    let row = normal_row(row)?;
    let minutes = [
        (row.start_world_min, "start_world_min"),
        (row.end_world_min, "end_world_min"),
    ];
    for (minute, field) in minutes {
        if let Some(minute) = minute {
            in_range(minute, field)?;
        }
    }
    if row.end_mark.is_none() && row.end_world_min.is_some() {
        return Err(invalid("end_world_min", "invalid"));
    }
    if row.end_mark.is_none() && row.end_length_min.is_some() {
        return Err(invalid("end_length_min", "invalid"));
    }
    let calendar_link_hidden = match row.shown_calendar_id {
        Some(calendar) => !is_calendar_active(t, scope, calendar)?,
        None => false,
    };
    Ok(SceneTimeRow {
        scene_id,
        start_length_min: checked_length(row.start_length_min, "start_length_min")?,
        end_length_min: checked_length(row.end_length_min, "end_length_min")?,
        calendar_link_hidden,
        updated_utc_ms: now,
        ..row
    })
}

/// Viết lại hai mốc ở dạng chuẩn để so được với hàng trong kho.
fn normal_row(row: SceneTimeRow) -> Result<SceneTimeRow> {
    let normal = |mark: &MarkJson, field: &str| mark.parse(field)?.to_json(field);
    Ok(SceneTimeRow {
        start_mark: normal(&row.start_mark, "start")?,
        end_mark: row
            .end_mark
            .as_ref()
            .map(|mark| normal(mark, "end"))
            .transpose()?,
        ..row
    })
}

/// Ghi hoặc xóa hàng giờ của cảnh, báo `cal.time_changed` rồi xét lại việc thiếu giờ.
fn replace_row<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
    scope: Uuid,
    scene_id: Uuid,
    new: Option<&SceneTimeRow>,
    now: UtcMs,
) -> Result<()> {
    // Đọc mạch kể trước khi ghi để lỗi đọc không để lại hàng dở.
    let order = read_order(tx, timeline, context_id)?;
    match new {
        Some(row) => {
            // Truyện chỉ bật `tl.world` không qua `create_calendar`, nên dòng chính tạo ở đây để
            // `lich.v1` giải ra được ID.
            main_line(tx, context_id)?;
            store(tx, context_id, row)?;
        }
        None => {
            tx.execute(
                "DELETE FROM cal_scene_times WHERE context_id=?1 AND scene_id=?2",
                params![context_id.to_bytes(), scene_id.as_bytes()],
            )?;
        }
    }
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "cal.time_changed",
            scope_id: Some(scope),
            context_id: Some(context_id.0),
            object_id: Some(scene_id),
            object_kind: Some("tl_scene"),
            payload: Some(&json!({"scene_id": scene_id})),
        },
        now,
    )?;
    if let Some(order) = order {
        sync_reviews(tx, scope, context_id, order, now)?;
    }
    Ok(())
}

/// Giờ cuối cảnh sẽ lấy khi giờ đầu là `start_world_min` dài `start_length_min`, cùng luật với
/// `scene_times`. Chỉ đọc, bỏ qua giờ đang lưu của chính cảnh. Lỗi như `set_scene_time`, phút hoặc
/// độ dài ngoài miền trả `input.invalid`.
pub fn preview_scene_end<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
    scene_id: Uuid,
    start_world_min: f64,
    start_length_min: Option<f64>,
) -> Result<SceneEndPreview> {
    let scope = writable_scene(tx, timeline, context_id, scene_id)?;
    let start = Extent {
        start: in_range(start_world_min, "start_world_min")?,
        length: checked_length(start_length_min, "start_length_min")?,
    };
    let order = read_order(tx, timeline, context_id)?
        .ok_or_else(|| AppError::new("contract.provider_off"))?;
    Ok(Ends::load(tx, scope, context_id, order)?.preview(scene_id, start))
}

/// Đọc giờ theo đúng thứ tự hỏi, 1 đến 500 ID. Cảnh chưa có giờ trả hàng trống. Đọc được cả khi
/// tắt hai công tắc. Timeline tắt thì trả giờ đã gắn, không suy cuối.
pub fn scene_times<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
    scene_ids: &[Uuid],
) -> Result<Vec<SceneTimeView>> {
    if !(1..=500).contains(&scene_ids.len()) {
        return Err(invalid("scene_ids", "out_of_range"));
    }
    let scope = main_story(tx, context_id)?;
    let rows = load_rows(tx, context_id, scene_ids)?;
    let ends = read_order(tx, timeline, context_id)?
        .map(|order| Ends::load(tx, scope, context_id, order))
        .transpose()?;
    let axis = ends.as_ref().map(Ends::axis).unwrap_or_default();
    Ok(scene_ids
        .iter()
        .map(|id| {
            let row = rows.get(id);
            let start = row.and_then(|row| extent(row.start_world_min, row.start_length_min));
            let set_end = row.and_then(|row| extent(row.end_world_min, row.end_length_min));
            let (end, end_reason) = match (start, set_end, &ends) {
                (Some(_), Some(_), _) => (set_end, Some(EndReason::Set)),
                (Some(start), None, Some(ends)) => {
                    let ahead = ends.preview(*id, start);
                    let end = extent(ahead.end_world_min, ahead.end_length_min);
                    (end, Some(ahead.end_reason))
                }
                _ => (set_end, None),
            };
            SceneTimeView {
                scene_id: *id,
                line_id: row.and_then(|row| row.line_id),
                start_world_min: start.map(|start| start.start),
                end_world_min: end.map(|end| end.start),
                start_length_min: start.and_then(|start| start.length),
                end_length_min: end.and_then(|end| end.length),
                // Cảnh chưa có bản văn, hoặc Timeline tắt: không có cảnh kể trước để đứng cạnh.
                axis_world_min: axis.get(id).copied().or(start.map(|start| start.start)),
                end_inferred: end_reason == Some(EndReason::Inferred),
                calendar_id: row
                    .filter(|row| !row.calendar_link_hidden)
                    .and_then(|row| row.shown_calendar_id),
                calendar_link_hidden: row.is_some_and(|row| row.calendar_link_hidden),
                start_mark: row.map(|row| row.start_mark.clone()),
                end_mark: row.and_then(|row| row.end_mark.clone()),
                end_before_start: matches!((start, end), (Some(start), Some(end)) if end.is_before(start)),
                next_scene_id: ends.as_ref().and_then(|ends| ends.order.next(*id)),
                end_reason,
            }
        })
        .collect())
}

/// Xét lại mọi việc thiếu giờ của ngữ cảnh, dùng khi bật lại công tắc hoặc đổi ngưỡng.
/// Tắt cả hai công tắc hoặc Timeline tắt thì để việc đứng yên.
pub fn refresh_scene_time_reviews<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
    now: UtcMs,
) -> Result<()> {
    let scope = main_story(tx, context_id)?;
    if !any_feature(tx, scope, &SWITCHES)? {
        return Ok(());
    }
    if let Some(order) = read_order(tx, timeline, context_id)? {
        sync_reviews(tx, scope, context_id, order, now)?;
    }
    Ok(())
}

/// Xét lại việc thiếu giờ trong giao dịch của N2 hoặc Timeline khi mạch kể đổi.
/// Chuyển nguyên lỗi đọc và ghi để bên gọi quay lui.
pub struct SceneTimeReviews<'a>(pub &'a dyn for<'db> TimelineProvider<Transaction<'db>>);

impl NarrativeChangeHook for SceneTimeReviews<'_> {
    fn apply(&self, tx: &Transaction<'_>, change: &NarrativeChange) -> Result<()> {
        self.update(tx, change.context_id, change.now)
    }
}

impl SceneChangeHook for SceneTimeReviews<'_> {
    fn apply(&self, tx: &Transaction<'_>, change: &SceneChange<'_>) -> Result<()> {
        self.update(tx, change.context_id, change.now)
    }
}

impl SceneTimeReviews<'_> {
    fn update(&self, tx: &Transaction<'_>, context_id: ContextId, now: UtcMs) -> Result<()> {
        // Truyện chưa gắn giờ nào thì không tốn lượt đọc mạch kể. Hàng của nhánh phụ
        // nằm ngoài miền và không được làm hỏng lượt dời.
        let used: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM cal_scene_times t JOIN contexts c USING(context_id)
             WHERE t.context_id=?1 AND c.context_kind='main')",
            [context_id.to_bytes()],
            |r| r.get(0),
        )?;
        if used {
            refresh_scene_time_reviews(tx, self.0, context_id, now)?;
        }
        Ok(())
    }
}

/// Truyện của ngữ cảnh chính. Thư viện trả `scope_not_story`, nhánh phụ trả `input.invalid`.
fn main_story(t: &Connection, context_id: ContextId) -> Result<Uuid> {
    let (scope, kind) = t
        .query_row(
            "SELECT scope_id,context_kind FROM contexts WHERE context_id=?1",
            [context_id.to_bytes()],
            |r| Ok((Uuid::from_bytes(r.get(0)?), r.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    require_story(t, scope)?;
    if kind != "main" {
        return Err(invalid("context_id", "invalid"));
    }
    Ok(scope)
}

/// Kiểm công tắc rồi kiểm cảnh gắn giờ được, trả Truyện.
fn writable_scene<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
    scene_id: Uuid,
) -> Result<Uuid> {
    let scope = main_story(tx, context_id)?;
    if !any_feature(tx, scope, &SWITCHES)? {
        return Err(AppError::new("module.off").with_detail("tl.world"));
    }
    let missing = || AppError::new("notfound.object");
    // `scene_get` trả cả cảnh đã Lưu trữ nên trạng thái đọc ở sổ đối tượng.
    let lifecycle: String = tx
        .query_row(
            "SELECT lifecycle FROM objects WHERE object_id=?1 AND owner_scope_id=?2
             AND kind='tl_scene' AND presence='present'",
            params![scene_id.as_bytes(), scope.as_bytes()],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(missing)?;
    let request = SceneGetRequest {
        context_id,
        ids: vec![scene_id],
    };
    let found = timeline.scene_get(tx, request)?;
    let scene = found
        .scenes
        .iter()
        .find(|scene| scene.id == scene_id)
        .ok_or_else(missing)?;
    match lifecycle.as_str() {
        "active" => {}
        "archived" => return Err(AppError::new("notfound.archived")),
        _ => return Err(missing()),
    }
    if scene.planning == ScenePlanning::Cut {
        return Err(invalid("scene_id", "invalid"));
    }
    Ok(scope)
}

/// Kiểm và quy đổi đầu vào thành hàng sẽ lưu. Mốc trùng mốc đang lưu giữ nguyên phút, mốc theo
/// lịch giữ cả độ dài.
fn resolve(
    tx: &Transaction<'_>,
    scope: Uuid,
    scene_id: Uuid,
    input: SceneTimeInput,
    old: Option<&SceneTimeRow>,
    now: UtcMs,
) -> Result<SceneTimeRow> {
    let saved_or_new = |mark: &Mark,
                        sent_length: Option<f64>,
                        field: &str,
                        saved: Option<(&MarkJson, Option<Extent>)>| {
        if let Some((saved, Some(extent))) = saved
            && saved.parse(field).is_ok_and(|saved| saved == *mark)
        {
            let length = match mark {
                Mark::World(_) => sent_length,
                Mark::At { .. } if extent.length.is_some() => extent.length,
                Mark::At { .. } => missing_length(tx, scope, mark)?,
            };
            return Ok(Extent { length, ..extent });
        }
        mark_extent(tx, scope, mark, sent_length, field)
    };
    let start = input
        .start
        .ok_or_else(|| invalid("start", "required"))?
        .parse("start")?;
    let end = input.end.map(|mark| mark.parse("end")).transpose()?;
    let start_length = sent_length(Some(&start), input.start_length_min, "start_length_min")?;
    let end_length = sent_length(end.as_ref(), input.end_length_min, "end_length_min")?;
    let start_extent = saved_or_new(
        &start,
        start_length,
        "start",
        old.map(|row| {
            let saved = extent(row.start_world_min, row.start_length_min);
            (&row.start_mark, saved)
        }),
    )?;
    let end_extent = end
        .as_ref()
        .map(|end| {
            let saved = old.and_then(|row| {
                let saved = extent(row.end_world_min, row.end_length_min);
                Some((row.end_mark.as_ref()?, saved))
            });
            saved_or_new(end, end_length, "end", saved)
        })
        .transpose()?;
    let (shown_calendar_id, calendar_link_hidden) = match input.shown_calendar_id {
        Some(calendar) => {
            calendar_in_use(tx, scope, calendar)?;
            (Some(calendar), false)
        }
        None => default_calendar(tx, scope, &start, end.as_ref(), old)?,
    };
    Ok(SceneTimeRow {
        scene_id,
        start_mark: start.to_json("start")?,
        end_mark: end.as_ref().map(|end| end.to_json("end")).transpose()?,
        start_world_min: Some(start_extent.start),
        end_world_min: end_extent.map(|end| end.start),
        start_length_min: start_extent.length,
        end_length_min: end_extent.and_then(|end| end.length),
        shown_calendar_id,
        calendar_link_hidden,
        place_id: old.and_then(|row| row.place_id),
        line_id: None,
        updated_utc_ms: now,
    })
}

fn extent(start: Option<f64>, length: Option<f64>) -> Option<Extent> {
    start.map(|start| Extent { start, length })
}

/// Độ dài bên gọi gửi, chỉ nhận cho mốc `w`. Mốc theo lịch hoặc không có mốc mà gửi kèm thì
/// `input.invalid` tại `field`.
pub(super) fn sent_length(
    mark: Option<&Mark>,
    length: Option<f64>,
    field: &str,
) -> Result<Option<f64>> {
    match mark {
        Some(Mark::World(_)) => checked_length(length, field),
        _ if length.is_some() => Err(invalid(field, "invalid")),
        _ => Ok(None),
    }
}

/// Độ dài để điền cho mốc theo lịch đã lưu mà trống: hàng ghi trước phiếu P-G07, hoặc mốc chính
/// xác. Lịch không dùng được, hay mốc cũ không còn hợp lệ, thì vẫn để trống chứ không chặn lượt ghi.
fn missing_length(t: &Connection, scope: Uuid, mark: &Mark) -> Result<Option<f64>> {
    match mark_extent(t, scope, mark, None, "") {
        Ok(extent) => Ok(extent.length),
        Err(e)
            if matches!(
                e.code.as_str(),
                "input.invalid" | "module.off" | "notfound.object" | "notfound.archived"
            ) =>
        {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// Lịch để hiện khi bên gọi không chọn, kèm cờ ẩn liên kết. Lấy lịch đang dùng của mốc đầu,
/// rồi của mốc cuối. Lịch ở Lưu trữ chỉ giữ được dưới dạng liên kết ẩn, để khôi phục hiện lại.
fn default_calendar(
    t: &Connection,
    scope: Uuid,
    start: &Mark,
    end: Option<&Mark>,
    old: Option<&SceneTimeRow>,
) -> Result<(Option<Uuid>, bool)> {
    let same = |saved: &MarkJson, mark: &Mark| saved.parse("").is_ok_and(|saved| saved == *mark);
    // Giờ đầu giữ nguyên thì liên kết đang ẩn còn hiệu lực, kể cả khi cảnh nhập bằng phút.
    let hidden = old.filter(|row| row.calendar_link_hidden && same(&row.start_mark, start));
    let same_end = |row: &SceneTimeRow| match (&row.end_mark, end) {
        (Some(saved), Some(end)) => same(saved, end),
        (None, None) => true,
        _ => false,
    };
    if let Some(row) = hidden.filter(|row| same_end(row)) {
        return Ok((row.shown_calendar_id, true));
    }
    let calendars = [start.calendar(), end.and_then(Mark::calendar)];
    for calendar in calendars.into_iter().flatten() {
        if is_calendar_active(t, scope, calendar)? {
            return Ok((Some(calendar), false));
        }
    }
    let archived = match hidden {
        Some(row) => row.shown_calendar_id,
        None => calendars.into_iter().flatten().next(),
    };
    Ok((archived, archived.is_some()))
}

/// Hai hàng cùng giờ, bỏ qua lúc sửa. Mốc so sau khi kiểm dạng nên không phụ thuộc thứ tự khóa.
fn same_time(old: &SceneTimeRow, new: &SceneTimeRow) -> bool {
    let mark = |mark: &MarkJson| mark.parse("").and_then(|mark| mark.to_json("")).ok();
    old.start_world_min == new.start_world_min
        && old.end_world_min == new.end_world_min
        && old.start_length_min == new.start_length_min
        && old.end_length_min == new.end_length_min
        && old.shown_calendar_id == new.shown_calendar_id
        && old.calendar_link_hidden == new.calendar_link_hidden
        && mark(&old.start_mark).as_ref() == Some(&new.start_mark)
        && old.end_mark.as_ref().map(mark) == new.end_mark.clone().map(Some)
}

fn store(tx: &Transaction<'_>, context_id: ContextId, row: &SceneTimeRow) -> Result<()> {
    // Hàng mới không có nơi; hàng cũ giữ nguyên nơi đã gắn. Dòng thời gian luôn để trống.
    tx.execute(
        "INSERT INTO cal_scene_times(context_id,scene_id,start_mark,end_mark,start_world_min,
                                     end_world_min,shown_calendar_id,calendar_link_hidden,
                                     updated_utc_ms,start_length_min,end_length_min)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
         ON CONFLICT(context_id,scene_id) DO UPDATE
         SET line_id=NULL, start_mark=excluded.start_mark, end_mark=excluded.end_mark,
             start_world_min=excluded.start_world_min, end_world_min=excluded.end_world_min,
             start_length_min=excluded.start_length_min, end_length_min=excluded.end_length_min,
             shown_calendar_id=excluded.shown_calendar_id,
             calendar_link_hidden=excluded.calendar_link_hidden,
             updated_utc_ms=excluded.updated_utc_ms",
        params![
            context_id.to_bytes(),
            row.scene_id.as_bytes(),
            row.start_mark.0.to_string(),
            row.end_mark.as_ref().map(|mark| mark.0.to_string()),
            row.start_world_min,
            row.end_world_min,
            row.shown_calendar_id.map(Uuid::into_bytes),
            row.calendar_link_hidden,
            row.updated_utc_ms,
            row.start_length_min,
            row.end_length_min,
        ],
    )?;
    Ok(())
}

/// Giờ đang lưu của từng cảnh, thiếu khi chưa gắn.
pub(super) fn load_rows(
    t: &Connection,
    context_id: ContextId,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, SceneTimeRow>> {
    let list = vec!["?"; ids.len()].join(",");
    let mut q = t.prepare_cached(&format!(
        "SELECT scene_id,start_mark,end_mark,start_world_min,end_world_min,shown_calendar_id,
                calendar_link_hidden,place_id,updated_utc_ms,line_id,start_length_min,
                end_length_min
         FROM cal_scene_times WHERE context_id=? AND scene_id IN ({list})"
    ))?;
    let args = std::iter::once(context_id.to_bytes()).chain(ids.iter().map(|id| id.into_bytes()));
    let mut found = q.query(rusqlite::params_from_iter(args))?;
    let mut rows = HashMap::new();
    let uuid = |bytes: Option<[u8; 16]>| bytes.map(Uuid::from_bytes);
    while let Some(r) = found.next()? {
        let scene_id = Uuid::from_bytes(r.get(0)?);
        rows.insert(
            scene_id,
            SceneTimeRow {
                scene_id,
                start_mark: decode(r.get(1)?)?,
                end_mark: r.get::<_, Option<String>>(2)?.map(decode).transpose()?,
                start_world_min: r.get(3)?,
                end_world_min: r.get(4)?,
                shown_calendar_id: uuid(r.get(5)?),
                calendar_link_hidden: r.get(6)?,
                place_id: uuid(r.get(7)?),
                updated_utc_ms: r.get(8)?,
                line_id: uuid(r.get(9)?),
                start_length_min: r.get(10)?,
                end_length_min: r.get(11)?,
            },
        );
    }
    Ok(rows)
}

fn load_times(t: &Connection, context_id: ContextId) -> Result<HashMap<Uuid, SavedTime>> {
    Ok(t.prepare_cached(
        "SELECT scene_id,start_world_min,start_length_min,end_world_min IS NOT NULL
         FROM cal_scene_times WHERE context_id=?1",
    )?
    .query_map([context_id.to_bytes()], |r| {
        let time = (extent(r.get(1)?, r.get(2)?), r.get(3)?);
        Ok((Uuid::from_bytes(r.get(0)?), time))
    })?
    .collect::<rusqlite::Result<_>>()?)
}

/// Ngưỡng nhảy thời gian của Truyện. Chưa đặt thì không áp ngưỡng.
fn gap_threshold(t: &Connection, scope: Uuid) -> Result<Option<f64>> {
    Ok(t.query_row(
        "SELECT gap_threshold_min FROM cal_story_origins WHERE story_id=?1",
        [scope.as_bytes()],
        |r| r.get(0),
    )
    .optional()?
    .flatten())
}

/// Vị trí của cảnh trong mạch kể.
struct Order {
    /// Cảnh đã có bản văn theo thứ tự kể.
    placed: Vec<Uuid>,
    position: HashMap<Uuid, usize>,
    /// Cảnh đang dùng nhưng chưa có bản văn.
    unwritten: HashSet<Uuid>,
}

impl Order {
    fn next(&self, scene: Uuid) -> Option<Uuid> {
        self.placed.get(self.position.get(&scene)? + 1).copied()
    }
}

/// Trả `None` khi Timeline tắt.
fn read_order<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
) -> Result<Option<Order>> {
    let request = NarrativeUnitsRequest {
        context_id,
        from_chapter_id: None,
        to_chapter_id: None,
    };
    let units = match timeline.narrative_units(tx, request) {
        Ok(units) => units,
        Err(e) if e.code == "contract.provider_off" => return Ok(None),
        Err(e) => return Err(e),
    };
    let (mut placed, mut unwritten) = (vec![], HashSet::new());
    for unit in units {
        match (unit.scene_id, unit.chapter_id) {
            (Some(scene), Some(_)) => placed.push(scene),
            (Some(scene), None) => {
                unwritten.insert(scene);
            }
            // Chương chưa chia cảnh không có chỗ ghi giờ.
            (None, _) => {}
        }
    }
    let position = placed.iter().enumerate().map(|(i, &id)| (id, i)).collect();
    Ok(Some(Order {
        placed,
        position,
        unwritten,
    }))
}

/// Mọi thứ cần để suy giờ cuối, đọc một lần cho cả ngữ cảnh.
struct Ends {
    order: Order,
    times: HashMap<Uuid, SavedTime>,
    gap: Option<f64>,
}

impl Ends {
    fn load(t: &Connection, scope: Uuid, context_id: ContextId, order: Order) -> Result<Self> {
        Ok(Self {
            order,
            times: load_times(t, context_id)?,
            gap: gap_threshold(t, scope)?,
        })
    }

    fn start(&self, scene: Uuid) -> Option<Extent> {
        self.times.get(&scene)?.0
    }

    /// Điểm xếp của các cảnh đã có bản văn và đã có giờ.
    fn axis(&self) -> HashMap<Uuid, f64> {
        let placed = &self.order.placed;
        let starts: Vec<_> = placed.iter().map(|&scene| self.start(scene)).collect();
        placed
            .iter()
            .zip(axis_points(&starts))
            .filter_map(|(&scene, point)| Some((scene, point?)))
            .collect()
    }

    /// Luật suy cuối duy nhất, dùng cho đọc, xem trước và việc Cần xử lý: chỉ xét cảnh kế,
    /// không nhảy qua nó để tìm cảnh xa hơn.
    fn preview(&self, scene: Uuid, start: Extent) -> SceneEndPreview {
        let next_scene_id = self.order.next(scene);
        let next = next_scene_id.map(|id| self.start(id));
        let (end, end_reason) = match next {
            None if self.order.unwritten.contains(&scene) => (None, EndReason::NotWritten),
            None => (None, EndReason::NoNext),
            Some(None) => (None, EndReason::NextMissing),
            Some(Some(next)) if next.is_before(start) => (None, EndReason::NextEarlier),
            Some(Some(next)) if next.is_unclear_with(start) => (None, EndReason::NextUnclear),
            Some(Some(next)) if self.gap.is_some_and(|gap| next.start - start.end() > gap) => {
                (None, EndReason::NextTooFar)
            }
            Some(next) => (next, EndReason::Inferred),
        };
        SceneEndPreview {
            end_world_min: end.map(|end| end.start),
            end_length_min: end.and_then(|end| end.length),
            next_scene_id,
            end_reason,
        }
    }
}

/// Tính tập việc đúng từ mạch kể và bảng giờ, rồi để N2 chỉ ghi phần chênh.
fn sync_reviews(
    tx: &Transaction<'_>,
    scope: Uuid,
    context_id: ContextId,
    order: Order,
    now: UtcMs,
) -> Result<()> {
    let ends = Ends::load(tx, scope, context_id, order)?;
    let mut timed = false;
    let reviews: Vec<_> = ends
        .order
        .placed
        .iter()
        .map(|&scene| {
            let missing = match ends.times.get(&scene) {
                Some(&(Some(start), has_end)) => {
                    timed = true;
                    let ahead = ends.preview(scene, start);
                    // Cảnh cuối cùng không bị đòi giờ cuối. Chưa rõ trước sau là vì tác giả chủ ý
                    // ghi tới ngày, không phải ghi thiếu.
                    (!has_end
                        && ahead.end_world_min.is_none()
                        && ahead.next_scene_id.is_some()
                        && ahead.end_reason != EndReason::NextUnclear)
                        .then_some("end")
                }
                // Cảnh đứng trước cảnh đầu tiên có giờ thì chưa bị nhắc.
                _ => timed.then_some("start"),
            };
            SceneTimeReview { scene, missing }
        })
        .collect();
    sync_scene_time_reviews(tx, scope, context_id, &reviews, now)
}
