//! Đối chiếu bản dịch trên phiên kho hiện hành. M10 kiểm tra và ghi liên kết.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::{AppError, FieldError},
    modules::{
        m02_wiki::WikiReadProvider,
        m10_tr::{
            self, SetSourceReq, TrSourceListReq, TrSourceListRes, TrSourceSetReq, TrSourceSetRes,
            TrTermListReq, TrTermListRes, TrTermMissingListReq, TrTermMissingListRes,
            TrTermRemoveReq, TrTermRemoveRes, TrTermSaveReq, TrTermSaveRes, TrTermStatusSetReq,
            TrTermStatusSetRes, list_sources, set_source,
        },
    },
};
use serde_json::Value;
use tauri::State;

#[tauri::command]
pub(crate) fn tr_source_set(
    state: State<'_, AppState>,
    req: Value,
) -> Result<TrSourceSetRes, AppError> {
    // Giải mã trong lệnh để lỗi url: null không bị IPC biến thành lỗi chuỗi.
    let field = if req
        .pointer("/source/external/url")
        .is_some_and(|url| !url.is_string())
    {
        "url"
    } else if !req["confirmed"].is_boolean() {
        "confirmed"
    } else {
        "source"
    };
    let req: TrSourceSetReq = serde_json::from_value(req).map_err(|_| {
        let mut error = AppError::new("input.invalid");
        error.fields = Some(vec![FieldError {
            field: field.into(),
            reason_key: "invalid".into(),
        }]);
        error
    })?;
    let session = state.session()?;
    let source_binding_id = set_source(
        &session.vault,
        &SetSourceReq {
            context_id: req.context_id,
            translated_doc_id: req.translated_doc_id,
            translated_version_id: req.translated_version_id,
            source: req.source,
            confirmed: req.confirmed,
        },
        utc_now_ms()?,
    )?;
    Ok(TrSourceSetRes { source_binding_id })
}

#[tauri::command]
pub(crate) fn tr_source_list(
    state: State<'_, AppState>,
    req: TrSourceListReq,
) -> Result<TrSourceListRes, AppError> {
    let session = state.session()?;
    let versions = list_sources(&session.vault, req.context_id, req.doc_id)?;
    Ok(TrSourceListRes { versions })
}

#[tauri::command]
pub(crate) fn tr_term_list(
    state: State<'_, AppState>,
    req: TrTermListReq,
) -> Result<TrTermListRes, AppError> {
    m10_tr::tr_term_list(&state.session()?.vault, &WikiReadProvider, &req)
}

#[tauri::command]
pub(crate) fn tr_term_save(
    state: State<'_, AppState>,
    req: TrTermSaveReq,
) -> Result<TrTermSaveRes, AppError> {
    m10_tr::tr_term_save(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tr_term_status_set(
    state: State<'_, AppState>,
    req: TrTermStatusSetReq,
) -> Result<TrTermStatusSetRes, AppError> {
    m10_tr::tr_term_status_set(&state.session()?.vault, &req)
}

#[tauri::command]
pub(crate) fn tr_term_remove(
    state: State<'_, AppState>,
    req: TrTermRemoveReq,
) -> Result<TrTermRemoveRes, AppError> {
    m10_tr::tr_term_remove(&state.session()?.vault, &req)
}

#[tauri::command]
pub(crate) fn tr_term_missing_list(
    state: State<'_, AppState>,
    req: TrTermMissingListReq,
) -> Result<TrTermMissingListRes, AppError> {
    m10_tr::tr_term_missing_list(&state.session()?.vault, &WikiReadProvider, &req)
}
