//! P-B17: tiến trình Tauri thật, WebView2 thật và dữ liệu chẩn đoán trên thư mục thử riêng.

use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

mod fixture;

use fixture::{
    Process, app_identifier, diagnostics, expect_foreground_or_attention, expect_secondary_exit,
    launch, started, test_directory, wait_for,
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
    for release_at in [5, 6] {
        expect_close_with_pending_save(release_at);
    }
}

fn expect_close_with_pending_save(release_at: u64) {
    let (_desktop, data, mut a) = started("closing");
    wait_for(
        "the acknowledged close is holding the actual session_end IPC reply",
        || data.path().join("a-session-end-reply-held").is_file(),
    );
    let replied = data.path().join("a-session-end-replied");
    let closing = Instant::now();
    thread::sleep(Duration::from_secs(2));
    let mut b = launch(data.path(), "closing", "b");
    expect_secondary_exit(&mut b, data.path(), "b");
    wait_for("A received the reopen request", || {
        data.path().join("a-activation").is_file()
    });
    assert!(
        !replied.exists(),
        "the IPC reply is still held at activation"
    );
    expect_foreground_or_attention(data.path());
    thread::sleep(Duration::from_secs(5).saturating_sub(closing.elapsed()));
    assert!(a.0.try_wait().unwrap().is_none());
    assert!(!replied.exists());
    assert!(!data.path().join("a-activation-page-1").exists());
    assert!(!advance(data.path(), 3_000));
    assert!(!data.path().join("incident-open").exists());
    assert!(!data.path().join("a-page-2-reloaded-0").exists());
    thread::sleep(Duration::from_secs(release_at).saturating_sub(closing.elapsed()));
    fs::write(data.path().join("release-session-end"), []).unwrap();
    wait_for("the save reply reaches the page", || replied.is_file());
    wait_for("A exits after its acknowledged close finishes", || {
        a.0.try_wait().unwrap().is_some()
    });
    assert!(a.0.try_wait().unwrap().unwrap().success());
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

// Nghiệm thu P-B17, ca 4: tiến trình B thật; đồng hồ bắt đầu từ callback nhận tín hiệu của B.
#[test]
fn b17_second_launch_times_out_a_webview_that_holds_its_reply() {
    let (_desktop, data, _a) = started("unresponsive");
    wait_for("A has recovered from one renderer failure", || {
        data.path().join("a-page-2-reloaded-1").is_file()
    });
    let incident = data.path().join("incident-open");
    let same_page = data.path().join("a-activation-page-2");
    let mut b = launch(data.path(), "unresponsive", "b");
    wait_for("A received B before posting its native task", || {
        data.path().join("first-post-held").is_file()
    });
    let mut c = launch(data.path(), "unresponsive", "c");
    wait_for("C's native task ran while B was held", || {
        data.path().join("forwarded-2").is_file()
    });
    assert!(!data.path().join("forwarded-1").exists());
    fs::write(data.path().join("release-first-post"), []).unwrap();
    wait_for("B's task then ran and A pinged the WebView", || {
        data.path().join("forwarded-1").is_file() && same_page.is_file()
    });
    expect_secondary_exit(&mut b, data.path(), "b");
    expect_secondary_exit(&mut c, data.path(), "c");
    assert!(!advance(data.path(), 2_999));
    assert!(!incident.exists());
    assert!(advance(data.path(), 3_000));
    wait_for("the native loop presents the queued incident", || {
        incident.is_file()
    });
    assert!(!advance(data.path(), 3_000));
    assert!(incident.is_file());
    fs::write(data.path().join("choose-wait"), []).unwrap();
    wait_until_idle(data.path());
    assert!(!incident.exists());

    fs::remove_file(&same_page).unwrap();
    let mut d = launch(data.path(), "unresponsive", "d");
    wait_for("after Wait, a fresh launch queried the same page", || {
        same_page.is_file()
    });
    expect_secondary_exit(&mut d, data.path(), "d");
    assert!(advance(data.path(), 3_000));
    wait_for("the next incident is presented", || incident.is_file());
    fs::write(data.path().join("choose-reload"), []).unwrap();
    wait_for("the WebView reloaded without counting a crash", || {
        data.path().join("a-page-3-reloaded-1").is_file()
    });
}

fn launch_with_silent_webview(data: &Path, mode: &str) {
    let mut b = launch(data, mode, "b");
    expect_secondary_exit(&mut b, data, "b");
    wait_for("A queried the page and the reply is still held", || {
        data.join("a-activation-page-1").is_file()
    });
    assert!(advance(data, 3_000));
}

fn acknowledge_close_with_save_held(data: &Path) {
    fs::write(data.join("verify-close-ack"), []).unwrap();
    fs::write(data.join("close-for-test"), []).unwrap();
    wait_for(
        "native ACK is applied and the session_end reply is held",
        || {
            data.join("close-acknowledged-native").is_file()
                && data.join("a-session-end-reply-held").is_file()
        },
    );
}

fn finish_close(data: &Path, a: &mut Process) {
    assert!(a.0.try_wait().unwrap().is_none());
    fs::write(data.join("release-session-end"), []).unwrap();
    wait_for("A closes after the save reply is released", || {
        a.0.try_wait().unwrap().is_some()
    });
    assert!(a.0.try_wait().unwrap().unwrap().success());
}

// Ca 3a: giữ ngay trước presenter thật của adapter và chèn ACK có phản hồi lưu đang chờ.
#[test]
fn b17_close_ack_suppresses_queued_presentation() {
    for should_ack in [true, false] {
        let (_desktop, data, mut a) = started("presenter-order");
        let data = data.path();
        launch_with_silent_webview(data, "presenter-order");
        wait_for("the presentation is queued", || {
            data.join("presentation-held").is_file()
        });
        assert!(!data.join("incident-open").exists());
        if should_ack {
            acknowledge_close_with_save_held(data);
        }
        fs::write(data.join("release-presentation"), []).unwrap();
        wait_for("the native loop processed the presentation", || {
            data.join("presentation-processed").is_file()
        });
        assert_eq!(data.join("incident-open").is_file(), !should_ack);
        assert!(!data.join("a-page-2-reloaded-0").exists());
        if should_ack {
            finish_close(data, &mut a);
        } else {
            fs::write(data.join("choose-wait"), []).unwrap();
            wait_until_idle(data);
        }
    }
}

fn expect_native_visibility(data: &Path, visible: bool) {
    let expected = visible.to_string();
    wait_for("the modeless incident has the expected visibility", || {
        if fs::read_to_string(data.join("unresponsive-visible"))
            .is_ok_and(|value| value == expected)
        {
            return true;
        }
        fs::write(data.join("inspect-unresponsive"), []).unwrap();
        false
    });
}

// Windows thật: presenter modeless đã hiện nhưng vòng native vẫn xử lý được ACK và hủy hộp.
#[test]
fn b17_close_ack_hides_a_visible_native_incident() {
    let (_desktop, data, mut a) = started("presenter-visible");
    let data = data.path();
    launch_with_silent_webview(data, "presenter-visible");
    expect_native_visibility(data, true);
    acknowledge_close_with_save_held(data);
    expect_native_visibility(data, false);
    assert!(!data.join("a-page-2-reloaded-0").exists());
    finish_close(data, &mut a);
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
    wait_for("A runs the native tasks for both B and C", || {
        data.path().join("forwarded-1").is_file() && data.path().join("forwarded-2").is_file()
    });
    wait_for("the WebView acknowledged the activation", || {
        data.path().join("a-ack").is_file()
    });
    wait_until_idle(data.path());
    assert!(!advance(data.path(), 3_000));
}

// Quan sát đúng khoảng giữa tạo mutex và đăng ký cửa sổ nhận của plugin 2.4.5.
#[test]
fn b17_observes_the_overlap_before_receiver_registration() {
    let (_desktop, data) = test_directory();
    let held = data.path().join("receiver-registration-held");
    let _holder = Process(
        Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                r#"
            $created = $false
            $mutex = [Threading.Mutex]::new($true, $env:LILIKAN_TEST_B17_MUTEX, [ref]$created)
            if (!$created) { throw "Test mutex already exists" }
            try {
                [IO.File]::WriteAllText($env:LILIKAN_TEST_B17_HOLD, "held")
                [Threading.Thread]::Sleep(-1)
            } finally { $mutex.Dispose() }
        "#,
            ])
            .env(
                "LILIKAN_TEST_B17_MUTEX",
                format!("{}-sim", app_identifier(data.path())),
            )
            .env("LILIKAN_TEST_B17_HOLD", &held)
            .stdin(Stdio::null())
            .spawn()
            .unwrap(),
    );
    wait_for(
        "the mutex exists before registering a receiver window",
        || held.is_file(),
    );
    let mut b = launch(data.path(), "startup-overlap", "b");
    let setup = data.path().join("b-stage");
    wait_for(
        "B reaches setup or exits with the registration gap held",
        || setup.is_file() || b.0.try_wait().unwrap().is_some(),
    );
    let evidence = if setup.is_file() {
        "B17 startup overlap: B reached setup while the mutex existed without its receiver window.\n"
    } else {
        assert!(b.0.try_wait().unwrap().unwrap().success());
        "B17 startup overlap: B exited while the mutex existed without its receiver window.\n"
    };
    io::stdout().write_all(evidence.as_bytes()).unwrap();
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
