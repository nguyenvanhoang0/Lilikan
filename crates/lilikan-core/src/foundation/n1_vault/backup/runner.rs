//! Lượt chụp, công bố và ghi kết quả việc nền.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use rusqlite::params;
use serde_json::json;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::foundation::n1_vault::{
    jobs::{JobCompletion, JobPhase, JobRequest},
    package::{
        BackupPreparation, CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, StagingIo,
        capture_for_backup,
    },
    storage::Vault,
};

use super::{
    Backup, BackupGeneration, BackupPolicy, BackupRequest, Boundary, Observe, dependency_stamp,
    publications::{self, CheckRecord, ContentDay, Generation, Publication, Source, Verified},
    support::{self, JournalSnapshot},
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
        // Hàng đợi v0 dùng một lượt cho cả kho. Danh mục chốt một lượt tự động.
        if req.policy.automatic() && support::limits()?.automatic_concurrency != 1 {
            return Err(AppError::new("internal.bug")
                .with_detail("Invalid automatic backup concurrency for serial queue"));
        }
        let turn = self.queue.wait(req.scope);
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
            let saved = read_receipt(self.vault, source, job.receipt)?;
            let io = StagingIo(Some(self.clock));
            let base = support::destination(io, req.destination)?;
            let root = support::root(io, &base, source)?;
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
        let result = self
            .vault
            .run_job_with_progress(job_id, |_| {
                let published = self.publish(job_id, req, source, codecs, cancel, hooks)?;
                // Cả lượt dùng lại gói cũ cũng vào đây, để bộ đọc được theo kịp gói hiện hành.
                self.refresh_readable(req, source, cancel)?;
                Ok(JobCompletion::Write(Box::new(move |tx| {
                    write_receipt(tx, job_id, &published)
                })))
            })
            .and_then(|status| read_receipt(self.vault, source, status.receipt));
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
    ) -> Result<Published, AppError> {
        let io = StagingIo(Some(self.clock));
        let base = support::destination(io, req.destination)?;
        let root = support::root(io, &base, source)?;
        let mut inventory =
            self.recover(&root, source, codecs, io, &mut |boundary: Boundary<'_>| {
                // Đọc kiểm từng gói cũ cũng tốn thời gian ở kho lớn nên phải dừng được giữa hai gói.
                if matches!(boundary, Boundary::BeforeVerify) {
                    check_cancelled(cancel)?;
                }
                observe(boundary)
            })?;
        if let Some(existing) = inventory
            .verified
            .iter()
            .find(|item| item.info.generation.id == job_id)
        {
            return Ok(Published {
                generation: existing.label(),
                proof: None,
                checks: inventory.checks(),
            });
        }
        if let Some(current) = inventory.current()
            && req.policy.automatic()
            && self.is_covered(req, Some(current))?
        {
            return Ok(Published {
                generation: current.label(),
                proof: None,
                checks: inventory.checks(),
            });
        }
        let generation = Generation {
            number: inventory.max_number.checked_add(1).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Backup generation overflow")
            })?,
            id: job_id,
        };
        let with_journal = support::include_journal(self.vault, req.scope)?;
        let mut stamp = None;
        let mut story_count = None;
        let mut latest_saved = None;
        let mut plan = None;
        let captured = capture_for_backup(
            self.vault,
            &CaptureRequest {
                destination: &root,
                job_id,
                scope: req.scope,
                // Đường dò gói khi nối lại hay phục hồi chỉ nhận gói Toàn Thư viện mang đủ lịch sử.
                history: if req.policy.automatic() && req.scope != PackageScope::Library {
                    HistoryPolicy::Automatic
                } else {
                    HistoryPolicy::Full
                },
                policy_version: req.policy_version,
                config_version: req.config_version,
            },
            codecs,
            self.clock,
            &mut |prepare| match prepare {
                BackupPreparation::Snapshot(tx) => {
                    stamp = dependency_stamp(req, tx)?;
                    latest_saved = support::latest_saved_utc_ms(tx, req.scope)?;
                    // Đếm trong đúng ảnh chụp của gói, để số nêu ra khớp nội dung phục hồi được.
                    if req.scope == PackageScope::Library {
                        story_count = Some(support::active_story_count(tx)?);
                    }
                    Ok(())
                }
                BackupPreparation::Encoded {
                    bytes,
                    manifest_hash,
                } => {
                    check_cancelled(cancel)?;
                    let journal = if with_journal {
                        // Kiểm trước khi dùng chỗ trên ổ Workspace để đóng băng nhật ký.
                        support::check_space(io, self.vault.directory(), &base, bytes, available)?;
                        Some(JournalSnapshot::prepare(self.vault, req.journal_mark)?)
                    } else {
                        None
                    };
                    let published_utc_ms = self.vault.utc_now_ms()?;
                    let content_day = (req.scope != PackageScope::Library).then(|| {
                        let previous = inventory.verified.last().map(|item| &item.info);
                        ContentDay::new(latest_saved, published_utc_ms, previous, req.tz_offset_min)
                    });
                    let mark = journal.as_ref().and_then(|snapshot| snapshot.mark.as_ref());
                    let info = Publication {
                        generation,
                        policy: req.policy,
                        published_utc_ms,
                        manifest_hash: manifest_hash.to_owned(),
                        shared_deps_stamp: stamp.take(),
                        journal_hash: journal.as_ref().map(|snapshot| snapshot.hash.clone()),
                        journal_through_utc_ms: mark.and_then(|mark| mark.through_utc_ms),
                        journal_stamp: mark.map(|mark| mark.stamp.clone()),
                        replaces: None,
                        story_count,
                        content_day,
                    };
                    let bytes = bytes
                        .saturating_add(publications::metadata_bytes(&info)?)
                        .saturating_add(journal.as_ref().map_or(0, |snapshot| snapshot.bytes));
                    support::check_space(io, self.vault.directory(), &base, bytes, available)?;
                    check_cancelled(cancel)?;
                    support::create_root(io, &base, &root)?;
                    plan = Some((info, journal));
                    Ok(())
                }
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
        let (mut info, journal) = plan.ok_or_else(|| {
            AppError::new("internal.bug").with_detail("Missing measured backup plan")
        })?;
        if req.policy.automatic()
            && let Some(current) = inventory.current()
            && current.same_stories(&info, &captured.manifest, || {
                observe(Boundary::Comparing)?;
                check_cancelled(cancel)
            })?
        {
            if !current.same_journal(&info) {
                // Chỉ nhật ký đổi: thay gói tự động liền trước, trừ khi nhật ký trong đó không nằm trọn trong
                // nhật ký mới (tệp ở máy từng bị mất). Gói tác giả tự tạo thì giữ cả hai.
                if current.info.policy.automatic()
                    && current.journal.is_intact()
                    && journal
                        .as_ref()
                        .is_some_and(|journal| journal.continues(&current.path))
                {
                    info.replaces = Some(current.info.generation);
                }
            } else {
                let seq = captured.manifest.snapshot_commit_seq;
                current.remember(io, &root, job_id, seq, || {
                    observe(Boundary::BeforeCoverage)?;
                    check_cancelled(cancel)
                })?;
                return Ok(Published {
                    generation: current.label(),
                    proof: Some(current.checksum(seq)?),
                    checks: inventory.checks(),
                });
            }
        }
        if let Some(journal) = journal {
            journal.save(io, stage_dir)?;
        }
        let path = publications::publish_generation(io, stage_dir, &root, &info, || {
            check_cancelled(cancel)
        })?;
        stage.published = true;
        publications::sync_directory(io, &root)?;
        observe(Boundary::AfterRename)?;
        let verified = Verified {
            journal: info.intact_journal(),
            path,
            info,
            trusted: false,
            // Lượt chụp đã đọc lại cả gói, và nhật ký được so băm lúc chép.
            checked: true,
            covered_seq: captured.manifest.snapshot_commit_seq,
            manifest: captured.manifest,
        };
        let label = verified.label();
        let proof = verified.checksum(label.commit_seq)?;
        inventory.verified.push(verified);
        self.finalize(&root, source, &mut inventory, io, observe)?;
        Ok(Published {
            generation: label,
            proof: Some(proof),
            checks: inventory.checks(),
        })
    }
}

/// Kết quả một lượt, chờ ghi vào biên nhận.
struct Published {
    generation: BackupGeneration,
    proof: Option<String>,
    checks: Vec<CheckRecord>,
}

fn read_receipt(
    vault: &Vault,
    source: Source,
    receipt: Option<serde_json::Value>,
) -> Result<BackupGeneration, AppError> {
    let mut receipt = receipt.unwrap_or_default();
    if let Some(fields) = receipt.as_object_mut()
        && !fields.contains_key("published_utc_ms")
    {
        // Biên nhận cũ thiếu giờ. Bản ghi công bố còn giữ giờ kể cả khi gói đã được dọn.
        let generation_id = fields
            .get("id")
            .and_then(serde_json::Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok())
            .ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Invalid backup receipt ID")
            })?;
        let time = publications::recorded_publication_time(vault, source, generation_id)?;
        fields.insert("published_utc_ms".into(), time.into());
    }
    if let Some(fields) = receipt.as_object_mut()
        && !fields.contains_key("journal")
    {
        // Biên nhận của bản app cũ chỉ ghi có kèm hay không.
        let included = fields.get("journal_included") == Some(&true.into());
        let journal = match fields.get("published_utc_ms") {
            Some(time) if included => json!({"status": "present", "through_utc_ms": time}),
            _ => json!({"status": "not_included"}),
        };
        fields.insert("journal".into(), journal);
    }
    serde_json::from_value(receipt)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}

fn write_receipt(
    tx: &rusqlite::Transaction<'_>,
    job_id: Uuid,
    published: &Published,
) -> Result<(), AppError> {
    let generation = &published.generation;
    // Khóa nội bộ nhận diện lần kiểm cụ thể.
    tx.execute(
        "INSERT INTO op_item_results (job_id,item_key,result,target_id)
         VALUES (?1,?2,'done',?3)
         ON CONFLICT(job_id,item_key) DO NOTHING",
        params![
            job_id.as_bytes(),
            published
                .proof
                .clone()
                .unwrap_or_else(|| generation.id.to_string()),
            generation.id.as_bytes()
        ],
    )?;
    let encode =
        |err: serde_json::Error| AppError::new("internal.bug").with_detail(err.to_string());
    let mut receipt = serde_json::to_value(generation).map_err(encode)?;
    receipt[publications::CHECKS] = serde_json::to_value(&published.checks).map_err(encode)?;
    tx.execute(
        "UPDATE op_jobs SET item_count = 1, receipt = ?2 WHERE job_id = ?1",
        params![job_id.as_bytes(), receipt.to_string()],
    )?;
    Ok(())
}

struct Hooks<'a, 'b> {
    observe: &'a mut Observe<'b>,
    available: &'a dyn Fn(&Path) -> std::io::Result<u64>,
}

pub(super) fn check_cancelled(cancel: &AtomicBool) -> Result<(), AppError> {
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
