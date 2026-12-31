//! N1 mở bản làm việc trên máy và kiểm đích thư mục kho đã chọn.

use std::{
    fs, io,
    path::{Path, PathBuf, absolute},
    sync::Arc,
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::super::n2_library::ensure_library_scope;
use super::{
    backup::holds_only_other_vaults,
    storage::{DbFile, Vault},
};
use crate::common::{
    UtcMs,
    clock::{Clock, SystemClock},
    error::{AppError, FieldError},
    id::OpId,
};

/// Đường dẫn do adapter cấp. Sau lần thiết lập có thể bỏ trống thư mục kho.
/// Kiểu IPC do adapter khai, không có `workspace_directory` (B05-Q1), nên kiểu này không sinh TS.
#[derive(Debug, Serialize, Deserialize)]
pub struct VaultOpenReq {
    /// ID giữ nguyên nếu gửi lại yêu cầu mở.
    pub op_id: OpId,
    /// Thư mục chứa SQLite trong vùng dữ liệu của ứng dụng.
    pub workspace_directory: String,
    /// Thư mục bộ tệp do tác giả chọn lần đầu.
    pub vault_folder: Option<String>,
}

/// Thông tin của bản làm việc đã mở. Adapter hiện có sở hữu kiểu IPC (thêm nhãn `status`).
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultOpenRes {
    /// Kho chỉ đọc cũ có thể chưa có dòng thông tin.
    pub vault_id: Option<Uuid>,
    /// Phiên bản định dạng của bản làm việc.
    pub format_version: i32,
    /// Khóa đã ghi mà bản lõi này chưa nhận biết.
    pub unknown_capabilities: Vec<String>,
    /// Trạng thái hiện tại của kho trên máy.
    pub status: VaultStatusSnapshot,
}

/// Đọc trạng thái của kho hiện mở. Adapter hiện có sở hữu kiểu IPC của truy vấn.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct VaultStatusReq {
    /// Nếu có, đường dẫn phải chỉ đúng đích đã lưu.
    pub path: Option<String>,
}

/// Trạng thái đích bộ tệp theo DDL N1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum VaultFolderState {
    /// Đích còn truy cập được.
    Ok,
    /// Đích cũ bị mất, liên kết đã đổi sang đích khác, hoặc ở đó chỉ còn gói của kho khác.
    Missing,
    /// Dòng thông tin đang ghi nhận lượt dựng lại của luồng sao lưu.
    Rebuilding,
}

/// Trạng thái thư mục và chế độ của bản làm việc.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultStatusSnapshot {
    /// Đích đã lưu hiện còn truy cập được.
    pub folder_exists: bool,
    /// Đường dẫn được lưu khi tác giả chọn thư mục.
    pub vault_folder: Option<String>,
    /// Rỗng nếu chưa có đích được lưu.
    pub folder_state: Option<VaultFolderState>,
    /// Lỗi của đích bộ tệp. Bản làm việc vẫn đọc và ghi theo chế độ mở kho.
    pub folder_error: Option<AppError>,
    /// Chặn mutation nghiệp vụ khi đang ở chế độ chỉ đọc.
    pub read_only: bool,
    /// Mốc công bố gần nhất đã lưu, nếu có.
    pub last_backup_utc_ms: Option<UtcMs>,
}

/// Phản hồi của ca dùng N1. Snapshot đầy đủ cũng đi cùng kết quả mở kho.
pub type VaultStatusRes = VaultStatusSnapshot;

#[derive(Default)]
pub(super) struct OpenPolicy {
    pub(super) read_only: bool,
    pub(super) unknown_capabilities: Vec<String>,
}

pub(super) fn read_open_policy(conn: &Connection) -> Result<OpenPolicy, AppError> {
    let initialized: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'vault_capabilities')",
        [],
        |row| row.get(0),
    )?;
    if !initialized {
        return Ok(OpenPolicy::default());
    }

    let mut stmt = conn.prepare(
        "SELECT capability_key, need_to_open, need_to_write FROM vault_capabilities ORDER BY capability_key",
    )?;
    let mut rows = stmt.query([])?;
    let mut policy = OpenPolicy {
        read_only: conn
            .query_row(
                "SELECT opened_read_only FROM vault_info WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(false),
        ..OpenPolicy::default()
    };
    while let Some(row) = rows.next()? {
        // Chưa có khóa nào được bản v0 đăng ký là đã hiểu.
        let key: String = row.get(0)?;
        if row.get::<_, bool>(1)? {
            return Err(AppError::new("vault.format_newer").with_detail(key));
        }
        policy.read_only |= row.get::<_, bool>(2)?;
        policy.unknown_capabilities.push(key);
    }
    Ok(policy)
}

/// Mở bản làm việc và gắn đích đã chọn trong lần thiết lập. Adapter giữ đối tượng kho trả kèm.
/// Trả `vault.locked` nếu tiến trình khác giữ kho, `vault.format_newer` nếu thiếu khả năng đọc,
/// `vault.not_found` nếu đích chọn lần đầu bị mất và `conflict.state` nếu yêu cầu đổi đích đã lưu.
pub fn vault_open(req: VaultOpenReq) -> Result<(Vault, VaultOpenRes), AppError> {
    vault_open_with_clock(req, Arc::new(SystemClock::default()))
}

/// Dùng đồng hồ đã cấp khi mở bản làm việc và ghi mốc thiết lập lần đầu.
pub(super) fn vault_open_with_clock(
    req: VaultOpenReq,
    clock: Arc<dyn Clock + Send + Sync>,
) -> Result<(Vault, VaultOpenRes), AppError> {
    if req.workspace_directory.is_empty() {
        return Err(missing_path("workspace_directory"));
    }
    let vault = Vault::open_with_clock(&req.workspace_directory, clock)?;
    if !vault.is_read_only() {
        initialize_info(&vault, req.vault_folder.as_deref())?;
    }

    let (vault_id, format_version, status) = vault.read(DbFile::Workspace, |conn| {
        let info = read_info(conn)?;
        let (vault_id, format_version) = match &info {
            Some(info) => (Some(info.id), info.format_version),
            None => (
                None,
                conn.pragma_query_value(None, "user_version", |row| row.get(0))?,
            ),
        };
        Ok((vault_id, format_version, status_at(&vault, conn, info)?))
    })?;
    let result = VaultOpenRes {
        vault_id,
        format_version,
        unknown_capabilities: vault.unknown_capabilities().to_vec(),
        status,
    };
    Ok((vault, result))
}

/// Đọc chế độ của bản làm việc và kiểm lại đích đã lưu. Thư mục mất được báo bằng
/// `vault.not_found` trong trạng thái; lỗi tệp SQLite vẫn trả theo mã của kho.
pub fn vault_status(vault: &Vault, req: VaultStatusReq) -> Result<VaultStatusRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let info = read_info(conn)?;
        if let Some(requested) = req.path
            && (requested.is_empty()
                || info
                    .as_ref()
                    .and_then(|info| info.folder.as_deref())
                    .map(Path::new)
                    != Some(absolute(requested)?.as_path()))
        {
            return Err(AppError::new("vault.not_found")
                .with_detail("Requested vault folder is not assigned"));
        }
        status_at(vault, conn, info)
    })
}

fn initialize_info(vault: &Vault, folder: Option<&str>) -> Result<(), AppError> {
    let initial_folder = vault.write(DbFile::Workspace, |tx| {
        let info = read_info(tx)?;
        if let Some(saved) = info.as_ref().and_then(|info| info.folder.as_deref()) {
            if let Some(requested) = folder
                && (requested.is_empty() || absolute(requested)? != Path::new(saved))
            {
                return Err(AppError::new("conflict.state").with_detail("Vault folder is already assigned"));
            }
            ensure_library_scope(tx, vault.utc_now_ms()?)?;
            return Ok(None);
        }

        let requested = folder.filter(|path| !path.is_empty()).ok_or_else(|| missing_path("vault_folder"))?;
        let folder = absolute(requested)?;
        let canonical = check_folder(&folder)?;
        let stored_path = folder.to_str().ok_or_else(|| {
            AppError::new("io.unreadable").with_detail("Vault folder is not valid UTF-8")
        })?;
        let format_version: i32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let now = vault.utc_now_ms()?;
        tx.execute(
            "INSERT INTO vault_info
                (singleton, vault_id, format_version, vault_folder, created_utc_ms, created_app_version)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(singleton) DO UPDATE SET vault_folder = excluded.vault_folder",
            params![Uuid::new_v4().as_bytes(), format_version, stored_path, now, env!("CARGO_PKG_VERSION")],
        )?;
        ensure_library_scope(tx, now)?;
        Ok(Some(canonical))
    })?;
    if let Some(canonical) = initial_folder {
        // Các lượt kiểm sau nhận ra liên kết đổi đích sau khi ghi thành công.
        vault.matches_folder_origin(&canonical);
    }
    Ok(())
}

fn missing_path(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "required".into(),
    }]);
    error
}

struct VaultInfo {
    id: Uuid,
    format_version: i32,
    folder: Option<String>,
    rebuilding: bool,
}

fn read_info(conn: &Connection) -> Result<Option<VaultInfo>, AppError> {
    Ok(conn
        .query_row(
            "SELECT vault_id, format_version, vault_folder, folder_state = 'rebuilding'
         FROM vault_info WHERE singleton = 1",
            [],
            |row| {
                Ok(VaultInfo {
                    id: Uuid::from_bytes(row.get(0)?),
                    format_version: row.get(1)?,
                    folder: row.get(2)?,
                    rebuilding: row.get(3)?,
                })
            },
        )
        .optional()?)
}

fn status_at(
    vault: &Vault,
    conn: &Connection,
    info: Option<VaultInfo>,
) -> Result<VaultStatusRes, AppError> {
    let mut status = VaultStatusSnapshot {
        folder_exists: false,
        vault_folder: None,
        folder_state: None,
        folder_error: None,
        read_only: vault.is_read_only(),
        last_backup_utc_ms: conn.query_row(
            "SELECT MAX(published_utc_ms) FROM backup_publications",
            [],
            |row| row.get(0),
        )?,
    };
    if let Some(info) = info
        && let Some(folder) = info.folder
    {
        // Kho chưa sao lưu lần nào thì chưa thể nhận ra thư mục của nó theo gói.
        let known = status.last_backup_utc_ms.is_some();
        // Xét gói trước: thư mục của kho khác không được ghi nhớ làm đích của lượt mở này.
        match check_folder(Path::new(&folder)) {
            Ok(path) if known && holds_only_other_vaults(&path, info.id) => {
                status.folder_state = Some(VaultFolderState::Missing);
                status.folder_error = Some(
                    AppError::new("vault.not_found")
                        .with_detail("Vault folder holds the backups of another vault"),
                );
            }
            Ok(path) if vault.matches_folder_origin(&path) => {
                status.folder_exists = true;
                status.folder_state = Some(if info.rebuilding {
                    VaultFolderState::Rebuilding
                } else {
                    VaultFolderState::Ok
                });
            }
            outcome => {
                status.folder_state = Some(VaultFolderState::Missing);
                status.folder_error = Some(outcome.err().unwrap_or_else(|| {
                    AppError::new("vault.not_found")
                        .with_detail("Vault folder points to another location")
                }));
            }
        }
        status.vault_folder = Some(folder);
    }
    Ok(status)
}

fn check_folder(path: &Path) -> Result<PathBuf, AppError> {
    let missing = || AppError::new("vault.not_found").with_detail("Vault folder is missing");
    let canonical = path.canonicalize().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            missing()
        } else {
            AppError::from(error)
        }
    })?;
    if !fs::metadata(&canonical)
        .map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                missing()
            } else {
                AppError::from(error)
            }
        })?
        .is_dir()
    {
        return Err(missing());
    }
    Ok(canonical)
}
