//! Chụp riêng byte đã kiểm để bước ghi dùng đúng một gói nguồn.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use uuid::Uuid;

use super::{
    super::{
        file_errors::{with_file_retry, write_chunk_at},
        jobs::JobPhase,
        package::{
            CodecRegistry, PackageManifest, RestoreCodecRegistry, RestorePackage,
            open_package_for_restore,
        },
        storage::Vault,
    },
    directory::check_directory,
    limits::Limits,
    resume::{exists, job_status, proof_path, require_owned_directory},
};
use crate::common::{
    clock::{Clock, SystemClock},
    error::AppError,
};

mod zip;

use super::directory::MANIFEST;

/// Vùng tạm được xác thực theo kê khai. Các codec đã đăng ký xác thực bản ghi của mình.
pub struct StagedImport {
    directory: PathBuf,
    source: ImportSource,
    pub(super) job_id: Uuid,
    pub(super) fresh: bool,
}

enum ImportSource {
    Staged {
        package: RestorePackage,
        path: PathBuf,
    },
    Completed {
        manifest: PackageManifest,
        manifest_sha256: [u8; 32],
        unsupported_codecs: Vec<String>,
    },
}

impl StagedImport {
    /// Vùng tạm riêng của lượt nhập, chứa cả các tệp của codec chưa hỗ trợ.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Kê khai của đúng bản đã xác thực trong vùng tạm.
    pub fn manifest(&self) -> &PackageManifest {
        match &self.source {
            ImportSource::Staged { package, .. } => &package.package.manifest,
            ImportSource::Completed { manifest, .. } => manifest,
        }
    }

    /// Dấu nhận diện tính trên byte kê khai, để gắn quyết định với đúng gói.
    pub fn manifest_sha256(&self) -> [u8; 32] {
        match &self.source {
            ImportSource::Staged { package, .. } => package.manifest_sha256,
            ImportSource::Completed {
                manifest_sha256, ..
            } => *manifest_sha256,
        }
    }

    /// Danh sách codec chưa hỗ trợ, để bên gọi yêu cầu chọn phạm vi trước khi ghi.
    pub fn unsupported_codecs(&self) -> &[String] {
        match &self.source {
            ImportSource::Staged { package, .. } => &package.package.unsupported_codecs,
            ImportSource::Completed {
                unsupported_codecs, ..
            } => unsupported_codecs,
        }
    }

    pub(super) fn staged_source(&self) -> Result<(&RestorePackage, &Path), AppError> {
        match &self.source {
            ImportSource::Staged { package, path } => Ok((package, path)),
            ImportSource::Completed { .. } => {
                Err(AppError::new("conflict.state").with_detail("Completed import job is missing"))
            }
        }
    }
}

/// Sao chụp gói v2 vào vùng tạm của lượt nhập và xác thực lại ảnh chụp.
/// Từ chối gói lỗi theo bước kiểm của P-A18. Kho chỉ đọc trả `vault.read_only`.
/// Lượt đã có căn cứ dùng lại vùng tạm. Lượt đã xong đọc gói để đối chiếu
/// biên nhận mà không tạo lại vùng tạm. Sai dấu gói trả `conflict.state`.
pub fn stage_import_package(
    vault: &Vault,
    path: &Path,
    job_id: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
) -> Result<StagedImport, AppError> {
    stage_with_clock(vault, path, job_id, codecs, &SystemClock::default())
}

/// Dựng vùng tạm như `stage_import_package`; trả `op.cancelled` khi hủy lúc đọc ZIP.
pub fn stage_import_package_with_cancel(
    vault: &Vault,
    path: &Path,
    job_id: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
    cancel: &AtomicBool,
) -> Result<StagedImport, AppError> {
    stage(
        vault,
        path,
        job_id,
        codecs,
        &StageControl::new(&SystemClock::default(), cancel),
    )
}

pub(super) fn stage_with_clock(
    vault: &Vault,
    path: &Path,
    job_id: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
    clock: &dyn Clock,
) -> Result<StagedImport, AppError> {
    stage(
        vault,
        path,
        job_id,
        codecs,
        &StageControl::new(clock, &AtomicBool::new(false)),
    )
}

pub(super) struct StageControl<'a> {
    clock: &'a dyn Clock,
    cancel: &'a AtomicBool,
    #[cfg(test)]
    pub(super) after_zip_write: Option<ZipWriteObserver<'a>>,
}

impl<'a> StageControl<'a> {
    pub(super) fn new(clock: &'a dyn Clock, cancel: &'a AtomicBool) -> Self {
        Self {
            clock,
            cancel,
            #[cfg(test)]
            after_zip_write: None,
        }
    }
}

pub(super) fn stage(
    vault: &Vault,
    path: &Path,
    job_id: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
    control: &StageControl<'_>,
) -> Result<StagedImport, AppError> {
    let clock = control.clock;
    if vault.is_read_only() {
        return Err(AppError::new("vault.read_only"));
    }
    let path = staging_io(clock, || path.canonicalize())?;
    let directory = vault.directory().join(format!(".tmp-{job_id}"));
    if path.starts_with(&directory) {
        return Err(
            AppError::new("conflict.state").with_detail("The source is inside import staging")
        );
    }
    let _claim = vault.claim_job(job_id)?;
    let limits = Limits::from_catalog()?;
    if staging_io(clock, || fs::metadata(&path))?.is_file() {
        return zip::stage_zip(vault, &path, directory, job_id, codecs, limits, control);
    }
    let (original, _) = check_directory(&path, &CodecRegistry::default(), limits)?;
    let original = original.manifest;
    let job = job_status(vault, job_id)?;
    if job.is_some() || exists(&directory, clock)? {
        let source = open_package_for_restore(&path, codecs, clock)?;
        if job.is_some_and(|status| status.phase == JobPhase::Done) {
            return Ok(StagedImport {
                source: ImportSource::Staged {
                    package: source,
                    path,
                },
                directory,
                job_id,
                fresh: false,
            });
        }
        if !exists(&proof_path(&directory), clock)? {
            return Err(
                AppError::new("conflict.state").with_detail("Import staging proof is missing")
            );
        }
        require_owned_directory(&directory, clock)?;
        let staged = open_package_for_restore(&directory, codecs, clock)?;
        if staged.manifest_sha256 != source.manifest_sha256 {
            return Err(AppError::new("conflict.state").with_detail("Import package has changed"));
        }
        return Ok(StagedImport {
            source: ImportSource::Staged {
                package: staged,
                path: directory.clone(),
            },
            directory,
            job_id,
            fresh: false,
        });
    }
    let source = publish_attempt(vault, &directory, clock, |attempt| {
        copy_and_verify(&path, attempt, &original, limits, codecs, clock)
    })?;
    Ok(StagedImport {
        source: ImportSource::Staged {
            package: source,
            path: directory.clone(),
        },
        directory,
        job_id,
        fresh: true,
    })
}

#[cfg(test)]
type ZipWriteObserver<'a> = &'a dyn Fn(&Path, u64);

// Chỉ công bố đường dẫn của job khi bản chép đã qua xác thực.
fn publish_attempt<T>(
    vault: &Vault,
    directory: &Path,
    clock: &dyn Clock,
    prepare: impl FnOnce(&Path) -> Result<T, AppError>,
) -> Result<T, AppError> {
    let attempt = vault.directory().join(format!(".tmp-{}", Uuid::new_v4()));
    staging_io(clock, || fs::create_dir(&attempt))?;
    let result = prepare(&attempt).and_then(|prepared| {
        staging_io(clock, || fs::rename(&attempt, directory))?;
        Ok(prepared)
    });
    if result.is_err() {
        // Giữ lỗi gốc. Nếu tệp còn bị khóa, tên riêng của lượt chép
        // vẫn cho phép cùng job thử lại.
        let _ = staging_io(clock, || fs::remove_dir_all(&attempt));
    }
    result
}

fn copy_and_verify(
    path: &Path,
    directory: &Path,
    original: &PackageManifest,
    limits: Limits,
    codecs: &RestoreCodecRegistry<'_>,
    clock: &dyn Clock,
) -> Result<RestorePackage, AppError> {
    let mut total = 0_u64;
    for entry in &original.files {
        let bytes = copy(path, directory, &entry.path, entry.bytes, clock)?;
        if bytes != entry.bytes {
            return Err(AppError::new("io.unreadable").with_detail(entry.path.clone()));
        }
        total = total.saturating_add(bytes);
    }
    let remaining = limits.bytes.saturating_sub(total);
    let bytes = copy(path, directory, MANIFEST, remaining, clock)?;
    limits.check(
        total.saturating_add(bytes),
        original.files.len() as u64 + 1,
        MANIFEST,
    )?;
    let source = open_package_for_restore(directory, codecs, clock)?;
    if &source.package.manifest != original {
        return Err(AppError::new("conflict.state").with_detail("Package changed while staging"));
    }
    Ok(source)
}

fn copy(
    source: &Path,
    destination: &Path,
    relative: &str,
    limit: u64,
    clock: &dyn Clock,
) -> Result<u64, AppError> {
    let path = source.join(relative);
    let mut input = staging_io(clock, || File::open(&path))?.take(limit.saturating_add(1));
    copy_into(
        destination,
        relative,
        clock,
        |buffer| staging_io(clock, || input.read(buffer)),
        |_, _| Ok(()),
    )
}

fn copy_into(
    destination: &Path,
    relative: &str,
    clock: &dyn Clock,
    mut read: impl FnMut(&mut [u8]) -> Result<usize, AppError>,
    mut written: impl FnMut(&Path, u64) -> Result<(), AppError>,
) -> Result<u64, AppError> {
    let path = destination.join(relative);
    if let Some(parent) = path.parent() {
        staging_io(clock, || fs::create_dir_all(parent))?;
    }
    let mut output = staging_io(clock, || {
        OpenOptions::new().write(true).create_new(true).open(&path)
    })?;
    let mut copied = 0;
    let mut buffer = [0; 8192];
    loop {
        let count = read(&mut buffer)?;
        if count == 0 {
            break;
        }
        write_chunk_at(
            clock,
            &mut output,
            copied,
            &buffer[..count],
            "import.stage_copy",
        )
        .map_err(staging_error)?;
        copied += count as u64;
        written(&path, copied)?;
    }
    staging_io(clock, || output.sync_all())?;
    Ok(copied)
}

pub(super) fn staging_io<T>(
    clock: &dyn Clock,
    operation: impl FnMut() -> io::Result<T>,
) -> Result<T, AppError> {
    with_file_retry(clock, operation).map_err(staging_error)
}

fn staging_error(error: AppError) -> AppError {
    if error.code == "io.disk_full" {
        AppError::new("db.disk_full")
    } else {
        error
    }
}
