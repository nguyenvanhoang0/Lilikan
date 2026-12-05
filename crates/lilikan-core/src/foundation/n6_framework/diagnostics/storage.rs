//! Ghi theo lô trên luồng riêng vào tệp tùy chọn của N6.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{Event, ReadyMark, ResumeSample, RunStart, millis};
use crate::common::error::AppError;

const FILE_NAME: &str = "diagnostics.sqlite3";
const MIGRATION: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/diagnostics/0001_n6_chan_doan.sql"
));
const DEFAULTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
));
const EVENT_SCHEMA_VERSION: i64 = 1;
const RESUME_EVENT_SCHEMA_VERSION: i64 = 2;
const METRIC_RULE_VERSION: i64 = 1;
const MISSING: &str = "observation_missing";

struct Limits {
    retention_ms: i64,
    bytes: i64,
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
    let mut conn = open(directory, &limits, opened_utc_ms)?;
    prune(
        &mut conn,
        opened_utc_ms.saturating_sub(limits.retention_ms),
        capacity,
        None,
    )?;
    let run = Uuid::new_v4();
    conn.execute(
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

    let mut saved_missing = false;
    while let Some(first) = first.take().or_else(|| receiver.recv().ok()) {
        let events = std::iter::once(first).chain(receiver.try_iter().take(capacity.get() - 1));
        if let Err(error) = write_batch(&mut conn, run, events) {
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

fn open(directory: &Path, limits: &Limits, now: i64) -> Result<Connection, AppError> {
    let path = directory.join(FILE_NAME);
    if path.try_exists()? {
        let read = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        validate(&read)?;
    }
    std::fs::create_dir_all(directory)?;
    let mut conn = Connection::open(path)?;
    validate(&conn)?;
    // Tệp tùy chọn không chờ tiến trình khác nhả khóa.
    conn.busy_timeout(Duration::ZERO)?;
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(AppError::new("db.integrity"));
    }
    conn.execute_batch(
        "PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON; PRAGMA cache_spill = OFF;",
    )?;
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

    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if validate(&tx)? {
        tx.execute_batch(MIGRATION)?;
        let checksum = format!("{:x}", Sha256::digest(MIGRATION.replace("\r\n", "\n")));
        tx.execute(
            "INSERT INTO schema_migrations (owner, seq, name, checksum, app_version, applied_utc_ms)
             VALUES ('diagnostics', 1, '0001_n6_chan_doan.sql', ?1, ?2, ?3)",
            params![checksum, env!("CARGO_PKG_VERSION"), now],
        )?;
    }
    tx.commit()?;
    Ok(conn)
}

fn validate(conn: &Connection) -> Result<bool, AppError> {
    let id: i32 = conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
    let mode: String = conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if id == i32::from_be_bytes(*b"LLKD") && mode.eq_ignore_ascii_case("wal") {
        return match version {
            1 => Ok(false),
            2.. => Err(AppError::new("vault.format_newer")),
            _ => Err(AppError::new("io.unreadable")),
        };
    }
    if id == 0
        && version == 0
        && (mode.eq_ignore_ascii_case("wal")
            || conn
                .path()
                .and_then(|path| std::fs::metadata(path).ok())
                .is_some_and(|metadata| metadata.len() == 0))
        && conn.query_row(
            "SELECT NOT EXISTS (SELECT 1 FROM sqlite_schema)",
            [],
            |row| row.get(0),
        )?
    {
        return Ok(true);
    }
    Err(AppError::new("io.unreadable"))
}

fn checkpoint(conn: &Connection) -> Result<(), AppError> {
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
) -> Result<(), AppError> {
    checkpoint(conn)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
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
            Event::Finished(outcome) => {
                tx.execute(
                    "UPDATE diag_runs SET outcome = ?1 WHERE run_id = ?2",
                    params![outcome.code(), run.as_bytes()],
                )?;
            }
        }
    }
    tx.commit()?;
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

    #[test]
    fn page_budget_counts_wal_and_rejects_growth() {
        let dir = super::super::tests::TempDir::new();
        let limits = Limits {
            retention_ms: 0,
            bytes: 128 * 1024,
        };
        let conn = open(&dir.0, &limits, 0).unwrap();
        checkpoint(&conn).unwrap();
        conn.execute_batch(
            "CREATE TABLE size_test (payload BLOB); INSERT INTO size_test VALUES (zeroblob(8192));",
        )
        .unwrap();
        let size = |file| std::fs::metadata(dir.0.join(file)).unwrap().len();
        assert!(size(FILE_NAME) + size("diagnostics.sqlite3-wal") <= limits.bytes as u64);
        checkpoint(&conn).unwrap();
        let error = conn
            .execute(
                "INSERT INTO size_test VALUES (zeroblob(?1))",
                [limits.bytes],
            )
            .unwrap_err();
        assert_eq!(AppError::from(error).code, "db.disk_full");
        assert!(size(FILE_NAME) + size("diagnostics.sqlite3-wal") <= limits.bytes as u64);
    }
}
