//! Lệnh `vault_*` của N1: mở kho thật và đọc trạng thái kho đang mở.

use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf, absolute},
};

use fs2::FileExt;
use lilikan_core::{
    common::{
        error::{AppError, FieldError},
        id::OpId,
    },
    foundation::n1_vault::{
        opening::{self, VaultOpenRes},
        storage::Vault,
    },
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

/// Yêu cầu mở kho qua IPC: như ca dùng lõi nhưng không có `workspace_directory`, adapter tự điền (B05-Q1).
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultOpenReq {
    /// ID giữ nguyên nếu gửi lại yêu cầu mở.
    op_id: OpId,
    /// Thư mục bộ tệp do tác giả chọn; bỏ trống để mở kho duy nhất đã có.
    vault_folder: Option<String>,
}

/// Mở kho. Mỗi kho có bản làm việc riêng ở `<vùng dữ liệu>/vaults/<vault_id>/` (B05-Q1).
/// Có thư mục kho thì tìm bản làm việc đã gắn thư mục đó, không có thì dựng mới. Bỏ trống thì mở
/// bản làm việc duy nhất đã gắn thư mục kho; chưa có, có nhiều hoặc không dò được thì mở hộp chọn thư mục. Tác giả
/// hủy hộp chọn thì trả `input.invalid` (trường `vault_folder`). Lỗi của lõi trả nguyên mã.
#[tauri::command(async)]
pub(crate) fn vault_open(
    state: State<'_, AppState>,
    req: VaultOpenReq,
) -> Result<VaultOpenRes, AppError> {
    open_vault(&state, req)
}

/// Thân của `vault_open`, tách ra để bộ thử gọi trực tiếp từ nhiều luồng.
pub(crate) fn open_vault(state: &AppState, req: VaultOpenReq) -> Result<VaultOpenRes, AppError> {
    let vaults = state.data_directory().join(VAULTS_DIRECTORY);
    let folder = match req.vault_folder {
        Some(folder) => folder,
        None => {
            if let Some(res) = open_single(state, &vaults, req.op_id)? {
                return Ok(res);
            }
            // Hộp chọn chạy ngoài khóa; lượt tra theo thư mục bên dưới đọc lại danh sách trong khóa.
            let folder = state.pick_folder().ok_or_else(missing_folder)?;
            folder.to_str().map(str::to_owned).ok_or_else(|| {
                AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8")
            })?
        }
    };
    let _lock = lock_vaults(&vaults)?;
    let wanted = absolute(&folder)?;
    for workspace in existing_workspaces(&vaults)? {
        if let Some(opened) = open_workspace(&workspace, req.op_id, None)?
            && opened.1.status.vault_folder.as_deref().map(Path::new) == Some(wanted.as_path())
        {
            return keep(state, &vaults, &workspace, req.op_id, opened);
        }
    }
    // Bản làm việc mới dựng dưới tên `op_id` (gửi lại dùng lại thư mục này), rồi đổi tên theo `vault_id`.
    let staging = vaults.join(req.op_id.0.to_string());
    let opened = open_workspace(&staging, req.op_id, Some(folder))?.ok_or_else(missing_folder)?;
    keep(state, &vaults, &staging, req.op_id, opened)
}

const VAULTS_DIRECTORY: &str = "vaults";

/// Mở bản làm việc duy nhất đã gắn thư mục kho. Bản dựng dở (chưa gắn) không được tính (MHT-02).
/// Không xác nhận được đúng một đích (ví dụ một kho đang bị tiến trình khác khóa) thì trả `None`
/// để bên gọi mở hộp chọn; lỗi khóa chỉ trả về khi tác giả đã chọn đúng kho đó.
fn open_single(
    state: &AppState,
    vaults: &Path,
    op_id: OpId,
) -> Result<Option<VaultOpenRes>, AppError> {
    let _lock = lock_vaults(vaults)?;
    let mut bound = Vec::new();
    for workspace in existing_workspaces(vaults)? {
        match open_workspace(&workspace, op_id, None) {
            Ok(Some(opened)) => bound.push((workspace, opened)),
            Ok(None) => {}
            Err(_) => return Ok(None),
        }
    }
    match bound.pop() {
        Some((workspace, opened)) if bound.is_empty() => {
            keep(state, vaults, &workspace, op_id, opened).map(Some)
        }
        _ => Ok(None),
    }
}

/// Khóa tệp giữa các tiến trình và các lượt mở, từ lúc tra danh sách tới khi bản làm việc mang tên
/// `vault_id`, để một thư mục kho chỉ có một bản làm việc. Tên theo mẫu `workspace.sqlite3.lock` của N1.
fn lock_vaults(vaults: &Path) -> Result<File, AppError> {
    fs::create_dir_all(vaults)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(vaults.with_extension("lock"))?;
    FileExt::lock_exclusive(&file)?;
    Ok(file)
}

fn existing_workspaces(vaults: &Path) -> Result<Vec<PathBuf>, AppError> {
    let entries = match fs::read_dir(vaults) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut workspaces = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            workspaces.push(entry.path());
        }
    }
    workspaces.sort();
    Ok(workspaces)
}

/// Mở một bản làm việc. Bản chưa gắn thư mục kho (dựng dở) trả `None` để bên gọi bỏ qua.
fn open_workspace(
    workspace: &Path,
    op_id: OpId,
    vault_folder: Option<String>,
) -> Result<Option<(Vault, VaultOpenRes)>, AppError> {
    let workspace_directory = workspace
        .to_str()
        .ok_or_else(|| {
            AppError::new("io.permission").with_detail("Workspace directory is not valid UTF-8")
        })?
        .to_owned();
    match opening::vault_open(opening::VaultOpenReq {
        op_id,
        workspace_directory,
        vault_folder,
    }) {
        Ok(opened) => Ok(Some(opened)),
        Err(error) if needs_vault_folder(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Giữ kho làm phiên hiện tại. Thư mục chưa mang tên `vault_id` (vừa dựng, hoặc bị ngắt trước khi
/// đổi tên) được đóng, đổi tên rồi mở lại.
fn keep(
    state: &AppState,
    vaults: &Path,
    workspace: &Path,
    op_id: OpId,
    (vault, res): (Vault, VaultOpenRes),
) -> Result<VaultOpenRes, AppError> {
    let (vault, res) = match res.vault_id.map(|id| vaults.join(id.to_string())) {
        Some(target) if target != workspace => {
            drop(vault);
            fs::rename(workspace, &target)?;
            open_workspace(&target, op_id, None)?.ok_or_else(missing_folder)?
        }
        _ => (vault, res),
    };
    state.keep_session(res.vault_id, vault)?;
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

fn missing_folder() -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: "vault_folder".into(),
        reason_key: "required".into(),
    }]);
    error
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
