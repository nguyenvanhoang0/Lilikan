//! Đăng ký kho phục hồi vào cùng sổ với lượt mở thường.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{
        clock::SystemClock,
        error::{AppError, FieldError},
    },
    foundation::n1_vault::{
        backup::Backup,
        package::PackageScope,
        rebuild::{RestoreIdentity, RestoreRegistration, RestoreRegistry, VerifiedWorkspace},
        storage::Vault,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{CopyOf, Registry, RegistryEntry, VAULTS_DIRECTORY, utf8};

#[derive(Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
enum Phase {
    Reserved,
    Verified,
    Registered,
}

#[derive(Deserialize, Serialize)]
struct Entry {
    manifest_sha256: [u8; 32],
    folder: String,
    vault_id: Uuid,
    phase: Phase,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    copy_of: Option<CopyOf>,
    /// Kết quả lấy phần viết sau gói Toàn Thư viện (P-G72). Lõi chỉ trả nó ở lượt dựng thật, nên sổ
    /// giữ để lượt gửi lại và lượt hỏi trạng thái sau khi mở lại app vẫn nói đúng.
    #[serde(default, skip_serializing_if = "LaterOutcome::is_empty")]
    later: LaterOutcome,
}

/// Phần viết sau gói Toàn Thư viện: đã lấy gì, chưa lấy được gì.
#[derive(Clone, Default, Deserialize, Serialize)]
pub(crate) struct LaterOutcome {
    merged: Vec<TakenPart>,
    skipped: Vec<MissedPart>,
}

#[derive(Clone, Deserialize, Serialize)]
struct TakenPart {
    scope: PackageScope,
    created_utc_ms: i64,
    /// Thế hệ mới nhất hỏng, đã lùi về thế hệ này.
    fell_back: bool,
}

#[derive(Clone, Deserialize, Serialize)]
struct MissedPart {
    scope: PackageScope,
    error_code: String,
}

impl LaterOutcome {
    fn is_empty(&self) -> bool {
        self.merged.is_empty() && self.skipped.is_empty()
    }

    fn of(workspace: &VerifiedWorkspace<'_>) -> Self {
        Self {
            merged: workspace
                .merged()
                .iter()
                .map(|part| TakenPart {
                    scope: part.scope,
                    created_utc_ms: part.created_utc_ms,
                    fell_back: part.fallback_from.is_some(),
                })
                .collect(),
            skipped: workspace
                .skipped()
                .iter()
                .map(|part| MissedPart {
                    scope: part.scope,
                    error_code: part.error.code.to_string(),
                })
                .collect(),
        }
    }

    /// Phần `later` của biên nhận. Tên đọc từ kho vừa dựng; Truyện chưa có trong kho thì trống.
    pub(crate) fn receipt(&self, workspace: &Path) -> Value {
        let clock = SystemClock::default();
        let vault = (!self.is_empty())
            .then(|| Vault::open(workspace).ok())
            .flatten();
        let title = |scope| {
            vault
                .as_ref()
                .and_then(|vault| Backup::new(vault, &clock).scope_title(scope).ok())
        };
        json!({
            "merged": self.merged.iter().map(|part| json!({
                "scope": part.scope,
                "title": title(part.scope),
                "created_utc_ms": part.created_utc_ms,
                "fell_back": part.fell_back,
            })).collect::<Vec<_>>(),
            "skipped": self.skipped.iter().map(|part| json!({
                "scope": part.scope,
                "title": title(part.scope),
                "error_code": part.error_code,
            })).collect::<Vec<_>>(),
        })
    }
}

/// Ý định và kết quả phục hồi, nằm trong lần thay tệp sổ của P-B11.
#[derive(Default, Deserialize, Serialize)]
#[serde(transparent)]
pub(super) struct Restores(BTreeMap<Uuid, Entry>);

impl Restores {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn blocks_folder(&self, folder: &str) -> bool {
        self.0
            .values()
            .any(|entry| entry.phase != Phase::Registered && same_folder(&entry.folder, folder))
    }

    pub(super) fn matches_registered(&self, vault_id: Uuid, original: &str, folder: &str) -> bool {
        self.0.values().any(|entry| {
            entry.phase == Phase::Registered
                && entry.vault_id == vault_id
                && same_folder(original, folder)
        })
    }
}

/// Cùng một thư mục, kể cả khi một bên đi qua liên kết. Thư mục không còn thì chỉ so đường dẫn.
pub(crate) fn same_folder(a: impl AsRef<Path>, b: impl AsRef<Path>) -> bool {
    let (a, b) = (a.as_ref(), b.as_ref());
    a == b
        || real_folder(a)
            .zip(real_folder(b))
            .is_some_and(|(a, b)| a == b)
}

/// Đường dẫn đã giải liên kết. Thư mục đang mất (ổ rút ra, chưa tạo) thì giải thư mục cha, để hai lối viết
/// của cùng một chỗ vẫn khớp nhau. NTFS không phân biệt hoa thường (MHT-07).
fn real_folder(path: &Path) -> Option<PathBuf> {
    if let Ok(real) = path.canonicalize() {
        return Some(real);
    }
    let name = path.file_name()?;
    let name = if cfg!(windows) {
        name.to_string_lossy().to_lowercase().into()
    } else {
        name.to_owned()
    };
    Some(path.parent()?.canonicalize().ok()?.join(name))
}

fn conflict() -> AppError {
    AppError::new("conflict.state")
        .with_detail("Restore package or destination conflicts with vault registry")
}

fn folder_in_use() -> AppError {
    let mut error = conflict();
    error.fields = Some(vec![FieldError {
        field: "vault_folder".into(),
        reason_key: "folder_in_use".into(),
    }]);
    error
}

/// Cổng sổ đăng ký do lõi gọi ở ba biên của A17.
pub(crate) struct RegistryRestore<'a>(pub(crate) &'a Path);

/// ID dành cho lượt phục hồi và đích đã công bố, nếu mục kho đã chốt.
pub(crate) struct RestoreJob {
    pub(crate) vault_id: Uuid,
    pub(crate) vault_folder: Option<String>,
    pub(crate) later: LaterOutcome,
}

impl RegistryRestore<'_> {
    /// Gốc vùng tạm riêng cùng ổ với Workspace chính thức.
    pub(crate) fn staging_root(&self) -> PathBuf {
        self.0.join(VAULTS_DIRECTORY).with_extension("restore")
    }

    /// Đường dẫn Workspace theo ID đã đăng ký.
    pub(crate) fn workspace(&self, vault_id: Uuid) -> PathBuf {
        self.0.join(VAULTS_DIRECTORY).join(vault_id.to_string())
    }

    /// Bỏ phần dành chỗ của mọi lượt không còn chạy.
    pub(crate) fn release(&self, running: impl Fn(Uuid) -> bool) -> Result<(), AppError> {
        Registry::peek(self.0)?.release_restores(running)
    }

    /// Đọc kết cục đăng ký mà không chạy phục hồi hoặc mở kho.
    pub(crate) fn registered_job(&self, job_id: Uuid) -> Result<Option<RestoreJob>, AppError> {
        let registry = Registry::peek(self.0)?;
        Ok(registry
            .file
            .restores
            .0
            .get(&job_id)
            .map(|entry| RestoreJob {
                vault_id: entry.vault_id,
                vault_folder: (entry.phase == Phase::Registered).then(|| entry.folder.clone()),
                later: entry.later.clone(),
            }))
    }
}

impl Registry {
    /// Bỏ phần dành chỗ của lượt phục hồi không còn chạy (lượt lỗi, app tắt giữa chừng), để lượt sau
    /// không gặp xung đột với kho chưa từng có (P-E71). `running` nói lượt nào còn chạy trong tiến trình.
    pub(super) fn release_restores(
        &mut self,
        running: impl Fn(Uuid) -> bool,
    ) -> Result<(), AppError> {
        let stale: Vec<_> = self
            .file
            .restores
            .0
            .iter()
            .filter(|(id, entry)| entry.phase == Phase::Reserved && !running(**id))
            .map(|(id, _)| *id)
            .collect();
        if stale.is_empty() {
            return Ok(());
        }
        for id in &stale {
            self.file.restores.0.remove(id);
        }
        self.save()?;
        // Vùng tạm của lượt đã bỏ là rác. Không dọn được cũng không chặn lượt mới.
        let staging = RegistryRestore(&self.data).staging_root();
        for id in stale {
            let _ = fs::remove_dir_all(staging.join(id.to_string()));
        }
        Ok(())
    }

    fn check_restore(&self, identity: &RestoreIdentity) -> Result<Option<&Entry>, AppError> {
        let folder = utf8(&identity.vault_folder)?;
        if let Some(current) = self.file.restores.0.get(&identity.job_id) {
            if current.manifest_sha256 != identity.manifest_sha256 || current.folder != folder {
                return Err(conflict());
            }
            return Ok(Some(current));
        }
        if self
            .file
            .pending
            .iter()
            .any(|entry| same_folder(&entry.folder, &folder))
            || self
                .file
                .vaults
                .iter()
                .any(|entry| same_folder(&entry.folder, &folder))
            || self
                .file
                .restores
                .0
                .values()
                .any(|entry| same_folder(&entry.folder, &folder))
        {
            return Err(folder_in_use());
        }
        Ok(None)
    }

    /// Mã của kho sắp dựng, kèm dấu bản sao khi mã của gói đã có chủ trên máy (P-G43, ca 1, 2, 5, 6).
    /// Kho đó không mở được thì không cấp mã mới: phục hồi đúng kho hỏng là việc của P-G11.
    fn allot_id(&self, identity: &RestoreIdentity) -> Result<(Uuid, Option<CopyOf>), AppError> {
        let Some(source_vault_id) = identity.source_vault_id else {
            return Ok((Uuid::new_v4(), None));
        };
        let registered = self
            .file
            .vaults
            .iter()
            .find(|entry| entry.vault_id == source_vault_id);
        let taken = match registered {
            Some(entry) => {
                let workspace = self.data.join(VAULTS_DIRECTORY).join(&entry.workspace);
                if !Vault::is_usable(&workspace, source_vault_id) {
                    return Err(conflict());
                }
                true
            }
            // Lượt khác đang dựng kho mang mã này.
            None => self
                .file
                .restores
                .0
                .values()
                .any(|entry| entry.vault_id == source_vault_id),
        };
        if taken {
            return Ok((
                Uuid::new_v4(),
                Some(CopyOf {
                    source_vault_id,
                    backup_utc_ms: identity.backup_utc_ms,
                }),
            ));
        }
        Ok((source_vault_id, None))
    }

    fn finish_restore(&mut self, job_id: Uuid) -> Result<Uuid, AppError> {
        let entry = self.file.restores.0.get_mut(&job_id).ok_or_else(conflict)?;
        let vault_id = entry.vault_id;
        if entry.phase == Phase::Registered {
            return Ok(vault_id);
        }
        if entry.phase != Phase::Verified {
            return Err(conflict());
        }
        let workspace_name = vault_id.to_string();
        let root = self.data.join(VAULTS_DIRECTORY);
        let workspace = root.join(&workspace_name);
        let staging = RegistryRestore(&self.data)
            .staging_root()
            .join(job_id.to_string());
        if staging.try_exists()? {
            if workspace.try_exists()? {
                return Err(conflict());
            }
            fs::create_dir_all(&root)?;
            fs::rename(&staging, &workspace)?;
        } else if !workspace.is_dir() {
            return Err(
                AppError::new("io.unreadable").with_detail("Verified restore workspace is missing")
            );
        }
        self.file.vaults.push(RegistryEntry {
            folder: entry.folder.clone(),
            vault_id,
            workspace: workspace_name,
            open_seq: 0,
            last_opened_utc_ms: None,
            copy_of: entry.copy_of.clone(),
            replaced_by: None,
        });
        entry.phase = Phase::Registered;
        self.save()?;
        Ok(vault_id)
    }

    pub(super) fn recover_restores(&mut self) -> Result<(), AppError> {
        let pending: Vec<_> = self
            .file
            .restores
            .0
            .iter()
            .filter_map(|(id, entry)| (entry.phase == Phase::Verified).then_some(*id))
            .collect();
        for job in pending {
            self.finish_restore(job)?;
        }
        Ok(())
    }
}

impl RestoreRegistry for RegistryRestore<'_> {
    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        let mut registry = Registry::peek(self.0)?;
        let result = registry.check_restore(identity)?;
        match result {
            Some(entry) if entry.phase == Phase::Verified => registry
                .finish_restore(identity.job_id)
                .map(|id| Some(RestoreRegistration::Registered(id))),
            Some(entry) if entry.phase == Phase::Registered => {
                Ok(Some(RestoreRegistration::Registered(entry.vault_id)))
            }
            Some(entry) => Ok(Some(RestoreRegistration::Reserved(entry.vault_id))),
            None => Ok(None),
        }
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        let mut registry = Registry::peek(self.0)?;
        if let Some(entry) = registry.check_restore(identity)? {
            return match entry.phase {
                Phase::Verified => registry
                    .finish_restore(identity.job_id)
                    .map(RestoreRegistration::Registered),
                Phase::Registered => Ok(RestoreRegistration::Registered(entry.vault_id)),
                Phase::Reserved => Ok(RestoreRegistration::Reserved(entry.vault_id)),
            };
        }

        let (vault_id, copy_of) = registry.allot_id(identity)?;
        if self.workspace(vault_id).try_exists()? {
            return Err(conflict());
        }
        registry.file.restores.0.insert(
            identity.job_id,
            Entry {
                manifest_sha256: identity.manifest_sha256,
                folder: utf8(&identity.vault_folder)?,
                vault_id,
                phase: Phase::Reserved,
                copy_of,
                later: LaterOutcome::default(),
            },
        );
        registry.save()?;
        Ok(RestoreRegistration::Reserved(vault_id))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        let identity = workspace.identity();
        let mut registry = Registry::peek(self.0)?;
        let entry = registry.check_restore(identity)?.ok_or_else(conflict)?;
        if entry.vault_id != workspace.vault_id() || entry.phase != Phase::Reserved {
            return Err(conflict());
        }
        let expected = self.staging_root().join(identity.job_id.to_string());
        if expected.canonicalize()? != workspace.directory().canonicalize()? {
            return Err(conflict());
        }
        let entry = registry
            .file
            .restores
            .0
            .get_mut(&identity.job_id)
            .ok_or_else(conflict)?;
        entry.phase = Phase::Verified;
        entry.later = LaterOutcome::of(&workspace);
        registry.save()?;
        registry.finish_restore(identity.job_id)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
