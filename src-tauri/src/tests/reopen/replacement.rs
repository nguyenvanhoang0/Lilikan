//! P-B34: kiểm lượt mở trong lúc dựng lại cửa sổ chính trên Windows.

use std::{fs, path::Path};

use super::{
    fixture::{expect_secondary_exit, launch, started, wait_for},
    replacement_fixture::{await_mark, await_replacement, mark, request},
};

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
    let child = launch(data, mode, role);
    expect_secondary_exit(&child, data, role);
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
    super::clock::publish(&data.join("release-replacement"));
    await_replacement(data);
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
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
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
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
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
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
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
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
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
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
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

// Nghiệm thu P-B89, ca 5: mốc đến muộn của trang đầu không báo cửa sổ thay đã sẵn sàng.
#[test]
fn b89_05_late_mark_of_the_old_page_does_not_make_the_replacement_ready() {
    let mode = "replacement-success";
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
    let data = data.path();
    begin_replacement(data, mode);
    request(data, "late-old-page");
    await_mark(data, "a-stale-checkpoint");
    assert!(!data.join("a-replacement-scenario-ready").exists());
    assert!(!data.join("a-replacement-page-ready").exists());
    install(data, 500);
}

// Nghiệm thu P-B34 5g: ACK hợp lệ hủy đúng lượt của cửa sổ thay trước hạn.
#[test]
fn b34_5g_close_ack_cancels_the_replacement_probe() {
    let mode = "replacement-success";
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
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
        let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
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

// Nghiệm thu P-B37, ca 10: phép đo thật giữ nguyên ca 5e, còn ca này giữ tín hiệu của B.
#[test]
fn b37_reports_missing_b_task_after_c_runs_first() {
    let mode = "replacement-reordered";
    let (_desktop, data, _a) = started(mode, super::wait::LIMIT);
    let data = data.path();
    mark(data, "withhold-forwarded-1");
    let failure = std::panic::catch_unwind(|| begin_replacement(data, mode)).unwrap_err();
    assert!(data.join("forwarded-2").is_file());
    assert!(data.join("release-first-task").is_file());
    assert!(data.join("forwarded-1-withheld").is_file());
    assert!(!data.join("forwarded-1").exists());
    let message = failure.downcast_ref::<String>().unwrap();
    for evidence in [
        "forwarded-1",
        "khong_tin_hieu",
        "A alive, last stage ready",
        "B exited(0)",
        "C exited(0)",
    ] {
        assert!(message.contains(evidence), "{evidence}: {message}");
    }
    for role in ["B", "C"] {
        assert!(
            message
                .lines()
                .any(|line| line.starts_with(role) && line.contains("last stage spawned")),
            "{message}"
        );
    }
}
