//! Giữ ánh xạ thư mục của sổ đồng nhất với đích đã nối trong SQLite.

use std::path::Path;

use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::n1_vault::{
        backup::Backup,
        opening::{VaultStatusReq, vault_status},
        rebuild::{RebuildFolderRequest, vault_folder_relink, vault_rebuild_folder},
        storage::Vault,
    },
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Registry, VAULTS_DIRECTORY, open_workspace, registry_key, restore::same_folder, utf8};

#[derive(Deserialize, Serialize)]
pub(super) struct PendingRelink {
    op_id: OpId,
    vault_id: Uuid,
    folder: String,
}

/// Kiểm gói đúng ID trước khi ghi ý định đổi đích. Lõi giữ quyền xác thực và ghi Workspace.
/// Trả đường dẫn đã ghi ở cả Workspace lẫn sổ kho.
pub(crate) fn relink(
    data: &Path,
    vault: &Vault,
    vault_id: Uuid,
    op_id: OpId,
    path: &Path,
) -> Result<String, AppError> {
    let folder = registry_key(&utf8(path)?)?;
    let (codecs, _) = crate::backup::package_codecs()?;
    let clock = SystemClock::default();
    let package_id = Backup::new(vault, &clock).folder_vault_id(Path::new(&folder), &codecs)?;
    if package_id != vault_id {
        return Err(AppError::new("vault.id_mismatch"));
    }

    let mut registry = Registry::lock(data)?;
    registry.check_unassigned(vault_id, &folder)?;
    if !registry
        .file
        .vaults
        .iter()
        .any(|entry| entry.vault_id == vault_id)
    {
        return Err(AppError::new("vault.not_found"));
    }

    // Sổ chỉ giữ được một lượt nối dở: không đè lên lượt của kho khác.
    if let Some(other) = &registry.file.relink
        && other.vault_id != vault_id
    {
        return Err(AppError::new("conflict.state").with_detail("Another vault relink is pending"));
    }

    registry.file.relink = Some(PendingRelink {
        op_id,
        vault_id,
        folder: folder.clone(),
    });
    registry.save()?;
    let result = vault_folder_relink(vault, path, &codecs);
    // Dù lõi trả lỗi sau khi ghi, chỉ đích thực trong Workspace quyết định sổ sẽ giữ lối nào.
    let settled = registry.recover_relink();
    match result {
        Ok(_) => settled.map(|()| folder),
        Err(error) => Err(error),
    }
}

/// Dựng bộ tệp vào `request.destination`. Thư mục kho đang mất, hoặc đích chính là thư mục kho, thì nối luôn
/// sang đó và trả đường dẫn; thư mục cũ còn ở nơi khác thì chỉ dựng. Lượt trước ngắt giữa dựng và nối: đích
/// đã có gói Toàn Thư viện đạt của kho này nên không dựng lại (P-E90, ca 7).
pub(crate) fn rebuild(
    data: &Path,
    vault: &Vault,
    vault_id: Uuid,
    op_id: OpId,
    request: &RebuildFolderRequest<'_>,
) -> Result<Option<String>, AppError> {
    let destination = request.destination;
    // Trước khi ghi tệp nào: thư mục của kho khác có thể còn trống nên lõi không nhận ra.
    Registry::lock(data)?.check_unassigned(vault_id, &registry_key(&utf8(destination)?)?)?;
    let (codecs, _) = crate::backup::package_codecs()?;
    let status = vault_status(vault, VaultStatusReq::default())?;
    // Tác giả tạo lại thư mục trống ở đường dẫn cũ: trạng thái kho đã coi là còn, nhưng dựng vào đó vẫn là
    // nối lại (ca 5). Giữ cách viết đã ghi trong kho để lõi nhận ra đúng đường dẫn đó.
    let own = status
        .vault_folder
        .filter(|folder| same_folder(folder, destination));
    let connects = own.is_some() || !status.folder_exists;
    let built = connects
        && destination.is_dir()
        && Backup::new(vault, &SystemClock::default())
            .published_library_manifest(destination, &codecs)?
            .is_some();
    if !built {
        vault_rebuild_folder(vault, request, &codecs)?;
    }
    if connects {
        let folder = own.as_deref().map_or(destination, Path::new);
        relink(data, vault, vault_id, op_id, folder).map(Some)
    } else {
        Ok(None)
    }
}

impl Registry {
    /// Thư mục chưa thuộc kho khác trong sổ và không có lượt phục hồi nào đang giữ.
    fn check_unassigned(&self, vault_id: Uuid, folder: &str) -> Result<(), AppError> {
        if self
            .find(folder)
            .is_some_and(|entry| entry.vault_id != vault_id)
        {
            return Err(AppError::new("vault.id_mismatch")
                .with_detail("Vault folder is assigned to another vault"));
        }
        if self.file.restores.blocks_folder(folder) {
            return Err(
                AppError::new("conflict.state").with_detail("Vault restore owns this folder")
            );
        }
        Ok(())
    }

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
        // Lượt mở sẽ dựng bản mới vào thư mục vắng, nên kiểm trước.
        if !workspace.is_dir() {
            return Err(AppError::new("io.unreadable").with_detail("Vault workspace is missing"));
        }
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
