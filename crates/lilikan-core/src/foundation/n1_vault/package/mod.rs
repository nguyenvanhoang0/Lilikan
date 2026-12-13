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

mod batches;
mod codecs;
mod content;
mod holds;
mod manifest;
mod reader;
mod snapshot;
mod staging_io;

pub use codecs::{CodecRegistry, ModuleRecords, PackageCodec, PackageSelection};
pub use holds::{with_content_cleanup, with_unheld_asset};
pub use manifest::{
    ExternalEndpoint, HistoryPolicy, PackageFile, PackageFileKind, PackageManifest, PackageScope,
};
pub use reader::{VerifiedPackage, open_package};
pub(super) use staging_io::StagingIo;
pub(super) const BACKUP_PACKAGE: &str = "package";

use batches::{canonical_json, write_batches};
use holds::CaptureHold;
use manifest::{asset_path, limits};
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
    BeforeAsset(&'a Path),
    AssetChunk(&'a str),
    AfterAsset,
    FailedAssetWrite(&'a Path),
}

pub(super) type Observer<'a> = dyn FnMut(Phase<'_>) -> Result<(), AppError> + 'a;
type Prepare<'a> = dyn FnMut(&rusqlite::Transaction<'_>, u64) -> Result<(), AppError> + 'a;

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
    prepare: Option<&mut Prepare<'_>>,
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
    let (mut stage, snapshot, mut files) = vault.read_transaction(DbFile::Workspace, |tx| {
        let mut snapshot = snapshot::collect(tx, request.scope, request.history, codecs, observe)?;
        if let Some(prepare) = prepare {
            if snapshot.vault_id.is_none() {
                let source: [u8; 16] = tx.query_row(
                    "SELECT vault_id FROM vault_info WHERE singleton=1",
                    [],
                    |row| row.get(0),
                )?;
                snapshot.vault_id = Some(Uuid::from_bytes(source));
            }
            prepare(tx, required_payload_bytes(tx, &snapshot)?)?;
        }
        let stage = match initial_stage {
            Some(stage) => stage,
            None => Stage::open(request, io)?,
        };
        hold.protect(
            snapshot.assets.keys().cloned(),
            snapshot.content_keys.iter().cloned(),
        );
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
        Ok((stage, snapshot, files))
    })?;
    let Snapshot {
        seq,
        vault_id,
        codecs: module_codecs,
        endpoints,
        content_keys,
        assets,
        ..
    } = snapshot;

    // Đọc theo đúng khóa đã chụp; không giữ giao dịch nguồn khi ghi blob và ảnh.
    files.extend(write_batches(
        &stage.path,
        "content",
        None,
        PackageFileKind::Content,
        content_keys.into_iter().map(|key| {
            vault.read(DbFile::Workspace, |conn| {
                let tree = read_content(conn, &key)?;
                content::record(&key, tree)
            })
        }),
        limits,
        (io, observe),
    )?);
    for (hash, size) in assets {
        files.push(copy_asset(vault, &stage.path, &hash, size, io, observe)?);
    }
    drop(hold);

    files.sort_unstable_by(|left, right| left.path.cmp(&right.path));
    let manifest = PackageManifest {
        format_version: limits.version,
        min_reader_format_version: limits.version,
        package_id: Uuid::new_v4(),
        vault_id,
        kind: request.scope.kind().to_owned(),
        scope: request.scope,
        created_utc_ms,
        snapshot_commit_seq: seq,
        policy_version: request.policy_version,
        config_version: request.config_version,
        history_level: request.history.level().to_owned(),
        external_endpoints: endpoints.into_iter().collect(),
        module_codecs,
        files,
    };
    let mut file = io.create("package.open_manifest", &stage.path.join("manifest.json"))?;
    let value = serde_json::to_value(&manifest)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    io.write("package.write_manifest", &mut file, &canonical_json(value)?)?;
    io.sync("package.sync_manifest", &file)?;
    drop(file);
    open_package(&stage.path, codecs)?;
    stage.complete = true;
    Ok(CapturedPackage {
        directory: stage.path.clone(),
        manifest,
    })
}

fn copy_asset(
    vault: &Vault,
    stage: &Path,
    hash: &str,
    expected_bytes: u64,
    io: StagingIo<'_>,
    observe: &mut Observer<'_>,
) -> Result<PackageFile, AppError> {
    let relative = asset_path(hash).ok_or_else(|| unreadable_asset(hash, "Invalid hash"))?;
    let source = File::open(vault.directory().join(&relative))
        .map_err(|error| unreadable_asset(hash, error))?;
    let target = stage.join(&relative);
    if let Some(parent) = target.parent() {
        io.run(|| fs::create_dir_all(parent))?;
    }
    observe(Phase::BeforeAsset(&target))?;
    let mut output = io.create("package.open_asset", &target)?;
    let mut source = source.take(expected_bytes.saturating_add(1));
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
        if let Err(error) = io.write("package.write_asset", &mut output, &buffer[..size]) {
            observe(Phase::FailedAssetWrite(&target))?;
            return Err(error);
        }
        digest.update(&buffer[..size]);
        bytes += size as u64;
        observe(Phase::AssetChunk(hash))?;
    }
    if bytes != expected_bytes || format!("{:x}", digest.finalize()) != hash {
        return Err(unreadable_asset(hash, "Size or SHA-256 mismatch"));
    }
    io.sync("package.sync_asset", &output)?;
    drop(output);
    observe(Phase::AfterAsset)?;
    Ok(PackageFile {
        path: relative,
        kind: PackageFileKind::Asset,
        bytes,
        sha256: hash.to_owned(),
        codec: None,
    })
}

fn required_payload_bytes(
    tx: &rusqlite::Transaction<'_>,
    snapshot: &Snapshot,
) -> Result<u64, AppError> {
    let mut bytes = snapshot
        .assets
        .values()
        .copied()
        .fold(0_u64, u64::saturating_add);
    let mut stmt =
        tx.prepare_cached("SELECT raw_bytes FROM content_blobs WHERE content_key = ?1")?;
    for key in &snapshot.content_keys {
        let raw: i64 = stmt.query_row([key], |row| row.get(0))?;
        let raw = u64::try_from(raw)
            .map_err(|err| AppError::new("db.integrity").with_detail(err.to_string()))?;
        bytes = bytes.saturating_add(raw);
    }
    for records in snapshot.groups.values() {
        for record in records {
            bytes = bytes
                .saturating_add(
                    serde_json::to_vec(record)
                        .map_err(|error| {
                            AppError::new("internal.bug").with_detail(error.to_string())
                        })?
                        .len() as u64,
                )
                .saturating_add(1);
        }
    }
    Ok(bytes)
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
