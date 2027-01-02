//! Lệnh Ý tưởng trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::m01_idea::commands::{
        self, IdeaArchiveReq, IdeaArchiveRes, IdeaCopyReq, IdeaCopyRes, IdeaCreateReq,
        IdeaCreateRes, IdeaDraftCreateReq, IdeaDraftCreateRes, IdeaGetReq, IdeaGetRes,
        IdeaLifecycleSetReq, IdeaLifecycleSetRes, IdeaListReq, IdeaListRes, IdeaRestoreReq,
        IdeaRestoreRes, IdeaReviewBeginReq, IdeaReviewBeginRes, IdeaReviewCloseReq,
        IdeaReviewCloseRes, IdeaReviewNextReq, IdeaReviewNextRes, IdeaReviewOpenReq,
        IdeaReviewOpenRes, IdeaReviewRateReq, IdeaReviewRateRes, IdeaReviewUndoReq,
        IdeaReviewUndoRes, IdeaSceneCountsReq, IdeaSceneCountsRes, IdeaShareReq, IdeaShareRes,
        IdeaTagCreateReq, IdeaTagCreateRes, IdeaTagLinkReq, IdeaTagLinkRes, IdeaTagListReq,
        IdeaTagListRes, IdeaTagRemoveReq, IdeaTagRemoveRes, IdeaTagRenameReq, IdeaTagRenameRes,
        IdeaUnshareReq, IdeaUnshareRes, IdeaUpdateReq, IdeaUpdateRes, IdeaUseAttachReq,
        IdeaUseAttachRes, IdeaUseDetachReq, IdeaUseDetachRes, IdeaUseListReq, IdeaUseListRes,
        IdeaUseRestoreReq, IdeaUseRestoreRes, IdeaUseSetReq, IdeaUseSetRes,
    },
    modules::m04_tl::TimelineReadProvider,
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
    // Điểm nối neo chỉ đăng ký ở Editor của phiên, nên sửa ý và lưu Chương báo cùng một danh sách.
    let session = state.session()?;
    let hooks = session.editor.registered_anchor_hooks();
    commands::idea_update(&session.vault, req, &hooks, utc_now_ms()?)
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
    commands::idea_list(&state.session()?.vault, &TimelineReadProvider, req)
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

#[tauri::command]
pub(crate) fn idea_tag_rename(
    state: State<'_, AppState>,
    req: IdeaTagRenameReq,
) -> Result<IdeaTagRenameRes, AppError> {
    commands::idea_tag_rename(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_tag_remove(
    state: State<'_, AppState>,
    req: IdeaTagRemoveReq,
) -> Result<IdeaTagRemoveRes, AppError> {
    commands::idea_tag_remove(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_scene_counts(
    state: State<'_, AppState>,
    req: IdeaSceneCountsReq,
) -> Result<IdeaSceneCountsRes, AppError> {
    commands::idea_scene_counts(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_use_attach(
    state: State<'_, AppState>,
    req: IdeaUseAttachReq,
) -> Result<IdeaUseAttachRes, AppError> {
    commands::idea_use_attach(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_use_set(
    state: State<'_, AppState>,
    req: IdeaUseSetReq,
) -> Result<IdeaUseSetRes, AppError> {
    commands::idea_use_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_use_detach(
    state: State<'_, AppState>,
    req: IdeaUseDetachReq,
) -> Result<IdeaUseDetachRes, AppError> {
    commands::idea_use_detach(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_use_restore(
    state: State<'_, AppState>,
    req: IdeaUseRestoreReq,
) -> Result<IdeaUseRestoreRes, AppError> {
    commands::idea_use_restore(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_use_list(
    state: State<'_, AppState>,
    req: IdeaUseListReq,
) -> Result<IdeaUseListRes, AppError> {
    commands::idea_use_list(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn idea_share(
    state: State<'_, AppState>,
    req: IdeaShareReq,
) -> Result<IdeaShareRes, AppError> {
    commands::idea_share(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_unshare(
    state: State<'_, AppState>,
    req: IdeaUnshareReq,
) -> Result<IdeaUnshareRes, AppError> {
    commands::idea_unshare(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_copy(
    state: State<'_, AppState>,
    req: IdeaCopyReq,
) -> Result<IdeaCopyRes, AppError> {
    commands::idea_copy(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_draft_create(
    state: State<'_, AppState>,
    req: IdeaDraftCreateReq,
) -> Result<IdeaDraftCreateRes, AppError> {
    commands::idea_draft_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_review_open(
    state: State<'_, AppState>,
    req: IdeaReviewOpenReq,
) -> Result<IdeaReviewOpenRes, AppError> {
    commands::idea_review_open(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_review_begin(
    state: State<'_, AppState>,
    req: IdeaReviewBeginReq,
) -> Result<IdeaReviewBeginRes, AppError> {
    commands::idea_review_begin(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_review_next(
    state: State<'_, AppState>,
    req: IdeaReviewNextReq,
) -> Result<IdeaReviewNextRes, AppError> {
    commands::idea_review_next(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn idea_review_rate(
    state: State<'_, AppState>,
    req: IdeaReviewRateReq,
) -> Result<IdeaReviewRateRes, AppError> {
    commands::idea_review_rate(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_review_undo(
    state: State<'_, AppState>,
    req: IdeaReviewUndoReq,
) -> Result<IdeaReviewUndoRes, AppError> {
    commands::idea_review_undo(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn idea_review_close(
    state: State<'_, AppState>,
    req: IdeaReviewCloseReq,
) -> Result<IdeaReviewCloseRes, AppError> {
    commands::idea_review_close(&state.session()?.vault, req)
}
