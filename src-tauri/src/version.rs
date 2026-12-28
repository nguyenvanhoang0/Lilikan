//! Lệnh phiên bản trên phiên hiện tại (P-B56).
use lilikan_core::{
    common::error::AppError,
    foundation::{
        n3_editor::DocTarget,
        n4_versions::{
            self, VerCompareReq, VerCompareRes, VerCreateReq, VerCreateRes, VerListReq, VerListRes,
            VerRestoreReq, VerRestoreRes, VerSetMainReq, VerSetMainRes,
        },
    },
};
use tauri::State;

use crate::state::{AppState, utc_now_ms};

#[tauri::command]
pub(crate) fn ver_list(
    state: State<'_, AppState>,
    req: VerListReq,
) -> Result<VerListRes, AppError> {
    n4_versions::ver_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn ver_create(
    state: State<'_, AppState>,
    req: VerCreateReq,
) -> Result<VerCreateRes, AppError> {
    let session = state.session()?;
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    let res = {
        // Tuần tự hóa với tiền kiểm của `ver_restore` để không xen đổi đầu làm việc.
        let _grant = session.lock_grant()?;
        n4_versions::ver_create(&session.vault, req, utc_now_ms()?)?
    };
    session.automatic.note_saved(target);
    Ok(res)
}

#[tauri::command]
pub(crate) fn ver_set_main(
    state: State<'_, AppState>,
    req: VerSetMainReq,
) -> Result<VerSetMainRes, AppError> {
    let session = state.session()?;
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    let res = {
        // Tuần tự hóa với tiền kiểm của `ver_restore` để không xen đổi đầu làm việc.
        let _grant = session.lock_grant()?;
        n4_versions::ver_set_main(&session.vault, req, utc_now_ms()?)?
    };
    session.automatic.note_saved(target);
    Ok(res)
}

#[tauri::command]
pub(crate) fn ver_restore(
    state: State<'_, AppState>,
    req: VerRestoreReq,
) -> Result<VerRestoreRes, AppError> {
    let session = state.session()?;
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    let res = {
        let mut grant = session.lock_grant()?;
        // N4 không báo lượt nào là gửi lại; đầu làm việc còn bằng `expected_rev` thì đây là lượt mới
        // vì khôi phục thành công luôn đẩy tip của phiên bản sang `op_id.0` khác `expected_rev`.
        let list = n4_versions::ver_list(
            &session.vault,
            VerListReq {
                context_id: req.context_id,
                doc_id: req.doc_id,
            },
        )?;
        let is_fresh = list.working_revision_id == req.expected_rev;
        let res = n4_versions::ver_restore(&session.editor, req, utc_now_ms()?)?;
        if is_fresh && grant.as_ref().is_some_and(|held| held.target == target) {
            *grant = None;
        }
        res
    };
    // Hợp đồng P-B56: mọi lượt `ver_restore` thành công (gồm gửi lại) đều báo sao lưu tự động.
    session.automatic.note_saved(target);
    Ok(res)
}

#[tauri::command]
pub(crate) fn ver_compare(
    state: State<'_, AppState>,
    req: VerCompareReq,
) -> Result<VerCompareRes, AppError> {
    n4_versions::ver_compare(&state.session()?.vault, req)
}
