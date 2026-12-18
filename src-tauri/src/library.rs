//! Lệnh `lib_*` của N2. Mỗi lệnh gọi đúng một ca dùng lõi trên kho đang mở; mutation nhận mốc UTC từ adapter.

use lilikan_core::{
    common::error::AppError,
    foundation::n2_library::{
        self, LibChapterCreateReq, LibChapterCreateRes, LibChapterListReq, LibChapterListRes,
        LibChapterMoveReq, LibChapterMoveRes, LibShelfListReq, LibShelfListRes, LibStoryCreateReq,
        LibStoryCreateRes, LibStoryGetReq, LibStoryGetRes, LibVolumeCreateReq, LibVolumeCreateRes,
        LibVolumeDeleteReq, LibVolumeDeleteRes,
    },
    modules::m04_tl::TimelineVolumeLifecycle,
};
use tauri::State;

use crate::state::{AppState, utc_now_ms};

#[tauri::command]
pub(crate) fn lib_shelf_list(
    state: State<'_, AppState>,
    req: LibShelfListReq,
) -> Result<LibShelfListRes, AppError> {
    n2_library::lib_shelf_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_story_create(
    state: State<'_, AppState>,
    req: LibStoryCreateReq,
) -> Result<LibStoryCreateRes, AppError> {
    n2_library::lib_story_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_story_get(
    state: State<'_, AppState>,
    req: LibStoryGetReq,
) -> Result<LibStoryGetRes, AppError> {
    n2_library::lib_story_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_volume_create(
    state: State<'_, AppState>,
    req: LibVolumeCreateReq,
) -> Result<LibVolumeCreateRes, AppError> {
    n2_library::lib_volume_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_volume_delete(
    state: State<'_, AppState>,
    req: LibVolumeDeleteReq,
) -> Result<LibVolumeDeleteRes, AppError> {
    n2_library::lib_volume_delete_with_hooks(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        &[&TimelineVolumeLifecycle],
    )
}

#[tauri::command]
pub(crate) fn lib_chapter_create(
    state: State<'_, AppState>,
    req: LibChapterCreateReq,
) -> Result<LibChapterCreateRes, AppError> {
    n2_library::lib_chapter_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_chapter_list(
    state: State<'_, AppState>,
    req: LibChapterListReq,
) -> Result<LibChapterListRes, AppError> {
    n2_library::lib_chapter_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_chapter_move(
    state: State<'_, AppState>,
    req: LibChapterMoveReq,
) -> Result<LibChapterMoveRes, AppError> {
    n2_library::lib_chapter_move(&state.session()?.vault, req, utc_now_ms()?)
}
