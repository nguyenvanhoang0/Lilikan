//! P-B34: giữ các điểm ngắt dựng lại, READY và presenter trên vòng lặp Windows thật.

use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

use tauri::{AppHandle, Emitter, Manager};

use super::fixture::{expect_secondary_exit, launch, started, wait_for};
use crate::window_recovery::{self, ActivationControl, ReplacementControl};

pub(super) fn is_case(mode: &str) -> bool {
    mode.starts_with("replacement-")
}

fn mark(data: &Path, name: &str) {
    fs::write(data.join(name), []).unwrap();
}

fn await_mark(data: &Path, name: &str) {
    wait_for(name, || data.join(name).is_file());
}

pub(super) fn replacement_control(data: &Path, mode: &str) -> ReplacementControl {
    let (build, installed, incident) = (data.to_owned(), data.to_owned(), data.to_owned());
    let fail = mode == "replacement-fails";
    ReplacementControl {
        build: Box::new(move || {
            mark(&build, "replacement-held");
            await_mark(&build, "release-replacement");
            !fail
        }),
        installed: Box::new(move || mark(&installed, "replacement-installed")),
        incident: Box::new(move || mark(&incident, "crash-dialog")),
    }
}

pub(super) fn control(activation: ActivationControl, data: &Path, mode: &str) -> ActivationControl {
    let mut activation = activation.with_dialog({
        let data = data.to_owned();
        move |_| {
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(data.join("activation-dialogs"))
                .unwrap();
            writeln!(file, "shown").unwrap();
        }
    });
    if mode == "replacement-reordered" {
        let data = data.to_owned();
        activation = activation.with_reordered_delivery(move |receipt, post| {
            if receipt == 1 {
                let data = data.clone();
                mark(&data, "first-task-held");
                thread::spawn(move || {
                    await_mark(&data, "release-first-task");
                    post();
                });
            } else {
                post();
            }
        });
    }
    if mode == "replacement-stale-ready" {
        let (held, processed) = (data.to_owned(), data.to_owned());
        let first = AtomicBool::new(true);
        activation = activation.with_deferred_ready(
            move |post| {
                if first.swap(false, Ordering::Relaxed) {
                    let held = held.clone();
                    mark(&held, "old-ready-held");
                    thread::spawn(move || {
                        await_mark(&held, "release-old-ready");
                        post();
                    });
                } else {
                    post();
                }
            },
            move || mark(&processed, "ready-processed"),
        );
    }
    if mode == "replacement-presenter" {
        let (held, processed) = (data.to_owned(), data.to_owned());
        activation = activation.with_deferred_dialog(
            move |post| {
                let held = held.clone();
                mark(&held, "presentation-held");
                thread::spawn(move || {
                    await_mark(&held, "release-presentation");
                    post();
                });
            },
            move || mark(&processed, "presentation-processed"),
        );
    }
    activation
}

pub(super) fn serve(app: &AppHandle, data: PathBuf) {
    let app = app.clone();
    thread::spawn(move || {
        await_mark(&data, "a-ready");
        mark(&data, "prepared");
        loop {
            let request = data.join("replacement-request");
            if let Ok(action) = fs::read_to_string(&request) {
                fs::remove_file(request).unwrap();
                let (handle, data) = (app.clone(), data.clone());
                app.run_on_main_thread(move || {
                    let control = handle.state::<ActivationControl>();
                    let window = handle.get_webview_window("main");
                    let result = match action.as_str() {
                        "crash" => {
                            window_recovery::simulate_browser_failure(&handle);
                            String::new()
                        }
                        "ready" => {
                            window
                                .unwrap()
                                .eval("globalThis.releaseActivationReady()")
                                .unwrap();
                            String::new()
                        }
                        "late-old-ready" => {
                            // Mô phỏng IPC của trang đầu chỉ đến adapter sau khi đã cài cửa sổ thay.
                            handle
                                .emit("lilikan://window-activation-ready", 0_u32)
                                .unwrap();
                            String::new()
                        }
                        "ack" => {
                            window
                                .unwrap()
                                .eval("globalThis.releaseActivationAck()")
                                .unwrap();
                            String::new()
                        }
                        "close" => {
                            window.unwrap().close().unwrap();
                            String::new()
                        }
                        "resume" => {
                            // Chỉ dùng khi tách riêng ca READY hoặc ACK khỏi lỗi thiếu mốc dựng lại.
                            window_recovery::resume_activation(&handle);
                            String::new()
                        }
                        "inspect" => format!(
                            "{} {} {} {} {} {} {}",
                            window.is_some(),
                            control
                                .focus()
                                .is_some_and(|focus| focus.focused || focus.attention),
                            ActivationControl::idle(&handle),
                            control.timer_count(),
                            control.observed_pings(),
                            control.observed_reloads(),
                            ActivationControl::close_acknowledged(&handle),
                        ),
                        millis => control
                            .advance(&handle, Duration::from_millis(millis.parse().unwrap()))
                            .to_string(),
                    };
                    fs::write(data.join("replacement-response.tmp"), result).unwrap();
                    fs::rename(
                        data.join("replacement-response.tmp"),
                        data.join("replacement-response"),
                    )
                    .unwrap();
                })
                .unwrap();
            }
            thread::sleep(Duration::from_millis(10));
        }
    });
}

fn request(data: &Path, action: &str) -> String {
    let response = data.join("replacement-response");
    fs::write(data.join("replacement-request.tmp"), action).unwrap();
    fs::rename(
        data.join("replacement-request.tmp"),
        data.join("replacement-request"),
    )
    .unwrap();
    wait_for(action, || response.is_file());
    let result = fs::read_to_string(&response).unwrap();
    fs::remove_file(response).unwrap();
    result
}

struct Observation {
    present: bool,
    focused: bool,
    idle: bool,
    timers: usize,
    pings: usize,
    reloads: usize,
    close_acknowledged: bool,
}

fn observe(data: &Path) -> Observation {
    let result = request(data, "inspect");
    let mut fields = result.split_whitespace();
    Observation {
        present: fields.next().unwrap().parse().unwrap(),
        focused: fields.next().unwrap().parse().unwrap(),
        idle: fields.next().unwrap().parse().unwrap(),
        timers: fields.next().unwrap().parse().unwrap(),
        pings: fields.next().unwrap().parse().unwrap(),
        reloads: fields.next().unwrap().parse().unwrap(),
        close_acknowledged: fields.next().unwrap().parse().unwrap(),
    }
}

fn launch_in_gap(data: &Path, mode: &str, role: &str) {
    assert!(!observe(data).present, "main must be absent at launch");
    let mut child = launch(data, mode, role);
    expect_secondary_exit(&mut child, data, role);
}

fn begin_replacement(data: &Path, mode: &str) {
    request(data, "crash");
    await_mark(data, "replacement-held");
    launch_in_gap(data, mode, "b");
    if mode == "replacement-reordered" {
        await_mark(data, "first-task-held");
        assert!(!advance(data, 200));
        launch_in_gap(data, mode, "c");
        await_mark(data, "forwarded-2");
        assert!(!data.join("forwarded-1").exists());
        mark(data, "release-first-task");
    }
    await_mark(data, "forwarded-1");
    let gap = observe(data);
    assert!(
        !gap.present,
        "drain native launch tasks before installation"
    );
    assert_eq!(gap.pings, 0);
    assert_eq!(gap.timers, 0);
}

fn advance(data: &Path, millis: u32) -> bool {
    request(data, &millis.to_string()).parse().unwrap()
}

fn install(data: &Path, millis: u32) {
    assert!(!advance(data, millis));
    mark(data, "release-replacement");
    await_mark(data, "replacement-installed");
    await_mark(data, "a-replacement-page-ready");
}

fn dialog_count(data: &Path) -> usize {
    fs::read_to_string(data.join("activation-dialogs")).map_or(0, |shown| shown.lines().count())
}

fn close_ack(data: &Path) {
    request(data, "close");
    wait_for("close ACK was accepted by Rust", || {
        observe(data).close_acknowledged
    });
}

// Nghiệm thu P-B34 5a: chờ READY của cửa sổ thay thế, rồi ACK ping đúng trước hạn.
#[test]
fn b34_5a_replacement_focuses_and_pings_after_ready() {
    let mode = "replacement-success";
    let (_desktop, data, _a) = started(mode);
    let data = data.path();
    begin_replacement(data, mode);
    install(data, 500);
    assert!(
        observe(data).focused,
        "installation must focus A or request attention"
    );
    assert_eq!(observe(data).timers, 1);
    assert_eq!(observe(data).pings, 0);
    assert!(!advance(data, 2_000));
    request(data, "ready");
    await_mark(data, "a-activation-ack-held");
    assert_eq!(observe(data).pings, 1);
    assert!(!advance(data, 2_500));
    request(data, "ack");
    await_mark(data, "a-ack");
    assert!(!advance(data, 3_000));
    assert_eq!(dialog_count(data), 0);
}

fn expires_at_first_receipt(mode: &str) {
    let (_desktop, data, _a) = started(mode);
    let data = data.path();
    begin_replacement(data, mode);
    install(data, 500);
    assert!(!advance(data, 2_000));
    request(data, "ready");
    await_mark(data, "a-activation-ready-released");
    assert!(!advance(data, 2_999));
    assert_eq!(dialog_count(data), 0);
    assert!(
        advance(data, 3_000),
        "the replacement must inherit B's absolute deadline"
    );
    await_mark(data, "a-activation-ack-held");
    wait_for("one activation dialog was shown", || {
        dialog_count(data) == 1
    });
    assert_eq!(observe(data).timers, 1);
    assert!(!advance(data, 3_200));
    assert_eq!(dialog_count(data), 1);
}

// Nghiệm thu P-B34 5b: giữ ACK ping qua hạn của lần mở đầu tiên.
#[test]
fn b34_5b_replacement_keeps_the_original_deadline() {
    expires_at_first_receipt("replacement-success");
}

// Nghiệm thu P-B34 5c: cửa sổ có muộn thì xử lý hết hạn ngay khi cài.
#[test]
fn b34_5c_replacement_can_be_installed_after_the_deadline() {
    let mode = "replacement-success";
    let (_desktop, data, _a) = started(mode);
    let data = data.path();
    begin_replacement(data, mode);
    install(data, 3_100);
    assert!(
        observe(data).focused,
        "late installation must focus A or request attention"
    );
    wait_for("installation processes the expired probe", || {
        dialog_count(data) == 1
    });
    assert!(!advance(data, 3_200));
    assert_eq!(observe(data).pings, 0);
    assert_eq!(dialog_count(data), 1);
}

// Nghiệm thu P-B34 5d: cả hai lần dựng thất bại, chỉ presenter của P-B16 chạy.
#[test]
fn b34_5d_replacement_failure_releases_the_held_probe() {
    let mode = "replacement-fails";
    let (_desktop, data, _a) = started(mode);
    let data = data.path();
    begin_replacement(data, mode);
    assert!(!advance(data, 1_000));
    mark(data, "release-replacement");
    await_mark(data, "crash-dialog");
    assert!(
        observe(data).idle,
        "P-B16's terminal dialog must release the held launch"
    );
    assert!(!advance(data, 3_000));
    assert_eq!(dialog_count(data), 0);
}

// Nghiệm thu P-B34 5e: C chạy tác vụ native trước B nhưng không đổi hạn.
#[test]
fn b34_5e_two_launches_share_the_first_deadline() {
    expires_at_first_receipt("replacement-reordered");
}

// Nghiệm thu P-B34 5f: READY thật từ trang cũ đã vào Rust, giữ tới lúc đã cài trang thay.
#[test]
fn b34_5f_old_ready_cannot_unlock_a_ping_to_the_replacement() {
    let mode = "replacement-stale-ready";
    let (_desktop, data, _a) = started(mode);
    let data = data.path();
    request(data, "ready");
    await_mark(data, "old-ready-held");
    // Bắt đầu từ trang thay khi quan sát các mốc IPC tiếp theo.
    await_mark(data, "a-activation-ready-released");
    fs::remove_file(data.join("a-activation-ready-released")).unwrap();
    begin_replacement(data, mode);
    assert!(!advance(data, 300));
    install(data, 700);
    request(data, "resume");
    assert_eq!(observe(data).timers, 1);
    assert_eq!(observe(data).pings, 0);
    mark(data, "release-old-ready");
    await_mark(data, "ready-processed");
    assert_eq!(
        observe(data).pings,
        0,
        "processing old READY must not ping the replacement"
    );
    assert!(!data.join("a-activation-ack-held").exists());
    fs::remove_file(data.join("ready-processed")).unwrap();
    request(data, "late-old-ready");
    await_mark(data, "ready-processed");
    assert_eq!(observe(data).pings, 0);
    request(data, "ready");
    await_mark(data, "a-activation-ack-held");
    assert_eq!(observe(data).pings, 1);
}

// Nghiệm thu P-B34 5g: ACK hợp lệ hủy đúng lượt của cửa sổ thay trước hạn.
#[test]
fn b34_5g_close_ack_cancels_the_replacement_probe() {
    let mode = "replacement-success";
    let (_desktop, data, _a) = started(mode);
    let data = data.path();
    begin_replacement(data, mode);
    install(data, 500);
    assert_eq!(
        observe(data).timers,
        1,
        "a real timer must be armed before close ACK"
    );
    assert!(!advance(data, 1_500));
    close_ack(data);
    assert!(observe(data).idle);
    assert!(!advance(data, 3_000));
    assert_eq!(dialog_count(data), 0);
    assert_eq!(observe(data).reloads, 0);
}

// Nghiệm thu P-B34 5g và 5h: hồi quy, xanh trên mã cũ khi chủ động đăng hạn để chạm presenter.
#[test]
fn b34_5g_close_ack_invalidates_the_actual_queued_presenter() {
    let mode = "replacement-presenter";
    for acknowledged in [true, false] {
        let (_desktop, data, _a) = started(mode);
        let data = data.path();
        begin_replacement(data, mode);
        install(data, 500);
        request(data, "resume");
        assert!(advance(data, 3_000));
        await_mark(data, "presentation-held");
        assert_eq!(dialog_count(data), 0);
        if acknowledged {
            assert!(!advance(data, 3_001));
            close_ack(data);
        }
        mark(data, "release-presentation");
        await_mark(data, "presentation-processed");
        assert_eq!(dialog_count(data), usize::from(!acknowledged));
        assert_eq!(observe(data).reloads, 0);
    }
}
