use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf, absolute},
};

use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::super::{
    backup::Backup,
    file_errors::with_file_retry,
    package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageManifest, PackageScope,
        capture_package, open_package,
    },
    storage::{DbFile, Vault},
};
use super::files::copy_package;
use crate::common::{
    clock::{Clock, SystemClock},
    error::AppError,
};

/// Đích dựng bộ tệp và các phiên bản cấu hình đã xác định ở bên gọi.
pub struct RebuildFolderRequest<'a> {
    pub destination: &'a Path,
    pub job_id: Uuid,
    pub policy_version: u32,
    pub config_version: u32,
}

/// Nối kho với bộ tệp hợp lệ có đúng ID. Trả `vault.id_mismatch` nếu ID khác,
/// `io.unreadable` nếu gói không mở được. Đổi đường dẫn và đánh dấu con trỏ
/// tìm kiếm trong cùng giao dịch. N5 xử lý con trỏ khi chạy tiếp.
pub fn vault_folder_relink(
    vault: &Vault,
    destination: &Path,
    codecs: &CodecRegistry<'_>,
) -> Result<Uuid, AppError> {
    let destination = absolute(destination)?;
    let clock = SystemClock::default();
    let package_id = Backup::new(vault, &clock)
        .published_library_manifest(&destination, codecs)?
        .and_then(|manifest| manifest.vault_id)
        .ok_or_else(|| {
            AppError::new("io.unreadable").with_detail("No published full library backup")
        })?;
    let destination_text = destination.to_str().ok_or_else(|| {
        AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8")
    })?;
    let now = vault.utc_now_ms()?;

    vault.write(DbFile::Workspace, |tx| {
        let info = tx
            .query_row(
                "SELECT vault_id, vault_folder FROM vault_info WHERE singleton = 1",
                [],
                |row| {
                    Ok((
                        Uuid::from_bytes(row.get(0)?),
                        row.get::<_, Option<String>>(1)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| {
                AppError::new("vault.not_found").with_detail("Workspace has no vault ID")
            })?;
        if info.0 != package_id {
            return Err(AppError::new("vault.id_mismatch"));
        }
        if let Some(old_folder) = info.1.as_deref() {
            if old_folder == destination_text {
                return Ok(info.0);
            }
            match Path::new(old_folder).metadata() {
                Ok(_) => {
                    return Err(
                        AppError::new("conflict.state").with_detail("Vault folder still exists")
                    );
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        tx.execute(
            "UPDATE vault_info SET vault_folder = ?1, folder_state = 'ok' WHERE singleton = 1",
            [destination_text],
        )?;
        tx.execute(
            "INSERT INTO event_consumers (consumer_key, state, updated_utc_ms)
             VALUES ('search', 'rebuild_needed', ?1)
             ON CONFLICT (consumer_key) DO UPDATE
             SET state = excluded.state, updated_utc_ms = excluded.updated_utc_ms",
            params![now],
        )?;
        Ok(info.0)
    })
}

/// Dựng gói Toàn Thư viện đã kiểm từ bản làm việc vào thư mục rỗng.
/// Trả `conflict.state` khi đích có nội dung, `vault.locked` khi đích đang
/// được dựng, hoặc lỗi hệ tệp theo P-A23 ở biên công bố.
pub fn vault_rebuild_folder(
    vault: &Vault,
    request: &RebuildFolderRequest<'_>,
    codecs: &CodecRegistry<'_>,
) -> Result<PackageManifest, AppError> {
    rebuild_folder(vault, request, codecs, &SystemClock::default())
}

pub(super) fn rebuild_folder(
    vault: &Vault,
    request: &RebuildFolderRequest<'_>,
    codecs: &CodecRegistry<'_>,
    clock: &dyn Clock,
) -> Result<PackageManifest, AppError> {
    let destination = resolved_destination(request.destination, clock)?;
    let exists = empty_folder_exists(&destination, clock)?;
    let _lock = lock_destination(&destination, exists, clock)?;
    empty_folder_exists(&destination, clock)?;

    // Ánh xạ mọi lỗi ghi và thử lại ở ổ đích theo P-A23, tách khỏi
    // lỗi I/O của ảnh chụp nằm trên ổ bản làm việc.
    let parent = destination.parent().ok_or_else(invalid_destination)?;
    // Cùng đích dùng lại vùng dựng dưới cùng khóa, kể cả khi lượt mới có job_id khác.
    // Tên cạnh đích theo đúng cách hệ tệp so tên đích, kể cả khi đổi hoa thường sau ngắt.
    // Dấu ~ phân biệt với .tmp-<job_id> của sao lưu.
    let mut staging_name = OsString::from(".tmp-");
    staging_name.push(destination.file_name().ok_or_else(invalid_destination)?);
    staging_name.push("~");
    let staging = Staging::create(parent.join(staging_name), clock)?;
    // Workspace có thể dựng nhiều đích khác nhau, kể cả hai đích trùng tên.
    let key = Sha256::digest(destination.as_os_str().as_encoded_bytes());
    let snapshot = Staging::create(
        vault
            .directory()
            .join(format!(".tmp-rebuild-snapshot-{key:x}")),
        clock,
    )?;
    let captured = capture_package(
        vault,
        &CaptureRequest {
            destination: &snapshot.0,
            job_id: request.job_id,
            scope: PackageScope::Library,
            history: HistoryPolicy::Full,
            policy_version: request.policy_version,
            config_version: request.config_version,
        },
        codecs,
        || false,
    )?;
    copy_package(&captured, &staging.0, clock)?;
    let verified = open_package(&staging.0, codecs)?;
    if verified.manifest != captured.manifest {
        return Err(AppError::new("io.unreadable").with_detail("Staged package manifest changed"));
    }
    with_file_retry(clock, || fs::remove_dir_all(&snapshot.0))?;

    // Windows không thay thế thư mục đích có sẵn. remove_dir chỉ xóa
    // thư mục rỗng, kể cả nếu có ghi xen vào sau lần kiểm trên.
    let removed = empty_folder_exists(&destination, clock)?;
    if removed {
        with_file_retry(clock, || fs::remove_dir(&destination))?;
    }
    if let Err(error) = with_file_retry(clock, || publish_directory(&staging.0, &destination)) {
        // Trả lại đích rỗng nếu hệ tệp còn cho phép. Nếu một bên khác vừa
        // tạo đích thì create_dir thất bại mà không động tới dữ liệu đó.
        if removed {
            let _ = fs::create_dir(&destination);
        }
        return Err(error);
    }
    Ok(verified.manifest)
}

pub(super) fn resolved_destination(path: &Path, clock: &dyn Clock) -> Result<PathBuf, AppError> {
    let path = absolute(path)?;
    let parent = path.parent().ok_or_else(invalid_destination)?;
    let name = path.file_name().ok_or_else(invalid_destination)?;
    // Tên đích vẫn dùng được để lấy khóa ở biên sau khi bỏ thư mục rỗng.
    with_file_retry(clock, || match path.canonicalize() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(parent.canonicalize()?.join(name))
        }
        result => result,
    })
}

fn empty_folder_exists(path: &Path, clock: &dyn Clock) -> Result<bool, AppError> {
    let exists = with_file_retry(clock, || match fs::read_dir(path) {
        Ok(mut directory) => Ok(Some(directory.next().transpose()?.is_none())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    })?;
    match exists {
        Some(true) => Ok(true),
        None => Ok(false),
        Some(false) => {
            Err(AppError::new("conflict.state").with_detail("Vault folder is not empty"))
        }
    }
}

fn lock_destination(destination: &Path, create: bool, clock: &dyn Clock) -> Result<File, AppError> {
    let parent = destination.parent().ok_or_else(invalid_destination)?;
    let mut name = OsString::from(".");
    name.push(destination.file_name().ok_or_else(invalid_destination)?);
    name.push(".lock");
    let lock = with_file_retry(clock, || {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(create)
            .truncate(false)
            .open(parent.join(&name))
    })?;
    // Giữ nguyên tệp khóa khi nhả để các tiến trình luôn khóa cùng một tệp.
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|error| {
        if error.raw_os_error() == fs2::lock_contended_error().raw_os_error() {
            AppError::new("vault.locked")
        } else {
            error.into()
        }
    })?;
    Ok(lock)
}

fn invalid_destination() -> AppError {
    AppError::new("input.invalid").with_detail("Vault folder must have a parent directory")
}

fn publish_directory(from: &Path, to: &Path) -> io::Result<()> {
    #[cfg(test)]
    return crate::common::file_ops::rename("rebuild.rename_tmp", from, to);
    #[cfg(not(test))]
    fs::rename(from, to)
}

struct Staging(PathBuf);

impl Staging {
    fn create(path: PathBuf, clock: &dyn Clock) -> Result<Self, AppError> {
        with_file_retry(clock, || match fs::remove_dir_all(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        })?;
        with_file_retry(clock, || fs::create_dir(&path))?;
        Ok(Self(path))
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
