use std::num::NonZeroU32;
use std::process::{self, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{env, path::PathBuf};

use rusqlite::Transaction;
use serde_json::json;

use super::{AppError, DbFile, TempDir, Uuid, Vault};
use crate::foundation::n1_vault::jobs::{JobBatch, JobPhase, JobRequest};

pub(super) fn enqueue(vault: &Vault, job_id: Uuid) {
    vault
        .enqueue_job(JobRequest {
            job_id,
            job_kind: "vault_import",
            scope_id: None,
            format_code: Some("docx"),
        })
        .unwrap();
}

pub(super) fn record_item(tx: &Transaction<'_>, item: i64) -> Result<(), AppError> {
    tx.execute("INSERT INTO test_job_items VALUES (?1)", [item])?;
    Ok(())
}

pub(super) fn count_items(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row("SELECT count(*) FROM test_job_items", [], |row| row.get(0))?)
        })
        .unwrap()
}

pub(super) fn create_items_table(vault: &Vault) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("CREATE TABLE test_job_items (item INTEGER PRIMARY KEY)", [])?;
            Ok(())
        })
        .unwrap();
}

fn more() -> JobBatch {
    JobBatch::More(NonZeroU32::MIN)
}

pub(super) fn done(item_count: u32) -> JobBatch {
    JobBatch::Done {
        item_count,
        receipt: Some(json!({"items": "saved"})),
    }
}

// Nghiệm thu P-A06: mất tiến trình trong lô thứ hai thì việc chạy lại từ đúng lô đó.
#[test]
fn resumes_from_uncommitted_batch_after_process_exit() {
    const CHILD_DIRECTORY: &str = "LILIKAN_TEST_JOB_DIRECTORY";
    const INTERRUPTED: i32 = 74;
    let job_id = Uuid::from_u128(1);

    if let Some(directory) = env::var_os(CHILD_DIRECTORY) {
        let vault = Vault::open(PathBuf::from(directory)).unwrap();
        vault
            .run_job(job_id, &AtomicBool::new(false), |tx, item| {
                record_item(tx, item)?;
                if item == 1 {
                    // Trang đã ghi vào WAL nhưng giao dịch vẫn còn dở khi tiến trình dừng.
                    tx.cache_flush()?;
                    process::exit(INTERRUPTED);
                }
                Ok(more())
            })
            .unwrap();
        return;
    }

    let directory = TempDir::with_vault();
    {
        let vault = Vault::open(&directory.0).unwrap();
        create_items_table(&vault);
        enqueue(&vault, job_id);
    }
    let (_, test_module) = module_path!().split_once("::").unwrap();
    let test_name = format!("{test_module}::resumes_from_uncommitted_batch_after_process_exit");
    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", &test_name])
        .env(CHILD_DIRECTORY, &directory.0)
        .output()
        .unwrap();
    assert_eq!(
        child.status.code(),
        Some(INTERRUPTED),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );

    let vault = Vault::open(&directory.0).unwrap();
    assert_eq!(count_items(&vault), 1);
    assert_eq!(vault.job_status(job_id).unwrap().phase, JobPhase::Running);
    enqueue(&vault, job_id);
    let result = vault
        .run_job(job_id, &AtomicBool::new(false), |tx, item| {
            assert_eq!(item, 1);
            record_item(tx, item)?;
            Ok(done(1))
        })
        .unwrap();
    assert_eq!(result.phase, JobPhase::Done);
    assert_eq!(result.item_count, 2);
    assert_eq!(count_items(&vault), 2);
    assert_eq!(
        vault
            .run_job(job_id, &AtomicBool::new(false), |_, _| panic!(
                "Job already done"
            ))
            .unwrap(),
        result
    );
    vault
        .read(DbFile::Workspace, |conn| {
            let attempts: (i64, i64, i64) = conn.query_row(
                "SELECT count(DISTINCT attempt_id), count(ended_utc_ms), count(started_utc_ms)
                 FROM op_attempts WHERE job_id = ?1",
                [job_id.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
            assert_eq!(attempts, (2, 1, 2));
            Ok(())
        })
        .unwrap();
}

#[test]
fn same_id_rejects_another_request_and_an_overlapping_attempt() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let same_vault = Vault::open(&directory.0).unwrap();
    let job_id = Uuid::new_v4();
    enqueue(&vault, job_id);
    let conflict = vault
        .enqueue_job(JobRequest {
            job_id,
            job_kind: "vault_import",
            scope_id: None,
            format_code: Some("md"),
        })
        .unwrap_err();
    assert_eq!(conflict.code, "conflict.state");

    let status = vault
        .run_job(job_id, &AtomicBool::new(false), |_, _| {
            let conflict = same_vault
                .run_job(job_id, &AtomicBool::new(false), |_, _| {
                    panic!("Job already running")
                })
                .unwrap_err();
            assert_eq!(conflict.code, "conflict.state");
            Ok(done(0))
        })
        .unwrap();
    assert_eq!(status.phase, JobPhase::Done);
}

// Nghiệm thu P-A06: yêu cầu hủy giữa lô để lô đó commit rồi dừng trước lô sau.
#[test]
fn cancellation_stops_between_batches_and_keeps_progress_for_retry() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let job_id = Uuid::new_v4();
    create_items_table(&vault);
    enqueue(&vault, job_id);
    let cancel = AtomicBool::new(false);

    let error = vault
        .run_job(job_id, &cancel, |tx, item| {
            assert_eq!(item, 0);
            record_item(tx, item)?;
            cancel.store(true, Ordering::Relaxed);
            Ok(more())
        })
        .unwrap_err();
    assert_eq!(error.code, "op.cancelled");
    assert!(error.retry);
    let status = vault.job_status(job_id).unwrap();
    assert_eq!(status.phase, JobPhase::Cancelled);
    assert_eq!(status.item_count, 1);

    vault
        .read(DbFile::Workspace, |conn| {
            let attempt: (String, String, bool) = conn.query_row(
                "SELECT result, error_code, ended_utc_ms IS NOT NULL
                 FROM op_attempts WHERE job_id = ?1",
                [job_id.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
            assert_eq!(attempt, ("cancelled".into(), "op.cancelled".into(), true));
            Ok(())
        })
        .unwrap();

    let result = vault
        .run_job(job_id, &AtomicBool::new(false), |tx, item| {
            assert_eq!(item, 1);
            record_item(tx, item)?;
            Ok(done(1))
        })
        .unwrap();
    assert_eq!(result.item_count, 2);
    assert_eq!(count_items(&vault), 2);
}

#[test]
fn failed_batch_rolls_back_its_items_and_records_the_error() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let job_id = Uuid::new_v4();
    create_items_table(&vault);
    enqueue(&vault, job_id);

    let cancel = AtomicBool::new(false);
    let error = vault
        .run_job(job_id, &cancel, |tx, item| {
            record_item(tx, item)?;
            if item == 1 {
                return Err(AppError::new("op.timeout"));
            }
            Ok(more())
        })
        .unwrap_err();
    assert_eq!(error.code, "op.timeout");
    assert_eq!(count_items(&vault), 1);
    assert_eq!(vault.job_status(job_id).unwrap().phase, JobPhase::Failed);
    vault
        .read(DbFile::Workspace, |conn| {
            let code: String = conn.query_row(
                "SELECT error_code FROM op_attempts WHERE job_id = ?1",
                [job_id.as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(code, "op.timeout");
            Ok(())
        })
        .unwrap();

    let result = vault
        .run_job(job_id, &cancel, |tx, item| {
            assert_eq!(item, 1);
            record_item(tx, item)?;
            Ok(done(1))
        })
        .unwrap();
    assert_eq!(result.item_count, 2);
    assert_eq!(count_items(&vault), 2);
}
