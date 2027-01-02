//! Lệnh Quan hệ, loại quan hệ, cây gia đình, nơi chốn, cấp bậc và cây kỹ năng trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::{
        m02_wiki::WikiReadProvider,
        m03_rel::commands::{
            self, RelCreateReq, RelCreateRes, RelFamilyGetReq, RelFamilyGetRes, RelKinshipGetReq,
            RelKinshipGetRes, RelListReq, RelListRes, RelOccupantsListReq, RelOccupantsListRes,
            RelPlaceTreeReq, RelPlaceTreeRes, RelRankAtGetReq, RelRankAtGetRes,
            RelRankHistoryGetReq, RelRankHistoryGetRes, RelRankHoldersGetReq, RelRankHoldersGetRes,
            RelRankHoldingAddReq, RelRankHoldingAddRes, RelRankHoldingRemoveReq,
            RelRankHoldingRemoveRes, RelRankHoldingUpdateReq, RelRankHoldingUpdateRes,
            RelRankLevelsSetReq, RelRankLevelsSetRes, RelRankSystemArchiveReq,
            RelRankSystemArchiveRes, RelRankSystemCreateReq, RelRankSystemCreateRes,
            RelRankSystemListReq, RelRankSystemListRes, RelRankSystemRenameReq,
            RelRankSystemRenameRes, RelRankSystemRestoreReq, RelRankSystemRestoreRes,
            RelRemovalPreviewReq, RelRemovalPreviewRes, RelRemoveReq, RelRemoveRes,
            RelRemovedListReq, RelRemovedListRes, RelRestoreReq, RelRestoreRes, RelSkillAtGetReq,
            RelSkillAtGetRes, RelSkillHistoryGetReq, RelSkillHistoryGetRes, RelSkillLearnersGetReq,
            RelSkillLearnersGetRes, RelSkillPrereqsSetReq, RelSkillPrereqsSetRes,
            RelSkillRecordAddReq, RelSkillRecordAddRes, RelSkillRecordRemoveReq,
            RelSkillRecordRemoveRes, RelSkillRemoveReq, RelSkillRemoveRes, RelSkillSaveReq,
            RelSkillSaveRes, RelSkillTreeArchiveReq, RelSkillTreeArchiveRes, RelSkillTreeCreateReq,
            RelSkillTreeCreateRes, RelSkillTreeGetReq, RelSkillTreeGetRes, RelSkillTreeListReq,
            RelSkillTreeListRes, RelSkillTreeRenameReq, RelSkillTreeRenameRes,
            RelSkillTreeRestoreReq, RelSkillTreeRestoreRes, RelSpansSetReq, RelSpansSetRes,
            RelTransferReq, RelTransferRes, RelTransferUndoReq, RelTransferUndoRes,
            RelTypeCreateReq, RelTypeCreateRes, RelTypeListReq, RelTypeListRes,
            RelTypeRemovalPreviewReq, RelTypeRemovalPreviewRes, RelTypeRemoveReq, RelTypeRemoveRes,
            RelTypeRestoreReq, RelTypeRestoreRes, RelTypeSeedReq, RelTypeSeedRes, RelUpdateReq,
            RelUpdateRes,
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
pub(crate) fn rel_rank_system_list(
    state: State<'_, AppState>,
    req: RelRankSystemListReq,
) -> Result<RelRankSystemListRes, AppError> {
    commands::rel_rank_system_list(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_system_create(
    state: State<'_, AppState>,
    req: RelRankSystemCreateReq,
) -> Result<RelRankSystemCreateRes, AppError> {
    commands::rel_rank_system_create(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_system_rename(
    state: State<'_, AppState>,
    req: RelRankSystemRenameReq,
) -> Result<RelRankSystemRenameRes, AppError> {
    commands::rel_rank_system_rename(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_system_archive(
    state: State<'_, AppState>,
    req: RelRankSystemArchiveReq,
) -> Result<RelRankSystemArchiveRes, AppError> {
    commands::rel_rank_system_archive(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_system_restore(
    state: State<'_, AppState>,
    req: RelRankSystemRestoreReq,
) -> Result<RelRankSystemRestoreRes, AppError> {
    commands::rel_rank_system_restore(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_levels_set(
    state: State<'_, AppState>,
    req: RelRankLevelsSetReq,
) -> Result<RelRankLevelsSetRes, AppError> {
    commands::rel_rank_levels_set(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_history_get(
    state: State<'_, AppState>,
    req: RelRankHistoryGetReq,
) -> Result<RelRankHistoryGetRes, AppError> {
    commands::rel_rank_history_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_at_get(
    state: State<'_, AppState>,
    req: RelRankAtGetReq,
) -> Result<RelRankAtGetRes, AppError> {
    commands::rel_rank_at_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_holders_get(
    state: State<'_, AppState>,
    req: RelRankHoldersGetReq,
) -> Result<RelRankHoldersGetRes, AppError> {
    commands::rel_rank_holders_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_holding_add(
    state: State<'_, AppState>,
    req: RelRankHoldingAddReq,
) -> Result<RelRankHoldingAddRes, AppError> {
    commands::rel_rank_holding_add(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_holding_update(
    state: State<'_, AppState>,
    req: RelRankHoldingUpdateReq,
) -> Result<RelRankHoldingUpdateRes, AppError> {
    commands::rel_rank_holding_update(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_rank_holding_remove(
    state: State<'_, AppState>,
    req: RelRankHoldingRemoveReq,
) -> Result<RelRankHoldingRemoveRes, AppError> {
    commands::rel_rank_holding_remove(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_tree_list(
    state: State<'_, AppState>,
    req: RelSkillTreeListReq,
) -> Result<RelSkillTreeListRes, AppError> {
    commands::rel_skill_tree_list(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_tree_get(
    state: State<'_, AppState>,
    req: RelSkillTreeGetReq,
) -> Result<RelSkillTreeGetRes, AppError> {
    commands::rel_skill_tree_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_at_get(
    state: State<'_, AppState>,
    req: RelSkillAtGetReq,
) -> Result<RelSkillAtGetRes, AppError> {
    commands::rel_skill_at_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_learners_get(
    state: State<'_, AppState>,
    req: RelSkillLearnersGetReq,
) -> Result<RelSkillLearnersGetRes, AppError> {
    commands::rel_skill_learners_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_tree_create(
    state: State<'_, AppState>,
    req: RelSkillTreeCreateReq,
) -> Result<RelSkillTreeCreateRes, AppError> {
    commands::rel_skill_tree_create(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_tree_rename(
    state: State<'_, AppState>,
    req: RelSkillTreeRenameReq,
) -> Result<RelSkillTreeRenameRes, AppError> {
    commands::rel_skill_tree_rename(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_tree_archive(
    state: State<'_, AppState>,
    req: RelSkillTreeArchiveReq,
) -> Result<RelSkillTreeArchiveRes, AppError> {
    commands::rel_skill_tree_archive(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_tree_restore(
    state: State<'_, AppState>,
    req: RelSkillTreeRestoreReq,
) -> Result<RelSkillTreeRestoreRes, AppError> {
    commands::rel_skill_tree_restore(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_history_get(
    state: State<'_, AppState>,
    req: RelSkillHistoryGetReq,
) -> Result<RelSkillHistoryGetRes, AppError> {
    commands::rel_skill_history_get(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_save(
    state: State<'_, AppState>,
    req: RelSkillSaveReq,
) -> Result<RelSkillSaveRes, AppError> {
    commands::rel_skill_save(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_remove(
    state: State<'_, AppState>,
    req: RelSkillRemoveReq,
) -> Result<RelSkillRemoveRes, AppError> {
    commands::rel_skill_remove(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_prereqs_set(
    state: State<'_, AppState>,
    req: RelSkillPrereqsSetReq,
) -> Result<RelSkillPrereqsSetRes, AppError> {
    commands::rel_skill_prereqs_set(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_record_add(
    state: State<'_, AppState>,
    req: RelSkillRecordAddReq,
) -> Result<RelSkillRecordAddRes, AppError> {
    commands::rel_skill_record_add(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn rel_skill_record_remove(
    state: State<'_, AppState>,
    req: RelSkillRecordRemoveReq,
) -> Result<RelSkillRecordRemoveRes, AppError> {
    commands::rel_skill_record_remove(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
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
