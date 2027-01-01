//! Lệnh Quan hệ, loại quan hệ, cây gia đình và nơi chốn trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::{
        m02_wiki::WikiReadProvider,
        m03_rel::commands::{
            self, RelCreateReq, RelCreateRes, RelFamilyGetReq, RelFamilyGetRes, RelKinshipGetReq,
            RelKinshipGetRes, RelListReq, RelListRes, RelOccupantsListReq, RelOccupantsListRes,
            RelPlaceTreeReq, RelPlaceTreeRes, RelRemovalPreviewReq, RelRemovalPreviewRes,
            RelRemoveReq, RelRemoveRes, RelRemovedListReq, RelRemovedListRes, RelRestoreReq,
            RelRestoreRes, RelSpansSetReq, RelSpansSetRes, RelTransferReq, RelTransferRes,
            RelTransferUndoReq, RelTransferUndoRes, RelTypeCreateReq, RelTypeCreateRes,
            RelTypeListReq, RelTypeListRes, RelTypeRemovalPreviewReq, RelTypeRemovalPreviewRes,
            RelTypeRemoveReq, RelTypeRemoveRes, RelTypeRestoreReq, RelTypeRestoreRes,
            RelTypeSeedReq, RelTypeSeedRes, RelUpdateReq, RelUpdateRes,
        },
        m04_tl::TimelineReadProvider,
    },
};
use tauri::State;

#[tauri::command]
pub(crate) fn rel_type_seed(
    state: State<'_, AppState>,
    req: RelTypeSeedReq,
) -> Result<RelTypeSeedRes, AppError> {
    commands::rel_type_seed(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn rel_type_list(
    state: State<'_, AppState>,
    req: RelTypeListReq,
) -> Result<RelTypeListRes, AppError> {
    commands::rel_type_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn rel_type_create(
    state: State<'_, AppState>,
    req: RelTypeCreateReq,
) -> Result<RelTypeCreateRes, AppError> {
    commands::rel_type_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn rel_type_removal_preview(
    state: State<'_, AppState>,
    req: RelTypeRemovalPreviewReq,
) -> Result<RelTypeRemovalPreviewRes, AppError> {
    commands::rel_type_removal_preview(&state.session()?.vault, &WikiReadProvider, req)
}

#[tauri::command]
pub(crate) fn rel_type_remove(
    state: State<'_, AppState>,
    req: RelTypeRemoveReq,
) -> Result<RelTypeRemoveRes, AppError> {
    commands::rel_type_remove(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_type_restore(
    state: State<'_, AppState>,
    req: RelTypeRestoreReq,
) -> Result<RelTypeRestoreRes, AppError> {
    commands::rel_type_restore(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_list(
    state: State<'_, AppState>,
    req: RelListReq,
) -> Result<RelListRes, AppError> {
    commands::rel_list(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_create(
    state: State<'_, AppState>,
    req: RelCreateReq,
) -> Result<RelCreateRes, AppError> {
    commands::rel_create(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_update(
    state: State<'_, AppState>,
    req: RelUpdateReq,
) -> Result<RelUpdateRes, AppError> {
    commands::rel_update(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_spans_set(
    state: State<'_, AppState>,
    req: RelSpansSetReq,
) -> Result<RelSpansSetRes, AppError> {
    commands::rel_spans_set(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_removal_preview(
    state: State<'_, AppState>,
    req: RelRemovalPreviewReq,
) -> Result<RelRemovalPreviewRes, AppError> {
    commands::rel_removal_preview(&state.session()?.vault, &WikiReadProvider, req)
}

#[tauri::command]
pub(crate) fn rel_remove(
    state: State<'_, AppState>,
    req: RelRemoveReq,
) -> Result<RelRemoveRes, AppError> {
    commands::rel_remove(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn rel_restore(
    state: State<'_, AppState>,
    req: RelRestoreReq,
) -> Result<RelRestoreRes, AppError> {
    commands::rel_restore(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_removed_list(
    state: State<'_, AppState>,
    req: RelRemovedListReq,
) -> Result<RelRemovedListRes, AppError> {
    commands::rel_removed_list(
        &state.session()?.vault,
        &WikiReadProvider,
        &WikiReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_family_get(
    state: State<'_, AppState>,
    req: RelFamilyGetReq,
) -> Result<RelFamilyGetRes, AppError> {
    commands::rel_family_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_kinship_get(
    state: State<'_, AppState>,
    req: RelKinshipGetReq,
) -> Result<RelKinshipGetRes, AppError> {
    commands::rel_kinship_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_place_tree(
    state: State<'_, AppState>,
    req: RelPlaceTreeReq,
) -> Result<RelPlaceTreeRes, AppError> {
    commands::rel_place_tree(&state.session()?.vault, &WikiReadProvider, req)
}

#[tauri::command]
pub(crate) fn rel_occupants_list(
    state: State<'_, AppState>,
    req: RelOccupantsListReq,
) -> Result<RelOccupantsListRes, AppError> {
    commands::rel_occupants_list(&state.session()?.vault, &WikiReadProvider, req)
}

#[tauri::command]
pub(crate) fn rel_transfer(
    state: State<'_, AppState>,
    req: RelTransferReq,
) -> Result<RelTransferRes, AppError> {
    commands::rel_transfer(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_transfer_undo(
    state: State<'_, AppState>,
    req: RelTransferUndoReq,
) -> Result<RelTransferUndoRes, AppError> {
    commands::rel_transfer_undo(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}
