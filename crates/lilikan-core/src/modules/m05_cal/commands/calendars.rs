//! Lệnh tạo, đọc, sửa, dựng lại, bỏ và khôi phục lịch.
use super::*;
use crate::modules::m05_cal::{self as cal, marks::is_calendar_active};
use rusqlite::Connection;

/// Yêu cầu liệt kê lịch của một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalListReq {
    /// ID Truyện.
    pub story_id: StoryId,
}

/// Một lịch của Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalSummary {
    /// ID lịch.
    pub calendar_id: Uuid,
    /// Tên lịch.
    pub name: String,
    /// Mã mẫu, trống khi lịch nhập về không ghi mẫu.
    pub template_code: Option<String>,
    /// Lúc tạo.
    pub created_utc_ms: UtcMs,
    /// Đang dùng; `false` là ở Lưu trữ.
    pub active: bool,
}

/// Mọi lịch của Truyện, cũ trước.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalListRes {
    /// Lịch đang dùng và lịch ở Lưu trữ.
    pub calendars: Vec<CalSummary>,
}

/// Liệt kê lịch, đọc được cả khi `tl.cal` tắt. Truyện lạ trả `notfound.object`, phạm vi khác Truyện
/// trả `input.invalid`.
pub fn cal_list(vault: &Vault, req: CalListReq) -> Result<CalListRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        Ok(CalListRes {
            calendars: list_calendars(conn, req.story_id.0)?,
        })
    })
}

fn list_calendars(conn: &Connection, story: Uuid) -> Result<Vec<CalSummary>, AppError> {
    cal::require_story(conn, story)?;
    let mut query = conn.prepare_cached(
        "SELECT c.calendar_id,c.name,c.template_code,c.created_utc_ms,o.lifecycle='active'
         FROM cal_calendars c JOIN objects o ON o.object_id=c.calendar_id
         WHERE c.scope_id=? AND o.presence='present' AND o.lifecycle IN ('active','archived')
         ORDER BY c.created_utc_ms,c.calendar_id",
    )?;
    let found = query.query_map([story.as_bytes()], |row| {
        Ok(CalSummary {
            calendar_id: cal::uuid(row, 0)?,
            name: row.get(1)?,
            template_code: row.get(2)?,
            created_utc_ms: row.get(3)?,
            active: row.get(4)?,
        })
    })?;
    Ok(found.collect::<Result<_, _>>()?)
}

/// Yêu cầu đọc trọn một lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalGetReq {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Trọn một lịch. Màn giữ `parts` trước khi dựng lại để Hoàn tác.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalGetRes {
    /// ID lịch.
    pub calendar_id: Uuid,
    /// Truyện chứa lịch.
    pub story_id: StoryId,
    /// Tên lịch.
    pub name: String,
    /// Phút thế giới ứng với đơn vị gốc số 0.
    pub anchor: f64,
    /// Đang dùng; `false` là ở Lưu trữ.
    pub active: bool,
    /// Phần thuộc mẫu.
    pub parts: CalParts,
}

/// Đọc bậc, tên gọi, mẫu và neo. `tl.cal` tắt trả `module.off`, lịch lạ trả `notfound.object`.
pub fn cal_get(vault: &Vault, req: CalGetReq) -> Result<CalGetRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let calendar = cal::load_calendar(conn, req.calendar_id)?;
        Ok(CalGetRes {
            calendar_id: req.calendar_id,
            story_id: StoryId(calendar.scope),
            active: is_calendar_active(conn, calendar.scope, req.calendar_id)?,
            name: calendar.name,
            anchor: calendar.anchor,
            parts: CalParts::new(calendar.code, calendar.data),
        })
    })
}

/// Yêu cầu liệt kê mẫu lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalTemplateListReq {}

/// Các mẫu có sẵn. Tên mẫu là chữ giao diện theo `template_code`.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalTemplateListRes {
    /// Mẫu theo thứ tự mã.
    pub templates: Vec<CalParts>,
}

/// Liệt kê mẫu đi cùng ứng dụng, không đọc kho.
pub fn cal_template_list(_req: CalTemplateListReq) -> Result<CalTemplateListRes, AppError> {
    let templates = cal::templates()?
        .into_iter()
        .map(|(code, data)| CalParts::new(code, data))
        .collect();
    Ok(CalTemplateListRes { templates })
}

/// Yêu cầu tạo lịch từ mẫu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalCreateReq {
    /// ID lượt ghi, cũng là ID lịch.
    pub op_id: OpId,
    /// Truyện nhận lịch.
    pub story_id: StoryId,
    /// Mã mẫu.
    pub template_code: String,
    /// Tên lịch.
    pub name: String,
    /// Phút thế giới ứng với đơn vị gốc số 0.
    pub anchor: f64,
}

/// Kết quả tạo lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalCreateRes {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Tạo lịch. Lỗi và quy tắc gửi lại như `create_calendar`.
pub fn cal_create(vault: &Vault, req: CalCreateReq, now: UtcMs) -> Result<CalCreateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let calendar_id = cal::create_calendar(
            tx,
            req.op_id,
            req.story_id.0,
            &req.template_code,
            &req.name,
            req.anchor,
            now,
        )?;
        Ok(CalCreateRes { calendar_id })
    })
}

/// Luật nhuận chọn được ở chế độ Cơ bản.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum CalLeap {
    /// Không nhuận.
    None,
    /// Bốn năm một lần.
    Four,
    /// Như lịch Gregory.
    Gregorian,
}

/// Một thay đổi Cơ bản của lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CalChange {
    /// Đổi tên lịch.
    Rename {
        /// Tên mới.
        name: String,
    },
    /// Đổi tên bậc.
    RenameLevel {
        /// ID bậc.
        level_id: String,
        /// Tên mới.
        name: String,
    },
    /// Đổi số đơn vị của bậc chia đều, ví dụ một ngày 20 giờ.
    SetEven {
        /// ID bậc.
        level_id: String,
        /// Số đơn vị của bậc dưới.
        n: f64,
    },
    /// Đổi bảng độ dài.
    SetTable {
        /// ID bậc.
        level_id: String,
        /// Độ dài từng ô; `"*"` là ô nhận phần còn lại.
        #[ts(type = "Array<number | \"*\">")]
        lengths: Vec<Value>,
        /// Ô nhận phần dư, đếm từ 0.
        remainder: Option<usize>,
    },
    /// Đổi luật nhuận.
    SetLeap {
        /// ID bậc.
        level_id: String,
        /// Luật mới.
        leap: CalLeap,
    },
    /// Dời neo.
    SetAnchor {
        /// Phút thế giới ứng với đơn vị gốc số 0.
        anchor: f64,
    },
}

/// Yêu cầu sửa lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lịch.
    pub calendar_id: Uuid,
    /// Thay đổi.
    pub change: CalChange,
}

/// Kết quả sửa lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalUpdateRes {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Áp một thay đổi, áp lại cùng giá trị thì không ghi. Lỗi như `edit_basic`.
pub fn cal_update(vault: &Vault, req: CalUpdateReq, now: UtcMs) -> Result<CalUpdateRes, AppError> {
    let edit = match &req.change {
        CalChange::Rename { name } => BasicEdit::Rename(name),
        CalChange::RenameLevel { level_id, name } => BasicEdit::RenameLevel(level_id, name),
        CalChange::SetEven { level_id, n } => BasicEdit::SetEvenN(level_id, *n),
        CalChange::SetTable {
            level_id,
            lengths,
            remainder,
        } => BasicEdit::SetTable(level_id, lengths.clone(), *remainder),
        CalChange::SetLeap { level_id, leap } => BasicEdit::SetLeap(
            level_id,
            match leap {
                CalLeap::None => Leap::None,
                CalLeap::Four => Leap::Four,
                CalLeap::Gregorian => Leap::Gregorian,
            },
        ),
        CalChange::SetAnchor { anchor } => BasicEdit::SetAnchor(*anchor),
    };
    vault.write(DbFile::Workspace, |tx| {
        cal::edit_basic(tx, req.calendar_id, edit, now)
    })?;
    Ok(CalUpdateRes {
        calendar_id: req.calendar_id,
    })
}

/// Yêu cầu dựng lại lịch từ mẫu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRebuildReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lịch.
    pub calendar_id: Uuid,
    /// Mã mẫu.
    pub template_code: String,
}

/// Kết quả dựng lại. Không có bản chụp: lượt gửi lại sẽ chụp nhầm trạng thái mới.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRebuildRes {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Thay phần thuộc mẫu, giữ tên lịch, neo và giờ của cảnh. Lỗi như `rebuild_from_template`.
pub fn cal_rebuild(
    vault: &Vault,
    req: CalRebuildReq,
    now: UtcMs,
) -> Result<CalRebuildRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::rebuild_from_template(tx, req.calendar_id, &req.template_code, now)
    })?;
    Ok(CalRebuildRes {
        calendar_id: req.calendar_id,
    })
}

/// Yêu cầu hoàn tác một lượt dựng lại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRebuildUndoReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lịch.
    pub calendar_id: Uuid,
    /// Mã mẫu vừa dựng.
    pub built_template_code: String,
    /// `parts` của `cal_get` đọc trước khi dựng lại.
    pub previous: CalParts,
}

/// Kết quả hoàn tác dựng lại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRebuildUndoRes {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Đặt lại bản chụp, giữ tên lịch và neo hiện tại. Bậc hay tên gọi đã sửa sau khi dựng trả
/// `conflict.state`; đã đúng bản chụp thì thành công.
pub fn cal_rebuild_undo(
    vault: &Vault,
    req: CalRebuildUndoReq,
    now: UtcMs,
) -> Result<CalRebuildUndoRes, AppError> {
    let (code, previous) = req.previous.into_template()?;
    vault.write(DbFile::Workspace, |tx| {
        cal::edit::undo_rebuild(
            tx,
            req.calendar_id,
            &req.built_template_code,
            &code,
            previous,
            now,
        )
    })?;
    Ok(CalRebuildUndoRes {
        calendar_id: req.calendar_id,
    })
}

/// Yêu cầu xem trước việc bỏ lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRemovalPreviewReq {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Ảnh hưởng của việc bỏ lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRemovalPreviewRes {
    /// Số cảnh đang dùng hiện theo lịch.
    pub scene_count: u32,
    /// Dấu của tập cảnh đã xem, gửi lại cho `cal_remove`.
    pub seen: String,
}

/// Đếm cảnh bị ảnh hưởng. Lỗi như `preview_calendar_removal`.
pub fn cal_removal_preview(
    vault: &Vault,
    req: CalRemovalPreviewReq,
) -> Result<CalRemovalPreviewRes, AppError> {
    let preview = vault.read(DbFile::Workspace, |conn| {
        cal::preview_calendar_removal(conn, req.calendar_id)
    })?;
    Ok(CalRemovalPreviewRes {
        scene_count: preview.scene_count,
        seen: preview.seen,
    })
}

/// Yêu cầu bỏ lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lịch.
    pub calendar_id: Uuid,
    /// Dấu từ `cal_removal_preview`.
    pub seen: String,
}

/// Kết quả bỏ lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRemoveRes {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Đưa lịch vào Lưu trữ. Lỗi và quy tắc gửi lại như `remove_calendar`.
pub fn cal_remove(vault: &Vault, req: CalRemoveReq, now: UtcMs) -> Result<CalRemoveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::remove_calendar(tx, req.op_id, req.calendar_id, &req.seen, now)
    })?;
    Ok(CalRemoveRes {
        calendar_id: req.calendar_id,
    })
}

/// Yêu cầu khôi phục lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Kết quả khôi phục lịch.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalRestoreRes {
    /// ID lịch.
    pub calendar_id: Uuid,
}

/// Khôi phục lịch. Lỗi và quy tắc gửi lại như `restore_calendar`.
pub fn cal_restore(
    vault: &Vault,
    req: CalRestoreReq,
    now: UtcMs,
) -> Result<CalRestoreRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        cal::restore_calendar(tx, req.op_id, req.calendar_id, now)
    })?;
    Ok(CalRestoreRes {
        calendar_id: req.calendar_id,
    })
}
