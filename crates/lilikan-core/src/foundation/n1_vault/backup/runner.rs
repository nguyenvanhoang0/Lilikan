//! Lượt chụp, công bố và ghi kết quả việc nền.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use rusqlite::params;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::foundation::n1_vault::{
    jobs::{JobBatch, JobPhase, JobRequest},
    package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, StagingIo, capture_for_backup,
    },
};

use super::{
    Backup, BackupGeneration, BackupPolicy, BackupRequest, Boundary, Observe, dependency_stamp,
    publications::{self, Generation, Publication, Source, Verified},
    support,
};

impl Backup<'_> {
    pub(super) fn run_observed(
        &self,
        job_id: Uuid,
        req: &BackupRequest<'_>,
        codecs: &CodecRegistry<'_>,
        cancel: &AtomicBool,
        observe: &mut Observe<'_>,
        available: impl Fn(&Path) -> std::io::Result<u64>,
    ) -> Result<BackupGeneration, AppError> {
        check_cancelled(cancel)?;
        if matches!(req.policy, BackupPolicy::FullLibrary) && req.scope != PackageScope::Library {
            return Err(AppError::new("input.invalid")
                .with_detail("Full library backup requires the library scope"));
        }
        let turn = self.queue.wait(req.scope, true);
        check_cancelled(cancel)?;
        let source = support::source(self.vault, req.scope)?;
        if self.vault.is_read_only() {
            return Err(AppError::new("vault.read_only"));
        }
        let job = self.vault.enqueue_job(JobRequest {
            job_id,
            job_kind: "vault_backup_now",
            scope_id: Some(source.scope_id),
            format_code: Some("package"),
        })?;
        if job.phase == JobPhase::Done {
            let saved: BackupGeneration = serde_json::from_value(job.receipt.unwrap_or_default())
                .map_err(|error| {
                AppError::new("db.integrity").with_detail(error.to_string())
            })?;
            let base = support::destination(StagingIo(Some(self.clock)), req.destination)?;
            let root = support::root(&base, source)?;
            if saved.directory.parent() != Some(root.as_path()) {
                return Err(AppError::new("conflict.state")
                    .with_detail("Backup job belongs to another destination or scope"));
            }
            return Ok(saved);
        }
        let hooks = Hooks {
            observe,
            available: &available,
        };
        let result = self.publish(job_id, req, source, codecs, cancel, hooks);
        let completed = self.finish_job(job_id, &result);
        // Giữ lỗi gốc của lượt nếu ghi chẩn đoán cũng thất bại.
        let result = result.and_then(|generation| completed.map(|()| generation));
        turn.record(&result);
        result
    }

    fn publish(
        &self,
        job_id: Uuid,
        req: &BackupRequest<'_>,
        source: Source,
        codecs: &CodecRegistry<'_>,
        cancel: &AtomicBool,
        Hooks { observe, available }: Hooks<'_, '_>,
    ) -> Result<BackupGeneration, AppError> {
        let io = StagingIo(Some(self.clock));
        let base = support::destination(io, req.destination)?;
        let root = support::root(&base, source)?;
        let (mut generations, max_order) =
            self.recover(&root, source, codecs, io, &mut *observe)?;
        if let Some(existing) = generations
            .iter()
            .find(|item| item.info.generation.id == job_id)
        {
            return Ok(existing.label());
        }
        if let Some(current) = generations.last()
            && req.policy.automatic()
            && self.is_covered(req, Some(current))?
        {
            return Ok(current.label());
        }
        let generation = Generation {
            number: max_order.checked_add(1).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Backup generation overflow")
            })?,
            id: job_id,
        };
        let journal = support::include_journal(self.vault, req.scope)?;
        let mut stamp = None;
        let captured = capture_for_backup(
            self.vault,
            &CaptureRequest {
                destination: &root,
                job_id,
                scope: req.scope,
                history: if req.policy.automatic() {
                    HistoryPolicy::Automatic
                } else {
                    HistoryPolicy::Full
                },
                policy_version: req.policy_version,
                config_version: req.config_version,
            },
            codecs,
            self.clock,
            &mut |tx, payload_bytes| {
                stamp = dependency_stamp(req, tx)?;
                support::check_space(
                    self.vault.directory(),
                    &base,
                    payload_bytes,
                    journal,
                    available,
                )?;
                check_cancelled(cancel)?;
                io.run(|| fs::create_dir_all(&root))
            },
            &mut |phase| {
                observe(Boundary::Capture(phase))?;
                check_cancelled(cancel)
            },
        )?;
        let mut stage = Unpublished {
            path: root.join(format!(".tmp-{job_id}")),
            published: false,
        };
        let stage_dir = &stage.path;
        let journal_hash = journal
            .then(|| support::copy_journal(self.vault, io, stage_dir))
            .transpose()?;
        let info = Publication {
            generation,
            policy: req.policy,
            published_utc_ms: self.vault.utc_now_ms()?,
            manifest_hash: publications::manifest_hash(io, stage_dir)?,
            shared_deps_stamp: stamp,
            journal_hash,
        };
        publications::write_metadata(io, stage_dir, &info)?;
        publications::sync_tree(io, stage_dir)?;
        check_cancelled(cancel)?;
        let path = root.join(generation.name());
        io.rename("backup.rename_generation", stage_dir, &path)?;
        stage.published = true;
        publications::sync_directory(io, &root)?;
        observe(Boundary::AfterRename)?;
        let verified = Verified {
            path,
            info,
            manifest: captured.manifest,
        };
        let label = verified.label();
        generations.push(verified);
        self.finalize(&root, source, &mut generations, io, observe)?;
        Ok(label)
    }

    fn finish_job(
        &self,
        job_id: Uuid,
        result: &Result<BackupGeneration, AppError>,
    ) -> Result<(), AppError> {
        let recording = AtomicBool::new(false);
        self.vault.run_job(job_id, &recording, |tx, _| {
            let generation = result.as_ref().map_err(Clone::clone)?;
            tx.execute(
                "INSERT INTO op_item_results (job_id,item_key,result,target_id)
                 VALUES (?1,?2,'done',?3)
                 ON CONFLICT(job_id,item_key) DO NOTHING",
                params![
                    job_id.as_bytes(),
                    generation.id.to_string(),
                    generation.id.as_bytes()
                ],
            )?;
            let receipt = serde_json::to_value(generation)
                .map_err(|err| AppError::new("internal.bug").with_detail(err.to_string()))?;
            Ok(JobBatch::Done {
                item_count: 1,
                receipt: Some(receipt),
            })
        })?;
        Ok(())
    }
}

struct Hooks<'a, 'b> {
    observe: &'a mut Observe<'b>,
    available: &'a dyn Fn(&Path) -> std::io::Result<u64>,
}

fn check_cancelled(cancel: &AtomicBool) -> Result<(), AppError> {
    if cancel.load(Ordering::Relaxed) {
        Err(AppError::new("op.cancelled"))
    } else {
        Ok(())
    }
}

struct Unpublished {
    path: PathBuf,
    published: bool,
}

impl Drop for Unpublished {
    fn drop(&mut self) {
        if !self.published {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
