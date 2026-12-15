//! Chụp riêng byte đã kiểm để bước ghi dùng đúng một gói nguồn.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
};

use uuid::Uuid;

use super::{
    super::{
        package::{
            CodecRegistry, PackageManifest, RestoreCodecRegistry, RestorePackage,
            open_package_for_restore,
        },
        storage::Vault,
    },
    directory::check_directory,
    limits::Limits,
};
use crate::common::{clock::SystemClock, error::AppError};

const MANIFEST: &str = "manifest.json";

/// Vùng tạm được xác thực theo kê khai. Các codec đã đăng ký xác thực bản ghi của mình.
pub struct StagedImport {
    directory: PathBuf,
    pub(super) source: RestorePackage,
    pub(super) job_id: Uuid,
}

impl StagedImport {
    /// Vùng tạm riêng của lượt nhập, chứa cả các tệp của codec chưa hỗ trợ.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Kê khai của đúng bản đã xác thực trong vùng tạm.
    pub fn manifest(&self) -> &PackageManifest {
        &self.source.package.manifest
    }

    /// Dấu nhận diện tính trên byte kê khai, để gắn quyết định với đúng gói.
    pub fn manifest_sha256(&self) -> [u8; 32] {
        self.source.manifest_sha256
    }

    /// Danh sách codec chưa hỗ trợ, để bên gọi yêu cầu chọn phạm vi trước khi ghi.
    pub fn unsupported_codecs(&self) -> &[String] {
        &self.source.package.unsupported_codecs
    }
}

/// Sao chụp gói v2 vào vùng tạm của lượt nhập và xác thực lại ảnh chụp.
/// Từ chối gói lỗi theo bước kiểm của P-A18. Kho chỉ đọc trả `vault.read_only`.
/// Nếu vùng tạm của cùng lượt đã tồn tại thì trả `conflict.state`.
pub fn stage_import_package(
    vault: &Vault,
    path: &Path,
    job_id: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
) -> Result<StagedImport, AppError> {
    if vault.is_read_only() {
        return Err(AppError::new("vault.read_only"));
    }
    let path = path.canonicalize().map_err(|error| {
        AppError::new("io.unreadable").with_detail(format!("{}: {error}", path.display()))
    })?;
    let limits = Limits::from_catalog()?;
    let original = check_directory(&path, &CodecRegistry::default(), limits)?.manifest;
    let directory = vault.directory().join(format!(".tmp-{job_id}"));
    fs::create_dir(&directory).map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            AppError::new("conflict.state").with_detail("Import staging directory already exists")
        } else {
            error.into()
        }
    })?;

    let mut total = 0_u64;
    for entry in &original.files {
        let bytes = copy(&path, &directory, &entry.path, entry.bytes)?;
        if bytes != entry.bytes {
            return Err(AppError::new("io.unreadable").with_detail(entry.path.clone()));
        }
        total = total.saturating_add(bytes);
    }
    let remaining = limits.bytes.saturating_sub(total);
    let bytes = copy(&path, &directory, MANIFEST, remaining)?;
    limits.check(
        total.saturating_add(bytes),
        original.files.len() as u64 + 1,
        MANIFEST,
    )?;
    let source = open_package_for_restore(&directory, codecs, &SystemClock::default())?;
    if source.package.manifest != original {
        return Err(AppError::new("conflict.state").with_detail("Package changed while staging"));
    }
    Ok(StagedImport {
        directory,
        source,
        job_id,
    })
}

fn copy(source: &Path, destination: &Path, relative: &str, limit: u64) -> Result<u64, AppError> {
    let mut input = File::open(source.join(relative))?.take(limit.saturating_add(1));
    let output = destination.join(relative);
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    let copied = io::copy(&mut input, &mut output)?;
    output.sync_all()?;
    Ok(copied)
}
