//! Lệnh `cfg_activity_mark` (Hợp đồng giao tiếp §2, quyết định 08/12; phiếu P-B14): chuyển dấu thao tác đã
//! chốt của editor vào bộ ghi phiên N6 của kho đang mở. Quy mốc và chống trùng `op_id` ở `journal.rs`.

use lilikan_core::{
    common::error::AppError,
    foundation::n6_framework::session_recorder::{CfgActivityMarkReq, CfgActivityMarkRes},
};
use tauri::State;

use crate::state::AppState;

/// Dấu là dữ liệu tiện ích: kho không có bộ ghi (chỉ đọc) hoặc Doc chưa mở ở khung chính trong lần mở kho
/// này thì trả `accepted: false`, không chặn luồng viết. Chưa mở kho trả lỗi của `session()`.
#[tauri::command]
pub(crate) fn cfg_activity_mark(
    state: State<'_, AppState>,
    req: CfgActivityMarkReq,
) -> Result<CfgActivityMarkRes, AppError> {
    let session = state.session()?;
    let accepted = session
        .journal
        .as_ref()
        .is_some_and(|journal| journal.marks(&session.editor, &session.vault, req));
    Ok(CfgActivityMarkRes { accepted })
}
