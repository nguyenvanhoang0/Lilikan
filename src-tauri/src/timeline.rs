//! Lệnh Timeline trên kho của phiên hiện tại.
use crate::{
    module_hooks::SCENE,
    state::{AppState, utc_now_ms},
};
use lilikan_core::modules::m04_tl::commands::{
    TlChapterScenesGetReq, TlChapterScenesGetRes, TlSceneCreateFromTextReq,
    TlSceneCreateFromTextRes, TlScenePartSplitReq, TlScenePartSplitRes, TlScenePartSplitUndoReq,
    TlScenePartSplitUndoRes,
};
use lilikan_core::{
    common::error::AppError,
    modules::m04_tl::commands::{
        self, TlArcArchiveReq, TlArcArchiveRes, TlArcCreateReq, TlArcCreateRes, TlArcMemberAddReq,
        TlArcMemberAddRes, TlArcMemberRemoveReq, TlArcMemberRemoveRes, TlArcRestoreReq,
        TlArcRestoreRes, TlArcSaveReq, TlArcSaveRes, TlArcUpdateReq, TlArcUpdateRes,
        TlNarrativeListReq, TlNarrativeListRes, TlSceneArchiveReq, TlSceneArchiveRes,
        TlSceneCreateReq, TlSceneCreateRes, TlSceneMoveReq, TlSceneMoveRes, TlSceneRestoreReq,
        TlSceneRestoreRes, TlSceneUpdateReq, TlSceneUpdateRes, TlTimelineAllListReq,
        TlTimelineAllListRes, TlTimelineCreateReq, TlTimelineCreateRes, TlTimelineListReq,
        TlTimelineListRes, TlTimelineRenameReq, TlTimelineRenameRes, TlViewGetReq, TlViewGetRes,
    },
};
use tauri::State;

#[tauri::command]
pub(crate) fn tl_view_get(
    state: State<'_, AppState>,
    req: TlViewGetReq,
) -> Result<TlViewGetRes, AppError> {
    commands::tl_view_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_timeline_list(
    state: State<'_, AppState>,
    req: TlTimelineListReq,
) -> Result<TlTimelineListRes, AppError> {
    commands::tl_timeline_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_chapter_scenes_get(
    state: State<'_, AppState>,
    req: TlChapterScenesGetReq,
) -> Result<TlChapterScenesGetRes, AppError> {
    commands::tl_chapter_scenes_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_narrative_list(
    state: State<'_, AppState>,
    req: TlNarrativeListReq,
) -> Result<TlNarrativeListRes, AppError> {
    commands::tl_narrative_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_scene_create_from_text(
    state: State<'_, AppState>,
    req: TlSceneCreateFromTextReq,
) -> Result<TlSceneCreateFromTextRes, AppError> {
    commands::tl_scene_create_from_text(&state.session()?.vault, req, utc_now_ms()?, SCENE)
}

#[tauri::command]
pub(crate) fn tl_scene_create(
    state: State<'_, AppState>,
    req: TlSceneCreateReq,
) -> Result<TlSceneCreateRes, AppError> {
    commands::tl_scene_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn tl_scene_part_split(
    state: State<'_, AppState>,
    req: TlScenePartSplitReq,
) -> Result<TlScenePartSplitRes, AppError> {
    commands::tl_scene_part_split(&state.session()?.vault, req, utc_now_ms()?, SCENE)
}

#[tauri::command]
pub(crate) fn tl_scene_part_split_undo(
    state: State<'_, AppState>,
    req: TlScenePartSplitUndoReq,
) -> Result<TlScenePartSplitUndoRes, AppError> {
    commands::tl_scene_part_split_undo(&state.session()?.vault, req, utc_now_ms()?, SCENE)
}

#[tauri::command]
pub(crate) fn tl_scene_update(
    state: State<'_, AppState>,
    req: TlSceneUpdateReq,
) -> Result<TlSceneUpdateRes, AppError> {
    commands::tl_scene_update(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_scene_move(
    state: State<'_, AppState>,
    req: TlSceneMoveReq,
) -> Result<TlSceneMoveRes, AppError> {
    commands::tl_scene_move(&state.session()?.vault, req, utc_now_ms()?, SCENE)
}

#[tauri::command]
pub(crate) fn tl_scene_archive(
    state: State<'_, AppState>,
    req: TlSceneArchiveReq,
) -> Result<TlSceneArchiveRes, AppError> {
    commands::tl_scene_archive(&state.session()?.vault, req, utc_now_ms()?, SCENE)
}

#[tauri::command]
pub(crate) fn tl_scene_restore(
    state: State<'_, AppState>,
    req: TlSceneRestoreReq,
) -> Result<TlSceneRestoreRes, AppError> {
    commands::tl_scene_restore(&state.session()?.vault, req, utc_now_ms()?, SCENE)
}

#[tauri::command]
pub(crate) fn tl_arc_create(
    state: State<'_, AppState>,
    req: TlArcCreateReq,
) -> Result<TlArcCreateRes, AppError> {
    commands::tl_arc_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn tl_arc_update(
    state: State<'_, AppState>,
    req: TlArcUpdateReq,
) -> Result<TlArcUpdateRes, AppError> {
    commands::tl_arc_update(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_arc_member_add(
    state: State<'_, AppState>,
    req: TlArcMemberAddReq,
) -> Result<TlArcMemberAddRes, AppError> {
    commands::tl_arc_member_add(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_arc_member_remove(
    state: State<'_, AppState>,
    req: TlArcMemberRemoveReq,
) -> Result<TlArcMemberRemoveRes, AppError> {
    commands::tl_arc_member_remove(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_timeline_all_list(
    state: State<'_, AppState>,
    req: TlTimelineAllListReq,
) -> Result<TlTimelineAllListRes, AppError> {
    commands::tl_timeline_all_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_timeline_create(
    state: State<'_, AppState>,
    req: TlTimelineCreateReq,
) -> Result<TlTimelineCreateRes, AppError> {
    commands::tl_timeline_create(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_timeline_rename(
    state: State<'_, AppState>,
    req: TlTimelineRenameReq,
) -> Result<TlTimelineRenameRes, AppError> {
    commands::tl_timeline_rename(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tl_arc_save(
    state: State<'_, AppState>,
    req: TlArcSaveReq,
) -> Result<TlArcSaveRes, AppError> {
    commands::tl_arc_save(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn tl_arc_archive(
    state: State<'_, AppState>,
    req: TlArcArchiveReq,
) -> Result<TlArcArchiveRes, AppError> {
    commands::tl_arc_archive(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn tl_arc_restore(
    state: State<'_, AppState>,
    req: TlArcRestoreReq,
) -> Result<TlArcRestoreRes, AppError> {
    commands::tl_arc_restore(&state.session()?.vault, req, utc_now_ms()?)
}
