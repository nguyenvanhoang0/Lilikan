//! Lệnh `pub_*` của M9 trên phiên kho hiện hành. Mỗi lệnh gọi đúng một ca dùng lõi.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::m09_pub::commands::{self, *},
};
use tauri::State;

#[tauri::command]
pub(crate) fn pub_target_create(
    state: State<'_, AppState>,
    req: PubTargetCreateReq,
) -> Result<PubTargetCreateRes, AppError> {
    commands::pub_target_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_target_rename(
    state: State<'_, AppState>,
    req: PubTargetRenameReq,
) -> Result<PubTargetRenameRes, AppError> {
    commands::pub_target_rename(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn pub_target_default_get(
    state: State<'_, AppState>,
    req: PubTargetDefaultGetReq,
) -> Result<PubTargetDefaultGetRes, AppError> {
    commands::pub_target_default_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn pub_target_default_set(
    state: State<'_, AppState>,
    req: PubTargetDefaultSetReq,
) -> Result<PubTargetDefaultSetRes, AppError> {
    commands::pub_target_default_set(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn pub_readiness_confirm(
    state: State<'_, AppState>,
    req: PubReadinessConfirmReq,
) -> Result<PubReadinessConfirmRes, AppError> {
    commands::pub_readiness_confirm(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_readiness_revoke(
    state: State<'_, AppState>,
    req: PubReadinessRevokeReq,
) -> Result<PubReadinessRevokeRes, AppError> {
    commands::pub_readiness_revoke(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_record_add(
    state: State<'_, AppState>,
    req: PubRecordAddReq,
) -> Result<PubRecordAddRes, AppError> {
    commands::pub_record_add(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_record_bind(
    state: State<'_, AppState>,
    req: PubRecordBindReq,
) -> Result<PubRecordBindRes, AppError> {
    commands::pub_record_bind(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_record_update(
    state: State<'_, AppState>,
    req: PubRecordUpdateReq,
) -> Result<PubRecordUpdateRes, AppError> {
    commands::pub_record_update(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_record_void(
    state: State<'_, AppState>,
    req: PubRecordVoidReq,
) -> Result<PubRecordVoidRes, AppError> {
    commands::pub_record_void(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_record_restore(
    state: State<'_, AppState>,
    req: PubRecordRestoreReq,
) -> Result<PubRecordRestoreRes, AppError> {
    commands::pub_record_restore(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_record_add_many(
    state: State<'_, AppState>,
    req: PubRecordAddManyReq,
) -> Result<PubRecordAddManyRes, AppError> {
    commands::pub_record_add_many(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn pub_record_list(
    state: State<'_, AppState>,
    req: PubRecordListReq,
) -> Result<PubRecordListRes, AppError> {
    commands::pub_record_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn pub_progress_get(
    state: State<'_, AppState>,
    req: PubProgressGetReq,
) -> Result<PubProgressGetRes, AppError> {
    commands::pub_progress_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn pub_story_progress_get(
    state: State<'_, AppState>,
    req: PubStoryProgressGetReq,
) -> Result<PubStoryProgressGetRes, AppError> {
    commands::pub_story_progress_get(&state.session()?.vault, req)
}
