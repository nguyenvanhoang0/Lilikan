//! Điều phối dựng Workspace mới. Sổ trên máy do adapter thực hiện giao diện đăng ký.

use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    super::{
        backup::{check_location, published_with},
        file_errors::with_file_retry,
        package::{RestoreCodecRegistry, StagingIo, open_package_for_restore, peek_manifest},
        storage::Vault,
    },
    files::{restore_assets, verify_restored_assets},
    folder::resolved_destination,
    journal::{JournalRestore, restore_journal},
    payload,
};
use crate::common::{
    breakpoint::breakpoint,
    clock::{Clock, SystemClock},
    error::{AppError, FieldError},
};

/// Yêu cầu dựng kho từ bộ tệp cục bộ. Adapter dùng cùng gốc vùng tạm riêng
/// cho các lượt dựng, trên cùng ổ với Workspace chính thức và ngoài bộ tệp.
pub struct RestoreVaultRequest<'a> {
    pub job_id: Uuid,
    pub package_directory: &'a Path,
    pub vault_folder: &'a Path,
    pub staging_root: &'a Path,
}

/// Dấu dùng để xác định gửi lại. Đích là đường dẫn đã chuẩn hóa mà kho sẽ dùng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreIdentity {
    pub job_id: Uuid,
    pub manifest_sha256: [u8; 32],
    pub vault_folder: PathBuf,
    pub source_vault_id: Option<Uuid>,
    /// Giờ của bản sao lưu như tác giả thấy khi chọn: giờ công bố, hoặc giờ chụp nếu gói đứng rời.
    pub backup_utc_ms: i64,
    /// Lượt này thay bản làm việc đã hỏng hoặc mất của chính kho đó (P-G11).
    pub replaces_damaged: bool,
}

/// Danh tính giữ bền trong sổ và tình trạng công bố của lượt dựng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreRegistration {
    Reserved(Uuid),
    Registered(Uuid),
}

/// Bản dựng đã đóng kết nối và đọc kiểm. Đăng ký chỉ nhận được giá trị này
/// sau khi giao dịch và kiểm dữ liệu hoàn tất.
pub struct VerifiedWorkspace<'a> {
    identity: &'a RestoreIdentity,
    vault_id: Uuid,
    directory: &'a Path,
    journal: JournalRestore,
}

impl VerifiedWorkspace<'_> {
    /// Dấu yêu cầu đã gắn khi dành chỗ.
    pub fn identity(&self) -> &RestoreIdentity {
        self.identity
    }

    /// ID đã dành trong sổ: ID của gói Toàn Thư viện, hoặc ID mới.
    pub fn vault_id(&self) -> Uuid {
        self.vault_id
    }

    /// Vùng tạm đã xác thực, cùng ổ với bản làm việc chính thức.
    pub fn directory(&self) -> &Path {
        self.directory
    }

    /// Kết quả nhật ký viết. Sổ phải lưu bền trước khi công bố kho, để gửi lại vẫn trả đúng lý do.
    pub fn journal(&self) -> JournalRestore {
        self.journal
    }
}

/// Giao diện giữa A17 và sổ duy nhất của B24. Mọi kiểm tra đồng thời và
/// thay sổ thực hiện theo khóa P-B11. Dành ID không đưa kho vào danh sách.
pub trait RestoreRegistry {
    /// Đích đã là thư mục của một kho trong sổ mà bản làm việc của nó hỏng hoặc mất, và gói là của chính kho
    /// đó: trả đường dẫn đúng như sổ ghi để dựng lại tại chỗ (P-G11). Kho lành trả rỗng, để đi đường kiểm
    /// đích thường. Gói của kho khác trả `vault.id_mismatch`; chưa đọc được kho thì trả lý do đó.
    fn damaged_folder(
        &self,
        _job_id: Uuid,
        _folder: &Path,
        _source_vault_id: Option<Uuid>,
    ) -> Result<Option<PathBuf>, AppError> {
        Ok(None)
    }

    /// Đọc kết quả hoặc ý định có sẵn với cùng dấu và đích. Gói hoặc đích
    /// khác của cùng việc trả `conflict.state`; đích đã thuộc kho khác cũng vậy,
    /// kèm trường `vault_folder` có lý do `folder_in_use`.
    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError>;

    /// Dành ID bền vững cho việc. Kiểm lại điều kiện lookup dưới khóa ghi;
    /// giữ ID gói Toàn Thư viện khi máy chưa có kho đó, cấp ID mới khi kho đó đang có và mở được
    /// (P-G43) hoặc cho gói Truyện. Kho đó có mà không mở được thì trả `conflict.state`.
    /// Sau khi phục hồi một lần công bố đã ghi ý định, trả trạng thái Registered.
    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError>;

    /// Nhận vùng tạm đã kiểm, lưu bền ý định trước đổi tên và chốt mục
    /// cùng kết quả việc trong một lần thay sổ. Từ đây sổ sở hữu vùng tạm
    /// nếu có ý định công bố đang chờ phục hồi. Nếu lỗi trước khi ghi ý định,
    /// sổ dọn vùng tạm hoặc để lượt gửi lại dọn sau khi lấy khóa.
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError>;
}

/// Kết quả dựng hoặc kết quả đọc lại từ sổ của cùng việc.
#[derive(Debug, PartialEq, Eq)]
pub struct RestoredVault {
    pub vault_id: Uuid,
    pub unsupported_codecs: Vec<String>,
    /// Giới hạn thứ tự khi nguồn chỉ có revision v2 cũ.
    pub diagnostic: Option<super::super::package::PackageDiagnostic>,
}

/// Kiểm gói, dựng trong một giao dịch vào Workspace mới, đọc lại rồi đăng ký.
/// Gói hỏng trả `io.unreadable`, gói mới hơn trả `vault.format_newer`,
/// đích đang dựng trả `vault.locked`, và xung đột danh tính trả `conflict.state`.
pub fn vault_backup_restore(
    request: &RestoreVaultRequest<'_>,
    codecs: &RestoreCodecRegistry<'_>,
    registry: &dyn RestoreRegistry,
) -> Result<RestoredVault, AppError> {
    restore_vault(request, codecs, registry, &SystemClock::default())
}

pub(super) fn restore_vault(
    request: &RestoreVaultRequest<'_>,
    codecs: &RestoreCodecRegistry<'_>,
    registry: &dyn RestoreRegistry,
    clock: &dyn Clock,
) -> Result<RestoredVault, AppError> {
    let source_directory = with_file_retry(clock, || request.package_directory.canonicalize())?;
    // Chỉ đọc kê khai trước: lượt gửi lại phải nhận ra kết quả cũ, và đích sai phải bị từ chối trước khi
    // đọc cả gói (P-G43, ca 4, 4b).
    let (manifest, manifest_sha256) = peek_manifest(&source_directory, codecs, clock)?;
    let damaged =
        registry.damaged_folder(request.job_id, request.vault_folder, manifest.vault_id)?;
    let replaces_damaged = damaged.is_some();
    let identity = RestoreIdentity {
        job_id: request.job_id,
        manifest_sha256,
        vault_folder: match damaged {
            Some(folder) => folder,
            None => resolved_destination(request.vault_folder, clock)?,
        },
        source_vault_id: manifest.vault_id,
        backup_utc_ms: published_with(&source_directory, StagingIo(Some(clock)))?
            .unwrap_or(manifest.created_utc_ms),
        replaces_damaged,
    };
    let registered = match registry.lookup(&identity)? {
        Some(RestoreRegistration::Registered(vault_id)) => Some(vault_id),
        Some(RestoreRegistration::Reserved(_)) | None => {
            // Thư mục của kho hỏng còn giữ các bản sao lưu, hoặc đang mất cùng ổ: để nguyên cả hai.
            if !replaces_damaged {
                check_new_folder(&identity.vault_folder, clock)?;
            }
            None
        }
    };
    let source = open_package_for_restore(&source_directory, codecs, clock)?;
    if source.manifest_sha256 != identity.manifest_sha256 {
        return Err(AppError::new("conflict.state").with_detail("Package changed while restoring"));
    }
    for record in &source.package.records {
        if record["codec_version"]
            .as_u64()
            .is_some_and(|version| version > 1)
        {
            return Err(
                AppError::new("vault.format_newer").with_detail("Workspace record codec version")
            );
        }
    }

    if let Some(vault_id) = registered {
        return Ok(RestoredVault {
            vault_id,
            diagnostic: source.revision_order.diagnostic(),
            unsupported_codecs: source.package.unsupported_codecs,
        });
    }
    let root = resolved_destination(request.staging_root, clock)?;
    if [&source_directory, &identity.vault_folder]
        .into_iter()
        .any(|path| path.starts_with(&root) || root.starts_with(path))
    {
        return Err(AppError::new("input.invalid")
            .with_detail("Restore source or vault folder overlaps staging"));
    }
    let _lock = lock_destination(&root, &identity.vault_folder, clock)?;
    let mut folder = if replaces_damaged {
        NewFolder::existing(&identity.vault_folder)
    } else {
        NewFolder::create(&identity.vault_folder, clock)?
    };
    let directory = root.join(identity.job_id.to_string());
    let vault_id = match registry.reserve(&identity)? {
        RestoreRegistration::Reserved(id) => id,
        RestoreRegistration::Registered(vault_id) => {
            return Ok(RestoredVault {
                vault_id,
                diagnostic: source.revision_order.diagnostic(),
                unsupported_codecs: source.package.unsupported_codecs,
            });
        }
    };
    let mut stage = Stage::create(directory, clock)?;
    let vault = Vault::open(&stage.directory)?;
    restore_assets(
        &source_directory,
        &stage.directory,
        &source.package.manifest,
        clock,
    )?;
    let loaded = payload::populate(&vault, &source, codecs, vault_id, &identity.vault_folder);
    #[cfg(test)]
    let loaded = loaded.inspect_err(|error| {
        if crate::common::breakpoint::is_breakpoint(error, "rebuild.after_first_blob") {
            stage.keep = true;
        }
    });
    loaded?;
    drop(vault);

    let vault = Vault::open(&stage.directory)?;
    payload::verify(&vault, &source, codecs, vault_id, &identity.vault_folder)?;
    verify_restored_assets(&stage.directory, &source.package.manifest, clock)?;
    drop(vault);
    let journal = restore_journal(
        &source_directory,
        identity.manifest_sha256,
        &stage.directory,
        vault_id,
        clock,
    )?;
    breakpoint!("rebuild.after_validate", {
        stage.keep = true;
    });
    stage.keep = true;
    // Sổ có thể đã chốt kho rồi mới báo lỗi, nên từ đây không dọn thư mục kho nữa.
    folder.keep = true;
    registry.publish(VerifiedWorkspace {
        identity: &identity,
        vault_id,
        directory: &stage.directory,
        journal,
    })?;
    breakpoint!("rebuild.after_register");

    Ok(RestoredVault {
        vault_id,
        diagnostic: source.revision_order.diagnostic(),
        unsupported_codecs: source.package.unsupported_codecs,
    })
}

fn lock_destination(root: &Path, destination: &Path, clock: &dyn Clock) -> Result<File, AppError> {
    let key = Sha256::digest(destination.as_os_str().as_encoded_bytes());
    with_file_retry(clock, || fs::create_dir_all(root))?;
    let path = root.join(format!("{key:x}.lock"));
    let file = with_file_retry(clock, || {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
    })?;
    fs2::FileExt::try_lock_exclusive(&file).map_err(|error| {
        if error.raw_os_error() == fs2::lock_contended_error().raw_os_error() {
            AppError::new("vault.locked")
        } else {
            AppError::from(error)
        }
    })?;
    Ok(file)
}

/// Đích của kho mới: chỗ nhận được kho, và còn trống nếu đã có. Chưa có thì sẽ được tạo.
fn check_new_folder(folder: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    check_location(folder)?;
    let used = with_file_retry(clock, || match fs::read_dir(folder) {
        Ok(mut entries) => Ok(entries.next().transpose()?.is_some()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    });
    match used {
        Ok(false) => Ok(()),
        Ok(true) => {
            let mut error =
                AppError::new("conflict.state").with_detail("Vault folder is not empty");
            error.fields = Some(vec![FieldError {
                field: "vault_folder".into(),
                reason_key: "folder_not_empty".into(),
            }]);
            Err(error)
        }
        Err(_) if folder.is_file() => {
            Err(AppError::new("input.invalid").with_detail("Vault folder is not a directory"))
        }
        Err(error) => Err(error),
    }
}

/// Thư mục kho do lượt này tạo; lượt hỏng thì bỏ đi nếu còn trống, để không để lại thư mục lạ.
struct NewFolder<'a> {
    path: &'a Path,
    created: bool,
    keep: bool,
}

impl<'a> NewFolder<'a> {
    /// Thư mục của kho đang có: không tạo, không dọn.
    fn existing(path: &'a Path) -> Self {
        Self {
            path,
            created: false,
            keep: true,
        }
    }

    fn create(path: &'a Path, clock: &dyn Clock) -> Result<Self, AppError> {
        let created = with_file_retry(clock, || match fs::create_dir(path) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
            Err(error) => Err(error),
        })?;
        let folder = Self {
            path,
            created,
            keep: false,
        };
        // Hệ tệp có thể đổi tên lúc tạo; sổ và bản làm việc phải ghi đúng tên thật.
        if with_file_retry(clock, || path.canonicalize())? != path {
            return Err(AppError::new("input.invalid").with_detail("Vault folder name is altered"));
        }
        Ok(folder)
    }
}

impl Drop for NewFolder<'_> {
    fn drop(&mut self) {
        if self.created && !self.keep {
            let _ = fs::remove_dir(self.path);
        }
    }
}

struct Stage {
    directory: PathBuf,
    keep: bool,
}

impl Stage {
    fn create(directory: PathBuf, clock: &dyn Clock) -> Result<Self, AppError> {
        // reserve đã hòa giải ý định có thể công bố. Thư mục mang ID việc
        // còn ở đây thuộc lần dựng dở trước và chỉ lượt giữ khóa mới được dọn.
        with_file_retry(clock, || match fs::remove_dir_all(&directory) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        })?;
        with_file_retry(clock, || fs::create_dir(&directory))?;
        Ok(Self {
            directory,
            keep: false,
        })
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }
}
