//! Cầu nối riêng của cửa sổ Chưa mở kho tới hộp chọn và Explorer (P-B22).

use std::path::{Path, PathBuf};

use lilikan_core::common::error::AppError;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

use crate::state::AppState;

/// Chọn thư mục trên máy, trả rỗng khi hủy; việc mở hoặc tạo kho đi qua `vault_open`.
#[tauri::command(async)]
pub(crate) fn vault_folder_pick(state: State<'_, AppState>) -> Result<Option<String>, AppError> {
    state
        .pick_folder()
        .map(|path| {
            path.into_os_string().into_string().map_err(|_| {
                AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8")
            })
        })
        .transpose()
}

/// Xác nhận đích đang hiện và chọn thư mục kho hay thư mục cha của nó.
#[derive(Deserialize)]
pub(crate) struct VaultFolderShowReq {
    vault_folder: String,
    parent: bool,
}

/// Mở thư mục của lượt vừa thử. IPC chỉ xác nhận đích, đường dẫn dùng cho Explorer lấy từ adapter.
#[tauri::command(async)]
pub(crate) fn vault_folder_show(
    state: State<'_, AppState>,
    req: VaultFolderShowReq,
) -> Result<(), AppError> {
    let attempted = super::last_attempt(&state)?;
    let folder = explorer_directory(attempted.as_deref(), &req)?;
    show_directory(&folder)
}

fn explorer_directory(
    attempted: Option<&str>,
    req: &VaultFolderShowReq,
) -> Result<PathBuf, AppError> {
    let folder = attempted
        .filter(|attempted| *attempted == req.vault_folder)
        .map(Path::new)
        .ok_or_else(|| AppError::new("conflict.state").with_detail("Vault attempt has changed"))?;
    let directory = if req.parent {
        folder.parent()
    } else {
        Some(folder)
    };
    directory
        .filter(|path| path.is_dir())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            AppError::new("vault.not_found").with_detail("Explorer directory is missing")
        })
}

/// Lượt xuất mà tác giả muốn mở nơi lưu.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultJobFolderShowReq {
    job_id: Uuid,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultJobFolderShowRes {}

/// Mở nơi lưu của một lượt xuất đã xong. Lõi tự biết thư mục; giao diện không gửi đường dẫn.
#[tauri::command(async)]
pub(crate) fn vault_job_folder_show(
    state: State<'_, AppState>,
    req: VaultJobFolderShowReq,
) -> Result<VaultJobFolderShowRes, AppError> {
    show_directory(&export_directory(&state, req.job_id)?)?;
    Ok(VaultJobFolderShowRes {})
}

/// Việc chưa xong hay không phải việc xuất trả `conflict.state`; thư mục đã mất, ổ đã rút trả
/// `vault.not_found`.
pub(crate) fn export_directory(state: &AppState, job_id: Uuid) -> Result<PathBuf, AppError> {
    let folder = match state.jobs.export_folder(job_id)? {
        Some(folder) => folder,
        // Lượt xuất Markdown trước lần mở app này: kho còn giữ nơi lưu.
        None => state.session()?.vault.markdown_export_directory(job_id)?,
    };
    if folder.is_dir() {
        Ok(folder)
    } else {
        Err(AppError::new("vault.not_found").with_detail("Export directory is missing"))
    }
}

#[cfg(windows)]
pub(super) fn show_directory(folder: &Path) -> Result<(), AppError> {
    std::process::Command::new("explorer.exe")
        .arg(folder)
        .spawn()?;
    Ok(())
}

#[cfg(not(windows))]
pub(super) fn show_directory(_folder: &Path) -> Result<(), AppError> {
    Err(AppError::new("module.off").with_detail("Explorer is available on Windows"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // Nghiệm thu P-B22: 4c mở thư mục cha còn tồn tại khi thư mục kho đã mất.
    fn b22_explorer_resolves_parent_of_missing_folder() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Kho đã dời");
        let attempted = folder.to_str().unwrap();
        let mut req = VaultFolderShowReq {
            vault_folder: attempted.to_owned(),
            parent: true,
        };
        assert_eq!(
            explorer_directory(Some(attempted), &req).unwrap(),
            root.path()
        );

        req.parent = false;
        assert_eq!(
            explorer_directory(Some(attempted), &req).unwrap_err().code,
            "vault.not_found"
        );
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(explorer_directory(Some(attempted), &req).unwrap(), folder);
    }
}
