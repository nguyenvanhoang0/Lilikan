//! N2 giữ định danh thao tác và lịch sử, M9 kiểm tra riêng hai mốc đăng.
use super::{
    ConfirmProgress, ProgressRow, confirm_progress, current_progress, mark_language_sql,
    progress::invalid,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Phạm vi đọc mốc của một Chương.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressGetReq {
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: String,
}
/// Các mốc hiện hành theo thứ tự công việc và phát hành.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressGetRes {
    pub stages: Vec<ProgressRow>,
}

/// Yêu cầu xác nhận, chỉ Dự kiến và Đang viết được bỏ cặp Doc và revision.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: String,
    pub stage_code: String,
    #[ts(optional)]
    pub doc_id: Option<DocId>,
    #[ts(optional)]
    pub revision_id: Option<Uuid>,
}
/// Định danh bền của lần xác nhận, bằng op_id.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmRes {
    pub progress_id: Uuid,
}

/// Thu hồi theo ID, không cần bên gọi khai lại phạm vi hay loại mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressRevokeReq {
    pub op_id: OpId,
    pub progress_id: Uuid,
}
/// Thu hồi thành công, không xóa lịch sử.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressRevokeRes {}

/// Hoàn tác đúng một lần xác nhận. Không có `op_id`: `progress_id` đã chỉ đúng một lượt (P-E11).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressUndoReq {
    pub progress_id: Uuid,
}
/// Mốc bị thay đã có hiệu lực trở lại, nếu có.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressUndoRes {}

/// Đọc mốc theo thứ tự hiển thị. Chương ngoài ngữ cảnh trả `notfound.object`.
pub fn lib_progress_get(
    vault: &Vault,
    req: LibProgressGetReq,
) -> Result<LibProgressGetRes, AppError> {
    let mut stages = vault.read(DbFile::Workspace, |conn| {
        current_progress(conn, req.context_id, req.chapter_id, &req.language_tag)
    })?;
    sort_for_display(&mut stages);
    Ok(LibProgressGetRes { stages })
}

/// Xếp mốc theo thứ tự làm việc, từ Dự kiến tới Đã đăng.
pub(super) fn sort_for_display(stages: &mut [ProgressRow]) {
    let order = [
        "planned",
        "writing",
        "draft_done",
        "edited",
        "ready",
        "published",
    ];
    stages.sort_by_key(|row| {
        order
            .iter()
            .position(|s| *s == row.stage_code)
            .unwrap_or(order.len())
    });
}

/// Xác nhận bốn mốc nền. Mốc đăng phải qua M9, trùng ID khác dữ liệu trả `conflict.state`.
pub fn lib_progress_confirm(
    vault: &Vault,
    req: LibProgressConfirmReq,
    now: UtcMs,
) -> Result<LibProgressConfirmRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        confirm_once(tx, &req, now, || {
            if matches!(req.stage_code.as_str(), "ready" | "published") {
                return Err(invalid(
                    "stage_code",
                    "Publishing stage requires a publishing check",
                ));
            }
            Ok(())
        })
    })
}

// So cả hàng đã thu hồi trước khi xét trạng thái hiện tại để không làm sống lại mốc cũ.
pub(crate) fn confirm_once(
    tx: &Transaction<'_>,
    r: &LibProgressConfirmReq,
    now: UtcMs,
    check: impl FnOnce() -> Result<(), AppError>,
) -> Result<LibProgressConfirmRes, AppError> {
    let id = r.op_id.0;
    let same: Option<bool> = tx
        .query_row(
            "SELECT context_id=?2 AND chapter_id=?3 AND language_tag=?4 AND stage_code=?5
             AND doc_id IS ?6 AND revision_id IS ?7 AND batch_id IS NULL FROM work_progress WHERE progress_id=?1",
            params![
                id.as_bytes(),
                r.context_id.to_bytes(),
                r.chapter_id.to_bytes(),
                r.language_tag,
                r.stage_code,
                r.doc_id.map(|d| d.to_bytes()),
                r.revision_id.map(Uuid::into_bytes)
            ],
            |row| row.get(0),
        )
        .optional()?;
    match same {
        Some(true) => return Ok(LibProgressConfirmRes { progress_id: id }),
        Some(false) => return Err(AppError::new("conflict.state")),
        None => check()?,
    }
    let progress_id = confirm_progress(
        tx,
        &ConfirmProgress {
            progress_id: Some(id),
            context_id: r.context_id,
            chapter_id: r.chapter_id,
            language_tag: &r.language_tag,
            stage_code: &r.stage_code,
            doc_id: r.doc_id,
            revision_id: r.revision_id,
            now,
        },
    )?;
    Ok(LibProgressConfirmRes { progress_id })
}

/// Phạm vi và nhãn của mốc. `language_tag` là ngôn ngữ mốc đang thuộc về, không phải lúc ghi.
pub(crate) fn progress_scope(
    conn: &Connection,
    id: Uuid,
) -> Result<(LibProgressGetReq, String), AppError> {
    conn.query_row(
        &format!(
            "SELECT context_id, chapter_id, {}, stage_code
             FROM work_progress mark WHERE progress_id = ?1",
            mark_language_sql("mark")
        ),
        [id.as_bytes()],
        |row| {
            let scope = LibProgressGetReq {
                context_id: ContextId::from_bytes(row.get(0)?),
                chapter_id: ChapterId::from_bytes(row.get(1)?),
                language_tag: row.get(2)?,
            };
            Ok((scope, row.get(3)?))
        },
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}
