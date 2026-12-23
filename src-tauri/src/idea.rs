//! Lệnh Ý tưởng trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::m01_idea::commands::{
        self, IdeaArchiveReq, IdeaArchiveRes, IdeaCreateReq, IdeaCreateRes, IdeaGetReq, IdeaGetRes,
        IdeaLifecycleSetReq, IdeaLifecycleSetRes, IdeaListReq, IdeaListRes, IdeaRestoreReq,
        IdeaRestoreRes, IdeaTagCreateReq, IdeaTagCreateRes, IdeaTagLinkReq, IdeaTagLinkRes,
        IdeaTagListReq, IdeaTagListRes, IdeaUpdateReq, IdeaUpdateRes,
    },
};
use tauri::State;

#[tauri::command]
pub(crate) fn idea_create(
    state: State<'_, AppState>,
    req: IdeaCreateReq,
) -> Result<IdeaCreateRes, AppError> {
    commands::idea_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_update(
    state: State<'_, AppState>,
    req: IdeaUpdateReq,
) -> Result<IdeaUpdateRes, AppError> {
    commands::idea_update(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_get(
    state: State<'_, AppState>,
    req: IdeaGetReq,
) -> Result<IdeaGetRes, AppError> {
    commands::idea_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_list(
    state: State<'_, AppState>,
    req: IdeaListReq,
) -> Result<IdeaListRes, AppError> {
    commands::idea_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_lifecycle_set(
    state: State<'_, AppState>,
    req: IdeaLifecycleSetReq,
) -> Result<IdeaLifecycleSetRes, AppError> {
    commands::idea_lifecycle_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_archive(
    state: State<'_, AppState>,
    req: IdeaArchiveReq,
) -> Result<IdeaArchiveRes, AppError> {
    commands::idea_archive(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_restore(
    state: State<'_, AppState>,
    req: IdeaRestoreReq,
) -> Result<IdeaRestoreRes, AppError> {
    commands::idea_restore(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_tag_list(
    state: State<'_, AppState>,
    req: IdeaTagListReq,
) -> Result<IdeaTagListRes, AppError> {
    commands::idea_tag_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_tag_create(
    state: State<'_, AppState>,
    req: IdeaTagCreateReq,
) -> Result<IdeaTagCreateRes, AppError> {
    commands::idea_tag_create(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_tag_link(
    state: State<'_, AppState>,
    req: IdeaTagLinkReq,
) -> Result<IdeaTagLinkRes, AppError> {
    commands::idea_tag_link(&state.session()?.vault, req, utc_now_ms()?)
}
