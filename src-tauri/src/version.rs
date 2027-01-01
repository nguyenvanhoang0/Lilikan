//! Lệnh phiên bản trên phiên hiện tại (P-B56), và lệnh đọc một mốc cho khung chỉ đọc (P-E25).
use lilikan_core::{
    common::error::AppError,
    foundation::{
        n1_vault::storage::DbFile,
        n3_editor::DocTarget,
        n4_versions::{
            self, VerCompareReq, VerCompareRes, VerCreateReq, VerCreateRes, VerCreateUndoReq,
            VerCreateUndoRes, VerListReq, VerListRes, VerRenameReq, VerRenameRes, VerRestoreReq,
            VerRestoreRes, VerSetMainReq, VerSetMainRes, VerSetWorkingReq, VerSetWorkingRes,
        },
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;
use uuid::Uuid;

use crate::{
    module_hooks::VERSION,
    state::{AppState, utc_now_ms},
};

/// Mốc cần đọc, trong Doc và ngữ cảnh của khung.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VerRevisionGetReq {
    #[serde(flatten)]
    target: DocTarget,
    revision_id: Uuid,
}

/// Nội dung nguyên vẹn của một mốc.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VerRevisionGetRes {
    content: Value,
}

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
        n4_versions::ver_create_with_hooks(&session.vault, req, utc_now_ms()?, VERSION)?
    };
    session.automatic.note_saved(target);
    Ok(res)
}

#[tauri::command]
pub(crate) fn ver_create_undo(
    state: State<'_, AppState>,
    req: VerCreateUndoReq,
) -> Result<VerCreateUndoRes, AppError> {
    let session = state.session()?;
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    let res = {
        let mut grant = session.lock_grant()?;
        // Chỉ thu quyền khi đang viết ở chính phiên bản sắp bỏ. Lượt gửi lại không còn thấy phiên bản đó.
        let list = n4_versions::ver_list(
            &session.vault,
            VerListReq {
                context_id: req.context_id,
                doc_id: req.doc_id,
            },
        )?;
        let is_working = list.versions.iter().any(|version| {
            version.version_id == req.version_id
                && version.tip_revision_id == list.working_revision_id
        });
        let res =
            n4_versions::ver_create_undo_with_hooks(&session.editor, req, utc_now_ms()?, VERSION)?;
        if is_working && grant.as_ref().is_some_and(|held| held.target == target) {
            *grant = None;
        }
        res
    };
    session.automatic.note_saved(target);
    Ok(res)
}

#[tauri::command]
pub(crate) fn ver_rename(
    state: State<'_, AppState>,
    req: VerRenameReq,
) -> Result<VerRenameRes, AppError> {
    let session = state.session()?;
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    let res = n4_versions::ver_rename(&session.vault, req, utc_now_ms()?)?;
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
pub(crate) fn ver_set_working(
    state: State<'_, AppState>,
    req: VerSetWorkingReq,
) -> Result<VerSetWorkingRes, AppError> {
    let session = state.session()?;
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    let res = {
        // Tuần tự hóa với tiền kiểm của `ver_restore` để không xen đổi đầu làm việc.
        let _grant = session.lock_grant()?;
        n4_versions::ver_set_working(&session.vault, req, utc_now_ms()?)?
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

/// Đọc một mốc để xem trước. Không nhận quyền sửa, không tính là lượt mở Doc, không dời điểm Viết tiếp.
#[tauri::command]
pub(crate) fn ver_revision_get(
    state: State<'_, AppState>,
    req: VerRevisionGetReq,
) -> Result<VerRevisionGetRes, AppError> {
    let session = state.session()?;
    let DocTarget { context_id, doc_id } = req.target;
    let content = session.vault.read(DbFile::Workspace, |conn| {
        // `revision_content` không xét Doc đã lưu trữ; đọc đầu Doc trước để lỗi trùng với năm lệnh kia.
        n4_versions::check_doc_readable(conn, context_id, doc_id)?;
        n4_versions::revision_content(conn, context_id, doc_id, req.revision_id)
    })?;
    Ok(VerRevisionGetRes { content })
}
