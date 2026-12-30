//! Nghiệm thu P-C10 bằng tiến trình con và tệp SQLite thật.

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use crossbeam_channel::{Receiver, unbounded};
use rusqlite::{Connection, OpenFlags};

use super::tests::{TempDir, database, recorder};
use super::*;

const CHILD_DIR: &str = "LILIKAN_TEST_DIAGNOSTICS_DIR";
const CHILD_STAGE: &str = "LILIKAN_TEST_DIAGNOSTICS_STAGE";
const SIGNAL_FILE: &str = "diagnostics-test-stage";
const STAGE_TIMEOUT: Duration = Duration::from_secs(10);

// Tín hiệu đến từ điều kiện đã kiểm, nhịp thăm dò chỉ giới hạn thời gian chờ bộ thử.
fn wait_for<T>(timeout: Duration, mut probe: impl FnMut() -> Option<T>) -> Result<T, Duration> {
    let start = Instant::now();
    loop {
        if let Some(result) = probe() {
            return Ok(result);
        }
        let elapsed = start.elapsed();
        if elapsed >= timeout {
            return Err(elapsed);
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn opened_runs(directory: &Path, writing: bool) -> rusqlite::Result<i64> {
    let conn = Connection::open_with_flags(
        report_directory(directory).join("diagnostics.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    let sql = if writing {
        "SELECT count(*) FROM diag_runs WHERE ready_ms IS NOT NULL"
    } else {
        "SELECT count(*) FROM diag_runs"
    };
    conn.query_row(sql, [], |row| row.get(0))
}

fn committed_batches() -> (impl FnMut(RecorderCheckpoint), Receiver<()>) {
    let (sender, receiver) = unbounded();
    let observe = move |checkpoint| {
        // Chỉ đọc SQLite sau điểm này để đầu đọc của bộ thử không tranh khóa lúc mở kho.
        if matches!(checkpoint, RecorderCheckpoint::BeforeReceive) {
            let _ = sender.send(());
        }
    };
    (observe, receiver)
}

fn wait_for_commit(committed: &Receiver<()>, recorder: &Recorder, stage: &str) {
    let start = Instant::now();
    committed.recv_timeout(STAGE_TIMEOUT).unwrap_or_else(|error| {
        panic!(
            "diagnostics recorder did not reach its checkpoint: stage={stage} waited_ms={} missing={} error={error}",
            start.elapsed().as_millis(),
            recorder.has_missing_observations(),
        );
    });
}

#[test]
#[ignore = "entry point for the subprocess in the recovery tests"]
fn recorder_child() {
    let Some(directory) = std::env::var_os(CHILD_DIR).map(PathBuf::from) else {
        return;
    };
    let stage = std::env::var(CHILD_STAGE).unwrap();
    match stage.as_str() {
        "no_signal" => {
            io::stdin().read_line(&mut String::new()).unwrap();
            return;
        }
        "exit_before_signal" => {
            writeln!(io::stderr().lock(), "forced child failure").unwrap();
            std::process::exit(42);
        }
        _ => {}
    }
    let writing = stage == "writing";
    let before = opened_runs(&directory, writing).unwrap_or(0);
    let (observe, committed) = committed_batches();
    let recorder = Recorder::start_with_checkpoints(
        &directory,
        Instant::now(),
        true,
        RunKind::Cold,
        "0.1.0",
        NonZeroUsize::new(8).unwrap(),
        observe,
    )
    .unwrap();
    wait_for_commit(&committed, &recorder, &stage);
    if writing {
        assert!(
            recorder
                .cfg_diag_mark(CfgDiagMarkReq {
                    op_id: OpId::new(),
                    observation: DiagObservation::Ready {
                        mark: ReadyMark::ResumeEditable,
                    },
                })
                .unwrap()
                .accepted
        );
        wait_for_commit(&committed, &recorder, &stage);
    }
    let after = opened_runs(&directory, writing).unwrap();
    assert!(
        after > before,
        "diagnostics run did not become visible: stage={stage} before={before} after={after}"
    );
    // Nhánh mở kho giữ phản hồi qua stdin. Bộ ghi đã commit dòng phiên trước khi kho sẵn sàng.
    let reached = if stage == "backfill" {
        "opened"
    } else {
        &stage
    };
    fs::write(directory.join(SIGNAL_FILE), reached).unwrap();
    io::stdin().read_line(&mut String::new()).unwrap();
    recorder.shutdown();
}

pub(super) fn hold_backfill_before_commit(directory: &Path, conn: &Connection) {
    if std::env::var(CHILD_STAGE).as_deref() != Ok("backfill") {
        return;
    }
    let staged: i64 = conn
        .query_row("SELECT count(*) FROM diag_outcome_updates", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(staged, 1);
    fs::write(directory.join(SIGNAL_FILE), "after_update").unwrap();
    // Luồng vẫn giữ giao dịch cho tới khi tiến trình cha ngắt tiến trình con.
    loop {
        thread::park();
    }
}

struct RunningChild(Child);

impl Drop for RunningChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn interrupt(directory: &TempDir, stage: &str, before_kill: impl FnOnce()) -> String {
    interrupt_with_timeout(directory, stage, STAGE_TIMEOUT, before_kill)
}

fn interrupt_with_timeout(
    directory: &TempDir,
    stage: &str,
    timeout: Duration,
    before_kill: impl FnOnce(),
) -> String {
    let module = module_path!().split_once("::").unwrap().1;
    let signal = directory.0.join(SIGNAL_FILE);
    if signal.exists() {
        fs::remove_file(&signal).unwrap();
    }
    fs::create_dir_all(&directory.0).unwrap();
    let stderr_path = directory.0.join("diagnostics-test-stderr");
    let mut stderr_file = fs::File::create(&stderr_path).unwrap();
    thread::scope(|scope| {
        let spawned_at = Instant::now();
        let mut child = RunningChild(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--nocapture",
                    "--exact",
                    &format!("{module}::recorder_child"),
                ])
                .env(CHILD_DIR, &directory.0)
                .env(CHILD_STAGE, stage)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut stderr = child.0.stderr.take().unwrap();
        // Đọc song song để stderr đầy không chặn con. Drop của RunningChild ngắt con trước khi đợi luồng đọc.
        let capture = scope.spawn(move || io::copy(&mut stderr, &mut stderr_file));
        let reached = wait_for(timeout, || {
            if let Some(status) = child.0.try_wait().unwrap() {
                return Some(Err(status));
            }
            fs::read_to_string(&signal)
                .ok()
                .filter(|value| !value.is_empty())
                .map(Ok)
        });
        let elapsed_ms = spawned_at.elapsed().as_millis();
        let reached = match reached {
            Ok(Ok(reached)) => reached,
            Ok(Err(status)) => {
                let stderr = capture
                    .join()
                    .unwrap()
                    .and_then(|_| fs::read(&stderr_path))
                    .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                    .unwrap_or_else(|error| format!("failed to capture child stderr: {error}"));
                panic!(
                    "child exited before its signal: stage={stage} elapsed_ms={elapsed_ms} \
                     exit_code={:?}\nchild stderr:\n{stderr}",
                    status.code(),
                );
            }
            Err(waited) => panic!(
                "child stage timed out: stage={stage} waited_ms={} elapsed_ms={elapsed_ms} \
                 signal={:?} child_status={:?} diag_runs={:?}",
                waited.as_millis(),
                fs::read_to_string(&signal),
                child.0.try_wait(),
                opened_runs(&directory.0, false),
            ),
        };
        // Ghi số đo ra log CI kể cả khi ca xanh và libtest thu đầu ra mặc định.
        let _ = writeln!(
            io::stdout().lock(),
            "diagnostics child signal: stage={stage} signal={reached} elapsed_ms={elapsed_ms}"
        );
        before_kill();
        child.0.kill().unwrap();
        assert!(!child.0.wait().unwrap().success());
        reached
    })
}

fn assert_interrupt_error(
    run: impl FnOnce() -> String + std::panic::UnwindSafe,
    parts: &[&str],
) -> String {
    let error = std::panic::catch_unwind(run).expect_err("unexpected child signal");
    let message = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .expect("expected a text panic");
    for part in parts {
        assert!(message.contains(part), "missing {part:?} in {message:?}");
    }
    message.to_owned()
}

#[test]
fn child_signal_timeout_reports_wait_state() {
    // Nghiệm thu P-C16: con còn sống nhưng không báo tín hiệu, cha chạm trần thật.
    let dir = TempDir::new();
    recorder(&dir.0).shutdown();
    let timeout = Duration::from_millis(25);
    let message = assert_interrupt_error(
        || interrupt_with_timeout(&dir, "no_signal", timeout, || {}),
        &[
            "child stage timed out",
            "stage=no_signal",
            "signal=",
            "child_status=Ok(None)",
            "diag_runs=Ok(1)",
        ],
    );
    let duration_ms = |name| {
        message
            .split_ascii_whitespace()
            .filter_map(|field| field.split_once('='))
            .find(|(key, _)| *key == name)
            .and_then(|(_, value)| value.parse::<u128>().ok())
            .unwrap_or_else(|| panic!("missing or invalid {name} in {message:?}"))
    };
    let waited_ms = duration_ms("waited_ms");
    let elapsed_ms = duration_ms("elapsed_ms");
    assert!(
        elapsed_ms >= waited_ms && waited_ms >= timeout.as_millis(),
        "invalid timeout durations: {message}"
    );
}

#[test]
fn child_exit_before_signal_reports_stderr() {
    // Nghiệm thu P-C16: buộc con thoát trước điểm báo, giữ mã thoát và stderr.
    let dir = TempDir::new();
    assert_interrupt_error(
        || interrupt(&dir, "exit_before_signal", || {}),
        &[
            "child exited before its signal",
            "stage=exit_before_signal",
            "elapsed_ms=",
            "exit_code=Some(42)",
            "forced child failure",
        ],
    );
}

fn runs(directory: &TempDir) -> Vec<(String, Option<String>)> {
    let conn = database(directory);
    conn.prepare("SELECT hex(run_id), outcome FROM diag_runs ORDER BY rowid")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn track_outcome_updates(directory: &TempDir) {
    database(directory)
        .execute_batch(
            "CREATE TABLE diag_outcome_updates (run_id BLOB NOT NULL);
             CREATE TRIGGER track_diag_outcome AFTER UPDATE OF outcome ON diag_runs
             BEGIN
                 INSERT INTO diag_outcome_updates (run_id) VALUES (NEW.run_id);
             END;",
        )
        .unwrap();
}

fn updates(directory: &TempDir, id: &str) -> i64 {
    database(directory)
        .query_row(
            "SELECT count(*) FROM diag_outcome_updates WHERE hex(run_id) = ?1",
            [id],
            |row| row.get(0),
        )
        .unwrap()
}

#[test]
fn reopening_keeps_clean_outcome() {
    // Nghiệm thu P-C10: hồi quy, xanh trên mã cũ.
    let dir = TempDir::new();
    let first = recorder(&dir.0);
    first.finish(RunOutcome::Clean);
    first.shutdown();
    track_outcome_updates(&dir);
    let clean = runs(&dir).pop().unwrap();
    assert_eq!(clean.1.as_deref(), Some("clean"));

    recorder(&dir.0).shutdown();
    let reopened = runs(&dir);
    assert_eq!(reopened[0], clean);
    assert_eq!(reopened[1].1, None);
    assert_eq!(updates(&dir, &clean.0), 0);
}

#[test]
fn closing_run_replaces_its_own_backfilled_outcome() {
    // Nghiệm thu P-C10: hồi quy cho kết cục của chính phiên A khi hai tiến trình chồng lấn.
    let dir = TempDir::new();
    let (observe, committed) = committed_batches();
    let first = Recorder::open(
        &dir.0,
        Instant::now(),
        true,
        RunKind::Cold,
        "0.1.0",
        NonZeroUsize::new(8).unwrap(),
        observe,
    );
    wait_for_commit(&committed, &first, "parent opening");
    let [original] = runs(&dir).try_into().expect("expected one diagnostics run");
    assert_eq!(original.1, None);

    let reached = interrupt(&dir, "opening", || {
        let before_close = runs(&dir);
        assert_eq!(before_close.len(), 2);
        assert_eq!(
            before_close[0],
            (original.0.clone(), Some("unknown".into()))
        );
        assert_eq!(before_close[1].1, None);

        first.finish(RunOutcome::Clean);
        first.shutdown();
        let after_close = runs(&dir);
        assert_eq!(after_close.len(), 2);
        assert_eq!(after_close[0], (original.0, Some("clean".into())));
        assert_eq!(after_close[1], before_close[1]);
    });
    assert_eq!(reached, "opening");
}

#[test]
fn reopening_records_unknown_after_interruption_while_writing() {
    // Nghiệm thu P-C10: End task sau khi Doc đã sẵn sàng sửa.
    let dir = TempDir::new();
    assert_eq!(interrupt(&dir, "writing", || {}), "writing");
    assert_interrupted_run_recovered(&dir);
}

#[test]
fn reopening_records_unknown_after_interruption_while_opening_vault() {
    // Nghiệm thu P-C10: tiến trình chết sau khi dòng phiên bền, trong khi lượt mở kho còn chờ.
    let dir = TempDir::new();
    assert_eq!(interrupt(&dir, "opening", || {}), "opening");
    assert_interrupted_run_recovered(&dir);
}

fn assert_interrupted_run_recovered(dir: &TempDir) {
    let interrupted = runs(dir).pop().unwrap();
    assert_eq!(interrupted.1, None);
    recorder(&dir.0).shutdown();
    let reopened = runs(dir);
    assert_eq!(reopened[0], (interrupted.0, Some("unknown".into())));
    assert_eq!(reopened[1].1, None);
}

#[test]
fn reopening_twice_recovers_each_interrupted_run_once() {
    // Nghiệm thu P-C10: lần thứ hai chỉ bù phiên 1, lần thứ ba chỉ bù phiên 2.
    let dir = TempDir::new();
    assert_eq!(interrupt(&dir, "writing", || {}), "writing");
    let first = runs(&dir).pop().unwrap();
    assert_eq!(first.1, None);
    track_outcome_updates(&dir);

    let mut second = String::new();
    assert_eq!(
        interrupt(&dir, "opening", || {
            let before_kill = runs(&dir);
            assert_eq!(before_kill.len(), 2);
            assert_eq!(before_kill[0], (first.0.clone(), Some("unknown".into())));
            assert_eq!(before_kill[1].1, None);
            second.clone_from(&before_kill[1].0);
            assert_ne!(second, first.0);
        }),
        "opening"
    );
    recorder(&dir.0).shutdown();
    let third = runs(&dir);
    assert_eq!(third[0], (first.0.clone(), Some("unknown".into())));
    assert_eq!(third[1], (second.clone(), Some("unknown".into())));
    assert_eq!(third[2].1, None);
    assert_eq!(updates(&dir, &first.0), 1);
    assert_eq!(updates(&dir, &second), 1);
}

#[test]
fn reopening_retries_rolled_back_outcomes_without_duplicate_updates() {
    // Nghiệm thu P-C10: ngắt trong giao dịch ghi bù, trước khi commit.
    let dir = TempDir::new();
    recorder(&dir.0).shutdown();
    let old = runs(&dir).pop().unwrap();
    track_outcome_updates(&dir);
    let reached = interrupt(&dir, "backfill", || {});
    assert_eq!(runs(&dir)[0], old);
    assert_eq!(old.1, None);
    assert_eq!(updates(&dir, &old.0), 0);

    recorder(&dir.0).shutdown();
    recorder(&dir.0).shutdown();
    let recovered = runs(&dir)[0].1.clone();
    assert_eq!(
        (
            reached.as_str(),
            recovered.as_deref(),
            updates(&dir, &old.0)
        ),
        ("after_update", Some("unknown"), 1)
    );
}

#[test]
fn reopening_recovers_all_unfinished_rows_from_existing_database() {
    // Ca kề P-C10: dữ liệu viết bằng bản cũ có thể còn nhiều dòng NULL cùng lúc.
    let dir = TempDir::new();
    recorder(&dir.0).shutdown();
    database(&dir)
        .execute(
            "INSERT INTO diag_runs (run_id, run_kind, app_version, platform, started_utc_ms)
             SELECT ?1, run_kind, app_version, platform, started_utc_ms FROM diag_runs",
            [uuid::Uuid::new_v4().as_bytes()],
        )
        .unwrap();
    let old = runs(&dir);
    assert_eq!(old.len(), 2);
    assert!(old.iter().all(|(_, outcome)| outcome.is_none()));

    recorder(&dir.0).shutdown();
    let reopened = runs(&dir);
    for ((old_id, _), (id, outcome)) in old.iter().zip(&reopened) {
        assert_eq!(id, old_id);
        assert_eq!(outcome.as_deref(), Some("unknown"));
    }
    assert_eq!(reopened[2].1, None);
}
