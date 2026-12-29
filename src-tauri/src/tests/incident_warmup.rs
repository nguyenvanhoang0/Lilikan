//! Làm ấm hai đường khởi động Windows dùng trong các ca Tauri.

use super::desktop_wait::{Signal, trace_startup, wait_until};
use super::{
    CLOSE_BUSY, StartupMarkers, TestChild, close_clock, close_reading, read_close_marker,
    window_child_command,
};
use crate::tests::reopen::job::{JOB_DATA, Job};
use std::{
    fs,
    io::{self, Write},
    process::Stdio,
    thread,
    time::Duration,
};

#[test]
fn b52_windows_warmup() {
    if std::env::var("LILIKAN_TAURI_WARMUP").as_deref() != Ok("1") {
        return;
    }

    // Hai lượt chờ dùng chung một hạn. Dọn cây tiến trình qua Job sau READY.
    let start = close_clock();
    let deadline = start + Duration::from_secs(60);
    let directory = tempfile::tempdir().unwrap();
    let data = directory.path();
    fs::create_dir(data.join("vault-files")).unwrap();
    let mut job = Job::warm_up(data, deadline);
    let launched = close_clock();
    assert!(
        launched < deadline,
        "Windows Tauri warm-up failed before spawning WebView"
    );
    let markers = StartupMarkers::new(data);
    let mut child = TestChild(
        window_child_command(data, CLOSE_BUSY.0)
            .env(JOB_DATA, data)
            .stdout(Stdio::null())
            .stderr(fs::File::create(&markers.stderr).unwrap())
            .spawn()
            .unwrap(),
    );
    let mut progress = close_reading("warmup-webview", launched, Duration::ZERO);
    job.enroll_before(child.0.id(), Some(deadline), || {
        vec![markers.snapshot(&mut child.0, &mut progress)]
    })
    .unwrap_or_else(|error| panic!("Windows Tauri warm-up failed enrolling WebView: {error}"));
    let outcome = wait_until(
        launched,
        deadline,
        close_clock,
        thread::sleep,
        || {
            read_close_marker(&markers.ready).map_or(Signal::Unwritten, |at| {
                Signal::Written(at.saturating_sub(launched))
            })
        },
        || vec![markers.snapshot(&mut child.0, &mut progress)],
    );
    let reading = outcome
        .as_ref()
        .err()
        .and_then(|failure| failure.readings.first().cloned())
        .unwrap_or_else(|| markers.snapshot(&mut child.0, &mut progress));
    trace_startup(
        "warmup-webview",
        super::READY,
        deadline.saturating_sub(launched),
        outcome.as_ref().err().map(Box::as_ref),
        &reading,
    );
    outcome.unwrap_or_else(|error| {
        panic!("Windows Tauri warm-up failed waiting for WebView READY: {error}")
    });

    let elapsed = close_clock().saturating_sub(start);
    drop(job);
    drop(child);
    writeln!(
        io::stdout().lock(),
        "B52_WARMUP outcome=ready observed_us={}",
        elapsed.as_micros()
    )
    .unwrap();
}
