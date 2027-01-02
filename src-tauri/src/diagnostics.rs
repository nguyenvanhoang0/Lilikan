//! Lệnh chẩn đoán: báo mốc HP-01, mẫu SD-02 và đọc sự cố cửa sổ.

use lilikan_core::{
    common::error::AppError,
    foundation::n6_framework::diagnostics::{
        CfgDiagMarkReq, CfgDiagMarkRes, DiagFailureLine, DiagRunLine, RunOutcome, abnormal_runs,
        failure_lines,
    },
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime, State};

use crate::{state::AppState, window_recovery::WindowRecovery};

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

/// Lệnh đọc không nhận tham số (A19, P-B16).
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgIncidentGetReq {}

/// Số lần tải lại của trang hiện tại và kết cục lần chạy trước của máy.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgIncidentGetRes {
    reloaded: u32,
    previous_outcome: Option<RunOutcome>,
}

/// Chỉ đọc ảnh chụp kết cục từ lúc mở ứng dụng và lần tải lại hiện tại.
#[tauri::command]
pub(crate) fn cfg_incident_get<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    req: CfgIncidentGetReq,
) -> Result<CfgIncidentGetRes, AppError> {
    let CfgIncidentGetReq {} = req;
    Ok(CfgIncidentGetRes {
        reloaded: app
            .try_state::<WindowRecovery>()
            .map_or(0, |recovery| recovery.reloaded()),
        previous_outcome: state.previous_outcome,
    })
}

/// Lệnh đọc không nhận tham số (P-F88).
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgDiagReportGetReq {}

/// Các lần lỗi, và các lượt mở app không đóng êm, trong hạn giữ chẩn đoán, cũ trước (P-F88, P-U02).
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgDiagReportGetRes {
    failures: Vec<DiagFailureLine>,
    runs: Vec<DiagRunLine>,
}

/// Đọc tệp chẩn đoán ở ngoài kho, nên chạy được cả khi chưa mở được kho nào (P-F88, ca 20, 20b).
#[tauri::command(async)]
pub(crate) fn cfg_diag_report_get(
    state: State<'_, AppState>,
    req: CfgDiagReportGetReq,
) -> Result<CfgDiagReportGetRes, AppError> {
    let CfgDiagReportGetReq {} = req;
    Ok(CfgDiagReportGetRes {
        failures: failure_lines(state.data_directory())?,
        runs: abnormal_runs(state.data_directory())?,
    })
}
