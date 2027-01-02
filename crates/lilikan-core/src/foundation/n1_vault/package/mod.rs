//! Chụp Workspace vào vùng tạm và đọc bộ tệp thư mục v2 (17 §7).

use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    common::{clock::Clock, error::AppError},
    foundation::n4_versions::read_content,
};

use super::storage::{DbFile, Vault};

mod archive_output;
mod batches;
mod codecs;
mod content;
mod held;
mod holds;
mod manifest;
pub(super) mod objects;
mod reader;
mod revision_order;
pub use revision_order::PackageDiagnostic;
mod snapshot;
mod staging_io;

pub use codecs::{
    CodecRegistry, ExternalObject, IncomingSupport, ModuleRecords, PackageCodec, PackageSelection,
    RestoreCodec, RestoreCodecRegistry,
};
pub(super) use held::HeldSnapshot;
pub use holds::{with_content_cleanup, with_unheld_asset};
pub(super) use manifest::format_version;
pub use manifest::{
    ExternalEndpoint, HistoryPolicy, PackageFile, PackageFileKind, PackageManifest, PackageScope,
};
pub(super) use reader::identity;
pub(super) use reader::{
    EntrySource, RestorePackage, check_reader_version, open_package_entries,
    open_package_for_restore, open_package_with_digest, peek_manifest, verify_backup_package,
    verify_merged_package,
};
pub use reader::{VerifiedPackage, open_package};
pub(super) use staging_io::StagingIo;
pub(super) const BACKUP_PACKAGE: &str = "package";

use batches::{canonical_json, measure_batches, write_batches};
use holds::CaptureHold;
use manifest::{Limits, asset_path, limits};
use snapshot::Snapshot;

/// Yêu cầu chụp thuộc một lần chạy. Thư mục đích cục bộ đã được bên gọi chọn.
pub struct CaptureRequest<'a> {
    pub destination: &'a Path,
    pub job_id: Uuid,
    pub scope: PackageScope,
    pub history: HistoryPolicy,
    pub policy_version: u32,
    pub config_version: u32,
}

/// Gói thư mục đã kiểm trong vùng tạm. Bên gọi giữ quyền quyết định công bố.
pub struct CapturedPackage {
    pub directory: PathBuf,
    pub manifest: PackageManifest,
}

// Dữ liệu của biên dùng để xác nhận I/O và thứ tự trong bộ thử.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug)]
pub(crate) enum Phase<'a> {
    BeforeSnapshot,
    AfterScope(Uuid),
    AfterBatch(&'a Path),
    /// Một lô vừa đo xong, chưa ghi gì ra đích. Phần đo dài gần bằng phần chép nên cũng phải dừng được.
    AfterMeasuredBatch,
    BeforeAsset(&'a Path),
    AssetChunk(&'a str),
    AfterAsset,
    FailedAssetWrite(&'a Path),
}

pub(super) type Observer<'a> = dyn FnMut(Phase<'_>) -> Result<(), AppError> + 'a;
pub(super) enum BackupPreparation<'a, 'connection> {
    Snapshot(&'a rusqlite::Transaction<'connection>),
    Encoded { bytes: u64, manifest_hash: &'a str },
}

type Prepare<'a> = dyn FnMut(BackupPreparation<'_, '_>) -> Result<(), AppError> + 'a;

/// Chụp tất cả phạm vi đã chọn tại một mốc, chép blob và ảnh rồi kiểm lại gói.
/// Hủy tại biên lô trả `op.cancelled`. Thiếu byte ảnh trả `io.unreadable` kèm hash.
/// Lượt giữ blob và ảnh được trả trước khi đọc kiểm vùng tạm, kể cả khi lỗi hoặc hủy.
/// Đọc mốc bền của Workspace trong cùng giao dịch lấy ảnh chụp.
pub fn capture_package(
    vault: &Vault,
    request: &CaptureRequest<'_>,
    codecs: &CodecRegistry<'_>,
    mut is_cancelled: impl FnMut() -> bool,
) -> Result<CapturedPackage, AppError> {
    capture(vault, request, codecs, &mut |phase| {
        if matches!(
            phase,
            Phase::BeforeSnapshot
                | Phase::AfterBatch(_)
                | Phase::BeforeAsset(_)
                | Phase::AfterAsset
        ) && is_cancelled()
        {
            return Err(AppError::new("op.cancelled"));
        }
        Ok(())
    })
}

fn capture(
    vault: &Vault,
    request: &CaptureRequest<'_>,
    codecs: &CodecRegistry<'_>,
    observe: &mut Observer<'_>,
) -> Result<CapturedPackage, AppError> {
    capture_inner(vault, request, codecs, observe, StagingIo(None), None)
}

// Sao lưu kiểm dung lượng và lấy dấu phụ thuộc trong chính giao dịch chụp.
pub(super) fn capture_for_backup(
    vault: &Vault,
    request: &CaptureRequest<'_>,
    codecs: &CodecRegistry<'_>,
    clock: &dyn Clock,
    prepare: &mut Prepare<'_>,
    observe: &mut Observer<'_>,
) -> Result<CapturedPackage, AppError> {
    capture_inner(
        vault,
        request,
        codecs,
        observe,
        StagingIo(Some(clock)),
        Some(prepare),
    )
}

fn capture_inner(
    vault: &Vault,
    request: &CaptureRequest<'_>,
    codecs: &CodecRegistry<'_>,
    observe: &mut Observer<'_>,
    io: StagingIo<'_>,
    mut prepare: Option<&mut Prepare<'_>>,
) -> Result<CapturedPackage, AppError> {
    let limits = limits()?;
    let created_utc_ms = vault.utc_now_ms()?;
    let initial_stage = if prepare.is_none() {
        Some(Stage::open(request, io)?)
    } else {
        None
    };
    let hold = CaptureHold::begin(vault);
    observe(Phase::BeforeSnapshot)?;
    let (mut snapshot, mut files) = vault.read_transaction(DbFile::Workspace, |tx| {
        let mut snapshot = snapshot::collect(tx, request.scope, request.history, codecs, observe)?;
        hold.protect(
            snapshot.assets.keys().cloned(),
            snapshot.content_keys.iter().cloned(),
        );
        if let Some(prepare) = prepare.as_deref_mut() {
            snapshot.require_vault_id(tx)?;
            prepare(BackupPreparation::Snapshot(tx))?;
        }
        let files = if let Some(stage) = &initial_stage {
            write_record_groups(&mut snapshot, stage, limits, io, observe)?
        } else {
            Vec::new()
        };
        Ok((snapshot, files))
    })?;

    let mut manifest = describe(&mut snapshot, request, limits, created_utc_ms);

    // Đo bằng cùng bộ cắt lô và mã hóa. Các khóa bất biến vẫn có lượt giữ
    // trong cả lượt đo lẫn lượt chép, nên có thể đọc theo khóa mà không giữ WAL.
    let encoded = if let Some(prepare) = prepare {
        manifest.files = measure_files(vault, &snapshot, limits, observe)?;
        let bytes = encode_manifest(&manifest)?;
        let size = manifest
            .files
            .iter()
            .map(|file| file.bytes)
            .fold(bytes.len() as u64, u64::saturating_add);
        let manifest_hash = format!("{:x}", Sha256::digest(&bytes));
        prepare(BackupPreparation::Encoded {
            bytes: size,
            manifest_hash: &manifest_hash,
        })?;
        Some(bytes)
    } else {
        None
    };
    let mut stage = match initial_stage {
        Some(stage) => stage,
        None => Stage::open(request, io)?,
    };
    files.extend(write_record_groups(
        &mut snapshot,
        &stage,
        limits,
        io,
        observe,
    )?);

    files.extend(write_batches(
        &stage.path,
        "content",
        None,
        PackageFileKind::Content,
        snapshot
            .content_keys
            .iter()
            .map(|key| content_record(vault, key)),
        limits,
        (io, observe),
    )?);
    for (hash, size) in snapshot.assets {
        files.push(copy_asset(vault, &stage.path, &hash, size, io, observe)?);
    }
    drop(hold);

    files.sort_unstable_by(|left, right| left.path.cmp(&right.path));
    let bytes = if let Some(encoded) = encoded {
        if manifest.files != files {
            return Err(AppError::new("db.integrity")
                .with_detail("Encoded backup differs from its measured layout"));
        }
        encoded
    } else {
        manifest.files = files;
        encode_manifest(&manifest)?
    };
    let mut file = io.create("package.open_manifest", &stage.path.join("manifest.json"))?;
    io.write("package.write_manifest", &mut file, &bytes)?;
    io.sync("package.sync_manifest", &file)?;
    drop(file);
    open_package(&stage.path, codecs)?;
    stage.complete = true;
    Ok(CapturedPackage {
        directory: stage.path.clone(),
        manifest,
    })
}

fn describe(
    snapshot: &mut Snapshot,
    request: &CaptureRequest<'_>,
    limits: Limits,
    created_utc_ms: i64,
) -> PackageManifest {
    PackageManifest {
        format_version: limits.version,
        min_reader_format_version: limits.version,
        package_id: Uuid::new_v4(),
        vault_id: snapshot.vault_id,
        kind: request.scope.kind().to_owned(),
        scope: request.scope,
        created_utc_ms,
        snapshot_commit_seq: snapshot.seq,
        policy_version: request.policy_version,
        config_version: request.config_version,
        history_level: request.history.level().to_owned(),
        external_endpoints: std::mem::take(&mut snapshot.endpoints)
            .into_iter()
            .collect(),
        module_codecs: std::mem::take(&mut snapshot.codecs),
        files: Vec::new(),
    }
}

fn write_record_groups(
    snapshot: &mut Snapshot,
    stage: &Stage,
    limits: Limits,
    io: StagingIo<'_>,
    observe: &mut Observer<'_>,
) -> Result<Vec<PackageFile>, AppError> {
    let mut files = Vec::new();
    for (directory, values) in std::mem::take(&mut snapshot.groups) {
        let codec = directory.strip_prefix("records/modules/");
        files.extend(write_batches(
            &stage.path,
            &directory,
            codec,
            PackageFileKind::Records,
            values.into_iter().map(Ok),
            limits,
            (io, observe),
        )?);
    }
    Ok(files)
}

fn content_record(vault: &Vault, key: &str) -> Result<serde_json::Value, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        content::record(key, read_content(conn, key)?)
    })
}

fn encode_manifest(manifest: &PackageManifest) -> Result<Vec<u8>, AppError> {
    let value = serde_json::to_value(manifest)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    canonical_json(value)
}

fn measure_files(
    vault: &Vault,
    snapshot: &Snapshot,
    limits: Limits,
    observe: &mut Observer<'_>,
) -> Result<Vec<PackageFile>, AppError> {
    let mut files = Vec::new();
    for (directory, values) in &snapshot.groups {
        files.extend(measure_batches(
            directory,
            directory.strip_prefix("records/modules/"),
            PackageFileKind::Records,
            values.iter().cloned().map(Ok),
            limits,
            observe,
        )?);
    }
    files.extend(measure_batches(
        "content",
        None,
        PackageFileKind::Content,
        snapshot
            .content_keys
            .iter()
            .map(|key| content_record(vault, key)),
        limits,
        observe,
    )?);
    for (hash, size) in &snapshot.assets {
        files.push(asset_description(hash, *size)?);
    }
    files.sort_unstable_by(|left, right| left.path.cmp(&right.path));
    Ok(files)
}

fn copy_asset(
    vault: &Vault,
    stage: &Path,
    hash: &str,
    expected_bytes: u64,
    io: StagingIo<'_>,
    observe: &mut Observer<'_>,
) -> Result<PackageFile, AppError> {
    let asset = asset_description(hash, expected_bytes)?;
    let source = open_asset(vault, &asset)?;
    let target = stage.join(&asset.path);
    if let Some(parent) = target.parent() {
        io.run(|| fs::create_dir_all(parent))?;
    }
    observe(Phase::BeforeAsset(&target))?;
    let mut output = io.create("package.open_asset", &target)?;
    stream_asset(source, &asset, &mut |chunk| {
        if let Err(error) = io.write("package.write_asset", &mut output, chunk) {
            observe(Phase::FailedAssetWrite(&target))?;
            return Err(error);
        }
        observe(Phase::AssetChunk(hash))
    })?;
    io.sync("package.sync_asset", &output)?;
    drop(output);
    observe(Phase::AfterAsset)?;
    Ok(asset)
}

fn open_asset(vault: &Vault, asset: &PackageFile) -> Result<File, AppError> {
    File::open(vault.directory().join(&asset.path))
        .map_err(|error| unreadable_asset(&asset.sha256, error))
}

/// Chuyển byte ảnh theo khúc rồi đối chiếu cỡ và băm. Thiếu hay khác byte trả `io.unreadable`.
fn stream_asset(
    source: File,
    asset: &PackageFile,
    write: &mut dyn FnMut(&[u8]) -> Result<(), AppError>,
) -> Result<(), AppError> {
    let hash = asset.sha256.as_str();
    let mut source = source.take(asset.bytes.saturating_add(1));
    let mut digest = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    let mut bytes = 0;
    loop {
        let size = source
            .read(&mut buffer)
            .map_err(|error| unreadable_asset(hash, error))?;
        if size == 0 {
            break;
        }
        write(&buffer[..size])?;
        digest.update(&buffer[..size]);
        bytes += size as u64;
    }
    if bytes != asset.bytes || format!("{:x}", digest.finalize()) != hash {
        return Err(unreadable_asset(hash, "Size or SHA-256 mismatch"));
    }
    Ok(())
}

fn asset_description(hash: &str, size: u64) -> Result<PackageFile, AppError> {
    let path = asset_path(hash).ok_or_else(|| unreadable_asset(hash, "Invalid hash"))?;
    Ok(PackageFile {
        path,
        kind: PackageFileKind::Asset,
        bytes: size,
        sha256: hash.to_owned(),
        codec: None,
    })
}

fn unreadable_asset(hash: &str, error: impl std::fmt::Display) -> AppError {
    AppError::new("io.unreadable").with_detail(format!("Asset {hash}: {error}"))
}

struct Stage {
    path: PathBuf,
    cleanup: PathBuf,
    complete: bool,
}

impl Stage {
    fn open(request: &CaptureRequest<'_>, io: StagingIo<'_>) -> Result<Self, AppError> {
        let cleanup = request.destination.join(format!(".tmp-{}", request.job_id));
        // Lượt không tạo được thư mục này không có quyền dọn thư mục của lượt khác.
        io.run(|| fs::create_dir(&cleanup))?;
        let stage = Self {
            path: if io.0.is_some() {
                cleanup.join(BACKUP_PACKAGE)
            } else {
                cleanup.clone()
            },
            cleanup,
            complete: false,
        };
        if io.0.is_some() {
            io.run(|| fs::create_dir(&stage.path))?;
        }
        Ok(stage)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !self.complete {
            let _ = fs::remove_dir_all(&self.cleanup);
        }
    }
}

#[cfg(test)]
mod tests;
