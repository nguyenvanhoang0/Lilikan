use std::{cell::Cell, fs};

use super::*;

fn launch_held(data: &Path, mode: &str, role: &str, stage: &str) -> Process {
    let mut command = desktop_command(data, mode, role);
    command.env(HOLD_STAGE, stage);
    let child = Process::spawn(&mut command, data, mode, role);
    let held = || {
        fs::read_to_string(data.join("b52-stage-held"))
            .ok()
            .as_deref()
            == Some(stage)
    };
    if stage == "foreign-locked" {
        wait_for_phase(
            data,
            "foreign-holder-hold",
            "foreign-hold-entered",
            &[
                "foreign-setup-entered",
                "foreign-vault-open-started",
                "foreign-vault-open-replied",
                "foreign-hold-entered",
                "foreign-locked",
            ],
            held,
        );
    } else {
        wait_for(stage, held);
    }
    child
}

fn foreign_vault_replied(data: &Path) -> Duration {
    let started = clock::read(&data.join("foreign-vault-open-started")).unwrap();
    let replied = clock::read(&data.join("foreign-vault-open-replied")).unwrap();
    assert!(replied >= started, "the vault replied before it was opened");
    replied
}

fn test_vault_stage(marker: &str, role: &str, last_stage: &str) {
    let (_desktop, data) = test_directory();
    let data = data.path();
    let _holder = if role == "A" {
        let holder = launch(data, "foreign-holder", "foreign");
        wait_for_vault_stage(data, "foreign-locked");
        holder
    } else {
        launch_held(data, "foreign-holder", "foreign", marker)
    };
    let _a = (role == "A").then(|| launch_held(data, "locked-vault", "a", marker));
    if role == "FOREIGN" {
        let replied = foreign_vault_replied(data);
        let held_at = clock::read(&data.join("foreign-hold-entered")).unwrap();
        assert!(held_at >= replied, "the hold must follow the vault reply");
    }
    let time = Cell::new(clock::now());
    let failure = await_vault_stage(
        data,
        marker,
        if role == "A" {
            WINDOWS_WEBVIEW_STARTUP_LIMIT
        } else {
            LIMIT
        },
        || time.get(),
        |step| time.set(time.get() + step),
    )
    .expect_err("held vault marker unexpectedly appeared");
    let log = failure.to_string();
    let stage = format!("startup stage {last_stage}");
    assert!(
        log.lines()
            .any(|line| line.starts_with(&format!("{role} alive"))
                && line.contains(&stage)
                && line.contains("job_enrolled=Some(")),
        "{marker}: missing {stage}: {log}"
    );
    if role == "A" {
        for evidence in [
            "adapter_ready=Some(",
            "ipc_ready=Some(",
            "vault_open_started=Some(",
            "vault_open_replied=Some(",
            "prepare_entered=None",
        ] {
            assert!(
                log.contains(evidence),
                "{marker}: missing {evidence}: {log}"
            );
        }
    }
}

// Nghiệm thu P-B52, ca 1: hai điểm chờ của B17 thuộc hai tiến trình khác nhau.
#[test]
fn b52_b17_reports_the_held_foreign_holder() {
    test_vault_stage("foreign-locked", "FOREIGN", "fixture_entered");
}

// Đối chứng ca 1: cùng tiến trình trợ giúp, cùng hạn và để nó công bố marker.
#[test]
fn b52_b17_foreign_holder_without_the_hold_publishes_the_marker() {
    let (_desktop, data) = test_directory();
    let data = data.path();
    let holder = launch(data, "foreign-holder", "foreign");
    wait_for_vault_stage(data, "foreign-locked");
    let replied = foreign_vault_replied(data);
    let published = clock::read(&data.join("foreign-locked")).unwrap();
    assert!(
        published >= replied,
        "the marker must follow the vault reply"
    );
    assert!(!data.join("foreign-hold-entered").exists());
    assert!(holder.try_wait().is_none());
}

#[test]
fn b52_b17_reports_the_held_vault_locked_reply() {
    test_vault_stage("a-vault-locked", "A", "webview_loaded");
}

fn test_prepared_stage(mode: &str) {
    let (_desktop, data) = test_directory();
    let data = data.path();
    let child = launch_held(data, mode, "a", "webview");
    let time = Cell::new(clock::now());
    let failure = if std::env::var_os(stack::STACK_CONTROL).is_some() {
        let measured = await_prepared(data, &child, LIMIT, clock::now, thread::sleep);
        assert!(
            child.try_wait().is_none(),
            "capturing the stack terminated A"
        );
        measured
    } else {
        await_prepared(
            data,
            &child,
            LIMIT,
            || time.get(),
            |step| time.set(time.get() + step),
        )
    }
    .expect_err("the fixture built its WebView while held");
    assert_eq!(failure.category, "cham_khoi_dong");
    let log = failure.to_string();
    for evidence in [
        "A alive, last stage spawned",
        "startup stage enrolled",
        "job_enrolled=Some(",
        "webview_loaded=None",
        "prepared=None",
    ] {
        assert!(log.contains(evidence), "{mode}: missing {evidence}: {log}");
    }
}

// Nghiệm thu P-B52, ca 3: WebView của cả hai chế độ B34 chưa dựng tại hạn.
#[test]
fn b52_b34_5d_reports_the_hold_after_enrollment() {
    test_prepared_stage("replacement-fails");
}

#[test]
fn b52_b34_5f_reports_the_hold_after_enrollment() {
    test_prepared_stage("replacement-stale-ready");
}
