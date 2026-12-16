//! Giữ ánh xạ thư mục của sổ đồng nhất với đích đã nối trong SQLite.

use std::path::Path;

use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::n1_vault::{
        backup::Backup, package::CodecRegistry, rebuild::vault_folder_relink, storage::Vault,
    },
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Registry, VAULTS_DIRECTORY, open_workspace, registry_key, utf8};

#[derive(Deserialize, Serialize)]
pub(super) struct PendingRelink {
    op_id: OpId,
    vault_id: Uuid,
    folder: String,
}

/// Kiểm gói đúng ID trước khi ghi ý định đổi đích. Lõi giữ quyền xác thực và ghi Workspace.
pub(crate) fn relink(
    data: &Path,
    vault: &Vault,
    vault_id: Uuid,
    op_id: OpId,
    path: &Path,
) -> Result<Uuid, AppError> {
    let folder = registry_key(&utf8(path)?)?;
    let codecs = CodecRegistry::default();
    let clock = SystemClock::default();
    let package_id = Backup::new(vault, &clock)
        .published_library_manifest(Path::new(&folder), &codecs)?
        .and_then(|manifest| manifest.vault_id)
        .ok_or_else(|| {
            AppError::new("io.unreadable").with_detail("No published full library backup")
        })?;
    if package_id != vault_id {
        return Err(AppError::new("vault.id_mismatch"));
    }

    let mut registry = Registry::lock(data)?;
    if registry
        .find(&folder)
        .is_some_and(|entry| entry.vault_id != vault_id)
        || registry.file.restores.blocks_folder(&folder)
    {
        return Err(AppError::new("conflict.state").with_detail("Vault folder is already assigned"));
    }
    if !registry
        .file
        .vaults
        .iter()
        .any(|entry| entry.vault_id == vault_id)
    {
        return Err(AppError::new("vault.not_found"));
    }

    registry.file.relink = Some(PendingRelink {
        op_id,
        vault_id,
        folder,
    });
    registry.save()?;
    let result = vault_folder_relink(vault, path, &codecs);
    // Dù lõi trả lỗi sau khi ghi, chỉ đích thực trong Workspace quyết định sổ sẽ giữ lối nào.
    let settled = registry.recover_relink();
    match result {
        Ok(id) => settled.map(|()| id),
        Err(error) => Err(error),
    }
}

impl Registry {
    pub(super) fn recover_relink(&mut self) -> Result<(), AppError> {
        let Some(intent) = &self.file.relink else {
            return Ok(());
        };
        let entry = self
            .file
            .vaults
            .iter_mut()
            .find(|entry| entry.vault_id == intent.vault_id)
            .ok_or_else(|| AppError::new("vault.not_found"))?;
        let workspace = self.data.join(VAULTS_DIRECTORY).join(&entry.workspace);
        let (_, opened) = open_workspace(&workspace, intent.op_id)?;
        if opened.vault_id != Some(intent.vault_id) {
            return Err(AppError::new("vault.id_mismatch"));
        }
        if opened.status.vault_folder.as_deref() == Some(intent.folder.as_str()) {
            entry.folder.clone_from(&intent.folder);
        }
        self.file.relink = None;
        self.save()
    }
}
