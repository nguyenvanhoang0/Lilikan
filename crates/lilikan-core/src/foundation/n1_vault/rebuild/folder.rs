use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf, absolute},
};

use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::super::{
    backup::{Backup, publish_rebuilt_library},
    file_errors::with_file_retry,
    opening::{VaultStatusReq, vault_status},
    package::{
        BACKUP_PACKAGE, CaptureRequest, CodecRegistry, HistoryPolicy, PackageManifest,
        PackageScope, capture_package, open_package,
    },
    storage::{DbFile, Vault},
};
use super::files::copy_package;
use crate::common::{
    clock::{Clock, SystemClock},
    error::{AppError, FieldError},
};

/// Đích dựng bộ tệp và các phiên bản cấu hình đã xác định ở bên gọi.
pub struct RebuildFolderRequest<'a> {
    pub destination: &'a Path,
    pub job_id: Uuid,
    pub policy_version: u32,
    pub config_version: u32,
}

/// Nối kho với bộ tệp hợp lệ có đúng ID; một thế hệ đạt của phạm vi bất kỳ là đủ. Trả `vault.id_mismatch`
/// nếu ID khác, `io.unreadable` nếu không có gói nào đạt, `conflict.state` nếu thư mục cũ còn dùng được.
/// Đổi đường dẫn và đánh dấu con trỏ tìm kiếm trong cùng giao dịch, rồi lượt mở hiện tại nhận ngay đích mới.
/// N5 xử lý con trỏ khi chạy tiếp.
pub fn vault_folder_relink(
    vault: &Vault,
    destination: &Path,
    codecs: &CodecRegistry<'_>,
) -> Result<Uuid, AppError> {
    let destination = absolute(destination)?;
    let clock = SystemClock::default();
    let package_id = Backup::new(vault, &clock).folder_vault_id(&destination, codecs)?;
    let origin = destination.canonicalize()?;
    let destination_text = destination.to_str().ok_or_else(|| {
        AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8")
    })?;
    let now = vault.utc_now_ms()?;
    // Cùng cách xét với trạng thái kho: ổ chưa sẵn sàng hay thư mục của kho khác đều là đã mất.
    let previous = vault_status(vault, VaultStatusReq::default())?;

    let vault_id = vault.write(DbFile::Workspace, |tx| {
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
        if info.1.as_deref() == Some(destination_text) {
            return Ok(info.0);
        }
        if previous.folder_exists || info.1 != previous.vault_folder {
            return Err(AppError::new("conflict.state").with_detail("Vault folder still exists"));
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
    })?;
    vault.set_folder_origin(origin);
    Ok(vault_id)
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
    let mut staging = Staging::create(vault, parent, &destination, clock)?;
    let output = staging.destination.path.join("output");
    let generation = staging.destination.path.join("generation");
    let package = generation.join(BACKUP_PACKAGE);
    with_file_retry(clock, || fs::create_dir(&output))?;
    with_file_retry(clock, || fs::create_dir_all(&package))?;
    let captured = capture_package(
        vault,
        &CaptureRequest {
            destination: &staging.snapshot.path,
            job_id: request.job_id,
            scope: PackageScope::Library,
            history: HistoryPolicy::Full,
            policy_version: request.policy_version,
            config_version: request.config_version,
        },
        codecs,
        || false,
    )?;
    copy_package(&captured, &package, clock)?;
    let verified = open_package(&package, codecs)?;
    if verified.manifest != captured.manifest {
        return Err(AppError::new("io.unreadable").with_detail("Staged package manifest changed"));
    }
    with_file_retry(clock, || staging.snapshot.remove())?;
    publish_rebuilt_library(
        vault,
        &output,
        &generation,
        request.job_id,
        &verified,
        clock,
    )?;

    // Windows không thay thế thư mục đích có sẵn. remove_dir chỉ xóa
    // thư mục rỗng, kể cả nếu có ghi xen vào sau lần kiểm trên.
    let removed = empty_folder_exists(&destination, clock)?;
    if removed {
        with_file_retry(clock, || fs::remove_dir(&destination))?;
    }
    if let Err(error) = with_file_retry(clock, || publish_directory(&output, &destination)) {
        // Trả lại đích rỗng nếu hệ tệp còn cho phép. Nếu một bên khác vừa
        // tạo đích thì create_dir thất bại mà không động tới dữ liệu đó.
        if removed {
            let _ = fs::create_dir(&destination);
        }
        return Err(error);
    }
    // Thư mục đã công bố nằm ngoài vùng sở hữu của hai handle dọn.
    staging.finish();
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
            let mut error =
                AppError::new("conflict.state").with_detail("Vault folder is not empty");
            error.fields = Some(vec![FieldError {
                field: "destination".into(),
                reason_key: "folder_not_empty".into(),
            }]);
            Err(error)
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

struct Staging {
    destination: OwnedStage,
    snapshot: OwnedStage,
    record: PathBuf,
}

impl Staging {
    /// Hồ sơ nằm trong Workspace và gắn với đường dẫn đích dưới khóa đang giữ.
    fn create(
        vault: &Vault,
        parent: &Path,
        destination: &Path,
        clock: &dyn Clock,
    ) -> Result<Self, AppError> {
        let vault_id: [u8; 16] = vault.read(DbFile::Workspace, |db| {
            db.query_row(
                "SELECT vault_id FROM vault_info WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| AppError::new("vault.not_found"))
        })?;
        let mut key = Sha256::new();
        key.update(vault_id);
        key.update(destination.as_os_str().as_encoded_bytes());
        let key = key.finalize();
        let workspace = vault.directory();
        let record = workspace.join(format!("rebuild-staging-{key:x}"));
        if let Some(metadata) = with_file_retry(clock, || optional(record.symlink_metadata()))? {
            if !metadata.is_file() {
                return Err(
                    AppError::new("conflict.state").with_detail("Invalid rebuild staging record")
                );
            }
            let bytes = with_file_retry(clock, || fs::read(&record))?;
            if let Ok(owner) = <[u8; 16]>::try_from(bytes) {
                let id = Uuid::from_bytes(owner);
                with_file_retry(clock, || {
                    remove_owned(&destination_stage(parent, id), id)?;
                    remove_owned(&snapshot_stage(workspace, id), id)
                })?;
            }
            with_file_retry(clock, || fs::remove_file(&record))?;
        }
        let id = Uuid::new_v4();
        let destination = OwnedStage::create(destination_stage(parent, id), id, clock)?;
        let snapshot = OwnedStage::create(snapshot_stage(workspace, id), id, clock)?;
        let file = with_file_retry(clock, || File::create_new(&record))?;
        let staging = Self {
            destination,
            snapshot,
            record,
        };
        write_owner(file, id, clock)?;
        Ok(staging)
    }

    fn finish(&mut self) {
        let destination = self.destination.remove();
        let snapshot = self.snapshot.remove();
        if destination.is_ok() && snapshot.is_ok() {
            let _ = fs::remove_file(&self.record);
        }
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        self.finish();
    }
}

fn destination_stage(parent: &Path, id: Uuid) -> PathBuf {
    parent.join(format!(".tmp-{id}-folder"))
}

fn snapshot_stage(workspace: &Path, id: Uuid) -> PathBuf {
    workspace.join(format!(".tmp-{id}-snapshot"))
}

struct OwnedStage {
    path: PathBuf,
    owner: Option<Uuid>,
}

impl OwnedStage {
    fn create(path: PathBuf, id: Uuid, clock: &dyn Clock) -> Result<Self, AppError> {
        with_file_retry(clock, || fs::create_dir(&path))?;
        let stage = Self {
            path,
            owner: Some(id),
        };
        let marker = with_file_retry(clock, || File::create_new(stage.path.join("owner")))?;
        write_owner(marker, id, clock)?;
        Ok(stage)
    }

    fn remove(&mut self) -> io::Result<()> {
        if let Some(id) = self.owner {
            remove_owned(&self.path, id)?;
            self.owner = None;
        }
        Ok(())
    }
}

impl Drop for OwnedStage {
    fn drop(&mut self) {
        let _ = self.remove();
    }
}

fn write_owner(mut file: File, id: Uuid, clock: &dyn Clock) -> Result<(), AppError> {
    with_file_retry(clock, || {
        io::Seek::rewind(&mut file)?;
        file.write_all(id.as_bytes())?;
        file.sync_all()
    })
}

fn remove_owned(path: &Path, id: Uuid) -> io::Result<()> {
    if !optional(path.symlink_metadata())?.is_some_and(|meta| meta.is_dir()) {
        return Ok(());
    }
    let marker = path.join("owner");
    if optional(marker.symlink_metadata())?.is_some_and(|meta| meta.is_file())
        && optional(fs::read(marker))?.is_some_and(|bytes| bytes == id.as_bytes())
    {
        optional(fs::remove_dir_all(path))?;
    }
    Ok(())
}

fn optional<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
