//! Lệnh hồ sơ Wiki trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    contracts::profile_merge::ProfileMergeHook,
    modules::{
        m02_wiki::{
            WikiReadProvider,
            commands::{
                self, WikiAliasAddReq, WikiAliasAddRes, WikiAliasEditReq, WikiAliasEditRes,
                WikiAliasRemoveReq, WikiAliasRemoveRes, WikiProfileArchiveReq,
                WikiProfileArchiveRes, WikiProfileCreateReq, WikiProfileCreateRes,
                WikiProfileFindReq, WikiProfileFindRes, WikiProfileGetReq, WikiProfileGetRes,
                WikiProfileListReq, WikiProfileListRes, WikiProfileRenameReq, WikiProfileRenameRes,
                WikiProfileRestoreReq, WikiProfileRestoreRes, WikiProfileTypesSetReq,
                WikiProfileTypesSetRes, WikiProfileVolumeSetReq, WikiProfileVolumeSetRes,
            },
        },
        m03_rel::RelationMerge,
        m04_tl::TimelineReadProvider,
        m06_prop::PropositionMerge,
        m07_facts::FactsMerge,
    },
};
use tauri::State;

/// Phần của các mô-đun trong một lượt gộp hồ sơ. Xem trước, gộp và hoàn tác dùng chung.
const MERGE: &[&dyn ProfileMergeHook] = &[
    &RelationMerge(&WikiReadProvider),
    &PropositionMerge,
    &FactsMerge(&TimelineReadProvider),
];

#[tauri::command]
pub(crate) fn wiki_profile_create(
    state: State<'_, AppState>,
    req: WikiProfileCreateReq,
) -> Result<WikiProfileCreateRes, AppError> {
    commands::wiki_profile_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_get(
    state: State<'_, AppState>,
    req: WikiProfileGetReq,
) -> Result<WikiProfileGetRes, AppError> {
    commands::wiki_profile_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_list(
    state: State<'_, AppState>,
    req: WikiProfileListReq,
) -> Result<WikiProfileListRes, AppError> {
    commands::wiki_profile_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_find(
    state: State<'_, AppState>,
    req: WikiProfileFindReq,
) -> Result<WikiProfileFindRes, AppError> {
    commands::wiki_profile_find(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_rename(
    state: State<'_, AppState>,
    req: WikiProfileRenameReq,
) -> Result<WikiProfileRenameRes, AppError> {
    commands::wiki_profile_rename(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_summary_set(
    state: State<'_, AppState>,
    req: commands::WikiProfileSummarySetReq,
) -> Result<commands::WikiProfileSummarySetRes, AppError> {
    commands::wiki_profile_summary_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_types_set(
    state: State<'_, AppState>,
    req: WikiProfileTypesSetReq,
) -> Result<WikiProfileTypesSetRes, AppError> {
    commands::wiki_profile_types_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_volume_set(
    state: State<'_, AppState>,
    req: WikiProfileVolumeSetReq,
) -> Result<WikiProfileVolumeSetRes, AppError> {
    commands::wiki_profile_volume_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_alias_add(
    state: State<'_, AppState>,
    req: WikiAliasAddReq,
) -> Result<WikiAliasAddRes, AppError> {
    commands::wiki_alias_add(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_alias_edit(
    state: State<'_, AppState>,
    req: WikiAliasEditReq,
) -> Result<WikiAliasEditRes, AppError> {
    commands::wiki_alias_edit(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_alias_remove(
    state: State<'_, AppState>,
    req: WikiAliasRemoveReq,
) -> Result<WikiAliasRemoveRes, AppError> {
    commands::wiki_alias_remove(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_archive(
    state: State<'_, AppState>,
    req: WikiProfileArchiveReq,
) -> Result<WikiProfileArchiveRes, AppError> {
    commands::wiki_profile_archive(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_restore(
    state: State<'_, AppState>,
    req: WikiProfileRestoreReq,
) -> Result<WikiProfileRestoreRes, AppError> {
    commands::wiki_profile_restore(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_add(
    state: State<'_, AppState>,
    req: commands::WikiSectionAddReq,
) -> Result<commands::WikiSectionAddRes, AppError> {
    commands::wiki_section_add(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_create(
    state: State<'_, AppState>,
    req: commands::WikiSectionCreateReq,
) -> Result<commands::WikiSectionCreateRes, AppError> {
    commands::wiki_section_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_body_create(
    state: State<'_, AppState>,
    req: commands::WikiSectionBodyCreateReq,
) -> Result<commands::WikiSectionBodyCreateRes, AppError> {
    commands::wiki_section_body_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_move(
    state: State<'_, AppState>,
    req: commands::WikiSectionMoveReq,
) -> Result<commands::WikiSectionMoveRes, AppError> {
    commands::wiki_section_move(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_rename(
    state: State<'_, AppState>,
    req: commands::WikiSectionRenameReq,
) -> Result<commands::WikiSectionRenameRes, AppError> {
    commands::wiki_section_rename(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_hidden_set(
    state: State<'_, AppState>,
    req: commands::WikiSectionHiddenSetReq,
) -> Result<commands::WikiSectionHiddenSetRes, AppError> {
    commands::wiki_section_hidden_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_attribute_set(
    state: State<'_, AppState>,
    req: commands::WikiAttributeSetReq,
) -> Result<commands::WikiAttributeSetRes, AppError> {
    commands::wiki_attribute_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_definition_create(
    state: State<'_, AppState>,
    req: commands::WikiDefinitionCreateReq,
) -> Result<commands::WikiDefinitionCreateRes, AppError> {
    commands::wiki_definition_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_definition_list(
    state: State<'_, AppState>,
    req: commands::WikiDefinitionListReq,
) -> Result<commands::WikiDefinitionListRes, AppError> {
    commands::wiki_definition_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_option_add(
    state: State<'_, AppState>,
    req: commands::WikiOptionAddReq,
) -> Result<commands::WikiOptionAddRes, AppError> {
    commands::wiki_option_add(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_option_list(
    state: State<'_, AppState>,
    req: commands::WikiOptionListReq,
) -> Result<commands::WikiOptionListRes, AppError> {
    commands::wiki_option_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_merge_preview(
    state: State<'_, AppState>,
    req: commands::WikiMergePreviewReq,
) -> Result<commands::WikiMergePreviewRes, AppError> {
    commands::wiki_merge_preview(&state.session()?.vault, req, MERGE)
}

#[tauri::command]
pub(crate) fn wiki_merge_list(
    state: State<'_, AppState>,
    req: commands::WikiMergeListReq,
) -> Result<commands::WikiMergeListRes, AppError> {
    commands::wiki_merge_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_merge(
    state: State<'_, AppState>,
    req: commands::WikiProfileMergeReq,
) -> Result<commands::WikiProfileMergeRes, AppError> {
    commands::wiki_profile_merge(&state.session()?.vault, req, utc_now_ms()?, MERGE)
}

#[tauri::command]
pub(crate) fn wiki_merge_undo(
    state: State<'_, AppState>,
    req: commands::WikiMergeUndoReq,
) -> Result<commands::WikiMergeUndoRes, AppError> {
    commands::wiki_merge_undo(&state.session()?.vault, req, utc_now_ms()?, MERGE)
}
