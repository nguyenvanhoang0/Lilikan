//! Lệnh Lịch và giờ của cảnh trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::{
        m04_tl::TimelineReadProvider,
        m05_cal::commands::{
            self, CalConvertReq, CalConvertRes, CalCreateReq, CalCreateRes, CalGetReq, CalGetRes,
            CalListReq, CalListRes, CalRebuildReq, CalRebuildRes, CalRebuildUndoReq,
            CalRebuildUndoRes, CalRemovalPreviewReq, CalRemovalPreviewRes, CalRemoveReq,
            CalRemoveRes, CalRestoreReq, CalRestoreRes, CalSceneTimeClearReq, CalSceneTimeClearRes,
            CalSceneTimeListReq, CalSceneTimeListRes, CalSceneTimePreviewReq,
            CalSceneTimePreviewRes, CalSceneTimeRestoreReq, CalSceneTimeRestoreRes,
            CalSceneTimeSetReq, CalSceneTimeSetRes, CalTemplateListReq, CalTemplateListRes,
            CalUpdateReq, CalUpdateRes,
        },
    },
};
use tauri::State;

#[tauri::command]
pub(crate) fn cal_list(
    state: State<'_, AppState>,
    req: CalListReq,
) -> Result<CalListRes, AppError> {
    commands::cal_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn cal_get(state: State<'_, AppState>, req: CalGetReq) -> Result<CalGetRes, AppError> {
    commands::cal_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn cal_template_list(req: CalTemplateListReq) -> Result<CalTemplateListRes, AppError> {
    commands::cal_template_list(req)
}

#[tauri::command]
pub(crate) fn cal_create(
    state: State<'_, AppState>,
    req: CalCreateReq,
) -> Result<CalCreateRes, AppError> {
    commands::cal_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn cal_update(
    state: State<'_, AppState>,
    req: CalUpdateReq,
) -> Result<CalUpdateRes, AppError> {
    commands::cal_update(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn cal_rebuild(
    state: State<'_, AppState>,
    req: CalRebuildReq,
) -> Result<CalRebuildRes, AppError> {
    commands::cal_rebuild(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn cal_rebuild_undo(
    state: State<'_, AppState>,
    req: CalRebuildUndoReq,
) -> Result<CalRebuildUndoRes, AppError> {
    commands::cal_rebuild_undo(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn cal_removal_preview(
    state: State<'_, AppState>,
    req: CalRemovalPreviewReq,
) -> Result<CalRemovalPreviewRes, AppError> {
    commands::cal_removal_preview(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn cal_remove(
    state: State<'_, AppState>,
    req: CalRemoveReq,
) -> Result<CalRemoveRes, AppError> {
    commands::cal_remove(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn cal_restore(
    state: State<'_, AppState>,
    req: CalRestoreReq,
) -> Result<CalRestoreRes, AppError> {
    commands::cal_restore(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn cal_convert(
    state: State<'_, AppState>,
    req: CalConvertReq,
) -> Result<CalConvertRes, AppError> {
    commands::cal_convert(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn cal_scene_time_list(
    state: State<'_, AppState>,
    req: CalSceneTimeListReq,
) -> Result<CalSceneTimeListRes, AppError> {
    commands::cal_scene_time_list(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn cal_scene_time_set(
    state: State<'_, AppState>,
    req: CalSceneTimeSetReq,
) -> Result<CalSceneTimeSetRes, AppError> {
    commands::cal_scene_time_set(
        &state.session()?.vault,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn cal_scene_time_clear(
    state: State<'_, AppState>,
    req: CalSceneTimeClearReq,
) -> Result<CalSceneTimeClearRes, AppError> {
    commands::cal_scene_time_clear(
        &state.session()?.vault,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn cal_scene_time_restore(
    state: State<'_, AppState>,
    req: CalSceneTimeRestoreReq,
) -> Result<CalSceneTimeRestoreRes, AppError> {
    commands::cal_scene_time_restore(
        &state.session()?.vault,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn cal_scene_time_preview(
    state: State<'_, AppState>,
    req: CalSceneTimePreviewReq,
) -> Result<CalSceneTimePreviewRes, AppError> {
    commands::cal_scene_time_preview(&state.session()?.vault, &TimelineReadProvider, req)
}
