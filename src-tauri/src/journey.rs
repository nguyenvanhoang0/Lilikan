//! Lệnh Hành trình viết trên Thư viện của phiên kho hiện hành.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::m08_journey::{
        Journey,
        commands::{self, *},
    },
};
use tauri::State;

#[tauri::command]
pub(crate) fn jour_session_list(
    state: State<'_, AppState>,
    req: JourSessionListReq,
) -> Result<JourSessionListRes, AppError> {
    let session = state.session()?;
    commands::jour_session_list(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_note_list(
    state: State<'_, AppState>,
    req: JourNoteListReq,
) -> Result<JourNoteListRes, AppError> {
    let session = state.session()?;
    commands::jour_note_list(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_note_add(
    state: State<'_, AppState>,
    req: JourNoteAddReq,
) -> Result<JourNoteAddRes, AppError> {
    let session = state.session()?;
    commands::jour_note_add(
        &Journey::new(&session.vault, session.library_id()?),
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn jour_note_edit(
    state: State<'_, AppState>,
    req: JourNoteEditReq,
) -> Result<JourNoteEditRes, AppError> {
    let session = state.session()?;
    commands::jour_note_edit(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_note_delete(
    state: State<'_, AppState>,
    req: JourNoteDeleteReq,
) -> Result<JourNoteDeleteRes, AppError> {
    let session = state.session()?;
    commands::jour_note_delete(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_milestone_list(
    state: State<'_, AppState>,
    req: JourMilestoneListReq,
) -> Result<JourMilestoneListRes, AppError> {
    let session = state.session()?;
    commands::jour_milestone_list(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_milestone_create(
    state: State<'_, AppState>,
    req: JourMilestoneCreateReq,
) -> Result<JourMilestoneCreateRes, AppError> {
    let session = state.session()?;
    commands::jour_milestone_create(
        &Journey::new(&session.vault, session.library_id()?),
        req,
        utc_now_ms()?,
    )
}

#[tauri::command]
pub(crate) fn jour_milestone_rename(
    state: State<'_, AppState>,
    req: JourMilestoneRenameReq,
) -> Result<JourMilestoneRenameRes, AppError> {
    let session = state.session()?;
    commands::jour_milestone_rename(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_milestone_reached_set(
    state: State<'_, AppState>,
    req: JourMilestoneReachedSetReq,
) -> Result<JourMilestoneReachedSetRes, AppError> {
    let session = state.session()?;
    commands::jour_milestone_reached_set(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_milestone_hidden_set(
    state: State<'_, AppState>,
    req: JourMilestoneHiddenSetReq,
) -> Result<JourMilestoneHiddenSetRes, AppError> {
    let session = state.session()?;
    commands::jour_milestone_hidden_set(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_pin_list(
    state: State<'_, AppState>,
    req: JourPinListReq,
) -> Result<JourPinListRes, AppError> {
    let session = state.session()?;
    commands::jour_pin_list(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_pin_add(
    state: State<'_, AppState>,
    req: JourPinAddReq,
) -> Result<JourPinAddRes, AppError> {
    let session = state.session()?;
    commands::jour_pin_add(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_pin_remove(
    state: State<'_, AppState>,
    req: JourPinRemoveReq,
) -> Result<JourPinRemoveRes, AppError> {
    let session = state.session()?;
    commands::jour_pin_remove(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_pin_sort(
    state: State<'_, AppState>,
    req: JourPinSortReq,
) -> Result<JourPinSortRes, AppError> {
    let session = state.session()?;
    commands::jour_pin_sort(&Journey::new(&session.vault, session.library_id()?), req)
}
