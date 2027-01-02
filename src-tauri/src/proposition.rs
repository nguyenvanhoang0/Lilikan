//! Lệnh Mệnh đề trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::{m02_wiki::WikiReadProvider, m04_tl::TimelineReadProvider, m06_prop::commands},
};
use tauri::State;

#[tauri::command]
pub(crate) fn prop_list(
    state: State<'_, AppState>,
    req: commands::PropListReq,
) -> Result<commands::PropListRes, AppError> {
    commands::prop_list(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_get(
    state: State<'_, AppState>,
    req: commands::PropGetReq,
) -> Result<commands::PropGetRes, AppError> {
    commands::prop_get(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_create(
    state: State<'_, AppState>,
    req: commands::PropCreateReq,
) -> Result<commands::PropCreateRes, AppError> {
    commands::prop_create(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_question_set(
    state: State<'_, AppState>,
    req: commands::PropQuestionSetReq,
) -> Result<commands::PropQuestionSetRes, AppError> {
    commands::prop_question_set(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_note_set(
    state: State<'_, AppState>,
    req: commands::PropNoteSetReq,
) -> Result<commands::PropNoteSetRes, AppError> {
    commands::prop_note_set(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_archive(
    state: State<'_, AppState>,
    req: commands::PropArchiveReq,
) -> Result<commands::PropArchiveRes, AppError> {
    commands::prop_archive(
        &state.session()?.vault,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_restore(
    state: State<'_, AppState>,
    req: commands::PropRestoreReq,
) -> Result<commands::PropRestoreRes, AppError> {
    commands::prop_restore(
        &state.session()?.vault,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_answer_add(
    state: State<'_, AppState>,
    req: commands::PropAnswerAddReq,
) -> Result<commands::PropAnswerAddRes, AppError> {
    commands::prop_answer_add(
        &state.session()?.vault,
        &WikiReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_answer_revise(
    state: State<'_, AppState>,
    req: commands::PropAnswerReviseReq,
) -> Result<commands::PropAnswerReviseRes, AppError> {
    commands::prop_answer_revise(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn prop_answer_final_set(
    state: State<'_, AppState>,
    req: commands::PropAnswerFinalSetReq,
) -> Result<commands::PropAnswerFinalSetRes, AppError> {
    commands::prop_answer_final_set(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_answer_remove(
    state: State<'_, AppState>,
    req: commands::PropAnswerRemoveReq,
) -> Result<commands::PropAnswerRemoveRes, AppError> {
    commands::prop_answer_remove(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_participant_add(
    state: State<'_, AppState>,
    req: commands::PropParticipantAddReq,
) -> Result<commands::PropParticipantAddRes, AppError> {
    commands::prop_participant_add(&state.session()?.vault, &WikiReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_participant_remove(
    state: State<'_, AppState>,
    req: commands::PropParticipantRemoveReq,
) -> Result<commands::PropParticipantRemoveRes, AppError> {
    commands::prop_participant_remove(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_start_set(
    state: State<'_, AppState>,
    req: commands::PropStartSetReq,
) -> Result<commands::PropStartSetRes, AppError> {
    commands::prop_start_set(
        &state.session()?.vault,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_turn_list(
    state: State<'_, AppState>,
    req: commands::PropTurnListReq,
) -> Result<commands::PropTurnListRes, AppError> {
    commands::prop_turn_list(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_turn_create(
    state: State<'_, AppState>,
    req: commands::PropTurnCreateReq,
) -> Result<commands::PropTurnCreateRes, AppError> {
    commands::prop_turn_create(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
    )
}

#[tauri::command]
pub(crate) fn prop_turn_update(
    state: State<'_, AppState>,
    req: commands::PropTurnUpdateReq,
) -> Result<commands::PropTurnUpdateRes, AppError> {
    commands::prop_turn_update(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_turn_remove(
    state: State<'_, AppState>,
    req: commands::PropTurnRemoveReq,
) -> Result<commands::PropTurnRemoveRes, AppError> {
    commands::prop_turn_remove(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn prop_turn_restore(
    state: State<'_, AppState>,
    req: commands::PropTurnRestoreReq,
) -> Result<commands::PropTurnRestoreRes, AppError> {
    commands::prop_turn_restore(
        &state.session()?.vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_turn_hidden_set(
    state: State<'_, AppState>,
    req: commands::PropTurnHiddenSetReq,
) -> Result<commands::PropTurnHiddenSetRes, AppError> {
    commands::prop_turn_hidden_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn prop_orphan_hidden_set(
    state: State<'_, AppState>,
    req: commands::PropOrphanHiddenSetReq,
) -> Result<commands::PropOrphanHiddenSetRes, AppError> {
    commands::prop_orphan_hidden_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn prop_turn_order_set(
    state: State<'_, AppState>,
    req: commands::PropTurnOrderSetReq,
) -> Result<commands::PropTurnOrderSetRes, AppError> {
    commands::prop_turn_order_set(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_table_get(
    state: State<'_, AppState>,
    req: commands::PropTableGetReq,
) -> Result<commands::PropTableGetRes, AppError> {
    commands::prop_table_get(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_closing_get(
    state: State<'_, AppState>,
    req: commands::PropClosingGetReq,
) -> Result<commands::PropClosingGetRes, AppError> {
    commands::prop_closing_get(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_closing_suggest(
    state: State<'_, AppState>,
    req: commands::PropClosingSuggestReq,
) -> Result<commands::PropClosingSuggestRes, AppError> {
    commands::prop_closing_suggest(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_close(
    state: State<'_, AppState>,
    req: commands::PropCloseReq,
) -> Result<commands::PropCloseRes, AppError> {
    commands::prop_close(
        &state.session()?.vault,
        &TimelineReadProvider,
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn prop_reopen(
    state: State<'_, AppState>,
    req: commands::PropReopenReq,
) -> Result<commands::PropReopenRes, AppError> {
    commands::prop_reopen(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_closing_keep(
    state: State<'_, AppState>,
    req: commands::PropClosingKeepReq,
) -> Result<commands::PropClosingKeepRes, AppError> {
    commands::prop_closing_keep(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn prop_closing_restore(
    state: State<'_, AppState>,
    req: commands::PropClosingRestoreReq,
) -> Result<commands::PropClosingRestoreRes, AppError> {
    commands::prop_closing_restore(&state.session()?.vault, &TimelineReadProvider, req)
}

#[tauri::command]
pub(crate) fn prop_chapter_turns_count(
    state: State<'_, AppState>,
    req: commands::PropChapterTurnsCountReq,
) -> Result<commands::PropChapterTurnsCountRes, AppError> {
    commands::prop_chapter_turns_count(&state.session()?.vault, req)
}
