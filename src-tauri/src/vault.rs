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
                && let Ok(res) = open_entry(state, data, &entry, req.op_id)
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
        return open_entry(state, data, &entry, req.op_id);
    }
    // Bản làm việc mới dựng dưới tên `op_id` (gửi lại dùng lại thư mục này), đổi tên theo `vault_id`
    // rồi mới ghi mục vào sổ, vẫn dưới khóa sổ để hai lượt mở cùng thư mục chỉ dựng một bản.
    let vaults = data.join(VAULTS_DIRECTORY);
    let staging = vaults.join(req.op_id.0.to_string());
    let (vault, res) = opening::vault_open(opening::VaultOpenReq {
        op_id: req.op_id,
        workspace_directory: utf8(&staging)?,
        vault_folder: Some(folder),
    })?;
    let (vault, res, workspace) = match res.vault_id {
        Some(vault_id) => {
            let workspace = vault_id.to_string();
            drop(vault);
            fs::rename(&staging, vaults.join(&workspace))?;
            let (vault, res) = open_workspace(&vaults.join(&workspace), req.op_id)?;
            (vault, res, workspace)
        }
        None => (vault, res, req.op_id.0.to_string()),
    };
    registry.record(RegistryEntry {
        folder: key,
        vault_id: res.vault_id,
        workspace,
        last_opened_utc_ms: utc_now_ms()?,
    })?;
    drop(registry);
    state.keep_session(res.vault_id, vault)?;
    Ok(res.into())
}

const VAULTS_DIRECTORY: &str = "vaults";
const REGISTRY_FILE: &str = "vaults.json";

/// Mở bản làm việc của một mục trong sổ, giữ làm phiên và ghi lại lần mở thành công.
fn open_entry(
    state: &AppState,
    data: &Path,
    entry: &RegistryEntry,
    op_id: OpId,
) -> Result<VaultOpenRes, AppError> {
    let workspace = data.join(VAULTS_DIRECTORY).join(&entry.workspace);
    let (vault, res) = open_workspace(&workspace, op_id)?;
    Registry::lock(data)?.record(RegistryEntry {
        last_opened_utc_ms: utc_now_ms()?,
        ..entry.clone()
    })?;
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

/// Một kho trong sổ: thư mục kho, `vault_id`, thư mục bản làm việc (tên dưới `vaults/`) và lần mở
/// thành công cuối.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct RegistryEntry {
    folder: String,
    vault_id: Option<Uuid>,
    workspace: String,
    last_opened_utc_ms: UtcMs,
}

#[derive(Default, Serialize, Deserialize)]
struct RegistryFile {
    vaults: Vec<RegistryEntry>,
}

/// Sổ đăng ký kho trên máy (MHT-05), đọc và ghi dưới khóa tệp ngắn `vaults.lock` của riêng sổ.
/// Khóa nhả khi giá trị bị hủy. Tên khóa theo mẫu `workspace.sqlite3.lock` của N1.
struct Registry {
    path: PathBuf,
    file: RegistryFile,
    _lock: File,
}

impl Registry {
    fn lock(data: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(data)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(data.join(VAULTS_DIRECTORY).with_extension("lock"))?;
        FileExt::lock_exclusive(&lock)?;
        let path = data.join(REGISTRY_FILE);
        let file = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| {
                AppError::new("internal.bug").with_detail(format!("Vault registry: {error}"))
            })?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => RegistryFile::default(),
            Err(error) => return Err(error.into()),
        };
        Ok(Self {
            path,
            file,
            _lock: lock,
        })
    }

    fn find(&self, folder: &str) -> Option<RegistryEntry> {
        self.file
            .vaults
            .iter()
            .find(|entry| entry.folder == folder)
            .cloned()
    }

    /// Mục mở thành công gần nhất; cùng mốc thì mục ghi sau thắng.
    fn most_recent(&self) -> Option<RegistryEntry> {
        self.file
            .vaults
            .iter()
            .max_by_key(|entry| entry.last_opened_utc_ms)
            .cloned()
    }

    /// Ghi mục (thay mục cùng thư mục kho) lên cuối sổ: ghi tệp tạm rồi đổi tên để sổ không dở dang.
    fn record(&mut self, entry: RegistryEntry) -> Result<(), AppError> {
        self.file.vaults.retain(|kept| kept.folder != entry.folder);
        self.file.vaults.push(entry);
        let bytes = serde_json::to_vec_pretty(&self.file)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        let staging = self.path.with_extension("json.tmp");
        fs::write(&staging, bytes)?;
        fs::rename(&staging, &self.path)?;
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
