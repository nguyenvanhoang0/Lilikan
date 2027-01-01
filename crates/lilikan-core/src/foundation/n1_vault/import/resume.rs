//! Đối chiếu yêu cầu, biên nhận và vùng tạm của một lượt nhập.

use std::{
    fs::{self, OpenOptions},
    io::{self, Seek, Write},
    path::{Path, PathBuf},
};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::{Builder, Uuid};

use super::{
    StagedImport,
    apply::{ImportRequest, check_references, conflict},
    staging::staging_io,
};
use crate::{
    common::{clock::Clock, error::AppError},
    foundation::n1_vault::{
        jobs::{JobPhase, JobStatus},
        storage::{DbFile, Vault, workspace_commit_seq},
    },
};

pub(super) struct ImportProof {
    digest: [u8; 32],
    baseline: i64,
}

#[derive(Deserialize, Serialize)]
struct StagingProof {
    digest: [u8; 32],
    workspace_mark: i64,
}

impl ImportProof {
    pub(super) fn new(
        vault: &Vault,
        staged: &StagedImport,
        request: &ImportRequest,
    ) -> Result<Self, AppError> {
        let (vault_id, baseline) = vault.read_transaction(DbFile::Workspace, |tx| {
            let vault_id = tx
                .query_row(
                    "SELECT vault_id FROM vault_info WHERE singleton = 1",
                    [],
                    |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
                )
                .optional()?
                .ok_or_else(|| conflict("Import destination has no vault ID"))?;
            Ok((vault_id, workspace_commit_seq(tx)?))
        })?;
        let input = json!({
            "vault_id": vault_id,
            "job_id": staged.job_id,
            "package_id": staged.manifest().package_id,
            "manifest_sha256": staged.manifest_sha256(),
            "allow_partial": request.allow_partial,
            "decisions": request.decisions,
        });
        Ok(Self {
            digest: Sha256::digest(input.to_string()).into(),
            baseline,
        })
    }

    // ID biên nhận ràng buộc yêu cầu kể cả sau khi dọn bằng chứng tạm.
    pub(super) fn receipt_id(&self) -> Uuid {
        uuid_from_digest(self.digest)
    }

    // Các bản sao thuộc đúng lượt này. Lô sau có thể tham chiếu bản sao đã commit.
    pub(super) fn copy_id(&self, source_id: Uuid, namespace: Option<&str>) -> Uuid {
        let mut hash = Sha256::new();
        hash.update(self.digest);
        hash.update(source_id.as_bytes());
        if let Some(namespace) = namespace {
            hash.update(namespace.as_bytes());
        }
        uuid_from_digest(hash.finalize().into())
    }

    pub(super) fn bind(
        &self,
        staged: &StagedImport,
        has_job: bool,
        clock: &dyn Clock,
    ) -> Result<(), AppError> {
        let path = proof_path(staged.directory());
        if let Some(proof) = read_proof(&path, clock)? {
            return self.require_match(&proof);
        }
        if has_job || !staged.fresh {
            return Err(conflict("Import request proof is missing"));
        }
        require_owned_directory(staged.directory(), clock)?;
        let contents = serde_json::to_vec(&StagingProof {
            digest: self.digest,
            workspace_mark: self.baseline,
        })
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        let file = staging_io(clock, || {
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(None),
                result => result.map(Some),
            }
        })?;
        let Some(mut file) = file else {
            let proof = read_proof(&path, clock)?
                .ok_or_else(|| conflict("Import request changed concurrently"))?;
            return self.require_match(&proof);
        };
        staging_io(clock, || {
            file.rewind()?;
            file.write_all(&contents)
        })?;
        staging_io(clock, || file.sync_all())
    }

    fn require_match(&self, proof: &StagingProof) -> Result<(), AppError> {
        if proof.digest != self.digest {
            return Err(conflict("Import request differs from the staged request"));
        }
        Ok(())
    }

    /// Kiểm bằng chứng đã ghi rồi dọn vùng tạm. Trả phạm vi đích ghi ở biên nhận.
    pub(super) fn finish(
        &self,
        vault: &Vault,
        staged: &StagedImport,
        status: &JobStatus,
        clock: &dyn Clock,
    ) -> Result<Option<Uuid>, AppError> {
        let _claim = vault.claim_job(staged.job_id)?;
        let directory = staged.directory();
        let path = proof_path(directory);
        let proof = read_proof(&path, clock)?;
        if let Some(proof) = &proof {
            self.require_match(proof)?;
        }
        let target = vault.read_transaction(DbFile::Workspace, |tx| {
            let persisted: Option<(String, i64, Option<[u8; 16]>)> = tx
                .query_row(
                    "SELECT receipt.result, job.item_count, receipt.target_scope_id
                 FROM import_receipts AS receipt JOIN op_jobs AS job USING(job_id)
                 WHERE receipt.receipt_id=?1 AND receipt.job_id=?2
                   AND receipt.source_kind='package' AND job.job_kind='vault_import'
                   AND job.format_code='package' AND job.phase='done'
                   AND job.receipt=receipt.result",
                    params![self.receipt_id().as_bytes(), staged.job_id.as_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;
            let Some((result, count, target)) = persisted else {
                return Err(conflict("Matching completed import receipt is missing"));
            };
            let report: Value = serde_json::from_str(&result)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
            let (items, changed): (i64, bool) = tx.query_row(
                "SELECT count(*), coalesce(max(result IN ('copy', 'take_incoming')), 0)
                 FROM op_item_results WHERE job_id=?1",
                [staged.job_id.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            let mark = workspace_commit_seq(tx)?;
            if status.phase != JobPhase::Done
                || status.receipt.as_ref() != Some(&report)
                || status.item_count != count
                || count != items
                || proof.as_ref().is_some_and(|proof| {
                    mark < proof.workspace_mark || (changed && mark == proof.workspace_mark)
                })
            {
                return Err(
                    AppError::new("db.integrity").with_detail("Invalid import commit evidence")
                );
            }
            check_references(tx)?;
            Ok(target.map(Uuid::from_bytes))
        })?;
        if exists(directory, clock)? {
            if proof.is_none() {
                return Err(conflict("Import staging ownership proof is missing"));
            }
            require_owned_directory(directory, clock)?;
            staging_io(clock, || absent_ok(fs::remove_dir_all(directory)))?;
        }
        if proof.is_some() {
            staging_io(clock, || absent_ok(fs::remove_file(&path)))?;
        }
        Ok(target)
    }
}

fn uuid_from_digest(digest: [u8; 32]) -> Uuid {
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&digest[..16]);
    Builder::from_custom_bytes(bytes).into_uuid()
}

/// Lấy danh sách codec từ kết quả đã lưu của việc nhập hoàn tất.
pub(super) fn completed_codec_names(status: &JobStatus) -> Result<Vec<String>, AppError> {
    status
        .receipt
        .as_ref()
        .and_then(|report| report.get("unsupported_codecs"))
        .and_then(|codecs| serde_json::from_value(codecs.clone()).ok())
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid import codec receipt"))
}

pub(super) fn job_status(vault: &Vault, job: Uuid) -> Result<Option<JobStatus>, AppError> {
    match vault.job_status(job) {
        Ok(status) => Ok(Some(status)),
        Err(error) if error.code == "notfound.object" => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn proof_path(directory: &Path) -> PathBuf {
    directory.with_extension("request")
}

fn read_proof(path: &Path, clock: &dyn Clock) -> Result<Option<StagingProof>, AppError> {
    let metadata = staging_io(clock, || optional(fs::symlink_metadata(path)))?;
    let Some(metadata) = metadata else {
        return Ok(None);
    };
    if !metadata.is_file() {
        return Err(conflict("Invalid import staging proof file"));
    }
    let bytes = staging_io(clock, || fs::read(path))?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| conflict("Invalid import staging proof"))
}

pub(super) fn require_owned_directory(path: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    let metadata = staging_io(clock, || fs::symlink_metadata(path))?;
    if !metadata.is_dir() || staging_io(clock, || path.canonicalize())? != path {
        return Err(conflict(
            "Import staging path does not identify its own directory",
        ));
    }
    Ok(())
}

pub(super) fn exists(path: &Path, clock: &dyn Clock) -> Result<bool, AppError> {
    Ok(staging_io(clock, || optional(fs::symlink_metadata(path)))?.is_some())
}

fn optional<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn absent_ok(result: io::Result<()>) -> io::Result<()> {
    optional(result).map(|_| ())
}
