//! P-B17: tiến trình Tauri thật, WebView2 thật và dữ liệu chẩn đoán trên thư mục thử riêng.

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub(super) mod clock;
mod fixture;
pub(super) mod job;
mod measure;
mod page_error;
mod process;
mod process_test;
mod replacement;
mod replacement_fixture;
pub(super) mod stack;
use super::incident::{desktop_navigation as navigation, desktop_wait as wait};
use replacement_fixture::{await_mark, await_replacement};
use wait::WINDOWS_WEBVIEW_STARTUP_LIMIT;

use fixture::{
    Process, app_identifier, diagnostics, expect_foreground_or_attention, expect_secondary_exit,
    launch, started, test_directory, wait_for, wait_for_phase, wait_for_vault_stage,
};

// Nghiệm thu P-B17, ca 1: A đã mở kho và dòng của A chưa có kết cục.
#[test]
fn b17_second_launch_does_not_start_a_recorder() {
    let (_desktop, data, _a) = started("foreground", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    wait_for("A committed an open diagnostics run", || {
        diagnostics(data.path()) == (1, None)
    });
    let b = launch(data.path(), "foreground", "b");
    wait_for(
        "B exits or its old recorder changes the diagnostics rows",
        || b.try_wait().is_some() || diagnostics(data.path()) != (1, None),
    );
    assert_eq!(diagnostics(data.path()), (1, None));
    expect_secondary_exit(&b, data.path(), "b");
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
    let (_desktop, data, _a) = started("maximized", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    let b = launch(data.path(), "maximized", "b");
    expect_secondary_exit(&b, data.path(), "b");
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
    let (_desktop, data, a) = started("closing", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    wait_for(
        "the acknowledged close is holding the actual session_end IPC reply",
        || data.path().join("a-session-end-reply-held").is_file(),
    );
    let replied = data.path().join("a-session-end-replied");
    let closing = Instant::now();
    wait_for("launch B two seconds after the acknowledged close", || {
        closing.elapsed() >= Duration::from_secs(2)
    });
    let b = launch(data.path(), "closing", "b");
    expect_secondary_exit(&b, data.path(), "b");
    wait_for("A received the reopen request", || {
        data.path().join("a-activation").is_file()
    });
    assert!(
        !replied.exists(),
        "the IPC reply is still held at activation"
    );
    expect_foreground_or_attention(data.path());
    wait_for("observe the acknowledged close after five seconds", || {
        closing.elapsed() >= Duration::from_secs(5)
    });
    assert!(a.try_wait().is_none());
    assert!(!replied.exists());
    assert!(!data.path().join("a-activation-page-1").exists());
    assert!(!advance(data.path(), 3_000));
    assert!(!data.path().join("incident-open").exists());
    assert!(!data.path().join("a-page-2-reloaded-0").exists());
    wait_for("hold the save reply until the requested time", || {
        closing.elapsed() >= Duration::from_secs(release_at)
    });
    a.allow_successful_exit();
    clock::publish(&data.path().join("release-session-end"));
    let markers = [
        "a-close-ack-received",
        "a-session-end-reply-held",
        "release-session-end",
        "a-session-end-eval-requested",
        "a-session-end-replied",
        "a-close-finished-received",
    ];
    wait_for_phase(
        data.path(),
        "acknowledged-close",
        "the save reply reaches the page",
        &markers,
        || replied.is_file(),
    );
    wait_for_phase(
        data.path(),
        "acknowledged-close",
        "A exits after its acknowledged close finishes",
        &markers,
        || a.try_wait().is_some(),
    );
    assert!(a.try_wait().unwrap().success());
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
    let (_desktop, data, _a) = started("unresponsive", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    wait_for("A has recovered from one renderer failure", || {
        data.path().join("a-page-2-reloaded-1").is_file()
    });
    let incident = data.path().join("incident-open");
    let same_page = data.path().join("a-activation-page-2");
    let b = launch(data.path(), "unresponsive", "b");
    wait_for("A received B before posting its native task", || {
        data.path().join("first-post-held").is_file()
    });
    assert!(!advance(data.path(), 200));
    let c = launch(data.path(), "unresponsive", "c");
    wait_for("C's native task ran while B was held", || {
        data.path().join("forwarded-2").is_file()
    });
    assert!(!data.path().join("forwarded-1").exists());
    fs::write(data.path().join("release-first-post"), []).unwrap();
    wait_for("B's task then ran and A pinged the WebView", || {
        data.path().join("forwarded-1").is_file() && same_page.is_file()
    });
    expect_secondary_exit(&b, data.path(), "b");
    expect_secondary_exit(&c, data.path(), "c");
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
    let d = launch(data.path(), "unresponsive", "d");
    wait_for("after Wait, a fresh launch queried the same page", || {
        same_page.is_file()
    });
    expect_secondary_exit(&d, data.path(), "d");
    assert!(advance(data.path(), 3_000));
    wait_for("the next incident is presented", || incident.is_file());
    fs::write(data.path().join("choose-reload"), []).unwrap();
    // P-G51 ca 3: trang treo thật không nhận `Reload()`, nên nút này thay cửa sổ.
    await_mark(data.path(), "replacement-held");
    clock::publish(&data.path().join("release-replacement"));
    await_replacement(data.path());
    assert!(
        data.path().join("a-replacement-reloaded-1").is_file(),
        "the button must not count as a crash"
    );
}

fn launch_with_silent_webview(data: &Path, mode: &str) {
    let b = launch(data, mode, "b");
    expect_secondary_exit(&b, data, "b");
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

fn finish_close(data: &Path, a: &Process) {
    assert!(a.try_wait().is_none());
    a.allow_successful_exit();
    fs::write(data.join("release-session-end"), []).unwrap();
    wait_for("A closes after the save reply is released", || {
        a.try_wait().is_some()
    });
    assert!(a.try_wait().unwrap().success());
}

// Ca 3a: giữ ngay trước presenter thật của adapter và chèn ACK có phản hồi lưu đang chờ.
#[test]
fn b17_close_ack_suppresses_queued_presentation() {
    for should_ack in [true, false] {
        let (_desktop, data, a) = started("presenter-order", WINDOWS_WEBVIEW_STARTUP_LIMIT);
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
            finish_close(data, &a);
        } else {
            fs::write(data.join("choose-wait"), []).unwrap();
            wait_until_idle(data);
        }
    }
}

fn expect_native_visibility(data: &Path, visible: bool) {
    let request = data.join("inspect-unresponsive");
    let response = data.join("unresponsive-visible");
    fs::write(&request, []).unwrap();
    wait_for("the modeless incident has the expected visibility", || {
        let Ok(observed) = fs::read_to_string(&response)
            .and_then(|value| value.parse::<bool>().map_err(std::io::Error::other))
        else {
            return false;
        };
        // Tiến trình con xóa yêu cầu trước khi ghi phản hồi. Chỉ gửi lại sau khi đã nhận và dọn phản hồi.
        if fs::remove_file(&response).is_err() {
            return false;
        }
        if observed == visible {
            return true;
        }
        fs::write(&request, []).unwrap();
        false
    });
}

// Windows thật: presenter modeless đã hiện nhưng vòng native vẫn xử lý được ACK và hủy hộp.
#[test]
fn b17_close_ack_hides_a_visible_native_incident() {
    let (_desktop, data, a) = started("presenter-visible", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    let data = data.path();
    launch_with_silent_webview(data, "presenter-visible");
    expect_native_visibility(data, true);
    acknowledge_close_with_save_held(data);
    expect_native_visibility(data, false);
    assert!(!data.join("a-page-2-reloaded-0").exists());
    finish_close(data, &a);
}

// Nghiệm thu P-B17, ca 6: hai tiến trình gửi tín hiệu tới cùng cửa sổ.
#[test]
fn b17_two_quick_launches_only_activate_the_primary() {
    let (_desktop, data, _a) = started("quick", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    let b = launch(data.path(), "quick", "b");
    let first_launched = Instant::now();
    wait_for("space the two quick launches by 200 ms", || {
        first_launched.elapsed() >= Duration::from_millis(200)
    });
    let c = launch(data.path(), "quick", "c");
    expect_secondary_exit(&b, data.path(), "b");
    expect_secondary_exit(&c, data.path(), "c");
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

// Kiểm cả đã có cửa sổ nhận, đăng ký trễ và hết hạn với mutex Windows thật.
#[test]
fn b17_startup_overlap_forwards_once_or_exits_at_the_deadline() {
    for mode in ["ready", "delayed", "missing"] {
        expect_startup_forwarding(mode);
    }
}

fn expect_startup_forwarding(mode: &str) {
    let (_desktop, data) = test_directory();
    let data = data.path();
    let _holder = startup_receiver(data, mode);
    let ready = if mode == "ready" {
        "receiver-registered"
    } else {
        "receiver-mutex-held"
    };
    wait_for(
        "A reached the requested receiver registration state",
        || data.join(ready).is_file(),
    );
    let b = launch(data, "startup-overlap", "b");
    wait_for(
        "B is about to initialize the actual single-instance plugin",
        || data.join("b-before-single-instance").is_file(),
    );
    let at_plugin = Instant::now();
    expect_secondary_exit(&b, data, "b");
    assert!(
        !data.join("b-setup-entered").exists(),
        "B must exit before setup ({mode})"
    );
    assert!(
        !data.join("diagnostics/diagnostics.sqlite3").exists(),
        "B must not create diagnostics ({mode})"
    );
    let signals = fs::read_to_string(data.join("receiver-signals")).unwrap_or_default();
    if mode == "missing" {
        assert!(signals.is_empty());
        // Chừa một nhịp lấy mốc giữa hai tiến trình và thời gian dọn Tauri sau hạn.
        assert!(
            (Duration::from_millis(900)..Duration::from_secs(4)).contains(&at_plugin.elapsed())
        );
    } else {
        assert_eq!(signals.lines().count(), 1, "{mode}");
    }
}

fn startup_receiver(data: &Path, mode: &str) -> Process {
    Process::spawn(Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &clock::with_marker_writer(r#"

$enrolled = Join-Path $env:LILIKAN_REOPEN_JOB_DATA ("job-enrolled-" + $PID)
$deadline = [System.Diagnostics.Stopwatch]::StartNew()
while (-not [System.IO.File]::Exists($enrolled)) {
    if ($deadline.ElapsedMilliseconds -ge [int]$env:LILIKAN_REOPEN_JOB_LIMIT) {
        throw "The job owner did not enroll the receiver"
    }
    Start-Sleep -Milliseconds ([int]$env:LILIKAN_REOPEN_JOB_POLL)
}
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

// FIXTURE_MARKER_CLOCK
public static class B17Receiver {
    delegate IntPtr WindowProc(IntPtr window, uint message, UIntPtr wparam, IntPtr lparam);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct WindowClass {
        public uint Style;
        public WindowProc Proc;
        public int ClassExtra, WindowExtra;
        public IntPtr Instance, Icon, Cursor, Background;
        public string Menu, Name;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct Message {
        public IntPtr Window;
        public uint Id;
        public UIntPtr WParam;
        public IntPtr LParam;
        public uint Time;
        public int X, Y;
        public uint Private;
    }

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    static extern IntPtr GetModuleHandleW(string name);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true, SetLastError = true)]
    static extern ushort RegisterClassW(ref WindowClass value);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true, SetLastError = true)]
    static extern IntPtr CreateWindowExW(uint ex, string klass, string title, uint style,
        int x, int y, int width, int height, IntPtr parent, IntPtr menu, IntPtr module, IntPtr param);
    [DllImport("user32.dll", ExactSpelling = true)]
    static extern IntPtr DefWindowProcW(IntPtr window, uint message, UIntPtr wparam, IntPtr lparam);
    [DllImport("user32.dll", ExactSpelling = true)]
    static extern int GetMessageW(out Message message, IntPtr window, uint min, uint max);
    [DllImport("user32.dll", ExactSpelling = true)]
    static extern IntPtr DispatchMessageW(ref Message message);


    public static void Run(string id, string dir, string mode) {
        bool created;
        using (var mutex = new Mutex(true, id + "-sim", out created)) {
            if (!created) throw new InvalidOperationException("Test mutex already exists");
            MarkerClock.Mark(dir, "receiver-mutex-held");
            if (mode == "missing") Thread.Sleep(Timeout.Infinite);
            if (mode == "delayed") {
                while (!File.Exists(Path.Combine(dir, "b-before-single-instance"))) Thread.Sleep(5);
                Thread.Sleep(50);
            }
            string klass = id + "-sic";
            WindowProc proc = (hwnd, msg, wparam, lparam) => {
                if (msg == 0x004A) {
                    File.AppendAllText(Path.Combine(dir, "receiver-signals"), "received\n");
                    return new IntPtr(1);
                }
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            };
            var descriptor = new WindowClass { Proc = proc, Instance = GetModuleHandleW(null), Name = klass };
            if (RegisterClassW(ref descriptor) == 0) throw new Win32Exception();
            if (CreateWindowExW(0, klass, id + "-siw", 0, 0, 0, 0, 0,
                    IntPtr.Zero, IntPtr.Zero, descriptor.Instance, IntPtr.Zero) == IntPtr.Zero)
                throw new Win32Exception();
            MarkerClock.Mark(dir, "receiver-registered");
            Message message;
            while (GetMessageW(out message, IntPtr.Zero, 0, 0) > 0) DispatchMessageW(ref message);
            GC.KeepAlive(proc);
        }
    }
}
'@
[B17Receiver]::Run($env:LILIKAN_TEST_B17_ID, $env:LILIKAN_TEST_B17_DIRECTORY, $env:LILIKAN_TEST_B17_RECEIVER)
"#)])
        .env("LILIKAN_TEST_B17_ID", app_identifier(data))
        .env("LILIKAN_TEST_B17_DIRECTORY", data)
        .env("LILIKAN_TEST_B17_RECEIVER", mode)
        .env("LILIKAN_REOPEN_JOB_LIMIT", wait::LIMIT.as_millis().to_string())
        .env("LILIKAN_REOPEN_JOB_POLL", wait::TICK.as_millis().to_string())
        .stdin(Stdio::null()), data, mode, "receiver")
}

fn expect_startup_activation(data: &Path, timers: usize) {
    let state = data.join("window-state");
    if state.is_file() {
        fs::remove_file(state).unwrap();
    }
    expect_foreground_or_attention(data);
    assert_eq!(
        fs::read_to_string(data.join("activation-timers")).unwrap(),
        timers.to_string()
    );
}

fn release_activation_ready(data: &Path) {
    let ready = data.join("a-activation-ready-released");
    if ready.is_file() {
        fs::remove_file(&ready).unwrap();
    }
    fs::write(data.join("release-activation-ready"), []).unwrap();
    wait_for("the WebView sends READY", || ready.is_file());
}

fn launch_before_ready(data: &Path, role: &str, receipt: usize) {
    let secondary = launch(data, "startup-unready", role);
    expect_secondary_exit(&secondary, data, role);
    assert!(!data.join(format!("{role}-setup-entered")).exists());
    wait_for("the receiver handled the launch before READY", || {
        data.join(format!("forwarded-{receipt}")).is_file()
    });
    assert!(!data.join("a-activation").exists());
}

// Ca 4b: READY trước hạn mở đường cho một ping và ACK hợp lệ hủy hạn.
#[test]
fn b17_keeps_the_first_launch_until_the_webview_can_listen() {
    let (_desktop, data, _a) = started("startup-unready", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    let data = data.path();
    launch_before_ready(data, "b", 1);
    expect_startup_activation(data, 1);
    assert!(!advance(data, 2_000));
    release_activation_ready(data);
    let ack_held = data.join("a-activation-ack-held");
    wait_for(
        "the WebView receives the saved launch and holds ACK",
        || ack_held.is_file(),
    );
    fs::remove_file(&ack_held).unwrap();
    release_activation_ready(data);
    assert!(!advance(data, 2_500));
    fs::write(data.join("release-activation-ack"), []).unwrap();
    wait_for("the WebView replies to the saved launch", || {
        data.join("a-ack").is_file()
    });
    wait_until_idle(data);
    assert!(
        !ack_held.exists(),
        "the repeated READY must not send another ping"
    );
    assert!(!advance(data, 3_000));
    assert!(!data.join("incident-open").exists());
    expect_startup_activation(data, 1);
    assert!(!data.join("forwarded-2").exists());
    assert_eq!(diagnostics(data), (1, None));
}

// Ca 4a và 4c: B và C dùng chung hạn; READY sau hạn không khởi động lại lượt.
#[test]
fn b17_focuses_and_times_out_before_the_webview_is_ready() {
    let (_desktop, data, _a) = started("startup-unready", WINDOWS_WEBVIEW_STARTUP_LIMIT);
    let data = data.path();
    launch_before_ready(data, "b", 1);
    expect_startup_activation(data, 1);
    assert!(!advance(data, 200));
    launch_before_ready(data, "c", 2);
    expect_startup_activation(data, 1);
    let incident = data.join("incident-open");
    assert!(!advance(data, 2_999));
    assert!(!incident.exists());
    assert!(advance(data, 3_000));
    wait_for("A presents exactly one incident before READY", || {
        incident.is_file()
    });
    assert!(!advance(data, 3_100));
    release_activation_ready(data);
    assert!(!advance(data, 3_100));
    assert!(!data.join("a-activation").exists());
    assert!(incident.is_file());
    expect_startup_activation(data, 1);
    assert_eq!(diagnostics(data), (1, None));
    fs::write(data.join("choose-wait"), []).unwrap();
    wait_until_idle(data);
}

// Ca 4d: hạn giữ từ điểm nhận khi chưa có cửa sổ, cả trước lẫn sau mốc 3.000 ms.
#[test]
fn b17_resumes_a_launch_when_the_native_window_is_built() {
    for (mode, timers) in [
        ("startup-window-in-time", 1),
        ("startup-window-after-deadline", 0),
    ] {
        let (_desktop, data, _a) = started(mode, WINDOWS_WEBVIEW_STARTUP_LIMIT);
        let data = data.path();
        expect_startup_activation(data, timers);
        let incident = data.join("incident-open");
        if timers == 1 {
            assert!(!advance(data, 2_999));
            assert!(!incident.exists());
            assert!(advance(data, 3_000));
        }
        wait_for("setup resumes the deadline from the saved receipt", || {
            incident.is_file()
        });
        assert!(!advance(data, 3_100));
        assert!(!data.join("a-activation").exists());
        fs::write(data.join("choose-wait"), []).unwrap();
        wait_until_idle(data);
    }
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
    wait_for_vault_stage(data.path(), "foreign-locked");
    let a = launch(data.path(), "locked-vault", "a");
    wait_for_vault_stage(data.path(), "a-vault-locked");
    assert!(a.try_wait().is_none());
}
