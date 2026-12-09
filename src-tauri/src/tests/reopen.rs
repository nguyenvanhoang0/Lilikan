//! P-B17: tiến trình Tauri thật, WebView2 thật và dữ liệu chẩn đoán trên thư mục thử riêng.

use std::{
    fs,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

mod fixture;

use fixture::{
    diagnostics, expect_foreground_or_attention, expect_secondary_exit, launch, started,
    test_directory, wait_for,
};

// Nghiệm thu P-B17, ca 1: A đã mở kho và dòng của A chưa có kết cục.
#[test]
fn b17_second_launch_does_not_start_a_recorder() {
    let (_desktop, data, _a) = started("foreground");
    wait_for("A committed an open diagnostics run", || {
        diagnostics(data.path()) == (1, None)
    });
    let mut b = launch(data.path(), "foreground", "b");
    wait_for(
        "B exits or its old recorder changes the diagnostics rows",
        || b.0.try_wait().unwrap().is_some() || diagnostics(data.path()) != (1, None),
    );
    assert_eq!(diagnostics(data.path()), (1, None));
    expect_secondary_exit(&mut b, data.path(), "b");
    wait_for("A received the reopen request", || {
        data.path().join("a-activation").is_file()
    });
    expect_foreground_or_attention(data.path());
    wait_for("A kept fullscreen", || {
        fs::read_to_string(data.path().join("fullscreen")).is_ok_and(|state| state == "true")
    });
}

// Nghiệm thu P-B17, ca 2: khôi phục cửa sổ phóng to từ thanh tác vụ.
#[test]
fn b17_reopens_the_minimized_maximized_window() {
    let (_desktop, data, _a) = started("maximized");
    let mut b = launch(data.path(), "maximized", "b");
    expect_secondary_exit(&mut b, data.path(), "b");
    wait_for("A received the reopen request", || {
        data.path().join("a-activation").is_file()
    });
    assert!(expect_foreground_or_attention(data.path()).ends_with("false true"));
    let previous_bounds = fs::read_to_string(data.path().join("maximized-bounds")).unwrap();
    wait_for("A kept its position and size", || {
        fs::read_to_string(data.path().join("bounds"))
            .is_ok_and(|current| current == previous_bounds)
    });
}

// Nghiệm thu P-B17, ca 3: đóng đang chờ kết quả, tiến trình thứ hai chỉ kích hoạt cửa sổ.
#[test]
fn b17_second_launch_does_not_cancel_the_acknowledged_close() {
    let (_desktop, data, mut a) = started("closing");
    wait_for(
        "the WebView acknowledged close and is waiting on session_end",
        || data.path().join("a-session-end-pending").is_file(),
    );
    let closing = Instant::now();
    thread::sleep(Duration::from_secs(2));
    let mut b = launch(data.path(), "closing", "b");
    expect_secondary_exit(&mut b, data.path(), "b");
    wait_for("A received the reopen request", || {
        data.path().join("a-activation").is_file()
    });
    expect_foreground_or_attention(data.path());
    thread::sleep(Duration::from_secs(5).saturating_sub(closing.elapsed()));
    assert!(a.0.try_wait().unwrap().is_none());
    assert!(data.path().join("a-activation").is_file());
    fs::write(data.path().join("release-session-end"), []).unwrap();
    wait_for("A exits after its acknowledged close finishes", || {
        a.0.try_wait().unwrap().is_some()
    });
}

fn advance(data: &Path, millis: u64) -> bool {
    let result = data.join("deadline-checked");
    if result.is_file() {
        fs::remove_file(&result).unwrap();
    }
    fs::write(data.join("advance"), millis.to_string()).unwrap();
    wait_for("the native loop checked the activation deadline", || {
        fs::read_to_string(&result).is_ok_and(|value| value == "true" || value == "false")
    });
    fs::read_to_string(result).unwrap() == "true"
}

fn choose_incident_button(owner: u32, button: &str) -> bool {
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("reopen/dialog.ps1"),
        ])
        .env("LILIKAN_TEST_DIALOG_PID", owner.to_string())
        .env(
            "LILIKAN_TEST_DIALOG_TITLE",
            "Lilikan đang mở nhưng không phản hồi",
        )
        .env("LILIKAN_TEST_DIALOG_BUTTON", button)
        .output()
        .unwrap();
    assert!(
        output.status.success() || output.status.code() == Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr),
    );
    output.status.success()
}

// Nghiệm thu P-B17, ca 4: tiến trình B thật; đồng hồ bắt đầu từ callback nhận tín hiệu của B.
#[test]
fn b17_second_launch_times_out_a_webview_that_holds_its_reply() {
    let (_desktop, data, a) = started("unresponsive");
    let mut b = launch(data.path(), "unresponsive", "b");
    wait_for(
        "A pinged the WebView while the native loop was alive",
        || data.path().join("a-activation").is_file(),
    );
    expect_secondary_exit(&mut b, data.path(), "b");
    assert!(!advance(data.path(), 2_999));
    assert!(!choose_incident_button(a.0.id(), "Đợi thêm"));
    assert!(advance(data.path(), 3_000));
    wait_for("the native incident dialog offers Wait", || {
        choose_incident_button(a.0.id(), "Đợi thêm")
    });
    wait_until_idle(data.path());
    assert!(!data.path().join("a-page-2-reloaded-0").is_file());

    fs::remove_file(data.path().join("a-activation")).unwrap();
    let mut c = launch(data.path(), "unresponsive", "c");
    wait_for("a fresh launch queried the WebView again", || {
        data.path().join("a-activation").is_file()
    });
    expect_secondary_exit(&mut c, data.path(), "c");
    assert!(advance(data.path(), 3_000));
    wait_for("the native incident dialog offers Reload", || {
        choose_incident_button(a.0.id(), "Mở lại giao diện")
    });
    wait_for("the WebView reloaded without counting a crash", || {
        data.path().join("a-page-2-reloaded-0").is_file()
    });
}

// Nghiệm thu P-B17, ca 6: hai tiến trình gửi tín hiệu tới cùng cửa sổ.
#[test]
fn b17_two_quick_launches_only_activate_the_primary() {
    let (_desktop, data, _a) = started("quick");
    let mut b = launch(data.path(), "quick", "b");
    thread::sleep(Duration::from_millis(200));
    let mut c = launch(data.path(), "quick", "c");
    expect_secondary_exit(&mut b, data.path(), "b");
    expect_secondary_exit(&mut c, data.path(), "c");
    assert_eq!(diagnostics(data.path()), (1, None));
    wait_for("the WebView acknowledged the activation", || {
        data.path().join("a-ack").is_file()
    });
    wait_until_idle(data.path());
    assert!(!advance(data.path(), 3_000));
}

fn wait_until_idle(data: &Path) {
    let marker = data.join("check-idle");
    fs::write(&marker, []).unwrap();
    wait_for("A completed its activation probe", || !marker.is_file());
}

// Nghiệm thu P-B17, ca 5. Hồi quy, hành vi đã có trên mã cũ.
#[test]
fn b17_an_external_vault_holder_still_produces_vault_locked() {
    let (_desktop, data) = test_directory();
    let _holder = launch(data.path(), "foreign-holder", "foreign");
    wait_for("the helper holds the vault before desktop startup", || {
        data.path().join("foreign-locked").is_file()
    });
    let mut a = launch(data.path(), "locked-vault", "a");
    wait_for("the desktop reports vault.locked", || {
        data.path().join("a-vault-locked").is_file()
    });
    assert!(a.0.try_wait().unwrap().is_none());
}
