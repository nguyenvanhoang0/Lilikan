//! Lệnh Hành trình viết trên Thư viện của phiên kho hiện hành.
use crate::state::{AppState, Session, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    modules::m08_journey::{
        Journey,
        commands::{self, *},
    },
};
use tauri::State;

/// Lượt ghi xong là phần chưa sao lưu (P-G65). Ghim chỉ là lựa chọn hiển thị nên không tính.
fn noted<T>(session: &Session, result: Result<T, AppError>) -> Result<T, AppError> {
    if result.is_ok() {
        session.automatic.note_journal_saved();
    }
    result
}

// Lọc theo Quyển có thể dò xa trong nhật ký (P-G20, ca 8) nên không chạy trên luồng cửa sổ.
#[tauri::command(async)]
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

// Đầu trang Thư viện gọi; dò bài của từng phiên có ghi chú nên không chạy trên luồng cửa sổ.
#[tauri::command(async)]
pub(crate) fn jour_note_latest_get(
    state: State<'_, AppState>,
    req: JourNoteLatestGetReq,
) -> Result<JourNoteLatestGetRes, AppError> {
    let session = state.session()?;
    commands::jour_note_latest_get(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_note_add(
    state: State<'_, AppState>,
    req: JourNoteAddReq,
) -> Result<JourNoteAddRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_note_add(
            &Journey::new(&session.vault, session.library_id()?),
            req,
            utc_now_ms()?,
        ),
    )
}

#[tauri::command]
pub(crate) fn jour_note_edit(
    state: State<'_, AppState>,
    req: JourNoteEditReq,
) -> Result<JourNoteEditRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_note_edit(&Journey::new(&session.vault, session.library_id()?), req),
    )
}

#[tauri::command]
pub(crate) fn jour_note_delete(
    state: State<'_, AppState>,
    req: JourNoteDeleteReq,
) -> Result<JourNoteDeleteRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_note_delete(&Journey::new(&session.vault, session.library_id()?), req),
    )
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
    noted(
        &session,
        commands::jour_milestone_create(
            &Journey::new(&session.vault, session.library_id()?),
            req,
            utc_now_ms()?,
        ),
    )
}

#[tauri::command]
pub(crate) fn jour_milestone_rename(
    state: State<'_, AppState>,
    req: JourMilestoneRenameReq,
) -> Result<JourMilestoneRenameRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_milestone_rename(&Journey::new(&session.vault, session.library_id()?), req),
    )
}

#[tauri::command]
pub(crate) fn jour_milestone_reached_set(
    state: State<'_, AppState>,
    req: JourMilestoneReachedSetReq,
) -> Result<JourMilestoneReachedSetRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_milestone_reached_set(
            &Journey::new(&session.vault, session.library_id()?),
            req,
        ),
    )
}

#[tauri::command]
pub(crate) fn jour_milestone_hidden_set(
    state: State<'_, AppState>,
    req: JourMilestoneHiddenSetReq,
) -> Result<JourMilestoneHiddenSetRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_milestone_hidden_set(
            &Journey::new(&session.vault, session.library_id()?),
            req,
        ),
    )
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

#[tauri::command]
pub(crate) fn jour_goal_list(
    state: State<'_, AppState>,
    req: JourGoalListReq,
) -> Result<JourGoalListRes, AppError> {
    let session = state.session()?;
    commands::jour_goal_list(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_goal_progress_get(
    state: State<'_, AppState>,
    req: JourGoalProgressGetReq,
) -> Result<JourGoalProgressGetRes, AppError> {
    let session = state.session()?;
    commands::jour_goal_progress_get(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_goal_create(
    state: State<'_, AppState>,
    req: JourGoalCreateReq,
) -> Result<JourGoalCreateRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_goal_create(
            &Journey::new(&session.vault, session.library_id()?),
            req,
            utc_now_ms()?,
        ),
    )
}

#[tauri::command]
pub(crate) fn jour_goal_target_set(
    state: State<'_, AppState>,
    req: JourGoalTargetSetReq,
) -> Result<JourGoalTargetSetRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_goal_target_set(&Journey::new(&session.vault, session.library_id()?), req),
    )
}

#[tauri::command]
pub(crate) fn jour_goal_paused_set(
    state: State<'_, AppState>,
    req: JourGoalPausedSetReq,
) -> Result<JourGoalPausedSetRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_goal_paused_set(&Journey::new(&session.vault, session.library_id()?), req),
    )
}

#[tauri::command]
pub(crate) fn jour_goal_archive(
    state: State<'_, AppState>,
    req: JourGoalArchiveReq,
) -> Result<JourGoalArchiveRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_goal_archive(&Journey::new(&session.vault, session.library_id()?), req),
    )
}

#[tauri::command]
pub(crate) fn jour_goal_restore(
    state: State<'_, AppState>,
    req: JourGoalRestoreReq,
) -> Result<JourGoalRestoreRes, AppError> {
    let session = state.session()?;
    noted(
        &session,
        commands::jour_goal_restore(&Journey::new(&session.vault, session.library_id()?), req),
    )
}

#[tauri::command]
pub(crate) fn jour_goal_pin_list(
    state: State<'_, AppState>,
    req: JourGoalPinListReq,
) -> Result<JourGoalPinListRes, AppError> {
    let session = state.session()?;
    commands::jour_goal_pin_list(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_goal_pin_add(
    state: State<'_, AppState>,
    req: JourGoalPinAddReq,
) -> Result<JourGoalPinAddRes, AppError> {
    let session = state.session()?;
    commands::jour_goal_pin_add(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_goal_pin_remove(
    state: State<'_, AppState>,
    req: JourGoalPinRemoveReq,
) -> Result<JourGoalPinRemoveRes, AppError> {
    let session = state.session()?;
    commands::jour_goal_pin_remove(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_goal_pin_sort(
    state: State<'_, AppState>,
    req: JourGoalPinSortReq,
) -> Result<JourGoalPinSortRes, AppError> {
    let session = state.session()?;
    commands::jour_goal_pin_sort(&Journey::new(&session.vault, session.library_id()?), req)
}

#[tauri::command]
pub(crate) fn jour_output_get(
    state: State<'_, AppState>,
    req: JourOutputGetReq,
) -> Result<JourOutputGetRes, AppError> {
    let session = state.session()?;
    commands::jour_output_get(
        &Journey::new(&session.vault, session.library_id()?),
        req,
        utc_now_ms()?,
    )
}
