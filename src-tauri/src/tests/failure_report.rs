//! «Sao chép báo lỗi» kể cả lần app sập, treo hay tắt đột ngột (P-U02), qua lệnh thật `cfg_diag_report_get`.

use lilikan_core::foundation::n1_vault::storage::{DbFile, open_machine_file};
use std::time::Duration;

use super::*;
use crate::{
    state::utc_now_ms,
    window_recovery::{self, WindowRecovery, webview::Action},
};

fn start(machine: &Path, recorder: Option<Recorder>) -> Harness {
    let app = Harness::start(AppState::new(
        machine.to_path_buf(),
        Box::new(|| None),
        recorder,
    ));
    app._app.manage(
        WindowRecovery::from_defaults()
            .unwrap()
            .with_hang_limits(Duration::from_millis(100), Duration::from_millis(100)),
    );
    app
}

fn codes(app: &Harness) -> Vec<String> {
    app.call("cfg_diag_report_get", json!({}))["failures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            assert_eq!(line["kind"], "ui_recovery");
            line["code"].as_str().unwrap().to_owned()
        })
        .collect()
}

/// Chờ dòng đầu tiên xuống đĩa.
fn wait_for_codes(app: &Harness) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let found = codes(app);
        if !found.is_empty() || Instant::now() >= deadline {
            return found;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn crash(app: &Harness, browser_exited: bool) -> Option<Action> {
    let mut performed = None;
    window_recovery::recover_webview(app._app.handle(), browser_exited, |_, action| {
        performed = Some(action);
    });
    performed
}

// Ca 2, 2b, 5: mỗi lần sập một dòng, kể cả lần thứ ba tác giả tự bấm mở lại; tùy chọn WebView2 không ra dòng nào.
#[test]
fn each_crash_of_the_page_leaves_one_line() {
    with_recorder(
        "tests::failure_report::each_crash_of_the_page_leaves_one_line",
        |root, recorder| {
            recorder.sample_reporter().crash_report_option_rejected();
            let app = start(&root.join("machine"), Some(recorder));
            assert_eq!(crash(&app, false), Some(Action::Reload(1)));
            assert_eq!(crash(&app, false), Some(Action::Reload(2)));
            assert_eq!(crash(&app, false), Some(Action::Dialog));
            window_recovery::retry_webview(app._app.handle(), |_, action| {
                assert_eq!(action, Action::Reload(3));
            });
            let mark = json!({ "op_id": op(), "observation": { "kind": "startup_failed" } });
            app.call("cfg_diag_mark", mark);
            app.webview.state::<AppState>().finish_recorder();
            assert_eq!(
                codes(&app),
                [
                    "crash_reload",
                    "crash_reload",
                    "crash_reload",
                    "startup_failed"
                ]
            );
        },
    );
}

// Ca 2: dựng cửa sổ thay không được là vẫn một lần sập, không phải lần sập nữa.
#[test]
fn a_failed_replacement_is_not_another_crash() {
    with_recorder(
        "tests::failure_report::a_failed_replacement_is_not_another_crash",
        |root, recorder| {
            let app = start(&root.join("machine"), Some(recorder));
            assert_eq!(crash(&app, true), Some(Action::Recreate(1)));
            window_recovery::fail_replacement(app._app.handle());
            assert_eq!(crash(&app, true), Some(Action::Recreate(2)));
            window_recovery::finish_replacement(app._app.handle());
            app.webview.state::<AppState>().finish_recorder();
            assert_eq!(codes(&app), ["crash_reload"]);
        },
    );
}

// Ca 1: giao diện treo, app tự mở lại.
#[test]
fn a_hung_page_leaves_its_own_line() {
    with_recorder(
        "tests::failure_report::a_hung_page_leaves_its_own_line",
        |root, recorder| {
            let app = start(&root.join("machine"), Some(recorder));
            let (sender, actions) = std::sync::mpsc::channel();
            window_recovery::webview_unresponsive(app._app.handle(), move |_, action| {
                sender.send(action).unwrap();
            });
            let action = actions.recv_timeout(Duration::from_secs(60)).unwrap();
            assert_eq!(action, Action::Recreate(1));
            // Dòng được ghi sau khi đã gọi mở lại, trên luồng khác: đóng bộ ghi ngay có thể chặn mất nó.
            assert_eq!(wait_for_codes(&app), ["unresponsive_reload"]);
        },
    );
}

// Ca 1: tác giả tự bấm «Mở lại giao diện» ở hộp «không phản hồi» cũng là một lần treo, dù trang kịp trả lời hay không.
#[test]
fn a_reload_from_the_unresponsive_dialog_leaves_its_own_line() {
    with_recorder(
        "tests::failure_report::a_reload_from_the_unresponsive_dialog_leaves_its_own_line",
        |root, recorder| {
            let app = start(&root.join("machine"), Some(recorder));
            let handle = app._app.handle();
            window_recovery::reload_from_dialog(handle, true, |_, action| {
                assert_eq!(action, Action::Reload(0));
            });
            window_recovery::reload_from_dialog(handle, false, |_, action| {
                assert_eq!(action, Action::Recreate(0));
            });
            app.webview.state::<AppState>().finish_recorder();
            assert_eq!(codes(&app), ["unresponsive_reload", "unresponsive_reload"]);
        },
    );
}

fn add_run(machine: &Path, version: &str, started_utc_ms: i64, outcome: Option<&str>) {
    open_machine_file(machine.join("diagnostics"), DbFile::Diagnostics)
        .unwrap()
        .execute(
            "INSERT INTO diag_runs (run_id, run_kind, app_version, platform, started_utc_ms, outcome)
             VALUES (?1, 'cold', ?2, 'test', ?3, ?4)",
            rusqlite::params![
                Uuid::new_v4().as_bytes().as_slice(),
                version,
                started_utc_ms,
                outcome
            ],
        )
        .unwrap();
}

// Ca 3, 4, 7: lượt mở tắt ngang có một dòng, chỉ gồm kết cục và giờ bắt đầu.
#[test]
fn abnormal_runs_are_reported_with_their_start_only() {
    let data = tempfile::tempdir().unwrap();
    let now = utc_now_ms().unwrap();
    for (age, outcome) in [
        (4, "clean"),
        (3, "unknown"),
        (2, "forced_close"),
        (1, "crash"),
    ] {
        add_run(data.path(), "0.3.0", now - age * 1_000, Some(outcome));
    }
    // Lượt đang chạy chưa có kết cục.
    add_run(data.path(), "0.3.0", now, None);
    let app = start(data.path(), None);
    assert_eq!(
        app.call("cfg_diag_report_get", json!({})),
        json!({
            "failures": [],
            "runs": [
                { "outcome": "unknown", "started_utc_ms": now - 3_000 },
                { "outcome": "forced_close", "started_utc_ms": now - 2_000 },
                { "outcome": "crash", "started_utc_ms": now - 1_000 },
            ],
        })
    );
}

fn outcome(machine: &Path) -> Option<String> {
    let file = machine.join("diagnostics/diagnostics.sqlite3");
    rusqlite::Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .query_row("SELECT outcome FROM diag_runs", [], |row| row.get(0))
        .unwrap()
}

/// Chờ kết cục xuống đĩa. Nghỉ trước mỗi lượt đọc: người đọc ngoài lệnh thật có thể làm bộ ghi bỏ lô đang ghi.
fn wait_for_outcome(machine: &Path) -> Option<String> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let found = outcome(machine);
        if found.is_some() || Instant::now() >= deadline {
            return found;
        }
    }
}

// Ca 3b: Windows tắt máy lúc app đang mở. Dấu có trên đĩa trước khi đóng kho, vì Windows có thể tắt app giữa chừng.
#[test]
fn windows_shutting_down_is_recorded_before_the_vault_closes() {
    with_recorder(
        "tests::failure_report::windows_shutting_down_is_recorded_before_the_vault_closes",
        |root, recorder| {
            let machine = root.join("machine");
            let app = start(&machine, Some(recorder));
            let handle = app._app.handle().clone();
            // Dòng này xuống đĩa thì dòng của lượt chạy đã có: bộ ghi tự mở tệp trên luồng riêng, đĩa chậm thì trễ.
            crash(&app, false);
            assert_eq!(wait_for_codes(&app), ["crash_reload"]);
            window_recovery::session_message(&handle, window_recovery::SESSION_QUERIED, 0);
            let exiting = {
                let state = handle.state::<AppState>();
                let _held = state.hold_vault_close();
                let exiting = handle.clone();
                let exiting = std::thread::spawn(move || {
                    window_recovery::run_event(&exiting, tauri::RunEvent::Exit);
                });
                assert_eq!(wait_for_outcome(&machine).as_deref(), Some("clean"));
                assert!(!exiting.is_finished());
                exiting
            };
            exiting.join().unwrap();
        },
    );
}

// Ca 3b: Windows có thể tắt tiến trình của trang trước app; trang mất lúc đó không phải lần sập.
#[test]
fn a_page_lost_while_windows_shuts_down_is_not_a_crash() {
    with_recorder(
        "tests::failure_report::a_page_lost_while_windows_shuts_down_is_not_a_crash",
        |root, recorder| {
            let app = start(&root.join("machine"), Some(recorder));
            let handle = app._app.handle();
            window_recovery::session_message(handle, window_recovery::SESSION_QUERIED, 0);
            assert_eq!(crash(&app, false), Some(Action::Reload(1)));
            app.webview.state::<AppState>().finish_recorder();
            assert!(codes(&app).is_empty());
        },
    );
}

// Ca 3b: tin «sẽ tắt» ghi ngay; app khác hủy lượt tắt máy thì lượt chạy này chưa có kết cục.
#[test]
fn a_cancelled_shutdown_leaves_the_run_open() {
    with_recorder(
        "tests::failure_report::a_cancelled_shutdown_leaves_the_run_open",
        |root, recorder| {
            let machine = root.join("machine");
            let app = start(&machine, Some(recorder));
            let handle = app._app.handle();
            let send = |message, wparam| window_recovery::session_message(handle, message, wparam);
            send(window_recovery::SESSION_QUERIED, 0);
            send(window_recovery::SESSION_ENDED, 0);
            assert!(!window_recovery::session_is_ending(handle));
            // Một mẫu đi qua luồng ghi chứng tỏ hàng đợi không còn kết cục nào đứng trước.
            crash(&app, false);
            assert_eq!(wait_for_codes(&app), ["crash_reload"]);
            assert_eq!(outcome(&machine), None);

            send(window_recovery::SESSION_QUERIED, 0);
            send(window_recovery::SESSION_ENDED, 1);
            assert_eq!(wait_for_outcome(&machine).as_deref(), Some("clean"));
        },
    );
}
