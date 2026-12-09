//! Ca P-B16 qua IPC adapter trên vùng dữ liệu tạm.

use lilikan_core::foundation::n1_vault::storage::{DbFile, open_machine_file};
use std::{
    fs,
    io::{self, Write},
    process::{Child, Command, Stdio},
    thread,
    time::Duration,
};

use super::*;

const DATA_DIR: &str = "LILIKAN_TEST_B16_DATA";
const READY: &str = "b16.ready";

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
#[ignore = "entry point for the subprocess testing a native close request"]
fn b16_window_child() {
    let directory = PathBuf::from(std::env::var_os(DATA_DIR).unwrap());
    let folder = directory.join("vault-files");
    let recorder = Recorder::start(
        &directory,
        Instant::now(),
        true,
        RunKind::Cold,
        "0.1.0",
        NonZeroUsize::new(8).unwrap(),
    );
    let harness = Harness::start(AppState::new(
        directory.clone(),
        Box::new(move || Some(folder.clone())),
        recorder,
    ));
    assert_eq!(harness.open_vault()["status"], "opened");
    harness
        ._app
        .manage(crate::window_recovery::WindowRecovery::from_defaults().unwrap());
    crate::window_recovery::listen(harness._app.handle());
    fs::write(directory.join(READY), "ready").unwrap();
    io::stdin().read_line(&mut String::new()).unwrap();
    let window = harness.webview;
    harness._app.run_return(move |app, event| {
        if matches!(event, tauri::RunEvent::Ready) {
            window.close().unwrap();
        }
        crate::window_recovery::run_event(app, event);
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
    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("vault-files");
    fs::create_dir(&folder).unwrap();
    let mut child = TestChild(
        Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "tests::incident::b16_window_child"])
            .env(DATA_DIR, directory.path())
            .stdin(Stdio::piped())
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
    child.0.stdin.take().unwrap().write_all(b"\n").unwrap();
    wait_for(|| child.0.try_wait().unwrap().is_some());
    assert!(child.0.wait().unwrap().success());

    let reopened = Harness::with_picker(directory.path(), Some(folder));
    assert_eq!(reopened.open_vault()["status"], "opened");
    assert_eq!(
        reopened.call("cfg_incident_get", json!({})),
        json!({ "reloaded": 0, "previous_outcome": "forced_close" })
    );
}
