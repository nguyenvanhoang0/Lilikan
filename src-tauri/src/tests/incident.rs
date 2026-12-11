//! Ca P-B16 qua IPC adapter trên vùng dữ liệu tạm.

use lilikan_core::foundation::{
    n1_vault::storage::{DbFile, open_machine_file},
    n6_framework::diagnostics::RecorderCheckpoint,
};
use std::{
    fs,
    process::{Child, Command},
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
const CLOSE_TIMINGS: &str = "b16.close-timings";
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
        if self.mode == "quit-after-crash" {
            return;
        }
        if self.mode == "late-receipt" {
            // Giao dịch đang mở, chưa thể gửi xác nhận ghi bền về adapter.
            loop {
                thread::park();
            }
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
        fs::write(self.directory.join(CLOSE_TIMINGS), timings.to_string()).unwrap();
    }
}

#[test]
#[ignore = "entry point for the subprocess testing a native close request"]
fn b16_window_child() {
    let directory = PathBuf::from(std::env::var_os(DATA_DIR).unwrap());
    let mode = std::env::var(MODE).unwrap();
    let folder = directory.join("vault-files");
    let control = matches!(
        mode.as_str(),
        "await-receipt" | "saturated" | "release-slot" | "late-receipt" | "quit-after-crash"
    )
    .then(|| {
        Arc::new(RecorderControl {
            directory: directory.clone(),
            mode: mode.clone(),
            hide_called_at: OnceLock::new(),
            queue_released_at: OnceLock::new(),
            commit_pending_at: OnceLock::new(),
            commit_released_at: OnceLock::new(),
        })
    });
    let recorder = if let Some(control) = &control {
        let control = Arc::clone(control);
        let mut receives_until_pause = match mode.as_str() {
            "await-receipt" | "quit-after-crash" => 0,
            "late-receipt" => 2,
            _ => 1,
        };
        let capacity = if mode == "quit-after-crash" {
            NonZeroUsize::new(8).unwrap()
        } else {
            NonZeroUsize::MIN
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
    } else {
        Recorder::start(
            &directory,
            Instant::now(),
            true,
            RunKind::Cold,
            "0.1.0",
            NonZeroUsize::new(8).unwrap(),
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
    let mut recovery = WindowRecovery::from_defaults().unwrap();
    if let Some(control) = control {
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
            let mark =
                |mark| {
                    harness.call("cfg_diag_mark", json!({
                    "op_id": Uuid::new_v4(), "observation": { "kind": "ready", "mark": mark }
                }))["accepted"].as_bool().unwrap()
                };
            assert!(mark("first_window"));
            if control.mode == "saturated" {
                assert!(!mark("library_ready"));
            }
        }
        let app = harness._app.handle().clone();
        let outcome_timeout_ms = crate::default_parameter("chan_doan", "cho_ghi_ket_cuc_toi_da")
            .unwrap()
            .try_into()
            .unwrap();
        // Chừa thời gian phát hai sự kiện và ghi số đo trước khi con thoát.
        let probe_budget =
            Duration::from_millis(outcome_timeout_ms).saturating_sub(Duration::from_millis(50));
        recovery = recovery.with_close_observer(move |checkpoint, now| {
            if matches!(checkpoint, CloseCheckpoint::RecorderReturned) {
                let recorder_taken = app.state::<AppState>().lock_recorder().unwrap().is_none();
                control.write_close_timings(now, recorder_taken);
                return;
            }
            control.hide_called_at.set(now).unwrap();
            fs::write(control.directory.join(HIDE_CALLED), []).unwrap();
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
    }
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

#[test]
fn b16_native_close_exits_releases_the_vault_and_reports_forced_close() {
    // Ca 2 và 8: tiến trình con không cài giao diện trả lời, dùng chính sự kiện đóng của Tauri.
    exercise_exit("close", "forced_close", None);
}

#[test]
fn b16_closing_during_webview_replacement_still_runs_the_native_watchdog() {
    exercise_exit("close-during-reload", "forced_close", None);
}

#[test]
fn b16_quitting_after_three_failures_records_crash_and_releases_the_vault() {
    exercise_exit("quit-after-crash", "crash", None);
}

#[test]
fn b16_native_close_waits_for_the_recorder_receipt() {
    exercise_exit("await-receipt", "forced_close", Some(20));
}

#[test]
fn b16_native_close_exits_at_the_shared_deadline_if_the_queue_stays_full() {
    exercise_exit("saturated", "unknown", None);
}

#[test]
fn b16_native_close_records_the_outcome_if_a_slot_opens_and_the_receipt_arrives() {
    exercise_exit("release-slot", "forced_close", Some(40));
}

#[test]
fn b16_a_last_minute_slot_does_not_extend_the_native_exit_deadline() {
    exercise_exit("late-receipt", "unknown", None);
}

#[cfg(target_os = "windows")]
#[test]
fn b33_repeats_each_native_close_case_thirty_times() {
    // Nghiệm thu P-B33: vẫn dùng tiến trình con thật và các điểm giữ của từng ca.
    let cases: [fn(); 7] = [
        b16_native_close_exits_releases_the_vault_and_reports_forced_close,
        b16_closing_during_webview_replacement_still_runs_the_native_watchdog,
        b16_quitting_after_three_failures_records_crash_and_releases_the_vault,
        b16_native_close_waits_for_the_recorder_receipt,
        b16_native_close_exits_at_the_shared_deadline_if_the_queue_stays_full,
        b16_native_close_records_the_outcome_if_a_slot_opens_and_the_receipt_arrives,
        b16_a_last_minute_slot_does_not_extend_the_native_exit_deadline,
    ];
    // Dùng một luồng của bộ thử Rust như các ca riêng để runner không phải
    // chạy thêm bảy tiến trình đóng cửa sổ cùng lúc với cả bộ thử.
    let mut failed = Vec::new();
    for sample in 1..=30 {
        for (index, case) in cases.into_iter().enumerate() {
            if std::panic::catch_unwind(case).is_err() {
                failed.push((sample, index + 1));
            }
        }
    }
    assert!(failed.is_empty(), "failed (sample, case) pairs: {failed:?}");
}

fn exercise_exit(mode: &str, outcome: &str, commit_release_ms: Option<u128>) {
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("vault-files");
    fs::create_dir(&folder).unwrap();
    let spawned_at = Instant::now();
    let mut child = TestChild(
        Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "tests::incident::b16_window_child"])
            .env(DATA_DIR, directory.path())
            .env(MODE, mode)
            .spawn()
            .unwrap(),
    );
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
    let timed_out = matches!(mode, "saturated" | "late-receipt");
    let observed_hide = if timed_out || commit_release_ms.is_some() {
        wait_for(|| directory.path().join(HIDE_CALLED).is_file());
        Some(Instant::now())
    } else {
        None
    };
    let exit_wait_ms = spawned_at.elapsed().as_millis();
    wait_for(|| child.0.try_wait().unwrap().is_some());
    let exit_observed_ms = spawned_at.elapsed().as_millis();
    let elapsed = observed_hide.map(|observed| observed.elapsed().as_millis());
    assert!(child.0.wait().unwrap().success());
    let since_spawn = || {
        format!(
            "since spawn: start_close_ms={start_close_ms} exit_wait_ms={exit_wait_ms} \
             exit_observed_ms={exit_observed_ms}"
        )
    };
    let trace: serde_json::Value = if observed_hide.is_some() || mode == "quit-after-crash" {
        let path = directory.path().join(CLOSE_TIMINGS);
        let body = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{mode}: reading {path:?}: {error}; {}", since_spawn()));
        serde_json::from_str(&body).unwrap_or_else(|error| {
            panic!("{mode}: invalid close timings: {error}; {}", since_spawn())
        })
    } else {
        serde_json::Value::Null
    };
    let read_ms = |key: &str| trace[key].as_u64().map(u128::from);
    let read_required_ms = |key: &str| {
        read_ms(key).unwrap_or_else(|| {
            panic!(
                "{mode}: missing {key}; {}; since hide: {trace}",
                since_spawn()
            );
        })
    };
    if let Some(elapsed) = elapsed {
        assert!(
            elapsed < 900,
            "process exited at {elapsed} ms after observing hide"
        );
    }
    if mode == "saturated" {
        let probe = fs::read_to_string(directory.path().join(RECORDER_TAKEN)).ok();
        assert!(
            probe
                .as_deref()
                .is_some_and(|probe| probe.starts_with("entered=true ")),
            "forced close did not enter the real recorder wait at the sample: {probe:?}; {trace}"
        );
        assert!(read_ms("commit_pending_ms").is_none(), "{mode}: {trace}");
    }

    if let Some(minimum) = commit_release_ms {
        let pending = read_required_ms("commit_pending_ms");
        let released = read_required_ms("commit_released_ms");
        let returned = read_required_ms("recorder_returned_ms");
        assert!(pending < released && released >= minimum, "{mode}: {trace}");
        assert!(
            (released..400).contains(&returned),
            "{mode}: recorder returned at {returned} ms; {trace}"
        );
    }
    if timed_out {
        // Dùng mốc đơn điệu trong tiến trình con cho hai ca hết hạn. Nếu cấp lại
        // 500 ms sau khi mở chỗ, ca giữ giao dịch sẽ vượt cận trên.
        let returned = read_required_ms("recorder_returned_ms");
        assert!(
            (500..675).contains(&returned),
            "{mode}: recorder returned at {returned} ms; {trace}"
        );
        assert!(read_ms("commit_released_ms").is_none(), "{mode}: {trace}");
        if mode == "late-receipt" {
            let pending = read_required_ms("commit_pending_ms");
            assert!(
                (u128::from(LATE_SLOT_MS)..500).contains(&pending),
                "{mode}: transaction was held at {pending} ms; {trace}"
            );
        }
    }
    assert_eq!(
        read_ms("queue_released_ms").is_some(),
        matches!(mode, "release-slot" | "late-receipt"),
        "{mode}: {trace}"
    );

    let connection = rusqlite::Connection::open_with_flags(
        directory.path().join("diagnostics.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let stored: Option<String> = connection
        .query_row("SELECT outcome FROM diag_runs", [], |row| row.get(0))
        .unwrap();
    assert_eq!(
        stored.as_deref(),
        (!timed_out).then_some(outcome),
        "{mode}: {}; since hide: {trace}",
        since_spawn()
    );
    drop(connection);

    let reopened = Harness::with_picker(directory.path(), Some(folder));
    assert_eq!(reopened.open_vault()["status"], "opened");
    assert_eq!(
        reopened.call("cfg_incident_get", json!({})),
        json!({ "reloaded": 0, "previous_outcome": outcome })
    );
}
