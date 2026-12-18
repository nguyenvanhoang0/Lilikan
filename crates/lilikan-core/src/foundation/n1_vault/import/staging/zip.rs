//! Dựng hoặc dùng lại vùng tạm ZIP mà không đọc nội dung ZIP ở lượt gửi lại.

use std::{
    fs::{self, OpenOptions},
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
};

use rusqlite::params;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    ImportSource, MANIFEST, StageControl, StagedImport, copy_into, publish_attempt, staging_io,
};
use crate::{
    common::{breakpoint::breakpoint, clock::Clock, error::AppError},
    foundation::n1_vault::{
        import::{
            ZipProbe,
            apply::conflict,
            archive::{ZipSource, check_cancel, io_error, open_zip},
            directory::validate_location,
            limits::Limits,
            resume::{exists, job_status, require_owned_directory},
        },
        jobs::JobPhase,
        package::{
            CodecRegistry, EntrySource, PackageManifest, RestoreCodecRegistry,
            open_package_for_restore,
        },
        storage::{DbFile, Vault},
    },
};

const SOURCE_PROOF: &str = "source.json";
const PACKAGE_DIRECTORY: &str = "package";

#[derive(Serialize, Deserialize, PartialEq)]
struct SourceProof {
    job_id: Uuid,
    manifest_sha256: [u8; 32],
}

pub(super) fn stage_zip(
    vault: &Vault,
    path: &Path,
    directory: PathBuf,
    job_id: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
    limits: Limits,
    control: &StageControl<'_>,
) -> Result<StagedImport, AppError> {
    let clock = control.clock;
    validate_location(path)?;
    let mut zip = open_zip(path, limits, &mut ZipProbe::default(), control.cancel)?;
    let manifest = zip.read_manifest(limits)?;
    let proof = SourceProof {
        job_id,
        manifest_sha256: Sha256::digest(zip.manifest_bytes()).into(),
    };
    let job = job_status(vault, job_id)?;
    let is_staged = exists(&directory, clock)?;
    if is_staged {
        require_source_proof(&directory, &proof, clock)?;
    }
    if let Some(done) = job.as_ref().filter(|status| status.phase == JobPhase::Done) {
        require_receipt_source(vault, &manifest, &proof)?;
        let unsupported_codecs = done
            .receipt
            .as_ref()
            .and_then(|report| report.get("unsupported_codecs"))
            .and_then(|codecs| serde_json::from_value(codecs.clone()).ok())
            .ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Invalid import codec receipt")
            })?;
        return Ok(StagedImport {
            directory,
            source: ImportSource::Completed {
                manifest,
                manifest_sha256: proof.manifest_sha256,
                unsupported_codecs,
            },
            job_id,
            fresh: false,
        });
    }
    let package_path = directory.join(PACKAGE_DIRECTORY);
    let package = if is_staged {
        require_owned_directory(&package_path, clock)?;
        let package = open_package_for_restore(&package_path, codecs, clock)?;
        if package.manifest_sha256 != proof.manifest_sha256 {
            return Err(conflict("Staged ZIP manifest has changed"));
        }
        package
    } else {
        if job.is_some() {
            return Err(conflict("Import staging proof is missing"));
        }
        zip.verify(&manifest, &CodecRegistry::default())?;
        breakpoint!("import.zip_before_staging");
        let package = publish_attempt(vault, &directory, clock, |attempt| {
            let content = attempt.join(PACKAGE_DIRECTORY);
            staging_io(clock, || fs::create_dir(&content))?;
            copy_zip(&mut zip, &manifest, &content, control)?;
            let package = open_package_for_restore(&content, codecs, clock)?;
            if package.manifest_sha256 != proof.manifest_sha256 {
                return Err(conflict("ZIP manifest changed while staging"));
            }
            write_source_proof(attempt, &proof, clock)?;
            check_cancel(control.cancel)?;
            Ok(package)
        })?;
        breakpoint!("import.after_zip_staging");
        package
    };
    // Có thể đã công bố nhưng chưa bind yêu cầu. Khi có job, bind vẫn đòi căn cứ P-A26.
    Ok(StagedImport {
        directory,
        source: ImportSource::Staged {
            package,
            path: package_path,
        },
        job_id,
        fresh: job.is_none(),
    })
}

fn copy_zip(
    zip: &mut ZipSource<'_>,
    manifest: &PackageManifest,
    destination: &Path,
    control: &StageControl<'_>,
) -> Result<(), AppError> {
    zip.start_copy();
    let files = manifest
        .files
        .iter()
        .map(|entry| (entry.path.as_str(), entry.bytes));
    for (relative, bytes) in files.chain(std::iter::once((
        MANIFEST,
        zip.manifest_bytes().len() as u64,
    ))) {
        let mut input = zip
            .open(relative)
            .map_err(|error| io_error(relative, error))?
            .take(bytes.saturating_add(1));
        let copied = copy_into(
            destination,
            relative,
            control.clock,
            |buffer| {
                input
                    .read(buffer)
                    .map_err(|error| io_error(relative, error))
            },
            |_path, _written| {
                breakpoint!("import.after_zip_chunk");
                #[cfg(test)]
                if let Some(after_write) = control.after_zip_write {
                    after_write(_path, _written);
                }
                check_cancel(control.cancel)
            },
        )?;
        if copied != bytes {
            return Err(conflict("ZIP entry size changed while staging"));
        }
    }
    Ok(())
}

fn write_source_proof(
    attempt: &Path,
    proof: &SourceProof,
    clock: &dyn Clock,
) -> Result<(), AppError> {
    let bytes = serde_json::to_vec(proof)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    let mut file = staging_io(clock, || {
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(attempt.join(SOURCE_PROOF))
    })?;
    staging_io(clock, || {
        file.rewind()?;
        file.write_all(&bytes)
    })?;
    staging_io(clock, || file.sync_all())
}

fn require_source_proof(
    directory: &Path,
    proof: &SourceProof,
    clock: &dyn Clock,
) -> Result<(), AppError> {
    require_owned_directory(directory, clock)?;
    let path = directory.join(SOURCE_PROOF);
    if !exists(&path, clock)? || !staging_io(clock, || fs::symlink_metadata(&path))?.is_file() {
        return Err(conflict("ZIP staging ownership proof is missing"));
    }
    let bytes = staging_io(clock, || fs::read(&path))?;
    let stored: SourceProof = serde_json::from_slice(&bytes)
        .map_err(|_| conflict("Invalid ZIP staging ownership proof"))?;
    breakpoint!("import.zip_compare_manifest");
    if stored != *proof {
        return Err(conflict("Import package has changed"));
    }
    Ok(())
}

fn require_receipt_source(
    vault: &Vault,
    manifest: &PackageManifest,
    proof: &SourceProof,
) -> Result<(), AppError> {
    breakpoint!("import.zip_compare_manifest");
    let matches: bool = vault.read_transaction(DbFile::Workspace, |tx| {
        Ok(tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM import_receipts
             WHERE job_id=?1 AND source_kind='package' AND source_name=?2 AND source_hash=lower(hex(?3)))",
            params![proof.job_id.as_bytes(), manifest.package_id.to_string(), proof.manifest_sha256.as_slice()],
            |row| row.get(0),
        )?)
    })?;
    if !matches {
        return Err(conflict("Import package has changed"));
    }
    Ok(())
}
