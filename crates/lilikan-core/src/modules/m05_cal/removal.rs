//! Bỏ một lịch đang dùng và lấy lại nó (TG-01). Cảnh giữ nguyên phút và mốc, chỉ ẩn hay hiện
//! liên kết tới lịch. `shown_calendar_id` là chuẩn duy nhất để biết cảnh đang hiện theo lịch nào.
use super::events::operation;
use super::marks::{calendar_in_use, is_calendar_active};
use super::*;
use crate::{common::id::OpId, foundation::n1_vault::archive};
use sha2::{Digest, Sha256};

/// Ảnh hưởng của việc bỏ một lịch.
#[derive(Clone, Debug, PartialEq)]
pub struct CalendarRemovalPreview {
    /// Số cảnh đang dùng hiện theo lịch, không đếm cảnh ở Lưu trữ.
    pub scene_count: u32,
    /// Dấu của tập cảnh đã xem, gửi lại cho `remove_calendar`.
    pub seen: String,
}

/// Đếm cảnh bị ảnh hưởng khi bỏ lịch. Chỉ đọc, đọc được cả khi `tl.cal` tắt. Trả
/// `notfound.object` khi thiếu lịch, `notfound.archived` khi lịch đã ở Lưu trữ.
pub fn preview_calendar_removal(t: &Connection, id: Uuid) -> Result<CalendarRemovalPreview> {
    calendar_in_use(t, story_of(t, id)?, id)?;
    shown_scenes(t, id)
}

/// Đưa lịch vào Lưu trữ và ẩn liên kết của mọi cảnh đang hiện theo nó, kể cả cảnh ở Lưu trữ.
/// Gửi lại cùng `op_id` không đổi gì, kể cả khi lịch đã được khôi phục. Trả `conflict.stale`
/// khi tập cảnh khác lúc xem trước, `module.off` khi `tl.cal` tắt, `notfound.*` khi lịch thiếu
/// hoặc đã ở Lưu trữ. Bên gọi phải quay lui giao dịch khi nhận lỗi.
pub fn remove_calendar(
    t: &Transaction,
    op_id: OpId,
    id: Uuid,
    seen: &str,
    now: UtcMs,
) -> Result<()> {
    let story = story_of(t, id)?;
    require(t, story)?;
    let request = operation(id, op_id, now);
    if !changes_lifecycle(t, story, id, || archive::archive(t, &request, &[]))? {
        return Ok(());
    }
    if shown_scenes(t, id)?.seen != seen {
        return Err(AppError::new("conflict.stale").with_detail(id.to_string()));
    }
    hide_links(t, id, true)?;
    event(t, story, id, now)
}

/// Khôi phục lịch và hiện lại đúng các cảnh còn ẩn vì nó. Gửi lại cùng `op_id` không đổi gì.
/// Trả `conflict.state` khi lịch không ở Lưu trữ, hoặc Truyện đang dùng lịch khác (`detail` là
/// ID lịch đó); `module.off` khi `tl.cal` tắt, `notfound.object` khi thiếu lịch.
pub fn restore_calendar(t: &Transaction, op_id: OpId, id: Uuid, now: UtcMs) -> Result<()> {
    let story = story_of(t, id)?;
    require(t, story)?;
    let request = operation(id, op_id, now);
    let restore = || archive::restore(t, &request, |t, _| only_calendar(t, story));
    if !changes_lifecycle(t, story, id, restore)? {
        return Ok(());
    }
    hide_links(t, id, false)?;
    event(t, story, id, now)
}

fn story_of(t: &Connection, calendar: Uuid) -> Result<Uuid> {
    t.query_row(
        "SELECT scope_id FROM cal_calendars WHERE calendar_id=?",
        [calendar.as_bytes()],
        |r| uuid(r, 0),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

/// Chạy một lượt của N1 và cho biết lịch có đổi trạng thái không. N1 trả lượt gửi lại giống
/// hệt lượt đầu, nên chỉ so trạng thái trước và sau mới nhận ra.
fn changes_lifecycle(
    t: &Connection,
    story: Uuid,
    id: Uuid,
    run: impl FnOnce() -> Result<()>,
) -> Result<bool> {
    let before = is_calendar_active(t, story, id)?;
    run()?;
    Ok(is_calendar_active(t, story, id)? != before)
}

/// Truyện chưa có lịch nào đang dùng, trái thì trả `conflict.state` kèm ID lịch đó.
fn only_calendar(t: &Connection, story: Uuid) -> Result<()> {
    let other = t
        .query_row(
            "SELECT c.calendar_id FROM cal_calendars c JOIN objects o ON o.object_id=c.calendar_id
             WHERE c.scope_id=? AND o.lifecycle='active' AND o.presence='present'
             ORDER BY c.created_utc_ms,c.calendar_id LIMIT 1",
            [story.as_bytes()],
            |r| uuid(r, 0),
        )
        .optional()?;
    match other {
        Some(other) => Err(AppError::new("conflict.state").with_detail(other.to_string())),
        None => Ok(()),
    }
}

/// Đọc một lượt mọi cảnh đang hiện theo lịch. `seen` băm cả cảnh ở Lưu trữ vì liên kết của
/// chúng cũng bị ẩn.
fn shown_scenes(t: &Connection, id: Uuid) -> Result<CalendarRemovalPreview> {
    let mut q = t.prepare_cached(
        "SELECT s.scene_id,s.updated_utc_ms,o.lifecycle='active' AND o.presence='present'
         FROM cal_scene_times s JOIN objects o ON o.object_id=s.scene_id
         WHERE s.shown_calendar_id=? AND s.calendar_link_hidden=0
         ORDER BY s.scene_id,s.context_id",
    )?;
    let mut found = q.query([id.as_bytes()])?;
    let (mut scene_count, mut hash) = (0, Sha256::new());
    while let Some(r) = found.next()? {
        // Mỗi cặp dài đúng 24 byte nên nối liền không nhầm ranh giới.
        hash.update(r.get::<_, [u8; 16]>(0)?);
        hash.update(r.get::<_, i64>(1)?.to_be_bytes());
        scene_count += u32::from(r.get::<_, bool>(2)?);
    }
    Ok(CalendarRemovalPreview {
        scene_count,
        seen: format!("{:x}", hash.finalize()),
    })
}

/// Đổi cờ ẩn của mọi hàng theo lịch này bằng một câu, không đụng `updated_utc_ms` vì giờ của cảnh
/// giữ nguyên. Lịch ở Lưu trữ không nhận cảnh mới, nên hàng đang ẩn đều do lượt bỏ nó mà ra.
fn hide_links(t: &Transaction, id: Uuid, hidden: bool) -> Result<()> {
    t.execute(
        "UPDATE cal_scene_times SET calendar_link_hidden=?2
         WHERE shown_calendar_id=?1 AND calendar_link_hidden<>?2",
        params![id.as_bytes(), hidden],
    )?;
    Ok(())
}
