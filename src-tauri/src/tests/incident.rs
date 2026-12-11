//! Ca P-B16 qua IPC adapter trên vùng dữ liệu tạm.

use lilikan_core::foundation::{
    n1_vault::storage::{DbFile, open_machine_file},
    n6_framework::diagnostics::RecorderCheckpoint,
};
use std::{
    fs,
    io::{self, BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    sync::{Arc, OnceLock},
    thread,
    time::Duration,
};

use tauri::Emitter;

use super::*;
use crate::window_recovery::{self, CloseCheckpoint, WindowRecovery, webview::Action};

const DATA_DIR: &str = "LILIKAN_TEST_B16_DATA";
const READY: &str = "b16.ready";
const CLOSE_ARMED: &str = "b16.close-armed";
const MODE: &str = "LILIKAN_TEST_B16_MODE";
const HIDE_CALLED: &str = "b16.hide-called";
const QUEUE_PAUSED: &str = "b16.queue-paused";
const CLOSE_TIMINGS: &str = "b16.close-timings ";
const RECORDER_TAKEN: &str = "b16.recorder-taken";
const LATE_SLOT_MS: u64 = 250;

#[test]
fn b16_reads_the_previous_outcome_without_writing() {
    let directory = tempfile::tempdir().unwrap();
    let connection = open_machine_file(directory.path(), DbFile::Diagnostics).unwrap();
    connection
        .execute(
            "INSERT INTO diag_runs (run_id, run_kind, app_version, platform, started_utc_ms, outcome)
             VALUES (?1, 'cold', '0.1.0', 'test', 0, 'forced_close')",
            [Uuid::new_v4().as_bytes().as_slice()],
        )
        .unwrap();
    let app = Harness::with_picker(directory.path(), None);

    for _ in 0..2 {
        assert_eq!(
            app.call("cfg_incident_get", json!({})),
            json!({ "reloaded": 0, "previous_outcome": "forced_close" })
        );
    }
    let row: (i64, String) = connection
        .query_row("SELECT count(*), max(outcome) FROM diag_runs", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(row, (1, "forced_close".into()));
}

#[test]
fn b16_webview_failure_reloads_and_updates_the_query_for_each_attempt() {
    let data = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(data.path(), None);
    let handle = app._app.handle();
    app._app.manage(WindowRecovery::from_defaults().unwrap());
    for attempt in [1, 2] {
        let mut applied = false;
        window_recovery::recover_webview(handle, false, |_, action| {
            assert_eq!(action, Action::Reload(attempt));
            app.webview.reload().unwrap();
            applied = true;
        });
        assert!(applied);
        assert_eq!(app.call("cfg_incident_get", json!({}))["reloaded"], attempt);
    }
    window_recovery::recover_webview(handle, false, |_, action| {
        assert_eq!(action, Action::Dialog);
    });
    assert_eq!(app.call("cfg_incident_get", json!({}))["reloaded"], 2);
    let mut applied = false;
    window_recovery::retry_webview(handle, |_, action| {
        assert_eq!(action, Action::Reload(3));
        app.webview.reload().unwrap();
        applied = true;
    });
    assert!(applied);
    assert_eq!(app.call("cfg_incident_get", json!({}))["reloaded"], 3);
}

fn sleep_until(wake_at: Instant) {
    thread::sleep(wake_at.saturating_duration_since(Instant::now()));
}

fn outcome_timeout() -> Duration {
    let millis = crate::default_parameter("chan_doan", "cho_ghi_ket_cuc_toi_da")
        .unwrap()
        .try_into()
        .unwrap();
    Duration::from_millis(millis)
}

struct RecorderControl {
    directory: PathBuf,
    mode: String,
    hide_called_at: OnceLock<Instant>,
    queue_released_at: OnceLock<Instant>,
    commit_pending_at: OnceLock<Instant>,
    commit_released_at: OnceLock<Instant>,
}

impl RecorderControl {
    fn queue_starts_full(&self) -> bool {
        matches!(
            self.mode.as_str(),
            "saturated" | "release-slot" | "late-receipt"
        )
    }

    fn pause_before_receive(&self) {
        fs::write(self.directory.join(QUEUE_PAUSED), []).unwrap();
        if self.mode == "saturated" {
            // Luồng ghi giữ nguyên một mẫu trong hàng đợi cho tới khi tiến trình thoát.
            loop {
                thread::park();
            }
        }
        let release_ms = if self.mode == "late-receipt" {
            LATE_SLOT_MS
        } else {
            20
        };
        sleep_until(*self.hide_called_at.wait() + Duration::from_millis(release_ms));
        self.queue_released_at.set(Instant::now()).unwrap();
    }

    fn pause_before_commit(&self) {
        let hide_called_at = *self
            .hide_called_at
            .get()
            .expect("outcome reached SQLite before hide");
        assert!(!self.queue_starts_full() || self.queue_released_at.get().is_some());
        let pending_at = Instant::now();
        self.commit_pending_at.set(pending_at).unwrap();
        if self.mode == "late-receipt" {
            // Giao dịch đang mở, chưa thể gửi xác nhận ghi bền về adapter.
            loop {
                thread::park();
            }
        }
        if !matches!(self.mode.as_str(), "await-receipt" | "release-slot") {
            return;
        }
        // Cha đã báo sẵn sàng trước lúc đóng. Giữ giao dịch trong tiến trình con
        // để độ trễ ghi tệp hay lịch chạy của cha không chiếm hạn chờ xác nhận.
        let release_ms = if self.queue_starts_full() { 40 } else { 20 };
        sleep_until(
            (hide_called_at + Duration::from_millis(release_ms))
                .max(pending_at + Duration::from_millis(5)),
        );
        self.commit_released_at.set(Instant::now()).unwrap();
    }

    fn write_close_timings(&self, returned_at: Instant, recorder_taken: bool) {
        let hidden_at = *self.hide_called_at.get().unwrap();
        let elapsed_ms = |at: &Instant| (*at - hidden_at).as_millis();
        let timings = json!({
            "queue_released_ms": self.queue_released_at.get().map(elapsed_ms),
            "commit_pending_ms": self.commit_pending_at.get().map(elapsed_ms),
            "commit_released_ms": self.commit_released_at.get().map(elapsed_ms),
            "recorder_returned_ms": elapsed_ms(&returned_at),
            "recorder_taken": recorder_taken,
        });
        writeln!(io::stdout().lock(), "{CLOSE_TIMINGS}{timings}").unwrap();
    }
}

#[test]
#[ignore = "entry point for the subprocess testing a native close request"]
fn b16_window_child() {
    let directory = PathBuf::from(std::env::var_os(DATA_DIR).unwrap());
    let mode = std::env::var(MODE).unwrap();
    if mode == "backfill" {
        Recorder::start(
            &directory,
            Instant::now(),
            true,
            RunKind::Cold,
            "0.1.0",
            NonZeroUsize::MIN,
        )
        .unwrap()
        .shutdown();
        return;
    }
    let folder = directory.join("vault-files");
    let control = Arc::new(RecorderControl {
        directory: directory.clone(),
        mode: mode.clone(),
        hide_called_at: OnceLock::new(),
        queue_released_at: OnceLock::new(),
        commit_pending_at: OnceLock::new(),
        commit_released_at: OnceLock::new(),
    });
    let recorder = {
        let control = Arc::clone(&control);
        let mut receives_until_pause = match mode.as_str() {
            "late-receipt" => 2,
            "saturated" | "release-slot" => 1,
            _ => 0,
        };
        let capacity = if control.queue_starts_full() || mode == "await-receipt" {
            NonZeroUsize::MIN
        } else {
            NonZeroUsize::new(8).unwrap()
        };
        Recorder::start_with_checkpoints(
            &directory,
            Instant::now(),
            true,
            RunKind::Cold,
            "0.1.0",
            capacity,
            move |checkpoint| match checkpoint {
                RecorderCheckpoint::BeforeReceive if receives_until_pause > 0 => {
                    receives_until_pause -= 1;
                    if receives_until_pause == 0 {
                        control.pause_before_receive();
                    }
                }
                RecorderCheckpoint::BeforeOutcomeCommit => control.pause_before_commit(),
                RecorderCheckpoint::BeforeReceive => {}
            },
        )
    };
    let harness = Harness::start(AppState::new(
        directory.clone(),
        Box::new(move || Some(folder.clone())),
        recorder,
    ));
    assert_eq!(harness.open_vault()["status"], "opened");
    wait_for(|| {
        rusqlite::Connection::open_with_flags(
            directory.join("diagnostics.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .and_then(|connection| {
            connection.query_row("SELECT count(*) FROM diag_runs", [], |row| {
                row.get::<_, i64>(0)
            })
        })
        .is_ok_and(|runs| runs == 1)
    });
    if mode == "late-receipt" {
        // Mẫu lặp vẫn chiếm chỗ trong hàng đợi thật. Ghi lần đầu trước hạn
        // đóng để khi mở chỗ chỉ giao dịch kết cục cần ghi dữ liệu mới.
        let sample = json!({ "op_id": Uuid::new_v4(), "observation": {
            "kind": "resume", "entry": "automatic", "requested_utc_ms": 1_765_000_000_000_i64,
            "editable_ms": 420, "first_useful_ms": null, "result": "right_doc_right_position"
        }});
        assert_eq!(
            harness.call("cfg_diag_mark", sample.clone())["accepted"],
            true
        );
        wait_for(|| directory.join(QUEUE_PAUSED).is_file());
        assert_eq!(harness.call("cfg_diag_mark", sample)["accepted"], true);
    } else if control.queue_starts_full() {
        wait_for(|| directory.join(QUEUE_PAUSED).is_file());
        let mark = |mark| {
            harness.call(
                "cfg_diag_mark",
                json!({
                    "op_id": Uuid::new_v4(), "observation": { "kind": "ready", "mark": mark }
                }),
            )["accepted"]
                .as_bool()
                .unwrap()
        };
        assert!(mark("first_window"));
        if control.mode == "saturated" {
            assert!(!mark("library_ready"));
        }
    }
    let app = harness._app.handle().clone();
    // Chừa thời gian phát hai sự kiện và ghi số đo trước khi con thoát.
    let probe_budget = outcome_timeout().saturating_sub(Duration::from_millis(50));
    let recovery = WindowRecovery::from_defaults()
        .unwrap()
        .with_close_observer(move |checkpoint, now| {
            if matches!(checkpoint, CloseCheckpoint::RecorderReturned) {
                let recorder_taken = app.state::<AppState>().lock_recorder().unwrap().is_none();
                control.write_close_timings(now, recorder_taken);
                return;
            }
            control.hide_called_at.set(now).unwrap();
            // Dấu ẩn đi qua pipe để phép ghi tệp của bộ thử không chiếm hạn SQLite.
            writeln!(io::stdout().lock(), "{HIDE_CALLED}").unwrap();
            if control.mode == "saturated" {
                let app = app.clone();
                let directory = control.directory.clone();
                thread::spawn(move || {
                    // Ca 13: cả báo nhận và kết quả đến khi luồng đóng đang chờ chỗ.
                    let cutoff = now + probe_budget;
                    let mut polls = 0;
                    let entered = loop {
                        if Instant::now() >= cutoff {
                            break false;
                        }
                        polls += 1;
                        if app.state::<AppState>().lock_recorder().unwrap().is_none() {
                            break true;
                        }
                        thread::sleep(
                            Duration::from_millis(5)
                                .min(cutoff.saturating_duration_since(Instant::now())),
                        );
                    };
                    let probe_ms = now.elapsed().as_millis();
                    if entered {
                        app.emit("lilikan://close-acknowledged", 1_u32).unwrap();
                        app.emit("lilikan://close-finished", json!({"id":1,"discard":false}))
                            .unwrap();
                    }
                    fs::write(
                        directory.join(RECORDER_TAKEN),
                        format!("entered={entered} after_hide_ms={probe_ms} polls={polls}"),
                    )
                    .unwrap();
                });
            }
        });
    harness._app.manage(recovery);
    window_recovery::listen(harness._app.handle());
    fs::write(directory.join(READY), "ready").unwrap();
    wait_for(|| directory.join(CLOSE_ARMED).is_file());
    let window = harness.webview;
    harness._app.run_return(move |app, event| {
        if matches!(event, tauri::RunEvent::Ready) {
            match mode.as_str() {
                "quit-after-crash" => {
                    for attempt in [1, 2] {
                        window_recovery::recover_webview(app, false, |_, action| {
                            assert_eq!(action, Action::Reload(attempt));
                            window.reload().unwrap();
                        });
                    }
                    window_recovery::recover_webview(app, false, |app, action| {
                        assert_eq!(action, Action::Dialog);
                        window_recovery::quit_after_crash(app);
                    });
                }
                "close-during-reload" => {
                    window_recovery::recover_webview(app, true, |_, action| {
                        // Ca 9: giữ dựng WebView ở chỗ dispatch, nhưng phát đóng qua Tauri.
                        assert_eq!(action, Action::Recreate(1));
                        window.close().unwrap();
                    });
                }
                _ => window.close().unwrap(),
            }
        }
        window_recovery::run_event(app, event);
    });
}

struct TestChild(Child);

impl Drop for TestChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !condition() {
        assert!(Instant::now() < deadline, "native close test timed out");
        thread::sleep(Duration::from_millis(10));
    }
}

fn window_child_command(directory: &Path, mode: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--ignored", "--exact", "tests::incident::b16_window_child"])
        .env(DATA_DIR, directory)
        .env(MODE, mode);
    command
}

type ExitCase = (&'static str, &'static str, Option<u128>);

const CLOSE: ExitCase = ("close", "forced_close", None);
const CLOSE_DURING_RELOAD: ExitCase = ("close-during-reload", "forced_close", None);
const QUIT_AFTER_CRASH: ExitCase = ("quit-after-crash", "crash", None);
const AWAIT_RECEIPT: ExitCase = ("await-receipt", "forced_close", Some(20));
const SATURATED: ExitCase = ("saturated", "unknown", None);
const RELEASE_SLOT: ExitCase = ("release-slot", "forced_close", Some(40));
const LATE_RECEIPT: ExitCase = ("late-receipt", "unknown", None);
const SAMPLE_COUNT: &str = "LILIKAN_TEST_B33_SAMPLES";

#[test]
fn b16_native_close_exits_releases_the_vault_and_reports_forced_close() {
    // Ca 2 và 8: tiến trình con không cài giao diện trả lời, dùng chính sự kiện đóng của Tauri.
    exercise_exit(CLOSE, &mut None);
}

#[test]
fn b16_closing_during_webview_replacement_still_runs_the_native_watchdog() {
    exercise_exit(CLOSE_DURING_RELOAD, &mut None);
}

#[test]
fn b16_quitting_after_three_failures_records_crash_and_releases_the_vault() {
    exercise_exit(QUIT_AFTER_CRASH, &mut None);
}

#[test]
fn b16_native_close_waits_for_the_recorder_receipt() {
    exercise_exit(AWAIT_RECEIPT, &mut None);
}

#[test]
fn b16_native_close_exits_at_the_shared_deadline_if_the_queue_stays_full() {
    exercise_exit(SATURATED, &mut None);
}

#[test]
fn b16_native_close_records_the_outcome_if_a_slot_opens_and_the_receipt_arrives() {
    exercise_exit(RELEASE_SLOT, &mut None);
}

#[test]
fn b16_a_last_minute_slot_does_not_extend_the_native_exit_deadline() {
    exercise_exit(LATE_RECEIPT, &mut None);
}

struct ExitTiming {
    after_recorder_ms: u128,
    after_hide_ms: u128,
}

fn report_latency(mode: &str, metric: &str, observations: impl Iterator<Item = u128>) {
    let mut values: Vec<_> = observations.collect();
    values.sort_unstable();
    let count = values.len();
    // Ghi trực tiếp vào stderr để cả lượt xanh của libtest cũng có số đo trong CI.
    let mut stderr = io::stderr().lock();
    if let Some(first) = values.first() {
        let median_twice = values[(count - 1) / 2] + values[count / 2];
        let p95 = values[(count * 95).div_ceil(100) - 1];
        let last = values[count - 1];
        writeln!(
            stderr,
            "B33_LATENCY mode={mode} metric={metric} n={count} min_ms={first} \
             median_ms={}.{} p95_ms={p95} max_ms={last} values_ms={values:?}",
            median_twice / 2,
            5 * (median_twice % 2),
        )
        .unwrap();
    } else {
        writeln!(stderr, "B33_LATENCY mode={mode} metric={metric} n=0").unwrap();
    }
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows runner latency measurement")]
fn b33_native_close_latency() {
    #[cfg(windows)]
    if std::env::var_os(SAMPLE_COUNT).is_none() {
        // Dùng cho ba lượt thu bằng chứng của P-B33 trên runner hiện có.
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::incident::b33_native_close_latency",
                "--nocapture",
            ])
            .env(SAMPLE_COUNT, "30")
            .status()
            .unwrap();
        assert!(status.success(), "Windows evidence test {status}");
        return;
    }
    let samples = match std::env::var(SAMPLE_COUNT) {
        Ok(value) if value == "30" => 30,
        Err(std::env::VarError::NotPresent) => 3,
        _ => panic!("{SAMPLE_COUNT} must be unset or 30"),
    };
    let cases = [
        CLOSE,
        CLOSE_DURING_RELOAD,
        QUIT_AFTER_CRASH,
        AWAIT_RECEIPT,
        SATURATED,
        RELEASE_SLOT,
        LATE_RECEIPT,
    ];
    // Xen kẽ các ca trên một luồng để phân bố phản ánh cùng khoảng tải của runner.
    let mut timings = cases.map(|_| Vec::with_capacity(samples));
    let mut failed = Vec::new();
    for sample in 1..=samples {
        for (case, observed) in cases.into_iter().zip(&mut timings) {
            let mut timing = None;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                exercise_exit(case, &mut timing);
            }));
            observed.extend(timing);
            if result.is_err() {
                failed.push((sample, case.0));
            }
        }
    }
    for ((mode, _, _), observed) in cases.into_iter().zip(timings) {
        report_latency(
            mode,
            "after_recorder",
            observed.iter().map(|timing| timing.after_recorder_ms),
        );
        report_latency(
            mode,
            "after_hide",
            observed.iter().map(|timing| timing.after_hide_ms),
        );
    }
    assert!(failed.is_empty(), "failed (sample, mode) pairs: {failed:?}");
}

fn exercise_exit((mode, outcome, commit_release_ms): ExitCase, timing: &mut Option<ExitTiming>) {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("vault-files");
    fs::create_dir(&folder).unwrap();
    let spawned_at = Instant::now();
    let mut child = TestChild(
        window_child_command(directory.path(), mode)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stdout = child.0.stdout.take().unwrap();
    let observer = thread::spawn(move || {
        let mut hidden_at = None;
        let mut trace = None;
        for line in BufReader::new(stdout).lines() {
            let line = line.unwrap();
            if line == HIDE_CALLED {
                hidden_at = Some(Instant::now());
            } else if let Some(timing) = line.strip_prefix(CLOSE_TIMINGS) {
                trace = Some(serde_json::from_str::<Value>(timing).unwrap());
            }
        }
        (hidden_at, trace, Instant::now())
    });
    wait_for(|| directory.path().join(READY).is_file());

    let app = Harness::with_picker(directory.path(), Some(folder.clone()));
    let locked = app
        .invoke(
            "vault_open",
            json!({ "op_id": Uuid::new_v4(), "vault_folder": null }),
        )
        .unwrap_err();
    assert_eq!(locked["code"], "vault.locked");
    drop(app);
    let start_close_ms = spawned_at.elapsed().as_millis();
    fs::write(directory.path().join(CLOSE_ARMED), []).unwrap();
    wait_for(|| child.0.try_wait().unwrap().is_some());
    let exit_observed_at = Instant::now();
    let status = child.0.wait().unwrap();
    let (hidden_at, trace, pipe_closed_at) = observer.join().unwrap();
    let exit_observed_ms = (exit_observed_at - spawned_at).as_millis();
    let pipe_closed_ms = (pipe_closed_at - spawned_at).as_millis();
    let trace = trace.unwrap_or_else(|| {
        panic!("{mode}: no recorder trace; start_close_ms={start_close_ms} exit_observed_ms={exit_observed_ms}")
    });
    let hidden_at = hidden_at.expect("child did not report hide");
    let elapsed = (exit_observed_at - hidden_at).as_millis();
    let deadline_ms = outcome_timeout().as_millis();
    let detail = || {
        format!(
            "{mode}: deadline_ms={deadline_ms} start_close_ms={start_close_ms} \
             exit_observed_ms={exit_observed_ms} pipe_closed_ms={pipe_closed_ms} \
             exit_after_hide_ms={elapsed}; since child hide: {trace}"
        )
    };
    let read_ms = |key: &str| trace[key].as_u64().map(u128::from);
    let returned = read_ms("recorder_returned_ms").expect("child did not report recorder return");
    // Hai thời lượng lấy dấu ẩn làm gốc. Lưu phép đo trước mọi kiểm tra kết cục.
    *timing = Some(ExitTiming {
        after_recorder_ms: elapsed.saturating_sub(returned),
        after_hide_ms: elapsed,
    });
    assert!(status.success(), "child {status}; {}", detail());
    assert!(elapsed < 900, "{}", detail());
    assert_eq!(trace["recorder_taken"], true, "{}", detail());
    let timed_out = returned >= deadline_ms;
    let pending = read_ms("commit_pending_ms");
    let released = read_ms("commit_released_ms");
    if mode == "saturated" {
        let probe = fs::read_to_string(directory.path().join(RECORDER_TAKEN)).ok();
        assert!(
            probe
                .as_deref()
                .is_some_and(|probe| probe.starts_with("entered=true ")),
            "forced close did not enter the real recorder wait at the sample: {probe:?}; {}",
            detail()
        );
        assert!(pending.is_none(), "{}", detail());
    }
    if matches!(mode, "saturated" | "late-receipt") {
        assert!(timed_out && released.is_none(), "{}", detail());
    }
    if timed_out {
        // Nếu cấp lại hạn sau khi mở chỗ, ca giữ giao dịch vượt cận này.
        assert!(returned < 675, "{}", detail());
    } else {
        assert!(pending.is_some_and(|at| at <= returned), "{}", detail());
    }
    if mode == "late-receipt"
        && let Some(pending) = pending
    {
        assert!(pending >= u128::from(LATE_SLOT_MS), "{}", detail());
    }
    if let Some(minimum) = commit_release_ms {
        if let Some(released) = released {
            assert!(
                pending.is_some_and(|at| at < released)
                    && released >= minimum
                    && released <= returned,
                "{}",
                detail()
            );
        } else {
            assert!(timed_out, "{}", detail());
        }
    }
    assert_eq!(
        read_ms("queue_released_ms").is_some(),
        matches!(mode, "release-slot" | "late-receipt"),
        "{}",
        detail()
    );

    let connection = rusqlite::Connection::open_with_flags(
        directory.path().join("diagnostics.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let (run_id, stored): (Vec<u8>, Option<String>) = connection
        .query_row("SELECT run_id, outcome FROM diag_runs", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(
        stored.as_deref(),
        (!timed_out).then_some(outcome),
        "{}",
        detail()
    );
    drop(connection);

    let reopened = Harness::with_picker(directory.path(), Some(folder));
    assert_eq!(reopened.open_vault()["status"], "opened");
    let previous_outcome = if timed_out { "unknown" } else { outcome };
    assert_eq!(
        reopened.call("cfg_incident_get", json!({})),
        json!({ "reloaded": 0, "previous_outcome": previous_outcome }),
        "{}",
        detail()
    );
    if timed_out {
        // Luồng ghi của lần mở mới ghi bù đúng dòng cũ theo P-C10.
        let mut backfill = TestChild(
            window_child_command(directory.path(), "backfill")
                .stdout(Stdio::null())
                .spawn()
                .unwrap(),
        );
        wait_for(|| backfill.0.try_wait().unwrap().is_some());
        assert!(backfill.0.wait().unwrap().success(), "{}", detail());
        let connection = rusqlite::Connection::open_with_flags(
            directory.path().join("diagnostics.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let backfilled: Option<String> = connection
            .query_row(
                "SELECT outcome FROM diag_runs WHERE run_id = ?1",
                [&run_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(backfilled.as_deref(), Some("unknown"), "{}", detail());
    }
}
