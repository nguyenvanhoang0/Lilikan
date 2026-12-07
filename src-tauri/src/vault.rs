//! Lệnh `vault_*` của N1: mở kho thật và đọc trạng thái kho đang mở.

use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf, absolute},
};

use fs2::FileExt;
use lilikan_core::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::{
        opening::{self, VaultStatusSnapshot},
        storage::Vault,
    },
};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

use crate::state::{AppState, utc_now_ms};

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
    /// Thư mục bộ tệp do tác giả chọn; bỏ trống để mở kho mở thành công gần nhất.
    vault_folder: Option<String>,
}

/// Kết quả mở kho qua IPC (Hợp đồng §2): đã mở, hoặc tác giả bấm Hủy hộp chọn.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "status", rename_all = "snake_case")]
pub(crate) enum VaultOpenRes {
    Opened {
        /// Kho chỉ đọc cũ có thể chưa có dòng thông tin.
        vault_id: Option<Uuid>,
        /// Phiên bản định dạng của bản làm việc.
        format_version: i32,
        /// Khóa đã ghi mà bản lõi này chưa nhận biết.
        unknown_capabilities: Vec<String>,
        /// Trạng thái kho trên máy; đổi tên vì `status` là nhãn kết quả (B05-Q15).
        vault_status: VaultStatusSnapshot,
    },
    Cancelled,
}

impl From<opening::VaultOpenRes> for VaultOpenRes {
    fn from(res: opening::VaultOpenRes) -> Self {
        Self::Opened {
            vault_id: res.vault_id,
            format_version: res.format_version,
            unknown_capabilities: res.unknown_capabilities,
            vault_status: res.status,
        }
    }
}

/// Mở kho. Mỗi kho có bản làm việc riêng ở `<vùng dữ liệu>/vaults/<vault_id>/` (B05-Q1); sổ đăng ký
/// kho ánh xạ thư mục kho sang bản làm việc (MHT-05). Bỏ trống thư mục thì mở kho mở thành công gần
/// nhất, không mở được mới hiện hộp chọn; Hủy hộp chọn trả `cancelled`. Lỗi của lõi trả nguyên mã.
#[tauri::command(async)]
pub(crate) fn vault_open(
    state: State<'_, AppState>,
    req: VaultOpenReq,
) -> Result<VaultOpenRes, AppError> {
    open_vault(&state, req)
}

/// Thân của `vault_open`, tách ra để bộ thử gọi trực tiếp từ nhiều luồng.
pub(crate) fn open_vault(state: &AppState, req: VaultOpenReq) -> Result<VaultOpenRes, AppError> {
    let data = state.data_directory();
    let folder = match req.vault_folder {
        Some(folder) => folder,
        None => {
            let recent = Registry::lock(data)?.most_recent();
            // Kho gần nhất không mở được (bị khóa, bị xóa...) thì để tác giả chọn.
            if let Some(entry) = recent
                && let Ok(res) = open_entry(state, data, &entry, req.op_id, true)
            {
                return Ok(res);
            }
            let Some(folder) = state.pick_folder() else {
                return Ok(VaultOpenRes::Cancelled);
            };
            folder.into_os_string().into_string().map_err(|_| {
                AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8")
            })?
        }
    };
    let key = registry_key(&folder)?;
    let mut registry = Registry::lock(data)?;
    if let Some(entry) = registry.find(&key) {
        // Nhả khóa sổ rồi mới lấy khóa của đúng kho đó.
        drop(registry);
        return open_entry(state, data, &entry, req.op_id, false);
    }
    // Dựng mới dưới khóa sổ, để hai lượt mở cùng thư mục chỉ dựng một bản làm việc.
    let (vault, res) = registry.create(key, folder, req.op_id)?;
    drop(registry);
    state.keep_session(res.vault_id, vault)?;
    Ok(res.into())
}

const VAULTS_DIRECTORY: &str = "vaults";
const STAGING_DIRECTORY: &str = "vaults.staging";
const REGISTRY_FILE: &str = "vaults.json";

/// Bước dựng kho mới, ở đường tạo lẫn đường phục hồi. Bộ thử ngắt lượt mở ngay sau một bước, như
/// tiến trình bị dừng ở đó: lượt bị ngắt trả lỗi mà không dọn gì.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CreateStep {
    /// Đã ghi mục `pending` vào sổ.
    Pending,
    /// Bản làm việc tạm đã dựng và gắn thư mục kho.
    Built,
    /// `vault_id` đã ghi bền vào `pending`, chưa đổi tên.
    VaultIdSaved,
    /// Thư mục tạm đã đổi tên theo `vault_id`, mục chưa chốt.
    Renamed,
    /// Mục đã chốt trong sổ, lượt mở chưa trả kết quả.
    Committed,
}

#[cfg(test)]
thread_local! {
    pub(crate) static CRASH_AFTER: std::cell::Cell<Option<CreateStep>> =
        const { std::cell::Cell::new(None) };
}

fn checkpoint(step: CreateStep) -> Result<(), AppError> {
    #[cfg(test)]
    if CRASH_AFTER.with(std::cell::Cell::get) == Some(step) {
        return Err(AppError::new("internal.bug").with_detail("Interrupted by test"));
    }
    let _ = step;
    Ok(())
}

/// Mở bản làm việc của một mục trong sổ, giữ làm phiên và ghi lại lần mở thành công.
/// Lượt tự mở lúc khởi động (`require_folder`) coi thư mục kho đã mất là không mở được (MHT-05 (c)).
fn open_entry(
    state: &AppState,
    data: &Path,
    entry: &RegistryEntry,
    op_id: OpId,
    require_folder: bool,
) -> Result<VaultOpenRes, AppError> {
    let workspace = data.join(VAULTS_DIRECTORY).join(&entry.workspace);
    let (vault, res) = open_workspace(&workspace, op_id)?;
    if require_folder && !res.status.folder_exists {
        return Err(AppError::new("vault.not_found").with_detail("Vault folder is missing"));
    }
    Registry::lock(data)?.record(entry.clone())?;
    state.keep_session(res.vault_id, vault)?;
    Ok(res.into())
}

/// Mở bản làm việc đã gắn thư mục kho. Bản chưa gắn (sổ hỏng hoặc thư mục bị xóa) là lỗi của lõi.
fn open_workspace(
    workspace: &Path,
    op_id: OpId,
) -> Result<(Vault, opening::VaultOpenRes), AppError> {
    opening::vault_open(opening::VaultOpenReq {
        op_id,
        workspace_directory: utf8(workspace)?,
        vault_folder: None,
    })
}

/// `vault_id` của bản làm việc tạm nếu nó đã dựng đủ (mở được và đã gắn thư mục kho), rồi đóng lại.
fn built_vault_id(staging: &Path, op_id: OpId) -> Option<Uuid> {
    if !staging.is_dir() {
        return None;
    }
    let (_, res) = open_workspace(staging, op_id).ok()?;
    res.status.vault_folder.as_ref()?;
    res.vault_id
}

fn utf8(path: &Path) -> Result<String, AppError> {
    path.to_str().map(str::to_owned).ok_or_else(|| {
        AppError::new("io.permission").with_detail("Workspace directory is not valid UTF-8")
    })
}

/// Khóa của sổ: đường dẫn tuyệt đối như lõi lưu đích của kho (`absolute`, không giải liên kết).
fn registry_key(folder: &str) -> Result<String, AppError> {
    absolute(folder)?
        .into_os_string()
        .into_string()
        .map_err(|_| AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8"))
}

/// Một kho trong sổ: thư mục kho, `vault_id`, thư mục bản làm việc (tên dưới `vaults/`), số thứ tự
/// lần mở thành công cuối và giờ UTC của lần đó (chỉ để hiển thị, MHT-04).
#[derive(Clone, Debug, Serialize, Deserialize)]
struct RegistryEntry {
    folder: String,
    vault_id: Uuid,
    workspace: String,
    open_seq: u64,
    last_opened_utc_ms: UtcMs,
}

/// Ý định dựng kho, ghi trước khi đổi tên thư mục tạm (MHT-05 (a)). `vault_id` có sau khi dựng xong.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct PendingEntry {
    folder: String,
    op_id: OpId,
    staging: String,
    vault_id: Option<Uuid>,
}

#[derive(Default, Serialize, Deserialize)]
struct RegistryFile {
    /// Số thứ tự của lần mở thành công sau cùng; tăng mỗi lần mở (MHT-05 (b)).
    open_seq: u64,
    vaults: Vec<RegistryEntry>,
    pending: Vec<PendingEntry>,
}

/// Sổ đăng ký kho trên máy (MHT-05), đọc và ghi dưới khóa tệp ngắn `vaults.lock` của riêng sổ.
/// Khóa nhả khi giá trị bị hủy. Tên khóa theo mẫu `workspace.sqlite3.lock` của N1.
struct Registry {
    data: PathBuf,
    file: RegistryFile,
    _lock: File,
}

impl Registry {
    /// Lấy khóa sổ, đọc sổ rồi xử lý lượt dựng kho bị ngắt trước đó.
    fn lock(data: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(data)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(data.join(VAULTS_DIRECTORY).with_extension("lock"))?;
        FileExt::lock_exclusive(&lock)?;
        let file = match fs::read(data.join(REGISTRY_FILE)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| {
                AppError::new("internal.bug").with_detail(format!("Vault registry: {error}"))
            })?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => RegistryFile::default(),
            Err(error) => return Err(error.into()),
        };
        let mut registry = Self {
            data: data.to_path_buf(),
            file,
            _lock: lock,
        };
        registry.recover()?;
        Ok(registry)
    }

    fn find(&self, folder: &str) -> Option<RegistryEntry> {
        self.file
            .vaults
            .iter()
            .find(|entry| entry.folder == folder)
            .cloned()
    }

    /// Mục có `open_seq` lớn nhất.
    fn most_recent(&self) -> Option<RegistryEntry> {
        self.file
            .vaults
            .iter()
            .max_by_key(|entry| entry.open_seq)
            .cloned()
    }

    /// Ghi một lần mở thành công: tăng `open_seq`, thay mục cùng thư mục kho.
    fn record(&mut self, entry: RegistryEntry) -> Result<(), AppError> {
        self.file.open_seq += 1;
        let entry = RegistryEntry {
            open_seq: self.file.open_seq,
            last_opened_utc_ms: utc_now_ms()?,
            ..entry
        };
        self.file.vaults.retain(|kept| kept.folder != entry.folder);
        self.file.vaults.push(entry);
        self.save()
    }

    /// Dựng bản làm việc mới: ghi `pending`, dựng ở thư mục tạm `vaults.staging/<op_id>`, ghi
    /// `vault_id` vào `pending`, đổi tên thành `vaults/<vault_id>`, rồi chốt mục.
    fn create(
        &mut self,
        folder: String,
        vault_folder: String,
        op_id: OpId,
    ) -> Result<(Vault, opening::VaultOpenRes), AppError> {
        let staging_name = op_id.0.to_string();
        let staging = self.data.join(STAGING_DIRECTORY).join(&staging_name);
        self.file.pending.push(PendingEntry {
            folder,
            op_id,
            staging: staging_name,
            vault_id: None,
        });
        self.save()?;
        checkpoint(CreateStep::Pending)?;
        fs::create_dir_all(self.data.join(STAGING_DIRECTORY))?;
        let built = opening::vault_open(opening::VaultOpenReq {
            op_id,
            workspace_directory: utf8(&staging)?,
            vault_folder: Some(vault_folder),
        });
        let vault_id = match built {
            Ok((vault, res)) => {
                drop(vault);
                res.vault_id.ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("New workspace has no vault_id")
                })
            }
            Err(error) => Err(error),
        };
        let vault_id = match vault_id {
            Ok(vault_id) => vault_id,
            Err(error) => {
                // Dựng không xong (thư mục kho sai...): bỏ ý định; dọn được hay không, lần khóa sau xử lý.
                let _ = self.recover();
                return Err(error);
            }
        };
        checkpoint(CreateStep::Built)?;
        if let Some(pending) = self.file.pending.last_mut() {
            pending.vault_id = Some(vault_id);
        }
        self.save()?;
        checkpoint(CreateStep::VaultIdSaved)?;
        let workspace = self.data.join(VAULTS_DIRECTORY).join(vault_id.to_string());
        fs::create_dir_all(self.data.join(VAULTS_DIRECTORY))?;
        fs::rename(&staging, &workspace)?;
        checkpoint(CreateStep::Renamed)?;
        self.recover()?;
        open_workspace(&workspace, op_id)
    }

    /// Hoàn tất hoặc bỏ các mục `pending` (lượt dựng bị ngắt; lượt đang dựng luôn giữ khóa sổ) và
    /// dọn thư mục tạm không mục nào trỏ tới.
    fn recover(&mut self) -> Result<(), AppError> {
        let staging_root = self.data.join(STAGING_DIRECTORY);
        if self.file.pending.is_empty() && !staging_root.exists() {
            return Ok(());
        }
        while let Some(pending) = self.file.pending.first().cloned() {
            let staging = staging_root.join(&pending.staging);
            let vault_id = pending
                .vault_id
                .or_else(|| built_vault_id(&staging, pending.op_id));
            if let Some(vault_id) = vault_id {
                let workspace = self.data.join(VAULTS_DIRECTORY).join(vault_id.to_string());
                if staging.is_dir() && !workspace.exists() {
                    fs::create_dir_all(self.data.join(VAULTS_DIRECTORY))?;
                    fs::rename(&staging, &workspace)?;
                    checkpoint(CreateStep::Renamed)?;
                }
                if workspace.is_dir() {
                    self.file.pending.remove(0);
                    self.record(RegistryEntry {
                        folder: pending.folder,
                        vault_id,
                        workspace: vault_id.to_string(),
                        open_seq: 0,
                        last_opened_utc_ms: 0,
                    })?;
                    checkpoint(CreateStep::Committed)?;
                    continue;
                }
            }
            self.file.pending.remove(0);
            self.save()?;
        }
        // Mọi thư mục tạm còn lại là rác. Dọn được hay không cũng không chặn lượt mở.
        if let Ok(entries) = fs::read_dir(&staging_root) {
            for entry in entries.flatten() {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
        Ok(())
    }

    /// Ghi tệp tạm rồi đổi tên để sổ không bao giờ dở dang.
    fn save(&self) -> Result<(), AppError> {
        let bytes = serde_json::to_vec_pretty(&self.file)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        let path = self.data.join(REGISTRY_FILE);
        let staging = path.with_extension("json.tmp");
        fs::write(&staging, bytes)?;
        fs::rename(&staging, &path)?;
        Ok(())
    }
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
