//! Ghi theo lô trên luồng riêng vào tệp tùy chọn của N6.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crossbeam_channel::Receiver;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde::de::DeserializeOwned;
use uuid::Uuid;

use super::{
    DiagFailureLine, DiagRunLine, Event, ReadyMark, RecorderCheckpoint, ResumeSample, RunOutcome,
    RunStart, SampleKind, UiRecovery, millis, report_directory,
};
use crate::common::error::AppError;
use crate::foundation::n1_vault::storage::{DbFile, open_machine_file};

const DEFAULTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
));
const EVENT_SCHEMA_VERSION: i64 = 1;
const RESUME_EVENT_SCHEMA_VERSION: i64 = 2;
const METRIC_RULE_VERSION: i64 = 1;
const MISSING: &str = "observation_missing";

/// Lượt đọc báo lỗi và hai việc cần tệp không có người đọc (dựng tệp, dọn WAL) chờ nhau trong tiến trình. Kết nối
/// chẩn đoán không chờ khóa của SQLite (A10-Q1), nên thiếu khóa này thì một lượt đọc làm bộ ghi bỏ cả lô (P-F88).
static FILE_ACCESS: Mutex<()> = Mutex::new(());

fn file_access() -> MutexGuard<'static, ()> {
    FILE_ACCESS.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Limits {
    retention_ms: i64,
    bytes: i64,
}

pub(super) fn previous_run_outcome(directory: &Path) -> Result<Option<RunOutcome>, AppError> {
    let file = report_directory(directory).join("diagnostics.sqlite3");
    if !file.try_exists()? {
        return Ok(None);
    }
    let connection = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let previous: Option<Option<String>> = connection
        .query_row(
            "SELECT outcome FROM diag_runs ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let Some(previous) = previous else {
        return Ok(None);
    };
    let Some(code) = previous else {
        return Ok(Some(RunOutcome::Unknown));
    };
    known(code).map(Some)
}

fn known<T: DeserializeOwned>(code: String) -> Result<T, AppError> {
    serde_json::from_value(serde_json::Value::String(code))
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

pub(super) fn failure_lines(directory: &Path, now: i64) -> Result<Vec<DiagFailureLine>, AppError> {
    const KINDS: [SampleKind; 5] = [
        SampleKind::SaveRecovered,
        SampleKind::SaveUnrecovered,
        SampleKind::BackupFailed,
        SampleKind::RestoreFailed,
        SampleKind::UiRecovery,
    ];
    let _access = file_access();
    let Some(connection) = open_report(directory)? else {
        return Ok(Vec::new());
    };
    let since = now - limits()?.retention_ms;
    let mut statement = connection.prepare(
        "SELECT result_code, value_ms, recorded_utc_ms FROM diag_samples
         WHERE sample_kind = ?1 AND recorded_utc_ms >= ?2 AND result_code IS NOT NULL
         ORDER BY rowid",
    )?;
    let mut lines = Vec::new();
    for kind in KINDS {
        let rows = statement.query_map(params![kind.code(), since], |row| {
            Ok(DiagFailureLine {
                kind,
                code: row.get(0)?,
                duration_ms: row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                recorded_utc_ms: row.get(2)?,
            })
        })?;
        for row in rows {
            let line = row?;
            // `ui_recovery` còn chở mã của tùy chọn WebView2, ghi mỗi lần mở app và không phải lỗi (P-U02, ca 2b).
            if kind != SampleKind::UiRecovery || known::<UiRecovery>(line.code.clone()).is_ok() {
                lines.push(line);
            }
        }
    }
    lines.sort_by_key(|line| line.recorded_utc_ms);
    Ok(lines)
}

pub(super) fn abnormal_runs(directory: &Path, now: i64) -> Result<Vec<DiagRunLine>, AppError> {
    let _access = file_access();
    let Some(connection) = open_report(directory)? else {
        return Ok(Vec::new());
    };
    let since = now - limits()?.retention_ms;
    let mut statement = connection.prepare(
        "SELECT outcome, started_utc_ms FROM diag_runs
         WHERE started_utc_ms >= ?1 AND outcome <> ?2 ORDER BY started_utc_ms",
    )?;
    let rows = statement.query_map(params![since, RunOutcome::Clean.code()], |row| {
        Ok((row.get::<_, String>(0)?, row.get(1)?))
    })?;
    let mut lines = Vec::new();
    for row in rows {
        let (outcome, started_utc_ms) = row?;
        // Mã lạ thì bỏ dòng đó, như `failure_lines`.
        if let Ok(outcome) = known(outcome) {
            lines.push(DiagRunLine {
                outcome,
                started_utc_ms,
            });
        }
    }
    Ok(lines)
}

// Mở để đọc báo lỗi; `None` khi máy chưa ghi gì. Gọi khi đang giữ `file_access`.
fn open_report(directory: &Path) -> Result<Option<Connection>, AppError> {
    let file = report_directory(directory).join("diagnostics.sqlite3");
    if !file.try_exists()? {
        return Ok(None);
    }
    let connection = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    Ok(Some(connection))
}

fn limits() -> Result<Limits, AppError> {
    let defaults: toml::Table = DEFAULTS.parse().map_err(|error: toml::de::Error| {
        AppError::new("internal.bug").with_detail(error.to_string())
    })?;
    let value = |key: &str| {
        defaults
            .get("chan_doan")
            .and_then(|section| section.get(key))
            .and_then(|entry| entry.get("gia_tri"))
            .and_then(toml::Value::as_integer)
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0)
            .ok_or_else(|| {
                AppError::new("internal.bug")
                    .with_detail(format!("Invalid diagnostics default: {key}"))
            })
    };
    let days = value("giu_chan_doan")?;
    Ok(Limits {
        retention_ms: millis(Duration::from_secs(u64::from(days) * 24 * 60 * 60).as_millis()),
        bytes: i64::from(value("tran_chan_doan")?) * 1024 * 1024,
    })
}

pub(super) fn record(
    directory: &Path,
    RunStart {
        kind,
        app_version,
        started,
    }: RunStart,
    initially_enabled: bool,
    receiver: Receiver<Event>,
    missing: &AtomicBool,
    capacity: NonZeroUsize,
    mut observe: impl FnMut(RecorderCheckpoint),
) -> Result<(), AppError> {
    let mut first = None;
    if !initially_enabled {
        // Chỉ mở kho khi có mẫu đầu tiên sau lúc bật.
        let Ok(event) = receiver.recv() else {
            return Ok(());
        };
        first = Some(event);
    }
    let limits = limits()?;
    let opened_utc_ms = utc_ms(started.utc_ms);
    let mut conn = open(directory, &limits)?;
    prune(
        &mut conn,
        opened_utc_ms.saturating_sub(limits.retention_ms),
        capacity,
        None,
    )?;
    let run = Uuid::new_v4();
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Chốt các phiên cũ trước khi tạo dòng phiên mới, cùng một giao dịch để lần mở sau thử lại khi bị ngắt.
    tx.execute(
        "UPDATE diag_runs SET outcome = ?1 WHERE outcome IS NULL",
        [RunOutcome::Unknown.code()],
    )?;
    #[cfg(test)]
    super::recovery_tests::hold_backfill_before_commit(directory, &tx);
    tx.execute(
        "INSERT INTO diag_runs (run_id, run_kind, app_version, platform, started_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            run.as_bytes(),
            kind.code(),
            app_version,
            std::env::consts::OS,
            started.utc_ms
        ],
    )?;
    tx.commit()?;

    let mut saved_missing = false;
    loop {
        observe(RecorderCheckpoint::BeforeReceive);
        let Some(first) = first.take().or_else(|| receiver.recv().ok()) else {
            break;
        };
        observe(RecorderCheckpoint::BatchReceived);
        let events = std::iter::once(first).chain(receiver.try_iter().take(capacity.get() - 1));
        if let Err(error) = write_batch(&mut conn, run, events, &mut observe) {
            missing.store(true, Ordering::Relaxed);
            if error.code == "db.disk_full" {
                // Ngừng nhận khi đã chạm trần. Dọn bằng đồng hồ lịch tại lúc bảo trì.
                drop(receiver);
                let now = utc_ms(started.utc_ms);
                prune(
                    &mut conn,
                    now.saturating_sub(limits.retention_ms),
                    capacity,
                    Some(run),
                )?;
                break;
            }
        }
        if !saved_missing && missing.load(Ordering::Relaxed) {
            saved_missing = save_missing(&conn, run, utc_ms(started.utc_ms)).is_ok();
        }
    }
    // Một lượt đầy hàng đợi có thể xuất hiện sau lần kiểm cuối trong vòng lặp.
    if !saved_missing && missing.load(Ordering::Relaxed) {
        save_missing(&conn, run, utc_ms(started.utc_ms))?;
    }
    Ok(())
}

fn open(directory: &Path, limits: &Limits) -> Result<Connection, AppError> {
    let conn = {
        let _access = file_access();
        open_machine_file(report_directory(directory), DbFile::Diagnostics)?
    };
    // Giữ tối đa một bản của mỗi trang trong WAL của một giao dịch ghi lô.
    conn.pragma_update(None, "cache_spill", false)?;
    checkpoint(&conn)?;
    let page_size: i64 = conn.pragma_query_value(None, "page_size", |row| row.get(0))?;
    // SQLite WAL: đầu tệp 32 byte, đầu mỗi frame 24 byte. Dành chỗ cho
    // một bản của mỗi trang trong WAL khi cả lô chạm mọi trang của DB.
    let max_pages = (limits.bytes - 32) / (page_size * 2 + 24);
    let actual: i64 =
        conn.pragma_update_and_check(None, "max_page_count", max_pages, |row| row.get(0))?;
    if actual != max_pages {
        return Err(AppError::new("db.disk_full"));
    }

    Ok(conn)
}

fn checkpoint(conn: &Connection) -> Result<(), AppError> {
    let _access = file_access();
    let busy: bool = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
    if busy {
        return Err(AppError::new("db.busy"));
    }
    Ok(())
}

fn prune(
    conn: &mut Connection,
    cutoff: i64,
    capacity: NonZeroUsize,
    active_run: Option<Uuid>,
) -> Result<(), AppError> {
    let limit = i64::try_from(capacity.get()).unwrap_or(i64::MAX);
    loop {
        checkpoint(conn)?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let samples = tx.execute(
            "DELETE FROM diag_samples WHERE (sample_kind, sample_id) IN
             (SELECT sample_kind, sample_id FROM diag_samples WHERE recorded_utc_ms < ?1 LIMIT ?2)",
            params![cutoff, limit],
        )?;
        let runs = tx.execute(
            "DELETE FROM diag_runs WHERE run_id IN
             (SELECT run_id FROM diag_runs AS run WHERE started_utc_ms < ?1
              AND run_id IS NOT ?3
              AND NOT EXISTS (SELECT 1 FROM diag_samples WHERE run_id = run.run_id)
              LIMIT ?2)",
            params![cutoff, limit, active_run.as_ref().map(Uuid::as_bytes)],
        )?;
        tx.commit()?;
        if samples == 0 && runs == 0 {
            return Ok(());
        }
    }
}

fn write_batch(
    conn: &mut Connection,
    run: Uuid,
    events: impl Iterator<Item = Event>,
    observe: &mut impl FnMut(RecorderCheckpoint),
) -> Result<(), AppError> {
    checkpoint(conn)?;
    observe(RecorderCheckpoint::BeforeBegin);
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut outcome_receipt = None;
    for event in events {
        match event {
            Event::Ready(mark, stamp) => {
                sample(
                    &tx,
                    run,
                    Uuid::new_v4(),
                    "HP-01",
                    mark.code(),
                    Some(stamp.elapsed_ms),
                    stamp.utc_ms,
                )?;
                if matches!(mark, ReadyMark::ResumeEditable) {
                    tx.execute(
                        "UPDATE diag_runs SET ready_ms = ?1 WHERE run_id = ?2",
                        params![stamp.elapsed_ms, run.as_bytes()],
                    )?;
                }
            }
            Event::Resume(
                id,
                ResumeSample {
                    entry,
                    requested_utc_ms,
                    editable_ms,
                    first_useful_ms,
                    result,
                },
            ) => {
                let code = format!("{}.{}", entry.code(), result.code());
                tx.execute(
                    "INSERT INTO diag_samples
                     (sample_kind, sample_id, run_id, event_schema_version, metric_rule_version,
                      value_num, value_ms, result_code, recorded_utc_ms)
                     VALUES ('SD-02', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                     ON CONFLICT(sample_kind, sample_id) DO NOTHING",
                    params![
                        id.to_bytes(),
                        run.as_bytes(),
                        RESUME_EVENT_SCHEMA_VERSION,
                        METRIC_RULE_VERSION,
                        first_useful_ms,
                        editable_ms,
                        code,
                        requested_utc_ms
                    ],
                )?;
            }
            Event::Coded(found) => {
                sample(
                    &tx,
                    run,
                    found.id.0,
                    found.kind.code(),
                    found.code,
                    found.value_ms,
                    found.utc_ms,
                )?;
            }
            Event::Finished(outcome, receipt) => {
                tx.execute(
                    "UPDATE diag_runs SET outcome = ?1 WHERE run_id = ?2",
                    params![outcome.code(), run.as_bytes()],
                )?;
                outcome_receipt = receipt;
            }
        }
    }
    if outcome_receipt.is_some() {
        observe(RecorderCheckpoint::BeforeOutcomeCommit);
    }
    tx.commit()?;
    if let Some(receipt) = outcome_receipt {
        let _ = receipt.try_send(());
    }
    Ok(())
}

fn utc_ms(fallback: i64) -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(fallback, |duration| millis(duration.as_millis()))
}

fn save_missing(conn: &Connection, run: Uuid, now: i64) -> Result<(), AppError> {
    checkpoint(conn)?;
    sample(conn, run, run, "HP-01", MISSING, None, now)
}

fn sample(
    conn: &Connection,
    run: Uuid,
    id: Uuid,
    kind: &str,
    code: &str,
    elapsed: Option<i64>,
    now: i64,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO diag_samples
         (sample_kind, sample_id, run_id, event_schema_version, metric_rule_version, value_ms, result_code, recorded_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(sample_kind, sample_id) DO NOTHING",
        params![kind, id.as_bytes(), run.as_bytes(), EVENT_SCHEMA_VERSION, METRIC_RULE_VERSION, elapsed, code, now],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::SampleKind;
    use super::*;

    #[test]
    fn catalog_matches_versions_and_retention_limits() {
        let catalog: toml::Table = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
        ))
        .parse()
        .unwrap();
        let codes = &catalog["diagnostics"];
        assert_eq!(
            codes["event_schema_version"].as_integer(),
            Some(EVENT_SCHEMA_VERSION)
        );
        assert_eq!(
            codes["metric_rule_version"].as_integer(),
            Some(METRIC_RULE_VERSION)
        );
        assert_eq!(codes["missing_observation"].as_str(), Some(MISSING));
        // Mỗi loại mẫu có một khóa riêng trong danh mục, và danh mục không có khóa nào thừa.
        let kinds = codes.as_table().unwrap().iter();
        let kinds: BTreeSet<_> = kinds
            .filter(|(key, value)| key.ends_with("_kind") && value.is_str())
            .map(|(key, value)| (key.clone(), value.as_str().unwrap()))
            .collect();
        let expected = SampleKind::CODES
            .iter()
            .map(|code| (format!("{code}_kind"), *code))
            .collect();
        assert_eq!(kinds, expected);
        assert_eq!(
            codes["resume_event_schema_version"].as_integer(),
            Some(RESUME_EVENT_SCHEMA_VERSION),
        );

        let defaults: toml::Table = DEFAULTS.parse().unwrap();
        let config = &defaults["chan_doan"];
        let limits = limits().unwrap();
        assert_eq!(
            limits.retention_ms,
            config["giu_chan_doan"]["gia_tri"].as_integer().unwrap() * 86_400_000
        );
        assert_eq!(
            limits.bytes,
            config["tran_chan_doan"]["gia_tri"].as_integer().unwrap() * 1_048_576
        );
    }

    // Nghiệm thu P-A10: đo tệp và WAL sau migration đầu, trước khi bộ ghi thu WAL.
    #[test]
    fn first_migration_fits_budget_before_checkpoint() {
        let dir = super::super::tests::TempDir::new();
        let _conn = open_machine_file(&dir.0, DbFile::Diagnostics).unwrap();
        let size = |file| std::fs::metadata(dir.0.join(file)).unwrap().len();
        let wal_bytes = size("diagnostics.sqlite3-wal");
        assert!(wal_bytes > 0);
        assert!(size("diagnostics.sqlite3") + wal_bytes <= limits().unwrap().bytes as u64);
    }

    #[test]
    fn page_budget_counts_wal_and_rejects_growth() {
        let dir = super::super::tests::TempDir::new();
        let limits = Limits {
            retention_ms: 0,
            bytes: 128 * 1024,
        };
        let conn = open(&dir.0, &limits).unwrap();
        checkpoint(&conn).unwrap();
        conn.execute_batch(
            "CREATE TABLE size_test (payload BLOB); INSERT INTO size_test VALUES (zeroblob(8192));",
        )
        .unwrap();
        let size = |file| {
            std::fs::metadata(report_directory(&dir.0).join(file))
                .unwrap()
                .len()
        };
        assert!(
            size("diagnostics.sqlite3") + size("diagnostics.sqlite3-wal") <= limits.bytes as u64
        );
        checkpoint(&conn).unwrap();
        let error = conn
            .execute(
                "INSERT INTO size_test VALUES (zeroblob(?1))",
                [limits.bytes],
            )
            .unwrap_err();
        assert_eq!(AppError::from(error).code, "db.disk_full");
        assert!(
            size("diagnostics.sqlite3") + size("diagnostics.sqlite3-wal") <= limits.bytes as u64
        );
    }
}
