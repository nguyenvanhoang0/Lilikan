//! Lệnh `vault_*` của N1: mở kho thật và đọc trạng thái kho đang mở.

use lilikan_core::{
    common::error::AppError,
    foundation::n1_vault::opening::{self, VaultOpenReq, VaultOpenRes},
};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::state::AppState;

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultStatusReq {
    path: Option<String>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultStatusRes {
    folder_exists: bool,
    read_only: bool,
    last_backup_utc_ms: Option<i64>,
}

/// Mở bản làm việc trong vùng dữ liệu ứng dụng. `workspace_directory` do adapter cấp, giá trị từ
/// giao diện bị thay. Lần đầu chưa có thư mục kho thì adapter mở hộp chọn thư mục rồi gửi lại cùng
/// `op_id`; tác giả hủy hộp chọn thì trả lỗi `input.invalid` (trường `vault_folder`) của lõi.
#[tauri::command(async)]
pub(crate) fn vault_open(
    state: State<'_, AppState>,
    req: VaultOpenReq,
) -> Result<VaultOpenRes, AppError> {
    let VaultOpenReq {
        op_id,
        vault_folder,
        ..
    } = req;
    let workspace_directory = state
        .workspace_directory()
        .to_str()
        .ok_or_else(|| {
            AppError::new("io.permission").with_detail("Workspace directory is not valid UTF-8")
        })?
        .to_owned();
    let request = |vault_folder| VaultOpenReq {
        op_id,
        workspace_directory: workspace_directory.clone(),
        vault_folder,
    };
    let (vault, res) = match opening::vault_open(request(vault_folder.clone())) {
        Err(error) if vault_folder.is_none() && needs_vault_folder(&error) => {
            let Some(folder) = state.pick_folder() else {
                return Err(error);
            };
            let folder = folder.to_str().map(str::to_owned).ok_or_else(|| {
                AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8")
            })?;
            opening::vault_open(request(Some(folder)))?
        }
        result => result?,
    };
    state.keep_session(vault)?;
    Ok(res)
}

/// Lõi đòi thư mục kho khi bản làm việc chưa có đích đã lưu.
fn needs_vault_folder(error: &AppError) -> bool {
    error.code == "input.invalid"
        && error
            .fields
            .as_ref()
            .is_some_and(|fields| fields.iter().any(|field| field.field == "vault_folder"))
}

/// Trạng thái kho đang mở. Đường dẫn chỉ định phải trùng đích đã lưu, nếu không trả `vault.not_found`.
#[tauri::command]
pub(crate) fn vault_status(
    state: State<'_, AppState>,
    req: VaultStatusReq,
) -> Result<VaultStatusRes, AppError> {
    let session = state.session()?;
    let status = opening::vault_status(&session.vault, opening::VaultStatusReq { path: req.path })?;
    Ok(VaultStatusRes {
        folder_exists: status.folder_exists,
        read_only: status.read_only,
        last_backup_utc_ms: status.last_backup_utc_ms,
    })
}
