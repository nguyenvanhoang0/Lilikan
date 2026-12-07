//! Lệnh `cfg_diag_mark`: chuyển mốc HP-01 và mẫu SD-02 của giao diện vào bộ ghi chẩn đoán N6.

use lilikan_core::{
    common::error::AppError,
    foundation::n6_framework::diagnostics::{CfgDiagMarkReq, CfgDiagMarkRes},
};
use tauri::State;

use crate::state::AppState;

/// Bộ ghi không mở được hoặc đã đóng thì trả `accepted: false`, không chặn luồng viết.
#[tauri::command]
pub(crate) fn cfg_diag_mark(
    state: State<'_, AppState>,
    req: CfgDiagMarkReq,
) -> Result<CfgDiagMarkRes, AppError> {
    match state.lock_recorder()?.as_ref() {
        Some(recorder) => recorder.cfg_diag_mark(req),
        None => Ok(CfgDiagMarkRes { accepted: false }),
    }
}
