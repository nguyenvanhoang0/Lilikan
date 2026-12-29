//! Sự kiện của thế giới truyện: vòng đời và các cảnh kể lại.
use super::*;
use crate::{
    common::id::OpId,
    contracts::timeline::v1 as timeline,
    foundation::n1_vault::archive::{self, ArchiveOperation},
};

pub(super) const EVENT_KIND: &str = "cal_event";
// [thu_vien].ten_toi_da, đếm Unicode scalar. Bộ thử đối chiếu với tham số gốc.
pub(super) const TITLE_LIMIT: usize = 200;

/// Truyện của ngữ cảnh chính, kể cả khi `tl.world` tắt. Ngữ cảnh lạ trả `notfound.object`,
/// Thư viện và nhánh phụ trả `input.invalid`.
pub(super) fn context_story(t: &Connection, context: ContextId) -> Result<StoryId> {
    let (story, kind) = t
        .query_row(
            "SELECT scope_id,context_kind FROM contexts WHERE context_id=?",
            [context.to_bytes()],
            |r| Ok((uuid(r, 0)?, r.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    require_story(t, story)?;
    if kind != "main" {
        return Err(invalid("context_id", "invalid"));
    }
    Ok(StoryId(story))
}

pub(super) fn writable_story(t: &Connection, context: ContextId) -> Result<StoryId> {
    let story = context_story(t, context)?;
    require_feature(t, story.0, "tl.world")?;
    Ok(story)
}

/// Đối tượng còn hiện diện, đúng loại và thuộc Truyện. Trả `true` khi đang dùng, `false` khi
/// ở Lưu trữ, `notfound.object` cho mọi trường hợp khác.
fn is_active(t: &Connection, story: StoryId, id: Uuid, kind: &str) -> Result<bool> {
    t.query_row(
        "SELECT lifecycle='active' FROM objects
         WHERE object_id=?1 AND owner_scope_id=?2 AND kind=?3
           AND presence='present' AND lifecycle IN ('active','archived')",
        params![id.as_bytes(), story.to_bytes(), kind],
        |r| r.get(0),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

fn require_active(t: &Connection, story: StoryId, id: Uuid, kind: &str) -> Result<()> {
    if !is_active(t, story, id, kind)? {
        return Err(AppError::new("notfound.archived"));
    }
    Ok(())
}

/// Sự kiện đang dùng của Truyện, sẵn sàng cho một lượt ghi.
pub(super) fn require_event(t: &Connection, story: StoryId, event: Uuid) -> Result<()> {
    require_active(t, story, event, EVENT_KIND)
}

fn checked_title(raw: &str) -> Result<&str> {
    let title = raw.trim();
    // Kiểm ký tự điều khiển trước khi cắt để không nuốt xuống dòng hay tab ở biên.
    let control = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
    if title.is_empty() || raw.chars().any(control) || title.chars().count() > TITLE_LIMIT {
        return Err(invalid("title", "invalid"));
    }
    Ok(title)
}

/// Tóm tắt trống lưu như chưa có tóm tắt.
fn stored_summary(raw: Option<&str>) -> Option<&str> {
    raw.filter(|s| !s.trim().is_empty())
}

/// Tạo sự kiện và đăng ký đối tượng N1; `op_id` là ID sự kiện. Gửi lại cùng nội dung trả ID
/// cũ, khác nội dung trả `conflict.state`. Tên trống hoặc quá dài trả `input.invalid`,
/// `tl.world` tắt trả `module.off`.
pub fn create_event(
    t: &Transaction,
    op_id: OpId,
    context_id: ContextId,
    title: &str,
    summary: Option<&str>,
    now: UtcMs,
) -> Result<Uuid> {
    let story = writable_story(t, context_id)?;
    let title = checked_title(title)?;
    let summary = stored_summary(summary);
    let id = op_id.0;
    let used: bool = t.query_row(
        "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?)",
        [id.as_bytes()],
        |r| r.get(0),
    )?;
    if used {
        let same: bool = t.query_row(
            "SELECT EXISTS(SELECT 1 FROM cal_events
             WHERE context_id=? AND event_id=? AND title=? AND summary IS ?)",
            params![context_id.to_bytes(), id.as_bytes(), title, summary],
            |r| r.get(0),
        )?;
        return if same {
            Ok(id)
        } else {
            Err(AppError::new("conflict.state").with_detail(id.to_string()))
        };
    }
    // `cal_events` có khóa ngoại tới `objects`, nên đăng ký trước.
    create_object(t, id, EVENT_KIND, Some(story.0), now)?;
    t.execute(
        "INSERT INTO cal_events(context_id,event_id,title,summary) VALUES(?,?,?,?)",
        params![context_id.to_bytes(), id.as_bytes(), title, summary],
    )?;
    Ok(id)
}

/// Đổi tên và tóm tắt. Trả `notfound.object`, `notfound.archived` khi sự kiện thiếu hoặc ở
/// Lưu trữ, `input.invalid` khi tên sai, `module.off` khi `tl.world` tắt.
pub fn update_event(
    t: &Transaction,
    context_id: ContextId,
    event_id: Uuid,
    title: &str,
    summary: Option<&str>,
) -> Result<()> {
    let story = writable_story(t, context_id)?;
    let title = checked_title(title)?;
    require_event(t, story, event_id)?;
    t.execute(
        "UPDATE cal_events SET title=?,summary=? WHERE context_id=? AND event_id=?",
        params![
            title,
            stored_summary(summary),
            context_id.to_bytes(),
            event_id.as_bytes()
        ],
    )?;
    Ok(())
}

/// Lượt Lưu trữ của một đối tượng M5.
pub(super) fn operation(object_id: Uuid, op_id: OpId, now: UtcMs) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id,
        root_object_id: object_id,
        reason: None,
        now,
    }
}

/// Lưu trữ riêng sự kiện qua N1, giữ nguyên giờ, thứ tự và cảnh kể. Trả `notfound.*` khi
/// thiếu sự kiện hoặc sự kiện đã ở Lưu trữ, `module.off` khi `tl.world` tắt.
pub fn archive_event(
    t: &Transaction,
    context_id: ContextId,
    event_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<()> {
    let story = writable_story(t, context_id)?;
    is_active(t, story, event_id, EVENT_KIND)?;
    archive::archive(t, &operation(event_id, op_id, now), &[])
}

/// Khôi phục sự kiện cùng mọi thứ của nó. Quan hệ thêm trong lúc Lưu trữ làm khôi phục khép
/// vòng thì trả `input.invalid`, `cycle`. Trả `conflict.state` khi sự kiện không ở Lưu trữ,
/// `notfound.object` khi thiếu, `module.off` khi `tl.world` tắt.
pub fn restore_event(
    t: &Transaction,
    context_id: ContextId,
    event_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<()> {
    let story = writable_story(t, context_id)?;
    is_active(t, story, event_id, EVENT_KIND)?;
    archive::restore(t, &operation(event_id, op_id, now), |t, items| {
        if items.len() != 1 || items[0].object_id != event_id {
            return Err(AppError::new("conflict.state")
                .with_detail("Expected an event-only archive operation"));
        }
        let edges = event_order::active_edges(t, context_id, Some(event_id))?;
        event_order::reject_cycle(&edges, event_id)
    })
}

/// Ghi rằng cảnh kể sự kiện; gắn lại cặp đã có thì giữ nguyên. Không đổi giờ của bên nào.
/// Cảnh thiếu hoặc ở ngữ cảnh khác trả `notfound.object`, ở Lưu trữ trả `notfound.archived`,
/// đã cắt trả `input.invalid`. Timeline tắt trả `contract.provider_off`.
pub fn link_event_scene<'a>(
    t: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    context_id: ContextId,
    event_id: Uuid,
    scene_id: Uuid,
) -> Result<()> {
    let story = writable_story(t, context_id)?;
    require_event(t, story, event_id)?;
    // `scene_get` trả cả cảnh ở Lưu trữ nên trạng thái đọc ở sổ đối tượng.
    require_active(t, story, scene_id, "tl_scene")?;
    let request = timeline::SceneGetRequest {
        context_id,
        ids: vec![scene_id],
    };
    let found = timeline.scene_get(t, request)?.scenes;
    let scene = found
        .iter()
        .find(|s| s.id == scene_id)
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if scene.planning == timeline::ScenePlanning::Cut {
        return Err(invalid("scene_id", "invalid"));
    }
    // Bảng không có UNIQUE cho cặp sự kiện, cảnh.
    t.execute(
        "INSERT INTO cal_tellings(telling_id,context_id,event_id,scene_id)
         SELECT ?1,?2,?3,?4 WHERE NOT EXISTS(SELECT 1 FROM cal_tellings
           WHERE context_id=?2 AND event_id=?3 AND scene_id=?4)",
        params![
            Uuid::new_v4().as_bytes(),
            context_id.to_bytes(),
            event_id.as_bytes(),
            scene_id.as_bytes()
        ],
    )?;
    Ok(())
}

/// Gỡ cảnh khỏi sự kiện, kể cả khi cảnh đã vào Lưu trữ hoặc Timeline tắt. Cặp chưa gắn thì
/// không đổi gì. Trả `notfound.*` khi sự kiện không dùng được, `module.off` khi `tl.world` tắt.
pub fn unlink_event_scene(
    t: &Transaction,
    context_id: ContextId,
    event_id: Uuid,
    scene_id: Uuid,
) -> Result<()> {
    let story = writable_story(t, context_id)?;
    require_event(t, story, event_id)?;
    t.execute(
        "DELETE FROM cal_tellings WHERE context_id=? AND event_id=? AND scene_id=?",
        params![
            context_id.to_bytes(),
            event_id.as_bytes(),
            scene_id.as_bytes()
        ],
    )?;
    Ok(())
}
