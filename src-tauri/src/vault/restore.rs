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
    foundation::{
        n1_vault::{
<<<<<<< HEAD
            backup::Backup,
            package::PackageScope,
=======
            backup::{FoundBackup, check_location, discover_backup_of},
>>>>>>> refs/tmp/prx1814
            rebuild::{
                EarlierTraces, JournalRestore, RestoreIdentity, RestoreRegistration,
                RestoreRegistry, VerifiedWorkspace, carry_journal, is_damaged, last_commit_seq,
                move_workspace, wait_closed,
            },
            storage::Vault,
        },
        n6_framework::configuration::cfg_machine_settings_restore,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    CopyOf, Registry, RegistryEntry, Unfinished, VAULTS_DIRECTORY, machine_settings, registry_key,
    replaced, utf8,
};
use crate::{backup::manual::DESTINATION, state::utc_now_ms};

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
    /// Kết quả nhật ký viết (P-G65). Hàng do bản app cũ ghi không có: chưa biết.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    journal: Option<JournalRestore>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replaces: Option<Replacement>,
}

<<<<<<< HEAD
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

/// Lượt dựng lại đúng kho có bản làm việc hỏng hoặc mất (P-G11). Mục kho trong sổ giữ nguyên.
=======
/// Lượt dựng lại đúng kho có bản làm việc hỏng hoặc mất (P-G11). Mục kho trong sổ giữ nguyên; kho chưa có mục vì
/// sổ từng bị mất thì được thêm khi chốt (P-C47).
>>>>>>> refs/tmp/prx1814
#[derive(Clone, Default, Deserialize, Serialize)]
pub(crate) struct Replacement {
    /// Tên thư mục cất bản cũ, chọn trước khi dời để lượt làm nốt tìm đúng chỗ.
    kept: String,
    /// Nơi sao lưu riêng đã mang sang.
    pub(crate) backup_destination: Option<String>,
    /// Không đọc được thiết lập cũ của máy, kể cả ở tệp chép.
    pub(crate) settings_lost: bool,
}

/// Bước thay kho hỏng. Bộ thử ngắt ngay sau một bước, như tiến trình bị dừng ở đó.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReplaceStep {
    /// Đã ghi ý định vào sổ, chưa dời gì.
    Verified,
    /// Bản hỏng đã cất, bản mới còn ở vùng tạm.
    OldKept,
    /// Bản mới đã vào chỗ, sổ chưa chốt.
    Placed,
}

#[cfg(test)]
thread_local! {
    static CRASH_AFTER: std::cell::Cell<Option<ReplaceStep>> = const { std::cell::Cell::new(None) };
}

/// Điểm ngắt chỉ nổ một lần, để lượt làm nốt sau đó chạy tiếp được.
fn checkpoint(step: ReplaceStep) -> Result<(), AppError> {
    #[cfg(test)]
    if CRASH_AFTER.with(std::cell::Cell::get) == Some(step) {
        CRASH_AFTER.with(|crash| crash.set(None));
        return Err(AppError::new("internal.bug").with_detail("Interrupted by test"));
    }
    let _ = step;
    Ok(())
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

    /// Lượt đang đưa bản mới vào chỗ của kho này. Lượt mới dành chỗ thì chưa: bản ở đó vẫn là bản cũ.
    pub(super) fn is_placing(&self, vault_id: Uuid) -> bool {
        self.0
            .values()
            .any(|entry| entry.phase == Phase::Verified && entry.vault_id == vault_id)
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

/// Hai thư mục trùng nhau, hoặc thư mục này nằm trong thư mục kia, kể cả khi một bên đi qua liên kết.
fn overlaps(a: &Path, b: &Path) -> bool {
    let nested = |a: &Path, b: &Path| a.starts_with(b) || b.starts_with(a);
    nested(a, b)
        || real_folder(a)
            .zip(real_folder(b))
            .is_some_and(|(a, b)| nested(&a, &b))
}

/// Đường dẫn đã giải liên kết. Phần đang mất (ổ rút ra, chưa tạo) thì giải thư mục cha gần nhất còn đó, để
/// hai lối viết của cùng một chỗ vẫn khớp nhau. NTFS không phân biệt hoa thường (MHT-07).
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
    Some(real_folder(path.parent()?)?.join(name))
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
    /// Trống khi lượt phục hồi do bản app cũ làm.
    pub(crate) journal: Option<JournalRestore>,
    /// Kho mới là bản sao đứng cạnh kho gốc đang tốt (P-G43).
    pub(crate) is_copy: bool,
    pub(crate) replacement: Option<Replacement>,
    /// Bản cũ đã cất và còn ở chỗ cất; kho mất hẳn thì không có gì để cất.
    pub(crate) old_copy_kept: bool,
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

    /// Đích là thư mục của kho đang mở mà bản làm việc của nó đã hỏng: phiên phải đóng trước khi thay.
    pub(crate) fn replaces_open_vault(
        &self,
        vault_id: Uuid,
        destination: &Path,
    ) -> Result<bool, AppError> {
        let entry = Registry::peek(self.0)?
            .file
            .vaults
            .iter()
            .find(|entry| entry.vault_id == vault_id)
            .filter(|entry| same_folder(&entry.folder, destination))
            .cloned();
        match entry {
            Some(entry) => is_damaged(
                &entry.workspace_directory(self.0),
                vault_id,
                &SystemClock::default(),
            ),
            None => Ok(false),
        }
    }

    /// Kho của gói còn bản làm việc trên máy nhưng sổ bị mất nên không có mục, và bản đó hỏng thật (P-C47). Chưa đọc
    /// được thì trả lý do. Phép kiểm đọc trọn kho nên chạy ngoài khóa sổ.
    fn has_damaged_leftover(
        &self,
        job_id: Uuid,
        source_vault_id: Option<Uuid>,
    ) -> Result<bool, AppError> {
        let Some(vault_id) = source_vault_id else {
            return Ok(false);
        };
        let workspace = self.workspace(vault_id);
        if Registry::peek(self.0)?.is_claimed(vault_id, job_id) || !workspace.try_exists()? {
            return Ok(false);
        }
        is_damaged(&workspace, vault_id, &SystemClock::default())
    }

    /// Thư mục đang giữ bản sao lưu của đúng kho này, như điều kiện nối lại thư mục kho.
    fn holds_backup_of(folder: &Path, vault_id: Uuid) -> bool {
        check_location(folder).is_ok()
            && matches!(
                discover_backup_of(folder, vault_id, &SystemClock::default()),
                Ok(FoundBackup::Library(library)) if library.vault_id == vault_id
            )
    }

    /// Chuẩn bị bản mới trước khi công bố: kho cũ phải thật sự hỏng và đã đóng; nhật ký và thiết lập của máy
    /// được chép sang. Không đổi gì ở bản cũ. Kết quả nhật ký là `from_package`, trừ khi nhật ký tại máy được giữ.
    fn prepare_replacement(
        &self,
        vault_id: Uuid,
        staging: &Path,
        from_package: JournalRestore,
    ) -> Result<(Replacement, JournalRestore), AppError> {
        let old = Registry::peek(self.0)?.replaced_workspace(vault_id);
        let clock = SystemClock::default();
        wait_closed(&old, &clock)?;
        // Tệp có thể vừa được trả lại trong lúc dựng: kho lành thì không thay (bất biến 4).
        if !is_damaged(&old, vault_id, &clock)? {
            return Err(conflict());
        }
        let journal = if old.try_exists()? && carry_journal(&old, staging, &clock)? {
            JournalRestore::Restored
        } else {
            from_package
        };
        let settings = machine_settings::rescue(self.0, &old, vault_id);
        if let Some(settings) = &settings {
            cfg_machine_settings_restore(&Vault::open(staging)?, settings, utc_now_ms()?)?;
        }
        let replacement = Replacement {
            kept: replaced::free_kept_name(self.0, vault_id),
            backup_destination: settings
                .as_ref()
                .and_then(|settings| settings.text(DESTINATION))
                .map(str::to_owned),
            settings_lost: settings.is_none(),
        };
        Ok((replacement, journal))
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
                journal: entry.journal,
                is_copy: entry.copy_of.is_some(),
                old_copy_kept: entry.replaces.as_ref().is_some_and(|replacement| {
                    replaced::kept_directory(self.0, entry.vault_id, &replacement.kept).is_dir()
                }),
                replacement: entry.replaces.clone(),
            }))
    }
}

impl Registry {
    /// Mã kho đã có mục trong sổ, hoặc đang được lượt dựng hay lượt phục hồi khác giữ.
    fn is_claimed(&self, vault_id: Uuid, job_id: Uuid) -> bool {
        let file = &self.file;
        file.vaults.iter().any(|entry| entry.vault_id == vault_id)
            || file
                .pending
                .iter()
                .any(|entry| entry.vault_id == Some(vault_id))
            || file
                .restores
                .0
                .iter()
                .any(|(id, entry)| *id != job_id && entry.vault_id == vault_id)
    }

    /// Bản làm việc mà lượt phục hồi thay. Kho không có mục trong sổ thì nằm ở chỗ theo mã kho.
    fn replaced_workspace(&self, vault_id: Uuid) -> PathBuf {
        self.file
            .vaults
            .iter()
            .find(|entry| entry.vault_id == vault_id)
            .map_or_else(
                || RegistryRestore(&self.data).workspace(vault_id),
                |entry| entry.workspace_directory(&self.data),
            )
    }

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

    /// Chỗ đặt kho mới, chung cho tạo kho và phục hồi: không trùng, không nằm trong và không bao ngoài thư mục
    /// của một kho có trong sổ, để hai kho không lồng nhau (P-F88, ca 4b).
    pub(super) fn check_free(&self, folder: &Path) -> Result<(), AppError> {
        // Lượt phục hồi đã xong có mục kho riêng trong `vaults`, và kho đó có thể đã nối sang thư mục khác: chỗ cũ
        // không còn của nó (P-C47, ca 5).
        let restoring = (self.file.restores.0.values())
            .filter(|entry| entry.phase != Phase::Registered)
            .map(|entry| &entry.folder);
        let taken = (self.file.vaults.iter().map(|entry| &entry.folder))
            .chain(self.file.pending.iter().map(|entry| &entry.folder))
            .chain(restoring)
            .any(|used| overlaps(Path::new(used), folder));
        if taken {
            return Err(folder_in_use());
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
        if !identity.replaces_damaged {
            self.check_free(Path::new(&folder))?;
            return Ok(None);
        }
        // Lượt thay kho hỏng dùng lại đúng thư mục của kho đó, kể cả khi nó từng được dựng bằng phục hồi. Chỗ đặt
        // không đổi nên không xét lồng nhau: kho cũ nằm sẵn trong thư mục khác vẫn phải cứu được.
        // Hai bản làm việc có thể cùng trỏ một thư mục: bản kia không chặn lượt cứu đúng kho hỏng (P-C47, ca 2c).
        let mut owners = (self.file.vaults.iter())
            .filter(|entry| same_folder(&entry.folder, &folder))
            .map(|entry| Some(entry.vault_id))
            .peekable();
        let taken = (self.file.pending.iter()).any(|entry| same_folder(&entry.folder, &folder))
            || owners.peek().is_some() && !owners.any(|owner| owner == identity.source_vault_id)
            // Lượt đã xong thì theo thư mục hiện tại của kho, vì kho có thể đã nối sang chỗ khác (P-C47, ca 5).
            || self.file.restores.blocks_folder(&folder);
        if taken {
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
        if let Some(replacement) = &entry.replaces {
            let kept = replacement.kept.clone();
            return self.finish_replacement(job_id, vault_id, &kept);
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
            last_written_utc_ms: None,
        });
        entry.phase = Phase::Registered;
        self.save()?;
        Ok(vault_id)
    }

    /// Đưa lượt thay kho hỏng đã ghi ý định tới kết cục. Mỗi bước là một lần đổi tên, và mọi trạng thái giữa hai
    /// bước đều làm tiếp được: bản cũ vào chỗ cất, bản mới vào chỗ của nó, rồi chốt sổ. Không dời được bản cũ
    /// thì bỏ lượt, kho cũ còn nguyên chỗ; bản mới không vào được chỗ thì trả bản cũ về (ca 5, 6).
    fn finish_replacement(
        &mut self,
        job_id: Uuid,
        vault_id: Uuid,
        kept: &str,
    ) -> Result<Uuid, AppError> {
        let clock = SystemClock::default();
        let workspace = self.replaced_workspace(vault_id);
        let kept = replaced::kept_directory(&self.data, vault_id, kept);
        let staging = RegistryRestore(&self.data)
            .staging_root()
            .join(job_id.to_string());
        if staging.try_exists()? {
            if workspace.try_exists()? {
                if let Err(error) = move_workspace(&workspace, &kept, &clock) {
                    self.abandon_restore(job_id)?;
                    return Err(error);
                }
                checkpoint(ReplaceStep::OldKept)?;
            }
            if let Err(error) = move_workspace(&staging, &workspace, &clock) {
                if kept.try_exists()? && move_workspace(&kept, &workspace, &clock).is_ok() {
                    self.abandon_restore(job_id)?;
                }
                return Err(error);
            }
            checkpoint(ReplaceStep::Placed)?;
        } else if !Vault::has_workspace(&workspace)? {
            return Err(
                AppError::new("io.unreadable").with_detail("Verified restore workspace is missing")
            );
        }
        let entry = self.file.restores.0.get_mut(&job_id).ok_or_else(conflict)?;
        entry.phase = Phase::Registered;
        let folder = entry.folder.clone();
        if !self
            .file
            .vaults
            .iter()
            .any(|entry| entry.vault_id == vault_id)
        {
            self.file.vaults.push(RegistryEntry {
                folder,
                vault_id,
                workspace: vault_id.to_string(),
                open_seq: 0,
                last_opened_utc_ms: None,
                copy_of: None,
                replaced_by: None,
                last_written_utc_ms: None,
            });
        }
        self.save()?;
        Ok(vault_id)
    }

    fn abandon_restore(&mut self, job_id: Uuid) -> Result<(), AppError> {
        self.file.restores.0.remove(&job_id);
        self.save()?;
        let staging = RegistryRestore(&self.data)
            .staging_root()
            .join(job_id.to_string());
        let _ = fs::remove_dir_all(staging);
        Ok(())
    }

    /// Kho đang được thay thì chưa mở: bản cũ có thể đã dời mà bản mới chưa vào chỗ.
    pub(super) fn check_not_replacing(
        &self,
        vault_id: Uuid,
        running: impl Fn(Uuid) -> bool,
    ) -> Result<(), AppError> {
        let replacing = self.file.restores.0.iter().any(|(id, entry)| {
            entry.vault_id == vault_id
                && entry.replaces.is_some()
                && (entry.phase == Phase::Verified
                    || entry.phase == Phase::Reserved && running(*id))
        });
        if replacing {
            return Err(AppError::new("vault.locked").with_detail("Vault is being replaced"));
        }
        Ok(())
    }

    /// Chốt các lượt đã kiểm xong. Lượt chưa chốt được giữ nguyên trong sổ và chỉ chặn thư mục của nó.
    pub(super) fn recover_restores(&mut self) {
        let pending: Vec<_> = self
            .file
            .restores
            .0
            .iter()
            .filter(|(_, entry)| entry.phase == Phase::Verified)
            .map(|(id, entry)| (*id, entry.folder.clone()))
            .collect();
        for (job, folder) in pending {
            if let Err(error) = self.finish_restore(job) {
                self.unfinished.push(Unfinished { folder, error });
            }
        }
    }
}

impl RestoreRegistry for RegistryRestore<'_> {
    fn damaged_folder(
        &self,
        job_id: Uuid,
        folder: &Path,
        source_vault_id: Option<Uuid>,
    ) -> Result<Option<PathBuf>, AppError> {
        let registry = Registry::peek(self.0)?;
        // Gửi lại lượt đã nhận: kho có thể đã lành nhờ chính lượt đó.
        if let Some(entry) = registry.file.restores.0.get(&job_id)
            && entry.phase != Phase::Reserved
        {
            let own = entry.replaces.is_some() && same_folder(&entry.folder, folder);
            return Ok(own.then(|| PathBuf::from(&entry.folder)));
        }
        let here = || {
            let vaults = registry.file.vaults.iter();
            vaults.filter(|entry| same_folder(&entry.folder, folder))
        };
        // Hai bản làm việc cùng trỏ thư mục này thì xét đúng bản của gói (P-C47, ca 2c).
        let own = here().find(|entry| Some(entry.vault_id) == source_vault_id);
        let Some(entry) = own.or_else(|| here().next()).cloned() else {
            drop(registry);
            // Thư mục còn trống đi đường kiểm đích thường; `reserve` tự nhận ra bản hỏng cần thay.
            return match source_vault_id {
                Some(vault_id)
                    if Self::holds_backup_of(folder, vault_id)
                        && self.has_damaged_leftover(job_id, source_vault_id)? =>
                {
                    Ok(Some(registry_key(&utf8(folder)?)?.into()))
                }
                _ => Ok(None),
            };
        };
        // Phép kiểm đọc trọn kho: nhả khóa sổ để các kho khác vẫn mở được.
        drop(registry);
        let workspace = entry.workspace_directory(self.0);
        if !is_damaged(&workspace, entry.vault_id, &SystemClock::default())? {
            return Ok(None);
        }
        if source_vault_id != Some(entry.vault_id) {
            return Err(
                AppError::new("vault.id_mismatch").with_detail("Package belongs to another vault")
            );
        }
        Ok(Some(entry.folder.into()))
    }

    fn earlier_traces(
        &self,
        identity: &RestoreIdentity,
        vault_id: Uuid,
    ) -> Result<EarlierTraces, AppError> {
        // Máy này chưa có kho đó: chỉ nơi chứa gói được chọn còn dấu vết, lõi tự đọc.
        if !identity.replaces_damaged {
            return Ok(EarlierTraces::default());
        }
        let entry = Registry::peek(self.0)?
            .file
            .vaults
            .iter()
            .find(|entry| entry.vault_id == vault_id)
            .cloned()
            .ok_or_else(conflict)?;
        let workspace = entry.workspace_directory(self.0);
        wait_closed(&workspace, &SystemClock::default())?;
        Ok(EarlierTraces {
            workspace_seq: last_commit_seq(&workspace, vault_id),
            destinations: replaced::own_places(self.0, &entry)
                .into_iter()
                .map(PathBuf::from)
                .collect(),
        })
    }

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
        let leftover = !identity.replaces_damaged
            && self.has_damaged_leftover(identity.job_id, identity.source_vault_id)?;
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

        let replaced = identity.source_vault_id.filter(|vault_id| {
            identity.replaces_damaged
                || leftover && !registry.is_claimed(*vault_id, identity.job_id)
        });
        let (vault_id, copy_of) = match replaced {
            Some(vault_id) => (vault_id, None),
            _ => {
                let (vault_id, copy_of) = registry.allot_id(identity)?;
                if self.workspace(vault_id).try_exists()? {
                    return Err(conflict());
                }
                (vault_id, copy_of)
            }
        };
        registry.file.restores.0.insert(
            identity.job_id,
            Entry {
                manifest_sha256: identity.manifest_sha256,
                folder: utf8(&identity.vault_folder)?,
                vault_id,
                phase: Phase::Reserved,
                copy_of,
                later: LaterOutcome::default(),
                journal: None,
                replaces: replaced.map(|_| Replacement::default()),
            },
        );
        registry.save()?;
        Ok(RestoreRegistration::Reserved(vault_id))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        let identity = workspace.identity();
        let reserved_as_replacement = Registry::peek(self.0)?
            .check_restore(identity)?
            .is_some_and(|entry| entry.replaces.is_some());
        let (replacement, journal) = if identity.replaces_damaged || reserved_as_replacement {
            let (replacement, journal) = self.prepare_replacement(
                workspace.vault_id(),
                workspace.directory(),
                workspace.journal(),
            )?;
            (Some(replacement), journal)
        } else {
            (None, workspace.journal())
        };
        let replaces = replacement.is_some();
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
        entry.journal = Some(journal);
        entry.phase = Phase::Verified;
        entry.later = LaterOutcome::of(&workspace);
        entry.replaces = replacement;
        registry.save()?;
        if replaces {
            checkpoint(ReplaceStep::Verified)?;
        }
        registry.finish_restore(identity.job_id)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
