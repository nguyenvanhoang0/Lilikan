//! Kho có bản làm việc hỏng hoặc mất: kiểm, tìm bản sao lưu của chính kho đó, và chỗ cất bản cũ (P-G11).

use std::{
    fs,
    path::{Path, PathBuf},
};

use chrono::Local;
use lilikan_core::{
    common::{clock::SystemClock, error::AppError},
    foundation::n1_vault::{
        backup::{FoundBackup, FoundLibrary, discover_backup_of},
        storage::{Vault, WorkspaceHealth},
    },
};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

use super::{
    Registry, RegistryEntry, VAULTS_DIRECTORY, VaultFolderBackup, desktop::show_directory,
    folder_backup, machine_settings, registry_key, restore::same_folder,
};
use crate::{backup::manual::DESTINATION, state::AppState};

/// Kho cần kiểm, và nơi tìm bản sao lưu khi tác giả tự chọn.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultWorkspaceCheckReq {
    /// Thư mục của kho trong sổ; rỗng thì kiểm kho đang mở.
    vault_folder: Option<String>,
    /// Rỗng thì tìm ở thư mục kho và nơi sao lưu riêng của kho đó.
    backup_folder: Option<String>,
}

/// `damaged` mới mở đường phục hồi: `busy` là chưa đọc được, không chứng minh tệp hỏng.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum VaultWorkspaceCheckRes {
    Ok,
    Busy,
    Damaged {
        /// Thư mục kho như sổ ghi: đích của lượt phục hồi.
        vault_folder: String,
        backup: VaultFolderBackup,
        /// Bản sao lưu tìm thấy là của kho khác, không phục hồi vào kho này được.
        other_vault: bool,
        /// Bản làm việc không còn trên máy: chữ viết sau bản sao lưu không nằm ở đâu để cất.
        workspace_lost: bool,
    },
}

/// Kiểm chỉ đọc bản làm việc của một kho trong sổ. Kho không có trong sổ trả `vault.not_found`.
#[tauri::command(async)]
pub(crate) fn vault_workspace_check(
    state: State<'_, AppState>,
    req: VaultWorkspaceCheckReq,
) -> Result<VaultWorkspaceCheckRes, AppError> {
    let data = state.data_directory();
    let entry = match &req.vault_folder {
        Some(folder) => Registry::peek(data)?.find(&registry_key(folder)?),
        None => {
            let current = state.session()?.vault_id;
            Registry::peek(data)?
                .file
                .vaults
                .iter()
                .find(|entry| Some(entry.vault_id) == current)
                .cloned()
        }
    }
    .ok_or_else(|| AppError::new("vault.not_found").with_detail("Vault is not registered"))?;
    let clock = SystemClock::default();
    let workspace = entry.workspace_directory(data);
    match Vault::check_workspace(&workspace, entry.vault_id, &clock) {
        Ok(WorkspaceHealth::Sound) => return Ok(VaultWorkspaceCheckRes::Ok),
        Ok(WorkspaceHealth::Busy) => return Ok(VaultWorkspaceCheckRes::Busy),
        Err(error) if error.code == "vault.locked" => return Ok(VaultWorkspaceCheckRes::Busy),
        Ok(WorkspaceHealth::Damaged) => {}
        Err(error) => return Err(error),
    }
    let places = match req.backup_folder {
        Some(folder) => vec![folder],
        None => own_places(data, &entry),
    };
    let (backup, other_vault) = find_backup(&places, entry.vault_id)?;
    Ok(VaultWorkspaceCheckRes::Damaged {
        vault_folder: entry.folder,
        backup,
        other_vault,
        workspace_lost: !Vault::has_workspace(&workspace)?,
    })
}

/// Các nơi kho này từng sao lưu vào: nơi lưu riêng nếu còn đọc được thiết lập, rồi thư mục kho.
pub(super) fn own_places(data: &Path, entry: &RegistryEntry) -> Vec<String> {
    let mut places = vec![entry.folder.clone()];
    if let Some(destination) =
        machine_settings::rescue(data, &entry.workspace_directory(data), entry.vault_id)
            .as_ref()
            .and_then(|settings| settings.text(DESTINATION))
        && !same_folder(destination, &entry.folder)
    {
        places.push(destination.to_owned());
    }
    places
}

/// Nơi có bản sao lưu mới nhất của đúng kho này. Không nơi nào có thì trả thứ tìm thấy ở nơi đầu tiên có gì đó.
fn find_backup(places: &[String], vault_id: Uuid) -> Result<(VaultFolderBackup, bool), AppError> {
    let published = |library: &FoundLibrary| {
        library
            .generations
            .first()
            .map(|found| found.generation.published_utc_ms)
    };
    let mut own: Option<FoundLibrary> = None;
    let mut other = None;
    let mut failure = None;
    for place in places {
        match discover_backup_of(Path::new(place), vault_id, &SystemClock::default()) {
            Ok(FoundBackup::Library(library)) if library.vault_id == vault_id => {
                if own
                    .as_ref()
                    .is_none_or(|kept| published(kept) < published(&library))
                {
                    own = Some(library);
                }
            }
            Ok(FoundBackup::None) => {}
            Ok(found) => other = other.or(Some(found)),
            // Ổ chứa một nơi đang vắng không được che bản sao lưu ở nơi kia.
            Err(error) => failure = failure.or(Some(error)),
        }
    }
    let other_vault = own.is_none() && matches!(other, Some(FoundBackup::Library(_)));
    let found = match (own, other, failure) {
        (Some(library), _, _) => FoundBackup::Library(library),
        (None, Some(found), _) => found,
        (None, None, Some(error)) if Path::new(&places[0]).is_dir() => return Err(error),
        (None, None, _) => FoundBackup::None,
    };
    Ok((folder_backup(found, None), other_vault))
}

/// Chỗ cất mọi bản làm việc đã bị thay. Mỗi kho một thư mục con, mỗi lượt thay một thư mục ghi giờ của máy.
fn kept_root(data: &Path) -> PathBuf {
    data.join(VAULTS_DIRECTORY).with_extension("replaced")
}

/// Tên chưa dùng cho bản cũ sắp cất: hai lượt thay liền nhau không đè lên nhau (ca 8).
/// Chỗ cất không đọc được thì coi là còn trống: lượt dời sẽ báo lỗi mà kho cũ còn nguyên.
pub(super) fn free_kept_name(data: &Path, vault_id: Uuid) -> String {
    let stamp = Local::now().format("%Y-%m-%d %H.%M.%S").to_string();
    let mut name = stamp.clone();
    let mut copy = 2;
    while kept_directory(data, vault_id, &name).exists() {
        name = format!("{stamp} ({copy})");
        copy += 1;
    }
    name
}

pub(super) fn kept_directory(data: &Path, vault_id: Uuid, name: &str) -> PathBuf {
    kept_root(data).join(vault_id.to_string()).join(name)
}

/// Bản cũ cất gần nhất của kho; tác giả đã bỏ hết thì thư mục cất chung.
fn latest_kept(data: &Path, vault_id: Uuid) -> Result<PathBuf, AppError> {
    let root = kept_root(data);
    let latest = fs::read_dir(root.join(vault_id.to_string()))
        .ok()
        .and_then(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .max()
        });
    latest
        .or_else(|| root.is_dir().then_some(root))
        .ok_or_else(|| AppError::new("vault.not_found").with_detail("No replaced workspace"))
}

/// Lệnh đọc không có tham số.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultReplacedFolderShowReq {}

/// Đã nhờ Explorer mở, không có gì để trả.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultReplacedFolderShowRes {}

/// Mở bản cũ đã cất của kho đang mở. Đường dẫn do adapter tự lấy, không nhận từ giao diện.
#[tauri::command(async)]
pub(crate) fn vault_replaced_folder_show(
    state: State<'_, AppState>,
    req: VaultReplacedFolderShowReq,
) -> Result<VaultReplacedFolderShowRes, AppError> {
    let _ = req;
    let vault_id = state
        .session()?
        .vault_id
        .ok_or_else(|| AppError::new("vault.not_found"))?;
    show_directory(&latest_kept(state.data_directory(), vault_id)?)?;
    Ok(VaultReplacedFolderShowRes {})
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-G11, ca 8: mở đúng bản cất gần nhất; đã bỏ hết thì về thư mục cất chung.
    #[test]
    fn the_latest_kept_copy_is_shown_then_the_shared_folder() {
        let root = tempfile::tempdir().unwrap();
        let id = Uuid::new_v4();
        assert_eq!(
            latest_kept(root.path(), id).unwrap_err().code,
            "vault.not_found"
        );
        let first = free_kept_name(root.path(), id);
        fs::create_dir_all(kept_directory(root.path(), id, &first)).unwrap();
        let second = free_kept_name(root.path(), id);
        assert_ne!(first, second);
        let second = kept_directory(root.path(), id, &second);
        fs::create_dir_all(&second).unwrap();
        assert_eq!(latest_kept(root.path(), id).unwrap(), second);
        fs::remove_dir_all(kept_root(root.path()).join(id.to_string())).unwrap();
        assert_eq!(
            latest_kept(root.path(), id).unwrap(),
            kept_root(root.path())
        );
    }
}
