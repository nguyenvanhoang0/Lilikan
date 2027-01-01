//! Ca P-B16 qua IPC adapter trên vùng dữ liệu tạm.

use lilikan_core::foundation::{
    n1_vault::storage::{DbFile, open_machine_file},
    n6_framework::diagnostics::RecorderCheckpoint,
};
use std::{
    fs,
    io::{self, BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, OnceLock},
    thread,
    time::Duration,
};

use tauri::Emitter;

use super::*;
use crate::window_recovery::{self, CloseCheckpoint, WindowRecovery, webview::Action};

#[path = "reopen/navigation.rs"]
pub(super) mod desktop_navigation;
#[path = "reopen/wait.rs"]
pub(super) mod desktop_wait;

#[cfg(windows)]
use super::reopen::clock as desktop_clock;
use desktop_wait::{
    LATE_OBSERVATION, LIMIT, Reading, Signal, WINDOWS_WEBVIEW_STARTUP_LIMIT, wait_until,
};

const DATA_DIR: &str = "LILIKAN_TEST_B16_DATA";
const READY: &str = "b16.ready";
const CLOSE_ARMED: &str = "b16.close-armed";
const FIXTURE_ENTERED: &str = "b16.fixture-entered";
const HARNESS_STARTED: &str = "b16.harness-started";
const VAULT_OPENED: &str = "b16.vault-opened";
const RUN_RECORDED: &str = "b16.run-recorded";
const HOLD_SETUP: &str = "b52-hold-setup";
#[cfg(windows)]
const WEBVIEW_REQUESTED: &str = "b16.webview-requested";
#[cfg(windows)]
const WEBVIEW_BUILT: &str = "b16.webview-built";
#[cfg(windows)]
const WEBVIEW_FAILED: &str = "b16.webview-failed";
#[cfg(windows)]
const WEBVIEW_LOADED: &str = "b16.webview-loaded";
const ARM_OBSERVED: &str = "b16.arm-observed";
const MODE: &str = "LILIKAN_TEST_B16_MODE";
const RETURN_AT_US: &str = "LILIKAN_TEST_B35_RETURN_AT_US";
const HOLD_CONFIRMED: &str = "LILIKAN_TEST_B52_HOLD_CONFIRMED";
const WRITER_TRACE: &str = "LILIKAN_B52_WRITER_TRACE";
const WRITER_HOLD_ENTERED: &str = "b52_writer_hold_entered";
const HIDE_CALLED: &str = "b16.hide-called";
const QUEUE_PAUSED: &str = "b16.queue-paused";
const CLOSE_TIMINGS: &str = "b16.close-timings ";
const EXIT_CHECKPOINT: &str = "b35.exit-checkpoint ";
const RECORDER_CONFIRMED: &str = "recorder_confirmed";
const RECORDER_WAIT_WITNESSED: &str = "b52_recorder_wait_witnessed";
const LATE_SLOT_MS: u64 = 250;
#[cfg(windows)]
const MAIN_BUSY_DURATION: Duration = Duration::from_secs(1);

#[test]
fn b16_reads_the_previous_outcome_without_writing() {
    let directory = tempfile::tempdir().unwrap();
    let connection =
        open_machine_file(directory.path().join("diagnostics"), DbFile::Diagnostics).unwrap();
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

// Nghiệm thu P-G42 ca 9, 10, 11, 14: sự kiện giả đi qua đúng bộ xử lý của adapter, với hạn rút ngắn.
#[test]
fn g42_an_unresponsive_page_is_reopened_only_when_it_stays_silent() {
    // Bộ ghi chẩn đoán chỉ mở được một lần mỗi tiến trình, nên ca có tiến trình riêng.
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::incident::g42_unresponsive_child",
            "--ignored",
        ])
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
#[ignore = "entry point for the subprocess that owns the diagnostics recorder"]
fn g42_unresponsive_child() {
    const LIMIT: Duration = Duration::from_millis(150);
    const GRACE: Duration = Duration::from_millis(100);
    let data = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(data.path(), None);
    let handle = app._app.handle();
    *handle.state::<AppState>().lock_recorder().unwrap() = Recorder::start(
        data.path(),
        Instant::now(),
        true,
        RunKind::Cold,
        "0.1.0",
        std::num::NonZeroUsize::new(8).unwrap(),
    );
    app._app.manage(
        WindowRecovery::from_defaults()
            .unwrap()
            .with_hang_limits(LIMIT, GRACE),
    );
    window_recovery::listen(handle);
    let (sender, actions) = std::sync::mpsc::channel();
    let report = || {
        let sender = sender.clone();
        window_recovery::webview_unresponsive(handle, move |_, action| {
            sender.send(action).unwrap();
        });
    };

    // Trang bận rồi trả lời: cả hai mốc hẹn trôi qua mà không có việc gì.
    report();
    handle
        .emit("lilikan://window-activation-acknowledged", 1)
        .unwrap();
    assert!(actions.recv_timeout((LIMIT + GRACE) * 3).is_err());

    // Trang im: sự kiện lặp không thêm lượt; mỗi đợt một lượt, hết lượt thì ra hộp.
    for expected in [Action::Recreate(1), Action::Recreate(2), Action::Dialog] {
        let started = Instant::now();
        report();
        report();
        let action = actions.recv_timeout(desktop_wait::LIMIT).unwrap();
        assert_eq!(action, expected);
        assert!(started.elapsed() >= LIMIT + GRACE);
        assert!(actions.recv_timeout((LIMIT + GRACE) * 2).is_err());
        if action != Action::Dialog {
            window_recovery::finish_replacement(handle);
        }
    }
    assert_eq!(app.call("cfg_incident_get", json!({}))["reloaded"], 2);

    handle.state::<AppState>().finish_recorder();
    let samples: (i64, String) = open_machine_file(
        data.path().join("diagnostics"),
        DbFile::Diagnostics,
    )
    .unwrap()
    .query_row(
        "SELECT count(*), max(result_code) FROM diag_samples WHERE sample_kind = 'ui_recovery'",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap();
    assert_eq!(samples, (2, "unresponsive_reload".into()));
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
    return_at: Option<Duration>,
    armed_at: OnceLock<Instant>,
    hide_called_at: OnceLock<Instant>,
    queue_released_at: OnceLock<Instant>,
    commit_pending_at: OnceLock<Instant>,
    commit_released_at: OnceLock<Instant>,
    outcome_batch_returned_at: OnceLock<Instant>,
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
        let released_at = Instant::now();
        self.queue_released_at.set(released_at).unwrap();
        self.trace_writer("b52_writer_woke", released_at);
    }

    fn pause_before_commit(&self) {
        let hide_called_at = *self
            .hide_called_at
            .get()
            .expect("outcome reached SQLite before hide");
        assert!(!self.queue_starts_full() || self.queue_released_at.get().is_some());
        let pending_at = Instant::now();
        self.commit_pending_at.set(pending_at).unwrap();
        self.trace_writer(WRITER_HOLD_ENTERED, pending_at);
        if matches!(
            self.mode.as_str(),
            "late-receipt" | "close-timeout" | "close-busy"
        ) {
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

    /// Mốc của luồng ghi ở `release-slot`, chỉ khi ca xin theo dõi. Luồng ghi bị giữ tới
    /// sau lúc ẩn nên mọi mốc đều có gốc thời gian.
    fn trace_writer(&self, name: &str, at: Instant) {
        if self.mode == RELEASE_SLOT.0
            && [HOLD_CONFIRMED, WRITER_TRACE]
                .iter()
                .any(|key| std::env::var_os(key).is_some())
        {
            self.write_exit_checkpoint(name, at);
        }
    }

    fn write_close_timings(&self, returned_at: Instant, recorder_taken: bool) {
        let hidden_at = *self.hide_called_at.get().unwrap();
        let elapsed_ms = |at: &Instant| (*at - hidden_at).as_millis();
        let timings = json!({
            "hide_since_arm_us": (hidden_at - *self.armed_at.get().unwrap()).as_micros(),
            "queue_released_ms": self.queue_released_at.get().map(elapsed_ms),
            "commit_pending_ms": self.commit_pending_at.get().map(elapsed_ms),
            "commit_released_ms": self.commit_released_at.get().map(elapsed_ms),
            "outcome_batch_returned_ms": self.outcome_batch_returned_at.get().map(elapsed_ms),
            "recorder_returned_ms": elapsed_ms(&returned_at),
            "recorder_returned_us": returned_at.duration_since(hidden_at).as_micros(),
            "recorder_taken": recorder_taken,
        });
        writeln!(io::stdout().lock(), "{CLOSE_TIMINGS}{timings}").unwrap();
    }

    fn write_exit_checkpoint(&self, name: &str, at: Instant) {
        let elapsed = at.duration_since(*self.hide_called_at.get().unwrap());
        writeln!(
            io::stdout().lock(),
            "{EXIT_CHECKPOINT}{name} {}",
            elapsed.as_micros()
        )
        .unwrap();
    }
}

#[test]
#[ignore = "entry point for the subprocess testing a native close request"]
fn b16_window_child() {
    #[cfg(windows)]
    super::reopen::job::await_enrollment();
    let directory = PathBuf::from(std::env::var_os(DATA_DIR).unwrap());
    let mode = std::env::var(MODE).unwrap();
    publish_close_marker(&directory.join(FIXTURE_ENTERED));
    if mode == "b52-exit-101" {
        writeln!(io::stderr().lock(), "injected startup exit").unwrap();
        std::process::exit(101);
    }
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
        return_at: std::env::var(RETURN_AT_US)
            .ok()
            .map(|micros| Duration::from_micros(micros.parse().unwrap())),
        armed_at: OnceLock::new(),
        hide_called_at: OnceLock::new(),
        queue_released_at: OnceLock::new(),
        commit_pending_at: OnceLock::new(),
        commit_released_at: OnceLock::new(),
        outcome_batch_returned_at: OnceLock::new(),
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
        // Ở `release-slot`, lô đầu là mẫu chiếm chỗ, lô sau là kết cục.
        let mut batch = "sample";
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
                RecorderCheckpoint::BeforeReceive => {
                    // Sau lô kết cục, bộ ghi đã thử gửi xác nhận nếu commit thành công.
                    if control.commit_pending_at.get().is_some() {
                        control.outcome_batch_returned_at.get_or_init(Instant::now);
                    } else if batch == "sample" {
                        control.trace_writer("b52_sample_written", Instant::now());
                        batch = "outcome";
                    }
                }
                RecorderCheckpoint::BatchReceived => {
                    control.trace_writer(&format!("b52_{batch}_received"), Instant::now());
                }
                RecorderCheckpoint::BeforeBegin => {
                    control.trace_writer(&format!("b52_{batch}_begin"), Instant::now());
                }
            },
        )
    };
    let state = AppState::new(
        directory.clone(),
        Box::new(move || Some(folder.clone())),
        recorder,
    );
    #[cfg(windows)]
    if mode == CLOSE_BUSY.0 {
        return run_busy_native_close(state, &control);
    }
    let harness = Harness::start(state);
    publish_close_marker(&directory.join(HARNESS_STARTED));
    assert_eq!(harness.open_vault()["status"], "opened");
    publish_close_marker(&directory.join(VAULT_OPENED));
    if mode == HOLD_SETUP {
        loop {
            thread::park();
        }
    }
    wait_for(|| {
        rusqlite::Connection::open_with_flags(
            directory.join("diagnostics/diagnostics.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .and_then(|connection| {
            connection.query_row("SELECT count(*) FROM diag_runs", [], |row| {
                row.get::<_, i64>(0)
            })
        })
        .is_ok_and(|runs| runs == 1)
    });
    publish_close_marker(&directory.join(RUN_RECORDED));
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
    arm_close(&harness._app, &control);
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

fn observe_close<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    control: Arc<RecorderControl>,
) -> WindowRecovery {
    // Chừa thời gian phát hai sự kiện và ghi số đo trước khi con thoát.
    let probe_budget = outcome_timeout().saturating_sub(Duration::from_millis(50));
    WindowRecovery::from_defaults()
        .unwrap()
        .with_close_observer(move |checkpoint, now| {
            match checkpoint {
                CloseCheckpoint::HideCalled => {}
                CloseCheckpoint::RecorderConfirmed => {
                    if let Some(return_at) = control.return_at {
                        control.write_exit_checkpoint(RECORDER_CONFIRMED, now);
                        let target = *control.hide_called_at.get().unwrap() + return_at;
                        // Giữ đúng chỗ adapter sắp trả, sau khi bộ ghi đã xác nhận commit.
                        sleep_until(target - Duration::from_millis(16));
                        while Instant::now() < target {
                            std::hint::spin_loop();
                        }
                        if let Some(path) = std::env::var_os(HOLD_CONFIRMED) {
                            control
                                .write_exit_checkpoint("b52_adapter_hold_entered", Instant::now());
                            let held_at =
                                control.hide_called_at.get().unwrap().elapsed().as_micros();
                            fs::write(path, held_at.to_string()).unwrap();
                            control.write_exit_checkpoint("b52_hold_ack_written", Instant::now());
                            loop {
                                thread::park();
                            }
                        }
                    }
                    return;
                }
                CloseCheckpoint::RecorderReturned => {
                    let recorder_taken = app.state::<AppState>().lock_recorder().unwrap().is_none();
                    return control.write_close_timings(now, recorder_taken);
                }
                CloseCheckpoint::DestroyEntered => {
                    return control.write_exit_checkpoint("destroy_entered", now);
                }
                CloseCheckpoint::DestroyReturned => {
                    return control.write_exit_checkpoint("destroy_returned", now);
                }
                CloseCheckpoint::BeforeExit => {
                    return control.write_exit_checkpoint("before_exit", now);
                }
            }
            control.hide_called_at.set(now).unwrap();
            // Dấu ẩn đi qua pipe để phép ghi tệp của bộ thử không chiếm hạn SQLite.
            writeln!(io::stdout().lock(), "{HIDE_CALLED}").unwrap();
            #[cfg(windows)]
            if control.mode == CLOSE_BUSY.0 {
                let app = app.clone();
                let control = Arc::clone(&control);
                thread::spawn(move || {
                    app.run_on_main_thread(move || {
                        let started = Instant::now();
                        control.write_exit_checkpoint("main_busy_started", started);
                        sleep_until(started + MAIN_BUSY_DURATION);
                        control.write_exit_checkpoint("main_busy_returned", Instant::now());
                    })
                    .unwrap();
                });
            }
            if control.mode == "saturated" {
                let app = app.clone();
                let control = Arc::clone(&control);
                thread::spawn(move || {
                    // Ca 13: cả báo nhận và kết quả đến khi luồng đóng đang chờ chỗ.
                    let cutoff = now + probe_budget;
                    let entered = loop {
                        if Instant::now() >= cutoff {
                            break false;
                        }
                        if app.state::<AppState>().lock_recorder().unwrap().is_none() {
                            break true;
                        }
                        thread::sleep(
                            Duration::from_millis(5)
                                .min(cutoff.saturating_duration_since(Instant::now())),
                        );
                    };
                    let witnessed_at = Instant::now();
                    if entered {
                        app.emit("lilikan://close-acknowledged", 1_u32).unwrap();
                        app.emit("lilikan://close-finished", json!({"id":1,"discard":false}))
                            .unwrap();
                    }
                    // Báo qua pipe: ghi tệp có thể chưa xong nội dung khi con thoát ở hạn 500 ms.
                    let name = if entered {
                        RECORDER_WAIT_WITNESSED
                    } else {
                        "b52_recorder_wait_missed"
                    };
                    control.write_exit_checkpoint(name, witnessed_at);
                });
            }
        })
}

fn arm_close<R: tauri::Runtime>(app: &tauri::App<R>, control: &Arc<RecorderControl>) {
    app.manage(observe_close(app.handle().clone(), Arc::clone(control)));
    window_recovery::listen(app.handle());
    publish_close_marker(&control.directory.join(READY));
    wait_for(|| control.directory.join(CLOSE_ARMED).is_file());
    control.armed_at.set(Instant::now()).unwrap();
    writeln!(io::stdout().lock(), "{ARM_OBSERVED}").unwrap();
}

#[cfg(windows)]
fn run_busy_native_close(state: AppState, control: &Arc<RecorderControl>) {
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    context.config_mut().build.dev_url = None;
    let app = tauri::Builder::default()
        .any_thread()
        .build(context)
        .unwrap();
    let folder = state.pick_folder();
    let folder = folder.as_deref().and_then(Path::to_str);
    let result = crate::vault::open_vault(&state, open_request(folder)).unwrap();
    assert!(matches!(result, crate::vault::VaultOpenRes::Opened { .. }));
    assert!(app.manage(state));
    let loaded = control.directory.join(WEBVIEW_LOADED);
    publish_close_marker(&control.directory.join(WEBVIEW_REQUESTED));
    let window = tauri::WebviewWindowBuilder::new(
        &app,
        "main",
        tauri::WebviewUrl::External("about:blank".parse().unwrap()),
    )
    .data_directory(control.directory.join("webview"))
    .on_page_load(move |_, payload| {
        if payload.event() == tauri::webview::PageLoadEvent::Finished {
            publish_close_marker(&loaded);
        }
    })
    .build()
    .unwrap_or_else(|error| {
        writeln!(
            io::stderr().lock(),
            "close-busy WebView creation failed: {error:#}"
        )
        .unwrap();
        publish_close_marker(&control.directory.join(WEBVIEW_FAILED));
        panic!("close-busy WebView creation failed");
    });
    publish_close_marker(&control.directory.join(WEBVIEW_BUILT));
    arm_close(&app, control);
    app.run_return(move |app, event| {
        if matches!(event, tauri::RunEvent::Ready) {
            window.close().unwrap();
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

fn wait_for(condition: impl FnMut() -> bool) {
    assert!(poll_until(condition), "native close test timed out");
}

fn poll_until(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + desktop_wait::LIMIT;
    while !condition() {
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(desktop_wait::TICK);
    }
    true
}

fn wait_for_ready(
    mode: &str,
    sample: &str,
    window: std::ops::Range<Duration>,
    now: impl Fn() -> Duration,
    mut pause: impl FnMut(Duration),
    mut written: impl FnMut() -> Option<Duration>,
    mut inspect: impl FnMut() -> Reading,
) -> Result<(), String> {
    let start = window.start;
    let relative = |at: Duration| at.saturating_sub(start);
    let outcome = wait_until(
        start,
        window.end,
        &now,
        &mut pause,
        || written().map_or(Signal::Unwritten, |at| Signal::Written(relative(at))),
        || vec![inspect()],
    )
    .map_err(|mut failure| {
        let observation = LATE_OBSERVATION;
        #[cfg(windows)]
        let observation = if mode == CLOSE_BUSY.0 && desktop_wait::measure_startup() {
            desktop_wait::RUNNER_LATE_OBSERVATION
        } else {
            observation
        };
        failure.observe_late(
            || relative(now()),
            &mut pause,
            || written().map(relative),
            observation,
        );
        failure
    });
    #[cfg(windows)]
    if desktop_wait::measure_startup() {
        desktop_wait::trace_startup(
            mode,
            READY,
            window.end.saturating_sub(start),
            outcome.as_ref().err().map(Box::as_ref),
            &inspect(),
        );
    }
    outcome.map_err(|failure| format!("{mode} {sample} waiting for READY: {failure}"))
}

#[cfg(windows)]
fn close_clock() -> Duration {
    desktop_clock::now()
}

#[cfg(not(windows))]
fn close_clock() -> Duration {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

fn close_reading(mode: &str, start: Duration, elapsed: Duration) -> Reading {
    Reading {
        role: mode.into(),
        elapsed,
        started_at: start,
        prepared: None,
        prepared_seen: None,
        ready: None,
        ready_signal: None,
        ready_signal_seen: None,
        prepares: true,
        job: None,
        startup: Default::default(),
        exit: None,
        stderr: None,
    }
}

fn publish_close_marker(path: &Path) {
    #[cfg(windows)]
    desktop_clock::publish(path);
    #[cfg(not(windows))]
    fs::write(path, []).unwrap();
}

fn read_close_marker(path: &Path) -> Option<Duration> {
    #[cfg(windows)]
    return desktop_clock::read(path);
    #[cfg(not(windows))]
    path.is_file().then(close_clock)
}

/// Mốc của đoạn từ vào fixture tới `READY`, µs từ lúc sinh con.
fn setup_stages(directory: &Path, launched: Duration) -> String {
    [HARNESS_STARTED, VAULT_OPENED, RUN_RECORDED, QUEUE_PAUSED]
        .map(|name| {
            let path = directory.join(name);
            // Mốc hàng đợi chỉ là tệp rỗng, không mang giờ.
            let at = read_close_marker(&path).map(|at| at.saturating_sub(launched).as_micros());
            format!("{name}={:?} exists={}", at, path.is_file())
        })
        .join(", ")
}

/// Lấy ngăn xếp của con còn sống khi quá hạn `READY`, trước khi `TestChild` dọn nó.
#[cfg(windows)]
fn capture_late_child(child: &mut Child, launched: Duration) {
    use super::reopen::stack;
    if let Some(debugger) = std::env::var_os(stack::DEBUGGER)
        && child.try_wait().unwrap().is_none()
    {
        stack::begin(debugger, child.id(), launched).join().unwrap();
    }
}

struct StartupMarkers {
    ready: PathBuf,
    entered: PathBuf,
    stderr: PathBuf,
    #[cfg(windows)]
    webview: [PathBuf; 4],
}

impl StartupMarkers {
    fn new(directory: &Path) -> Self {
        Self {
            ready: directory.join(READY),
            entered: directory.join(FIXTURE_ENTERED),
            stderr: directory.join("stderr"),
            #[cfg(windows)]
            webview: [
                WEBVIEW_REQUESTED,
                WEBVIEW_BUILT,
                WEBVIEW_FAILED,
                WEBVIEW_LOADED,
            ]
            .map(|marker| directory.join(marker)),
        }
    }

    fn snapshot(&self, child: &mut Child, progress: &mut Reading) -> Reading {
        let launched = progress.started_at;
        let relative = |at: Duration| at.saturating_sub(launched);
        let mark = |path: &Path| read_close_marker(path).map(relative);
        progress.startup.fixture_entered = progress
            .startup
            .fixture_entered
            .or_else(|| mark(&self.entered));
        #[cfg(windows)]
        {
            let [requested, built, failed, loaded] = &self.webview;
            progress.startup.webview_requested = mark(requested);
            progress.startup.webview_built = mark(built);
            progress.startup.webview_failed = mark(failed);
            progress.startup.webview_loaded = mark(loaded);
        }
        let written = mark(&self.ready);
        let status = child.try_wait().unwrap();
        let age = relative(close_clock());
        if progress.prepared.is_none() {
            progress.prepared = written;
            progress.prepared_seen = written.map(|_| age);
            progress.ready = written;
        }
        progress.elapsed = age;
        progress.exit = status.map(|status| (age, status.code(), false));
        progress.stderr = status.map(|_| self.stderr.clone());
        progress.clone()
    }
}

#[cfg(windows)]
#[path = "incident_warmup.rs"]
mod warmup;

#[path = "incident_startup_test.rs"]
mod startup_test;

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
const CLOSE_TIMEOUT: ExitCase = ("close-timeout", "unknown", None);
#[cfg(windows)]
const CLOSE_BUSY: ExitCase = ("close-busy", "unknown", None);
const CLOSE_DURING_RELOAD: ExitCase = ("close-during-reload", "forced_close", None);
const QUIT_AFTER_CRASH: ExitCase = ("quit-after-crash", "crash", None);
const AWAIT_RECEIPT: ExitCase = ("await-receipt", "forced_close", Some(20));
const SATURATED: ExitCase = ("saturated", "unknown", None);
const RELEASE_SLOT: ExitCase = ("release-slot", "forced_close", Some(40));
const LATE_RECEIPT: ExitCase = ("late-receipt", "unknown", None);
const SAMPLE_COUNT: &str = "LILIKAN_TEST_B33_SAMPLES";
const DEFAULT_CLOSE_SAMPLES: usize = 3;
const MAX_SAMPLE_REPLACEMENTS: usize = 3;
const MEASURED_READY_LIMIT: Duration = if cfg!(windows) {
    WINDOWS_WEBVIEW_STARTUP_LIMIT
} else {
    LIMIT
};

#[test]
fn b16_native_close_exits_releases_the_vault_and_reports_forced_close() {
    // Ca 2 và 8: tiến trình con không cài giao diện trả lời, dùng chính sự kiện đóng của Tauri.
    exercise_single_exit(CLOSE, 1);
}

#[test]
fn b16_closing_during_webview_replacement_still_runs_the_native_watchdog() {
    exercise_single_exit(CLOSE_DURING_RELOAD, 1);
}

#[test]
fn b16_quitting_after_three_failures_records_crash_and_releases_the_vault() {
    exercise_single_exit(QUIT_AFTER_CRASH, 1);
}

#[test]
fn b16_native_close_waits_for_the_recorder_receipt() {
    exercise_single_exit(AWAIT_RECEIPT, 1);
}

#[test]
fn b16_native_close_exits_at_the_shared_deadline_if_the_queue_stays_full() {
    exercise_single_exit(SATURATED, 1);
}

#[test]
fn b16_native_close_records_the_outcome_if_a_slot_opens_and_the_receipt_arrives() {
    exercise_exit_requiring_commit_coverage(RELEASE_SLOT);
}

#[test]
fn b16_a_last_minute_slot_does_not_extend_the_native_exit_deadline() {
    exercise_exit_requiring_commit_coverage(LATE_RECEIPT);
}

fn exercise_exit_requiring_commit_coverage(case: ExitCase) {
    assert!(
        (1..=DEFAULT_CLOSE_SAMPLES).any(|index| exercise_single_exit(case, index)),
        "{}: no sample covered the SQLite receipt path",
        case.0,
    );
}

#[derive(Debug)]
struct ExitTiming {
    after_recorder_ms: u128,
    after_hide_ms: u128,
    stages: ExitStages,
    #[cfg(windows)]
    after_hide_lower_ms: u128,
    #[cfg(windows)]
    recorder_returned_us: u128,
    #[cfg(windows)]
    recorder_confirmed_us: Option<u128>,
    #[cfg(windows)]
    before_exit_us: Option<u128>,
}

#[derive(Clone, Copy, Debug)]
struct ExitStages {
    recorder_to_destroy_us: Option<u128>,
    destroy_us: Option<u128>,
    destroy_to_exit_us: Option<u128>,
    exit_to_parent_ms: Option<u128>,
}

type StageMetric = (&'static str, fn(ExitStages) -> Option<u128>);

fn report_latency(
    output: &mut impl Write,
    mode: &str,
    metric: &str,
    observations: impl Iterator<Item = u128>,
) {
    let mut values: Vec<_> = observations.collect();
    values.sort_unstable();
    let count = values.len();
    let median_twice = values[(count - 1) / 2] + values[count / 2];
    let p95 = values[(count * 95).div_ceil(100) - 1];
    writeln!(
        output,
        "B33_LATENCY mode={mode} metric={metric} n={count} min_ms={} \
         median_ms={}.{} p95_ms={p95} max_ms={} values_ms={values:?}",
        values[0],
        median_twice / 2,
        5 * (median_twice % 2),
        values[count - 1],
    )
    .unwrap();
}

fn report_case_latency(
    output: &mut impl Write,
    mode: &str,
    samples: &[ExitSample],
    measurement: bool,
) -> bool {
    let retried = samples.iter().filter(|sample| sample.retries > 0).count();
    writeln!(
        output,
        "B33_EXIT_RETRIES mode={mode} samples={} retried_samples={retried}",
        samples.len()
    )
    .unwrap();
    let mut excluded = 0;
    for (index, sample) in samples.iter().enumerate() {
        sample.report_retries(output, mode, index + 1);
        excluded += usize::from(sample.attempts.is_empty())
            + sample
                .attempts
                .iter()
                .filter(|a| a.timing.is_none())
                .count();
    }
    if excluded > 0 {
        writeln!(output, "B33_LATENCY_EXCLUDED mode={mode} n={excluded}").unwrap();
    }
    // Cận dưới quyết định đo lại. Phân bố luôn lấy cận trên của mọi lượt hợp lệ,
    // kể cả lượt vượt cận trước khi đo lại và lượt cuối của mẫu đỏ.
    let observations: Vec<_> = samples
        .iter()
        .flat_map(|sample| &sample.attempts)
        .filter_map(|attempt| attempt.timing.as_ref())
        .collect();
    if observations.is_empty() {
        if measurement {
            writeln!(
                output,
                "B33_LATENCY_MISSING mode={mode}: missing measurements"
            )
            .unwrap();
        }
        return !measurement;
    }
    report_latency(
        output,
        mode,
        "after_recorder",
        observations.iter().map(|timing| timing.after_recorder_ms),
    );
    report_latency(
        output,
        mode,
        "after_hide",
        observations.iter().map(|timing| timing.after_hide_ms),
    );
    let stage_metrics: [StageMetric; 4] = [
        ("recorder_to_destroy", |stages| {
            stages.recorder_to_destroy_us.map(|us| us / 1_000)
        }),
        ("destroy", |stages| stages.destroy_us.map(|us| us / 1_000)),
        ("destroy_to_exit", |stages| {
            stages.destroy_to_exit_us.map(|us| us / 1_000)
        }),
        ("exit_to_parent", |stages| stages.exit_to_parent_ms),
    ];
    for (metric, measure) in stage_metrics {
        let values: Vec<_> = observations
            .iter()
            .filter_map(|timing| measure(timing.stages))
            .collect();
        if !values.is_empty() {
            report_latency(output, mode, metric, values.into_iter());
        }
    }
    true
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows runner latency measurement")]
fn b33_native_close_latency() {
    // Nghiệm thu P-B33: đo thời gian thoát và kiểm độ phủ đường chờ SQLite.
    let measurement = match std::env::var(SAMPLE_COUNT) {
        Ok(value) if value == "30" => true,
        Err(std::env::VarError::NotPresent) => false,
        _ => panic!("{SAMPLE_COUNT} must be unset or 30"),
    };
    let samples = if measurement {
        30
    } else {
        DEFAULT_CLOSE_SAMPLES
    };
    let cases = [
        CLOSE,
        CLOSE_TIMEOUT,
        #[cfg(windows)]
        CLOSE_BUSY,
        CLOSE_DURING_RELOAD,
        QUIT_AFTER_CRASH,
        AWAIT_RECEIPT,
        SATURATED,
        RELEASE_SLOT,
        LATE_RECEIPT,
    ];
    // Xen kẽ các ca trên một luồng để phân bố phản ánh cùng khoảng tải của runner.
    let mut timings = cases.map(|_| Vec::with_capacity(samples));
    let mut commit_coverage = cases.map(|_| 0);
    let mut failed = Vec::new();
    for sample in 1..=samples {
        for ((case, observed), covered) in cases
            .into_iter()
            .zip(&mut timings)
            .zip(&mut commit_coverage)
        {
            let mut attempt_group = ExitSample::default();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                exercise_exit(case, sample, &mut attempt_group, MEASURED_READY_LIMIT)
            }));
            observed.push(attempt_group);
            match result {
                Ok(hit) => *covered += usize::from(hit),
                Err(_) => failed.push((sample, case.0)),
            }
        }
    }
    let retried = timings
        .iter()
        .flatten()
        .filter(|sample| sample.retries > 0)
        .count();
    writeln!(
        io::stderr().lock(),
        "B33_EXIT_RETRIES total_samples={} retried_samples={retried}",
        cases.len() * samples
    )
    .unwrap();
    let mut missing_measurements = Vec::new();
    for ((mode, _, _), observed) in cases.into_iter().zip(timings) {
        // Ghi trực tiếp vào stderr để cả lượt xanh của libtest cũng có số đo trong CI.
        let mut stderr = io::stderr().lock();
        if !report_case_latency(&mut stderr, mode, &observed, measurement) {
            missing_measurements.push(mode);
        }
    }
    let missing_coverage: Vec<_> = cases
        .into_iter()
        .zip(commit_coverage)
        .filter(|(case, _)| matches!(case.0, "late-receipt" | "release-slot"))
        .filter_map(|(case, covered)| {
            writeln!(
                io::stderr().lock(),
                "B33_SQLITE_COVERAGE mode={} n={covered}",
                case.0
            )
            .unwrap();
            (covered == 0).then_some(case.0)
        })
        .collect();
    assert!(
        failed.is_empty() && missing_coverage.is_empty() && missing_measurements.is_empty(),
        "failed (sample, mode) pairs: {failed:?}; missing SQLite receipt coverage: \
         {missing_coverage:?}; missing measurements: {missing_measurements:?}"
    );
}

#[cfg(windows)]
#[test]
fn b35_release_slot_exits_on_the_confirmed_receipt() {
    // Nghiệm thu P-B35, ca 4–5: hồi quy, đo lượt adapter trả ở hai mốc trước hạn.
    let mut pairs = Vec::new();
    for pair in 1..=3 {
        let later = sample_release_slot_at(499, pair);
        let earlier = sample_release_slot_at(480, pair);
        let (early_exit, late_exit) = earlier.before_exit_us.zip(later.before_exit_us).unwrap();
        assert!(
            early_exit < late_exit && early_exit < outcome_timeout().as_micros(),
            "the adapter did not start exiting on receipt: early={earlier:?}; late={later:?}"
        );
        if earlier.after_hide_ms < later.after_hide_lower_ms {
            writeln!(
                io::stderr().lock(),
                "B35_RELEASE_SLOT early={earlier:?}; late={later:?}"
            )
            .unwrap();
            return;
        }
        pairs.push((earlier, later));
    }
    panic!("parent did not observe the 480 ms case exiting before the 499 ms case: {pairs:?}");
}

#[cfg(windows)]
fn sample_release_slot_at(target_ms: u64, pair: usize) -> ExitTiming {
    let mut attempts = Vec::new();
    for index in 1..=3 {
        let mut sample = ExitSample::default();
        let target = Duration::from_micros(target_ms * 1_000 + 100);
        let probe = ExitProbe::release_slot(pair, index, target, None);
        let outcome = sample.measure(|| try_exercise_exit_with_return(RELEASE_SLOT, &probe));
        sample.report_retries(&mut io::stderr().lock(), RELEASE_SLOT.0, index);
        if let Some(timing) = sample.attempts.pop().unwrap().timing
            && let Some(confirmed_us) = timing.recorder_confirmed_us
        {
            if outcome == Ok(true)
                && confirmed_us < u128::from(target_ms * 1_000)
                && timing.recorder_returned_us / 1_000 == u128::from(target_ms)
            {
                return timing;
            }
            attempts.push((Some(confirmed_us), Some(timing.recorder_returned_us)));
        } else {
            attempts.push((None, None));
        }
    }
    panic!(
        "no confirmed release-slot receipt at {target_ms} ms; (confirm, return) us: {attempts:?}"
    );
}

#[derive(Clone, Copy)]
struct CommitWait {
    returned: u128,
    deadline: u128,
    queue_released: Option<u128>,
    pending: Option<u128>,
    released: Option<u128>,
    batch_returned: Option<u128>,
}

impl CommitWait {
    fn receipt_before_deadline(self) -> bool {
        self.returned < self.deadline || self.batch_returned.is_some_and(|at| at < self.deadline)
    }

    fn held_through_deadline(self) -> bool {
        self.pending.is_some_and(|at| at < self.deadline) && self.released.is_none()
    }
}

fn check_commit_hold(
    (mode, _, minimum): ExitCase,
    wait: CommitWait,
    timed_out: bool,
    detail: &impl Fn() -> String,
) -> bool {
    assert_eq!(
        wait.queue_released.is_some(),
        matches!(mode, "release-slot" | "late-receipt"),
        "{}",
        detail()
    );
    if let (Some(opened), Some(pending)) = (wait.queue_released, wait.pending) {
        assert!(opened <= pending, "{}", detail());
    }
    if mode == "late-receipt" {
        assert!(timed_out && wait.released.is_none(), "{}", detail());
        return wait.held_through_deadline();
    }
    if let Some(minimum) = minimum {
        if let Some(released) = wait.released {
            assert!(
                wait.pending.is_some_and(|at| at < released) && released >= minimum,
                "{}",
                detail()
            );
            if !timed_out {
                assert!(
                    released < wait.deadline && released <= wait.returned,
                    "{}",
                    detail()
                );
                return mode == RELEASE_SLOT.0;
            }
        } else {
            assert!(timed_out, "{}", detail());
        }
    }
    false
}

#[test]
fn b33_receipt_coverage_requires_late_transaction_before_original_deadline() {
    // Nghiệm thu P-B33: trace lượt duyệt và hai mốc kề hạn.
    for (pending, covered) in [(None, false), (Some(499), true), (Some(500), false)] {
        let wait = CommitWait {
            returned: 514,
            deadline: 500,
            queue_released: Some(250),
            pending,
            released: None,
            batch_returned: None,
        };
        let detail = || format!("late-receipt commit pending at {pending:?}");
        assert_eq!(
            check_receipt(wait, None, "forced_close", &detail),
            ReceiptOutcome::TimedOut
        );
        assert_eq!(
            check_commit_hold(LATE_RECEIPT, wait, true, &detail),
            covered
        );
    }
}

#[test]
fn b33_receipt_coverage_requires_durable_release_slot_receipt() {
    // Nghiệm thu P-B33: ca 11 cần nhả giao dịch và có xác nhận ghi bền.
    let cases = [
        (None, None, None, None, false),
        (Some(30), Some(40), None, None, false),
        (Some(30), Some(40), None, Some("forced_close"), false),
        (Some(30), Some(40), Some(499), Some("forced_close"), true),
        (Some(30), Some(40), Some(500), Some("forced_close"), false),
    ];
    for (pending, released, batch_returned, stored, covered) in cases {
        let wait = CommitWait {
            returned: 502,
            deadline: 500,
            queue_released: Some(20),
            pending,
            released,
            batch_returned,
        };
        let detail = || {
            format!(
                "release-slot commit at {pending:?} released at {released:?}, outcome {stored:?}"
            )
        };
        let receipt = check_receipt(wait, stored, "forced_close", &detail);
        let hit = match receipt {
            ReceiptOutcome::Confirmed => check_commit_hold(RELEASE_SLOT, wait, false, &detail),
            ReceiptOutcome::TimedOut => check_commit_hold(RELEASE_SLOT, wait, true, &detail),
            ReceiptOutcome::Inconclusive => false,
        };
        assert_eq!(hit, covered);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReceiptOutcome {
    Confirmed,
    TimedOut,
    Inconclusive,
}

fn check_receipt(
    wait: CommitWait,
    stored: Option<&str>,
    expected: &str,
    detail: &impl Fn() -> String,
) -> ReceiptOutcome {
    if wait.receipt_before_deadline() {
        assert_eq!(
            stored,
            Some(expected),
            "timely receipt requires the durable outcome; {}",
            detail()
        );
        assert!(
            wait.pending.is_some_and(|at| at < wait.deadline),
            "{}",
            detail()
        );
        ReceiptOutcome::Confirmed
    } else if stored.is_some() {
        ReceiptOutcome::Inconclusive
    } else {
        // Mốc adapter luôn có; lô chưa trả tại mốc đó cũng chưa trả trước hạn.
        // Nếu cấp lại hạn sau khi mở chỗ, ca giữ giao dịch vượt cận này.
        assert!(wait.returned < 675, "{}", detail());
        ReceiptOutcome::TimedOut
    }
}

fn release_slot_fixture(batch_returned: u128, returned: u128) -> CommitWait {
    CommitWait {
        returned,
        deadline: 500,
        queue_released: Some(20),
        pending: Some(30),
        released: Some(40),
        batch_returned: Some(batch_returned),
    }
}

fn require_sample_evidence(mut exercise: impl FnMut() -> Result<bool, String>) -> bool {
    let mut replacements = 0;
    loop {
        match exercise() {
            Ok(covered) => return covered,
            Err(detail) => {
                assert!(
                    replacements < MAX_SAMPLE_REPLACEMENTS,
                    "insufficient evidence after {replacements} replacements; {detail}"
                );
                replacements += 1;
                writeln!(
                    io::stderr().lock(),
                    "B33_SAMPLE_INCONCLUSIVE replacement={replacements}/{MAX_SAMPLE_REPLACEMENTS}; {detail}"
                )
                .unwrap();
            }
        }
    }
}

#[test]
fn b33_receipt_case_01_batch_before_deadline_confirms_at_adapter_boundary() {
    let wait = release_slot_fixture(499, 500);
    let detail = || "release-slot: batch=499 adapter=500".into();
    assert_eq!(
        check_receipt(wait, Some("forced_close"), "forced_close", &detail),
        ReceiptOutcome::Confirmed
    );
    assert!(check_commit_hold(RELEASE_SLOT, wait, false, &detail));
}

#[test]
fn b33_receipt_case_02_timely_batch_covers_release_slot_with_late_adapter() {
    let wait = release_slot_fixture(499, 505);
    let detail = || "release-slot: batch=499 adapter=505".into();
    assert_eq!(
        check_receipt(wait, Some("forced_close"), "forced_close", &detail),
        ReceiptOutcome::Confirmed
    );
    assert!(check_commit_hold(RELEASE_SLOT, wait, false, &detail));
}

#[test]
fn b33_receipt_case_03_durable_outcome_at_deadline_is_inconclusive() {
    let wait = release_slot_fixture(500, 502);
    assert_eq!(
        check_receipt(wait, Some("forced_close"), "forced_close", &|| {
            "release-slot: batch=500 adapter=502".into()
        }),
        ReceiptOutcome::Inconclusive
    );
}

#[test]
fn b33_receipt_case_04_no_outcome_at_deadline_requires_backfill_without_coverage() {
    let wait = release_slot_fixture(500, 502);
    let detail = || "release-slot: batch=500 adapter=502".into();
    assert_eq!(
        check_receipt(wait, None, "forced_close", &detail),
        ReceiptOutcome::TimedOut
    );
    assert!(!check_commit_hold(RELEASE_SLOT, wait, true, &detail));
}

#[test]
fn b33_receipt_case_05_both_late_without_outcome_require_backfill() {
    let wait = release_slot_fixture(520, 521);
    let detail = || "release-slot: batch=520 adapter=521".into();
    assert_eq!(
        check_receipt(wait, None, "forced_close", &detail),
        ReceiptOutcome::TimedOut
    );
    assert!(!check_commit_hold(RELEASE_SLOT, wait, true, &detail));
}

#[test]
#[should_panic(expected = "timely receipt requires the durable outcome")]
fn b33_receipt_case_06_timely_receipt_without_durable_outcome_fails() {
    let wait = release_slot_fixture(480, 482);
    check_receipt(wait, None, "forced_close", &|| {
        "release-slot: batch=480 adapter=482".into()
    });
}

#[test]
fn b33_receipt_case_07_late_receipt_covers_a_held_transaction() {
    let wait = CommitWait {
        released: None,
        ..release_slot_fixture(520, 521)
    };
    let detail = || "late-receipt: pending=30 batch=520 adapter=521".into();
    assert_eq!(
        check_receipt(wait, None, "unknown", &detail),
        ReceiptOutcome::TimedOut
    );
    assert!(check_commit_hold(LATE_RECEIPT, wait, true, &detail));
}

#[test]
fn b33_receipt_case_08_late_receipt_without_pending_does_not_cover_sqlite() {
    let wait = CommitWait {
        pending: None,
        released: None,
        ..release_slot_fixture(520, 521)
    };
    let detail = || "late-receipt: no pending, batch=520 adapter=521".into();
    assert_eq!(
        check_receipt(wait, None, "unknown", &detail),
        ReceiptOutcome::TimedOut
    );
    assert!(!check_commit_hold(LATE_RECEIPT, wait, true, &detail));
}

#[test]
fn b33_receipt_case_09_fails_after_three_inconclusive_replacements() {
    let mut attempts = 0;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        require_sample_evidence(|| {
            attempts += 1;
            let wait = release_slot_fixture(500, 502);
            let detail = || "release-slot: batch=500 adapter=502".into();
            if check_receipt(wait, Some("forced_close"), "forced_close", &detail)
                == ReceiptOutcome::Inconclusive
            {
                Err(detail())
            } else {
                Ok(false)
            }
        })
    }));
    assert_eq!(attempts, 4);
    let error = result.unwrap_err();
    assert!(
        error
            .downcast_ref::<String>()
            .unwrap()
            .contains("insufficient evidence")
    );
}

#[test]
fn b33_receipt_case_10_empty_measurement_reports_missing_data() {
    let mut output = Vec::new();
    assert!(!report_case_latency(&mut output, CLOSE.0, &[], true));
    let report = String::from_utf8(output).unwrap();
    assert!(report.contains("B33_EXIT_RETRIES mode=close samples=0 retried_samples=0"));
    assert!(report.contains("B33_LATENCY_MISSING mode=close: missing measurements"));
}

fn simulated_exit(elapsed_ms: u128) -> (ExitAttempt, Result<bool, String>) {
    let stages = ExitStages {
        recorder_to_destroy_us: Some(4_000),
        destroy_us: Some(385_000),
        destroy_to_exit_us: Some(4_000),
        exit_to_parent_ms: Some(elapsed_ms - 899),
    };
    let timing = ExitTiming {
        after_recorder_ms: elapsed_ms - 506,
        after_hide_ms: elapsed_ms,
        stages,
        #[cfg(windows)]
        after_hide_lower_ms: elapsed_ms,
        #[cfg(windows)]
        recorder_returned_us: 506_000,
        #[cfg(windows)]
        recorder_confirmed_us: None,
        #[cfg(windows)]
        before_exit_us: Some(899_000),
    };
    (
        ExitAttempt {
            elapsed_ms,
            timing: Some(timing),
            detail: exit_detail(&format!("close: exit_after_hide_ms={elapsed_ms}"), stages),
            child_running: false,
            checkpoints: Default::default(),
            receipt: None,
        },
        Ok(true),
    )
}

#[test]
fn b35_remeasures_the_same_sample_without_losing_the_slow_reading() {
    // Ca 6: đỏ trên mã cũ ngay khi gặp 905 ms. Dừng ở lần đạt đầu tiên.
    let mut sample = ExitSample::default();
    let mut readings = [905, 899].into_iter();
    assert_eq!(
        sample.measure(|| simulated_exit(readings.next().unwrap())),
        Ok(true)
    );
    assert_eq!(readings.len(), 0);
    let mut output = Vec::new();
    assert!(report_case_latency(&mut output, CLOSE.0, &[sample], true));
    let report = String::from_utf8(output).unwrap();
    assert!(report.contains("mode=close samples=1 retried_samples=1"));
    assert!(
        report.contains("mode=close sample=1 retries=1 readings_ms=[905, 899] (mẫu đã đo lại)")
    );
    assert!(
        report.contains("metric=after_hide n=2 min_ms=899 median_ms=902.0 p95_ms=905 max_ms=905")
    );
}

#[test]
fn b35_exit_after_runner_bound_reports_all_stages() {
    // Ca 6: hai lần đo lại đều ngoài cận, báo cả ba số và chặng cuối.
    let mut sample = ExitSample::default();
    let mut readings = [900, 4_999, 905].into_iter();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sample.measure(|| simulated_exit(readings.next().unwrap()))
    }))
    .unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("outside supported runner timing (expected exit before 900 ms); close: exit_after_hide_ms=905"));
    assert!(message.contains("ExitStages { recorder_to_destroy_us: Some(4000), destroy_us: Some(385000), destroy_to_exit_us: Some(4000), exit_to_parent_ms: Some(6) }"));
    assert!(message.contains("readings_ms=[900, 4999, 905]"));
    assert_eq!(sample.retries, 2);
    let mut output = Vec::new();
    assert!(report_case_latency(&mut output, CLOSE.0, &[sample], true));
    let report = String::from_utf8(output).unwrap();
    assert!(report.contains("retries=2 readings_ms=[900, 4999, 905]"));
    assert!(report.contains("metric=after_hide n=3 min_ms=900 median_ms=905.0 p95_ms=4999"));
}

#[test]
fn b35_hard_limit_stops_even_during_a_retry() {
    for mut readings in [vec![5_000], vec![900, 5_000], vec![900, 901, 5_001]] {
        let mut sample = ExitSample::default();
        let expected = readings.len();
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sample.measure(|| simulated_exit(readings.remove(0)))
        }))
        .unwrap_err();
        assert!(
            failure
                .downcast_ref::<String>()
                .unwrap()
                .contains("hard exit limit 5000 ms reached")
        );
        assert_eq!(sample.attempts.len(), expected);
        assert_eq!(sample.retries, expected - 1);
    }
}

#[test]
fn b35_uses_the_lower_bound_and_accepts_the_second_retry() {
    let mut sample = ExitSample::default();
    let mut readings = [900, 905, 899].into_iter();
    let coverage = sample.measure(|| {
        let (mut attempt, _) = simulated_exit(readings.next().unwrap());
        attempt.timing.as_mut().unwrap().after_hide_ms += 8;
        (attempt, Ok(false))
    });
    assert_eq!(coverage, Ok(false));
    assert_eq!(sample.retries, 2);
    assert_eq!(sample.readings(), [900, 905, 899]);
}

#[test]
fn b35_inconclusive_receipt_does_not_reset_the_retry_budget() {
    let mut sample = ExitSample::default();
    let mut readings = [900, 905, 910, 899].into_iter();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        require_sample_evidence(|| {
            sample.measure(|| {
                let elapsed = readings.next().unwrap();
                let (mut attempt, coverage) = simulated_exit(elapsed);
                if elapsed == 905 {
                    attempt.timing = None;
                    return (attempt, Err("missing SQLite receipt".into()));
                }
                (attempt, coverage)
            })
        })
    }))
    .unwrap_err();
    assert!(
        failure
            .downcast_ref::<String>()
            .unwrap()
            .contains("readings_ms=[900, 905, 910]")
    );
    assert_eq!(readings.len(), 1);
    let mut output = Vec::new();
    assert!(report_case_latency(&mut output, CLOSE.0, &[sample], true));
    let report = String::from_utf8(output).unwrap();
    assert!(report.contains("B33_LATENCY_EXCLUDED mode=close n=1"));
    assert!(report.contains("metric=after_hide n=2 min_ms=900 median_ms=905.0 p95_ms=910"));
}

/// Lượt có mọi bằng chứng ghi nhưng con không báo `before_exit`.
fn simulated_exit_without_checkpoint(elapsed_ms: u128) -> (ExitAttempt, Result<bool, String>) {
    let (mut attempt, coverage) = simulated_exit(elapsed_ms);
    let (timing, coverage) = require_exit_checkpoint(None, attempt.timing.take(), coverage);
    attempt.timing = timing;
    (attempt, coverage)
}

// Nghiệm thu P-B89, ca 7: thiếu `before_exit` thì không biết con chậm trước hay sau mốc đó.
#[test]
fn b89_07_exit_without_its_checkpoint_is_inconclusive() {
    let fast = || simulated_exit_without_checkpoint(899);
    let slow = || simulated_exit_without_checkpoint(4_999);
    for attempt in [fast, slow] {
        let (attempt, coverage) = attempt();
        assert!(
            attempt.timing.is_none(),
            "it must not enter the distribution"
        );
        assert!(coverage.unwrap_err().contains("before_exit"));
    }

    // Thay mẫu được, nhưng không quá ba lần.
    let mut runs = 0;
    let mut sample = ExitSample::default();
    assert!(require_sample_evidence(|| {
        sample.measure(|| {
            runs += 1;
            if runs <= 3 {
                fast()
            } else {
                simulated_exit(899)
            }
        })
    }));
    assert_eq!(runs, 4);
    let failure = std::panic::catch_unwind(|| {
        let mut sample = ExitSample::default();
        require_sample_evidence(|| sample.measure(fast))
    })
    .unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    assert!(message.contains("insufficient evidence after 3 replacements"));

    // Thoát chậm vẫn đỏ: thiếu mốc không nới cận hay trần cứng.
    for elapsed in [4_999, 5_000] {
        assert!(
            std::panic::catch_unwind(|| {
                let mut sample = ExitSample::default();
                require_sample_evidence(|| {
                    sample.measure(|| simulated_exit_without_checkpoint(elapsed))
                })
            })
            .is_err(),
            "{elapsed}"
        );
    }

    // Có mốc thì giữ nguyên, và lý do thiếu bằng chứng có trước không bị thay.
    let (attempt, coverage) = simulated_exit(899);
    let (timing, coverage) = require_exit_checkpoint(Some(1), attempt.timing, coverage);
    assert!(timing.is_some());
    assert_eq!(coverage, Ok(true));
    let earlier = Err("missing SQLite receipt".to_owned());
    assert_eq!(
        require_exit_checkpoint(None, None, earlier.clone()).1,
        earlier
    );
}

/// Lượt đúng cận nhưng thiếu bằng chứng SQLite, như ca `b35_inconclusive_receipt_…`.
fn simulated_inconclusive_exit(elapsed_ms: u128) -> (ExitAttempt, Result<bool, String>) {
    let (mut attempt, _) = simulated_exit(elapsed_ms);
    attempt.timing = None;
    (attempt, Err("missing SQLite receipt".into()))
}

/// Chạy một mẫu qua đúng đường của `exercise_exit`: thay mẫu thiếu bằng chứng rồi đo lại.
/// Số âm là lượt thiếu bằng chứng.
fn run_sample(readings: &[i64]) -> (ExitSample, usize, Result<bool, String>) {
    let mut sample = ExitSample::default();
    let mut remaining = readings.iter().copied();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        require_sample_evidence(|| {
            sample.measure(|| {
                let reading = remaining.next().unwrap();
                let elapsed = u128::from(reading.unsigned_abs());
                if reading < 0 {
                    simulated_inconclusive_exit(elapsed)
                } else {
                    simulated_exit(elapsed)
                }
            })
        })
    }))
    .map_err(|failure| failure.downcast_ref::<String>().unwrap().clone());
    (sample, remaining.len(), result)
}

#[test]
fn b35_inconclusive_replacements_count_against_an_open_retry() {
    // Vòng 1 #159, Chặn 1: khi mẫu đang đo lại, lượt thay thế vì thiếu bằng chứng
    // cũng là lượt đo lại. Ngân sách hai lần thuộc mẫu, không đặt lại.
    let (sample, left, result) = run_sample(&[905, -899, -899, 899]);
    let failure = result.unwrap_err();
    assert!(failure.contains("insufficient evidence"), "{failure}");
    assert!(failure.contains("readings_ms=[905, 899, 899]"), "{failure}");
    assert_eq!((sample.retries, left), (2, 1));

    // Lùi một bước: lượt thứ ba kết luận được và đúng cận thì xanh.
    let (sample, left, result) = run_sample(&[905, -899, 899]);
    assert_eq!(result, Ok(true));
    assert_eq!(
        (sample.retries, sample.readings(), left),
        (2, vec![905, 899, 899], 0)
    );

    // Lượt thứ ba vượt cận: đỏ vì ngoài cận, không thay thế thêm.
    let (sample, left, result) = run_sample(&[905, -899, 905, 899]);
    let failure = result.unwrap_err();
    assert!(
        failure.contains("outside supported runner timing"),
        "{failure}"
    );
    assert_eq!((sample.retries, left), (2, 1));

    // Thay thế trước khi có lượt vượt cận vẫn theo P-B33, không trừ ngân sách đo lại.
    let (sample, left, result) = run_sample(&[-899, 905, 899]);
    assert_eq!(result, Ok(true));
    assert_eq!(
        (sample.retries, sample.readings(), left),
        (1, vec![899, 905, 899], 0)
    );
}

#[test]
fn b35_hard_limit_while_waiting_for_the_child_is_reported_in_the_sample() {
    // Vòng 1 #159, Chặn 2: con còn sống ở 5.000 ms sau lúc ẩn. Lượt đó vào mẫu
    // (≥ 5.000 ms, không vào phân bố) rồi ca đỏ ngay, kể cả khi đang đo lại.
    let hidden_at = Instant::now()
        .checked_sub(Duration::from_millis(5_000))
        .unwrap();
    for (before, retries) in [(vec![], 0), (vec![905], 1), (vec![900, 901], 2)] {
        let mut sample = ExitSample::default();
        let mut before_limit = before.clone().into_iter();
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sample.measure(|| match before_limit.next() {
                Some(elapsed) => simulated_exit(elapsed),
                None => {
                    let waited = wait_for_child_exit(|| false, || Some(hidden_at))
                        .unwrap()
                        .unwrap();
                    hard_limit_attempt("close: child still running".into(), waited)
                }
            })
        }))
        .unwrap_err();
        let message = failure.downcast_ref::<String>().unwrap();
        assert!(
            message.contains("hard exit limit 5000 ms reached"),
            "{message}"
        );
        assert_eq!(
            (sample.attempts.len(), sample.retries),
            (before.len() + 1, retries)
        );
        let mut output = Vec::new();
        assert_eq!(
            report_case_latency(&mut output, CLOSE.0, &[sample], true),
            !before.is_empty()
        );
        let report = String::from_utf8(output).unwrap();
        let prefix = before
            .iter()
            .map(|reading| format!("{reading}, "))
            .collect::<String>();
        assert!(
            report.contains(&format!(
                "B33_EXIT_SAMPLE mode=close sample=1 retries={retries} readings_ms=[{prefix}≥"
            )),
            "{report}"
        );
        assert!(report.contains("(hard limit)"), "{report}");
        assert!(
            report.contains("B33_LATENCY_EXCLUDED mode=close n=1"),
            "{report}"
        );
        if !before.is_empty() {
            assert!(
                report.contains(&format!("metric=after_hide n={} ", before.len())),
                "{report}"
            );
        }
    }
}

#[test]
fn b33_receipt_accepts_a_conclusive_third_replacement() {
    let mut attempts = 0;
    let covered = require_sample_evidence(|| {
        attempts += 1;
        if attempts == 4 {
            Ok(true)
        } else {
            Err("release-slot: batch=500 adapter=502".into())
        }
    });
    assert!(covered);
    assert_eq!(attempts, 4);
}

#[test]
fn b33_receipt_accepts_timely_adapter_when_batch_has_not_reported() {
    let wait = CommitWait {
        batch_returned: None,
        ..release_slot_fixture(499, 499)
    };
    let detail = || "release-slot: batch unobserved, adapter=499".into();
    assert_eq!(
        check_receipt(wait, Some("forced_close"), "forced_close", &detail),
        ReceiptOutcome::Confirmed
    );
    assert!(check_commit_hold(RELEASE_SLOT, wait, false, &detail));
}

struct ExitAttempt {
    elapsed_ms: u128,
    timing: Option<ExitTiming>,
    detail: String,
    /// Con còn sống ở trần cứng: `elapsed_ms` chỉ là cận dưới, báo dạng `≥`.
    child_running: bool,
    /// Mốc con đã báo, µs từ lúc ẩn.
    checkpoints: serde_json::Map<String, Value>,
    /// Kết quả phép thử xác nhận ghi; `None` khi ca dừng trước phép thử này.
    receipt: Option<ReceiptOutcome>,
}

#[derive(Default)]
struct ExitSample {
    attempts: Vec<ExitAttempt>,
    retries: usize,
}

const EXIT_BOUND_MS: u128 = 900;
const EXIT_HARD_LIMIT_MS: u128 = 5_000;
const MAX_EXIT_RETRIES: usize = 2;

impl ExitSample {
    fn readings(&self) -> Vec<u128> {
        self.attempts.iter().map(|a| a.elapsed_ms).collect()
    }

    /// Mọi số đo theo thứ tự, lượt con còn sống ở trần cứng in `≥`.
    fn readings_text(&self) -> String {
        let readings: Vec<_> = self
            .attempts
            .iter()
            .map(|a| {
                if a.child_running {
                    format!("≥{}", a.elapsed_ms)
                } else {
                    a.elapsed_ms.to_string()
                }
            })
            .collect();
        format!("[{}]", readings.join(", "))
    }

    fn report_retries(&self, output: &mut impl Write, mode: &str, index: usize) {
        // Trần cứng là lý do đỏ nên ưu tiên nhãn này, kể cả khi đã đo lại.
        let label = if self
            .attempts
            .last()
            .is_some_and(|a| a.elapsed_ms >= EXIT_HARD_LIMIT_MS)
        {
            "hard limit"
        } else if self.retries > 0 {
            "mẫu đã đo lại"
        } else {
            return;
        };
        writeln!(
            output,
            "B33_EXIT_SAMPLE mode={mode} sample={index} retries={} readings_ms={} ({label})",
            self.retries,
            self.readings_text()
        )
        .unwrap();
    }

    fn measure(
        &mut self,
        mut run: impl FnMut() -> (ExitAttempt, Result<bool, String>),
    ) -> Result<bool, String> {
        loop {
            // Mỗi lượt chạy cả kiểm tra kết cục, ghi bù và mở lại kho. Không bắt lỗi để đo lại.
            let (attempt, coverage) = run();
            self.attempts.push(attempt);
            let current = self.attempts.last().unwrap();
            assert!(
                current.elapsed_ms < EXIT_HARD_LIMIT_MS,
                "hard exit limit {EXIT_HARD_LIMIT_MS} ms reached; {}; readings_ms={}",
                current.detail,
                self.readings_text()
            );
            let within_bound = current.elapsed_ms < EXIT_BOUND_MS;
            // Mẫu chưa từng vượt cận: lượt thiếu bằng chứng trả về để
            // `require_sample_evidence` thay mẫu theo P-B33.
            if within_bound && (self.retries == 0 || coverage.is_ok()) {
                return coverage;
            }
            // Mẫu đang đo lại: mọi lượt chưa kết luận, kể cả lượt thay thế vì thiếu
            // bằng chứng SQLite, trừ vào ngân sách hai lần của mẫu (Chặn 1, vòng 1 #159).
            if self.retries >= MAX_EXIT_RETRIES {
                let current = self.attempts.last().unwrap();
                match coverage {
                    Err(reason) if within_bound => panic!(
                        "insufficient evidence after {MAX_EXIT_RETRIES} exit retries; {reason}; readings_ms={}",
                        self.readings_text()
                    ),
                    _ => panic!(
                        "outside supported runner timing (expected exit before {EXIT_BOUND_MS} ms); {}; readings_ms={}",
                        current.detail,
                        self.readings_text()
                    ),
                }
            }
            self.retries += 1;
            if let Err(reason) = coverage {
                writeln!(
                    io::stderr().lock(),
                    "B35_RETRY_INCONCLUSIVE retry={}/{MAX_EXIT_RETRIES}; {reason}",
                    self.retries
                )
                .unwrap();
            }
        }
    }
}

fn exercise_single_exit(case: ExitCase, index: usize) -> bool {
    let mut sample = ExitSample::default();
    let covered = exercise_exit(case, index, &mut sample, LIMIT);
    sample.report_retries(&mut io::stderr().lock(), case.0, index);
    covered
}

fn exercise_exit(
    case: ExitCase,
    index: usize,
    sample: &mut ExitSample,
    ready_limit: Duration,
) -> bool {
    let probe = ExitProbe {
        run: format!("sample={index}"),
        return_at: None,
        hold_after_confirmation: None,
        ready_limit,
    };
    require_sample_evidence(|| sample.measure(|| try_exercise_exit_with_return(case, &probe)))
}

/// Chờ tiến trình con thoát. Trả số ms đã chờ kể từ mốc ẩn nếu con còn sống ở trần cứng.
fn wait_for_child_exit(
    mut exited: impl FnMut() -> bool,
    hidden_at: impl Fn() -> Option<Instant>,
) -> Result<Option<u128>, &'static str> {
    let mut waited_ms = None;
    let finished = poll_until(|| {
        if exited() {
            return true;
        }
        // Mốc nhận qua pipe muộn hơn lúc ẩn thật nên số ms đã chờ là cận dưới an toàn.
        waited_ms = hidden_at()
            .map(|at| at.elapsed().as_millis())
            .filter(|waited| *waited >= EXIT_HARD_LIMIT_MS);
        waited_ms.is_some()
    });
    finished
        .then_some(waited_ms)
        .ok_or("khong_tin_hieu waiting for child exit")
}

/// Lượt con còn sống ở trần cứng (Chặn 2, vòng 1 #159): ghi vào mẫu, không vào phân bố,
/// để `ExitSample::measure` báo đỏ ngay với đủ số đo của mẫu.
fn hard_limit_attempt(trace: String, waited_ms: u128) -> (ExitAttempt, Result<bool, String>) {
    (
        ExitAttempt {
            elapsed_ms: waited_ms,
            timing: None,
            detail: format!("{trace} exit_after_hide_ms>={waited_ms}"),
            child_running: true,
            checkpoints: Default::default(),
            receipt: None,
        },
        Err("hard exit limit reached while waiting for child".into()),
    )
}

/// Lượt đạt mọi phép kiểm mà thiếu mốc `before_exit` là «chưa kết luận»: thay mẫu, không tính đạt.
fn require_exit_checkpoint(
    before_exit: Option<u128>,
    timing: Option<ExitTiming>,
    coverage: Result<bool, String>,
) -> (Option<ExitTiming>, Result<bool, String>) {
    if before_exit.is_none() && coverage.is_ok() {
        return (None, Err("the child did not report before_exit".into()));
    }
    (timing, coverage)
}

fn exit_detail(trace: &str, stages: ExitStages) -> String {
    format!("{trace}; {stages:?}")
}

struct ExitProbe<'a> {
    run: String,
    return_at: Option<Duration>,
    hold_after_confirmation: Option<&'a Path>,
    ready_limit: Duration,
}

impl<'a> ExitProbe<'a> {
    fn release_slot(pair: usize, attempt: usize, target: Duration, held: Option<&'a Path>) -> Self {
        Self {
            run: format!(
                "pair={pair} attempt={attempt} target_us={}",
                target.as_micros()
            ),
            return_at: Some(target),
            hold_after_confirmation: held,
            ready_limit: MEASURED_READY_LIMIT,
        }
    }
}

fn try_exercise_exit_with_return(
    case: ExitCase,
    probe: &ExitProbe<'_>,
) -> (ExitAttempt, Result<bool, String>) {
    let (mode, outcome, _) = case;
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("vault-files");
    fs::create_dir(&folder).unwrap();
    let spawned_at = Instant::now();
    let launched = close_clock();
    let markers = StartupMarkers::new(directory.path());
    let label = format!("{mode} {}", probe.run);
    let mut command = window_child_command(directory.path(), mode);
    if let Some(return_at) = probe.return_at {
        command.env(RETURN_AT_US, return_at.as_micros().to_string());
    }
    if let Some(held) = probe.hold_after_confirmation {
        command.env(HOLD_CONFIRMED, held);
    }
    let mut child = TestChild(
        command
            .stdout(Stdio::piped())
            .stderr(fs::File::create(&markers.stderr).unwrap())
            .spawn()
            .unwrap(),
    );
    let stdout = child.0.stdout.take().unwrap();
    let hide_observed = Arc::new(OnceLock::new());
    let hide_signal = Arc::clone(&hide_observed);
    let last_stage = Arc::new(Mutex::new("armed".to_owned()));
    let stage_signal = Arc::clone(&last_stage);
    let checkpoints = Arc::new(Mutex::new(serde_json::Map::new()));
    let checkpoint_signal = Arc::clone(&checkpoints);
    let trace_hold = probe.hold_after_confirmation.is_some();
    let trace_writer =
        matches!(mode, "saturated" | "release-slot") && std::env::var_os(WRITER_TRACE).is_some();
    let trace_label = format!(
        "test={:?} {label} child={}",
        thread::current().name().unwrap_or(""),
        child.0.id()
    );
    let observer_label = trace_label.clone();
    let observer = thread::spawn(move || {
        let mut arm_observed_at = None;
        let mut trace = None;
        for line in BufReader::new(stdout).lines() {
            let line = line.unwrap();
            if line == ARM_OBSERVED {
                arm_observed_at = Some(Instant::now());
            } else if line == HIDE_CALLED {
                hide_signal.set(Instant::now()).unwrap();
                *stage_signal.lock().unwrap() = "hidden".into();
            } else if let Some(timing) = line.strip_prefix(CLOSE_TIMINGS) {
                trace = Some(serde_json::from_str::<Value>(timing).unwrap());
                *stage_signal.lock().unwrap() = "recorder_returned".into();
            } else if let Some(checkpoint) = line.strip_prefix(EXIT_CHECKPOINT) {
                let observed_us = spawned_at.elapsed().as_micros();
                let (name, micros) = checkpoint.split_once(' ').unwrap();
                let elapsed: u64 = micros.parse().unwrap();
                assert!(
                    checkpoint_signal
                        .lock()
                        .unwrap()
                        .insert(name.to_owned(), json!(elapsed))
                        .is_none()
                );
                if trace_hold {
                    writeln!(io::stderr().lock(), "B52_RELEASE_SLOT phase={name} after_hide_us={micros} observed_since_spawn_us={}", spawned_at.elapsed().as_micros()).unwrap();
                }
                if trace_writer {
                    writeln!(
                        io::stderr().lock(),
                        "B52_WRITER phase={name} {observer_label} after_hide_us={micros} observed_since_spawn_us={observed_us}"
                    )
                    .unwrap();
                }
                if !name.starts_with("b52_") {
                    *stage_signal.lock().unwrap() = name.to_owned();
                }
            }
        }
        (arm_observed_at, trace, Instant::now())
    });
    let start = close_clock();
    let mut startup_progress = close_reading(&label, launched, Duration::ZERO);
    wait_for_ready(
        mode,
        &probe.run,
        start..start + probe.ready_limit,
        close_clock,
        thread::sleep,
        || read_close_marker(&markers.ready),
        || markers.snapshot(&mut child.0, &mut startup_progress),
    )
    .unwrap_or_else(|error| {
        let stages = setup_stages(directory.path(), launched);
        #[cfg(windows)]
        capture_late_child(&mut child.0, launched);
        panic!("{error}\nsetup stages: {stages}")
    });
    if trace_hold {
        writeln!(
            io::stderr().lock(),
            "B52_RELEASE_SLOT phase=ready observed_since_spawn_us={}",
            spawned_at.elapsed().as_micros()
        )
        .unwrap();
    }

    let app = Harness::with_picker(directory.path(), Some(folder.clone()));
    let locked = app
        .invoke(
            "vault_open",
            json!({ "op_id": Uuid::new_v4(), "vault_folder": null }),
        )
        .unwrap_err();
    assert_eq!(locked["code"], "vault.locked");
    drop(app);
    let armed_at = Instant::now();
    let start_close_ms = (armed_at - spawned_at).as_millis();
    fs::write(directory.path().join(CLOSE_ARMED), []).unwrap();
    let waited_ms = wait_for_child_exit(
        || child.0.try_wait().unwrap().is_some(),
        || hide_observed.get().copied(),
    )
    .unwrap_or_else(|error| {
        panic!(
            "{label}: {error}, last stage {}, elapsed={} ms",
            last_stage.lock().unwrap(),
            spawned_at.elapsed().as_millis()
        )
    });
    let hold_ack = probe.hold_after_confirmation.map(|path| {
        let written_us = fs::read_to_string(path).ok().and_then(|value| value.parse::<u128>().ok());
        let observed = written_us.is_some();
        writeln!(io::stderr().lock(), "B52_RELEASE_SLOT phase=hold_ack_observation hold_ack_observed={observed} marker_after_hide_us={written_us:?} observed_since_spawn_us={}", spawned_at.elapsed().as_micros()).unwrap();
        if trace_writer {
            writeln!(
                io::stderr().lock(),
                "B52_WRITER phase=hold_ack_observation {trace_label} observed={observed} after_hide_us={written_us:?} observed_since_spawn_us={}",
                spawned_at.elapsed().as_micros()
            )
            .unwrap();
        }
        observed
    });
    if let Some(waited_ms) = waited_ms {
        // Không chờ luồng đọc pipe: tiến trình cháu có thể còn giữ pipe. Con bị dừng khi
        // `child` ra khỏi phạm vi.
        let hold_evidence = hold_ack.map_or_else(String::new, |observed| {
            format!("; hold_ack_observed={observed}")
        });
        let (mut attempt, result) = hard_limit_attempt(
            format!(
                "{label}: child still running; last stage {}; start_close_ms={start_close_ms}{hold_evidence}",
                last_stage.lock().unwrap()
            ),
            waited_ms,
        );
        attempt.checkpoints = checkpoints.lock().unwrap().clone();
        return (attempt, result);
    }
    let exit_observed_at = Instant::now();
    if trace_writer {
        writeln!(
            io::stderr().lock(),
            "B52_WRITER phase=child_exit_observed {trace_label} observed_since_spawn_us={}",
            (exit_observed_at - spawned_at).as_micros()
        )
        .unwrap();
    }
    let status = child.0.wait().unwrap();
    if !status.success() {
        let stage = last_stage.lock().unwrap();
        panic!(
            "{label}: thoat_som with {status}, last stage {stage}, elapsed={} ms\n{}",
            (exit_observed_at - spawned_at).as_millis(),
            fs::read_to_string(&markers.stderr).unwrap_or_default()
        );
    }
    let (arm_observed_at, trace, pipe_closed_at) = observer.join().unwrap();
    let checkpoints = checkpoints.lock().unwrap().clone();
    let exit_observed_ms = (exit_observed_at - spawned_at).as_millis();
    let pipe_closed_ms = (pipe_closed_at - spawned_at).as_millis();
    let trace = trace.unwrap_or_else(|| {
        panic!("{label}: thoat_som with {status}; no recorder trace; last stage {}; start_close_ms={start_close_ms} exit_observed_ms={exit_observed_ms}", last_stage.lock().unwrap())
    });
    let hidden_at = *hide_observed.get().expect("child did not report hide");
    let hide_since_arm = Duration::from_micros(trace["hide_since_arm_us"].as_u64().unwrap());
    // Mốc con nhận bắt tay nằm giữa lúc cha gửi và lúc cha đọc lại qua pipe.
    let earliest_hide = armed_at + hide_since_arm;
    let latest_hide = arm_observed_at.expect("child did not report arming") + hide_since_arm;
    let pipe_delay_min = (hidden_at - latest_hide).as_millis();
    let pipe_delay_max = (hidden_at - earliest_hide).as_millis();
    let elapsed = (exit_observed_at - hidden_at.min(latest_hide)).as_millis();
    let elapsed_upper = (exit_observed_at - earliest_hide).as_millis();
    let deadline_ms = outcome_timeout().as_millis();
    let checkpoint = |name: &str| checkpoints.get(name)?.as_u64().map(u128::from);
    let destroy_entered = checkpoint("destroy_entered");
    let destroy_returned = checkpoint("destroy_returned");
    let before_exit = checkpoint("before_exit");
    let read_ms = |key: &str| trace[key].as_u64().map(u128::from);
    let returned = read_ms("recorder_returned_ms").expect("child did not report recorder return");
    let recorder_returned_us = read_ms("recorder_returned_us").unwrap();
    let stages = ExitStages {
        recorder_to_destroy_us: destroy_entered.and_then(|at| at.checked_sub(recorder_returned_us)),
        destroy_us: destroy_returned
            .zip(destroy_entered)
            .and_then(|(end, start)| end.checked_sub(start)),
        destroy_to_exit_us: before_exit
            .zip(destroy_returned)
            .and_then(|(end, start)| end.checked_sub(start)),
        exit_to_parent_ms: before_exit.and_then(|at| elapsed_upper.checked_sub(at / 1_000)),
    };
    let detail = || {
        exit_detail(
            &format!(
                "{label}: deadline_ms={deadline_ms} start_close_ms={start_close_ms} \
             exit_observed_ms={exit_observed_ms} pipe_closed_ms={pipe_closed_ms} \
             exit_after_hide_ms={elapsed} exit_after_hide_upper_ms={elapsed_upper} \
             hide_pipe_delay_ms={pipe_delay_min}..{pipe_delay_max}; since child hide: {trace}; \
             checkpoints_us={checkpoints:?}"
            ),
            stages,
        )
    };
    let wait = CommitWait {
        returned,
        deadline: deadline_ms,
        queue_released: read_ms("queue_released_ms"),
        pending: read_ms("commit_pending_ms"),
        released: read_ms("commit_released_ms"),
        batch_returned: read_ms("outcome_batch_returned_ms"),
    };
    let mut timing = None;
    let finish = |timing, receipt, coverage| {
        let (timing, coverage) = require_exit_checkpoint(before_exit, timing, coverage);
        (
            ExitAttempt {
                elapsed_ms: elapsed,
                timing,
                detail: detail(),
                child_running: false,
                checkpoints: checkpoints.clone(),
                receipt,
            },
            coverage,
        )
    };
    // Ca 3 vẫn kiểm cận ở mọi mẫu. Chỉ mẫu giữ giao dịch qua hạn mới vào p95.
    if mode == LATE_RECEIPT.0 && !wait.held_through_deadline() {
        writeln!(
            io::stderr().lock(),
            "B35_LATE_RECEIPT_NO_HELD_COMMIT {}",
            detail()
        )
        .unwrap();
    // Dùng cận trên để việc đọc pipe chậm không làm phân bố thấp đi.
    } else if pipe_delay_min == 0 && elapsed >= returned && hidden_at >= earliest_hide {
        timing = Some(ExitTiming {
            after_recorder_ms: elapsed_upper - returned,
            after_hide_ms: elapsed_upper,
            stages,
            #[cfg(windows)]
            after_hide_lower_ms: elapsed,
            #[cfg(windows)]
            recorder_returned_us,
            #[cfg(windows)]
            recorder_confirmed_us: checkpoint(RECORDER_CONFIRMED),
            #[cfg(windows)]
            before_exit_us: before_exit,
        });
    } else {
        writeln!(io::stderr().lock(), "B33_TIMING_INVALID {}", detail()).unwrap();
    }
    if elapsed >= EXIT_HARD_LIMIT_MS {
        // Trả số đo để mẫu báo đỏ ngay, không chờ mở kho hay tiến trình ghi bù.
        return finish(timing, None, Err("hard exit limit reached".into()));
    }
    #[cfg(windows)]
    if mode == CLOSE_BUSY.0 {
        let started = checkpoint("main_busy_started").expect("native event loop did not block");
        let released = checkpoint("main_busy_returned");
        assert!(
            started < 1_000 * deadline_ms && released.is_none_or(|at| recorder_returned_us < at),
            "native event loop was not blocked through recorder return; {}",
            detail()
        );
    }
    assert_eq!(trace["recorder_taken"], true, "{}", detail());
    if mode == LATE_RECEIPT.0 {
        assert!(
            wait.queue_released
                .is_some_and(|at| at >= u128::from(LATE_SLOT_MS)),
            "{}",
            detail()
        );
    }
    if mode == "saturated" {
        assert!(
            checkpoints.contains_key(RECORDER_WAIT_WITNESSED),
            "forced close did not enter the real recorder wait at the sample; {}",
            detail()
        );
        assert!(wait.pending.is_none(), "{}", detail());
    }
    let connection = rusqlite::Connection::open_with_flags(
        directory.path().join("diagnostics/diagnostics.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let (run_id, stored): (Vec<u8>, Option<String>) = connection
        .query_row("SELECT run_id, outcome FROM diag_runs", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    let receipt = check_receipt(wait, stored.as_deref(), outcome, &detail);
    let (timed_out, previous_outcome) = match receipt {
        ReceiptOutcome::Confirmed => (false, outcome),
        ReceiptOutcome::TimedOut => (true, "unknown"),
        ReceiptOutcome::Inconclusive => {
            if probe.return_at.is_none() {
                timing = None;
            }
            return finish(
                timing,
                Some(receipt),
                Err(format!("{}; stored outcome={stored:?}", detail())),
            );
        }
    };
    if mode == "saturated" {
        assert!(timed_out && wait.released.is_none(), "{}", detail());
    }
    let covered = check_commit_hold(case, wait, timed_out, &detail);
    drop(connection);

    let reopened = Harness::with_picker(directory.path(), Some(folder));
    assert_eq!(reopened.open_vault()["status"], "opened");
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
            directory.path().join("diagnostics/diagnostics.sqlite3"),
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
    if matches!(mode, "close-timeout" | "close-busy") {
        assert!(timed_out && wait.released.is_none(), "{}", detail());
        if !wait.held_through_deadline() {
            // Cận thoát và ghi bù đã được kiểm. Mẫu này chưa phủ đường giữ giao dịch.
            return finish(
                None,
                Some(receipt),
                Err(format!(
                    "close did not reach the SQLite commit before the deadline; {}",
                    detail()
                )),
            );
        }
    }
    finish(timing, Some(receipt), Ok(covered))
}
