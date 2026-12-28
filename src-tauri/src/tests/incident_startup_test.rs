use std::{
    cell::Cell,
    fs,
    io::{self, Write},
    time::Duration,
};

use serde_json::json;

use super::{
    ExitAttempt, ExitProbe, HOLD_SETUP, RELEASE_SLOT, TestChild, VAULT_OPENED, WRITER_HOLD_ENTERED,
    close_clock, close_reading,
    desktop_wait::{LIMIT, WINDOWS_WEBVIEW_STARTUP_LIMIT},
    hard_limit_attempt, read_close_marker, setup_stages, simulated_exit,
    try_exercise_exit_with_return, wait_for, wait_for_ready, window_child_command,
};

/// Số lần dựng ca tiêm lỗi `release-slot`, theo Quyết định TL 28/12.
const HOLD_ATTEMPTS: usize = 3;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

// Nghiệm thu P-B52 theo quyết định 19/12: READY tới sau hạn cũ của fixture.
#[test]
fn b52_incident_ready_accepts_a_marker_after_the_old_limit() {
    for mode in ["close-busy", "release-slot"] {
        for written in [ms(19_343), ms(24_999), ms(25_000)] {
            let time = Cell::new(Duration::ZERO);
            let result = wait_for_ready(
                mode,
                "sample=1",
                Duration::ZERO..WINDOWS_WEBVIEW_STARTUP_LIMIT,
                || time.get(),
                |step| time.set(time.get() + step),
                || (time.get() >= written).then_some(written),
                || close_reading(mode, Duration::ZERO, time.get()),
            );
            if written < WINDOWS_WEBVIEW_STARTUP_LIMIT {
                assert!(result.is_ok(), "{mode}: {result:?}");
            } else {
                let failure = result.expect_err("READY exactly at 25 s passed");
                assert!(failure.contains("cham_khoi_dong after 25000 ms"));
            }
        }
    }
}

// Nghiệm thu P-B52, ca 2: giữ con sống trước READY của mẫu close-busy.
#[test]
fn b52_close_busy_identifies_the_held_ready_wait() {
    let time = Cell::new(Duration::ZERO);
    let failure = wait_for_ready(
        "close-busy",
        "sample=1",
        Duration::ZERO..LIMIT,
        || time.get(),
        |step| time.set((time.get() + step).max(LIMIT)),
        || None,
        || close_reading("close-busy", Duration::ZERO, time.get()),
    )
    .unwrap_err();
    for evidence in [
        "close-busy",
        "READY",
        "cham_khoi_dong",
        "last stage spawned",
        "15000 ms",
    ] {
        assert!(failure.contains(evidence), "missing {evidence}: {failure}");
    }
}

/// Dựng lại ca tiêm lỗi khi bộ ghi chưa tới chỗ giữ giao dịch, còn đường hết hạn của con
/// đã qua mọi phép kiểm. Mọi kết quả khác trả về ngay để ca kết luận.
fn reach_writer_hold(
    output: &mut impl Write,
    mut run: impl FnMut(usize) -> (ExitAttempt, Result<bool, String>),
) -> (ExitAttempt, Result<bool, String>) {
    for index in 1..=HOLD_ATTEMPTS {
        let (attempt, result) = run(index);
        if attempt.checkpoints.contains_key(WRITER_HOLD_ENTERED) || result != Ok(false) {
            return (attempt, result);
        }
        writeln!(
            output,
            "B52_RELEASE_SLOT_REBUILD attempt={index}/{HOLD_ATTEMPTS} missing={WRITER_HOLD_ENTERED}; {}",
            attempt.detail
        )
        .unwrap();
    }
    panic!("the writer missed its hold in all {HOLD_ATTEMPTS} attempts");
}

// Nghiệm thu P-B52, ca 4: 480 ms giữ adapter sau xác nhận của bộ ghi, sau READY và lúc ẩn.
#[test]
fn b52_release_slot_reports_the_hold_after_recorder_confirmation() {
    let directory = tempfile::tempdir().unwrap();
    let held = directory.path().join("release-confirmed");
    let target = Duration::from_micros(480_100);
    let mut run = String::new();
    let (attempt, result) = reach_writer_hold(&mut io::stderr(), |index| {
        let probe = ExitProbe::release_slot(2, index, target, Some(&held));
        run.clone_from(&probe.run);
        try_exercise_exit_with_return(RELEASE_SLOT, &probe)
    });
    let reached_at = fs::read_to_string(&held).unwrap_or_else(|error| {
        panic!(
            "the real recorder confirmation was not reached: {error}; {}",
            attempt.detail
        )
    });
    assert!(reached_at.parse::<u128>().unwrap() >= target.as_micros());
    assert!(attempt.child_running);
    assert!(result.is_err());
    // Mỗi đoạn từ lúc thả hàng đợi tới chỗ giữ có mốc riêng, theo đúng thứ tự.
    let writer = [
        "b52_writer_woke",
        "b52_sample_received",
        "b52_sample_begin",
        "b52_sample_written",
        "b52_outcome_received",
        "b52_outcome_begin",
        WRITER_HOLD_ENTERED,
    ]
    .map(|name| {
        attempt
            .checkpoints
            .get(name)
            .and_then(|at| at.as_u64())
            .unwrap_or_else(|| panic!("missing {name}: {:?}", attempt.checkpoints))
    });
    assert!(writer.is_sorted(), "{:?}", attempt.checkpoints);
    for evidence in [
        "release-slot",
        &run,
        "last stage recorder_confirmed",
        "hold_ack_observed=true",
    ] {
        assert!(
            attempt.detail.contains(evidence),
            "missing {evidence}: {}",
            attempt.detail
        );
    }
}

type HoldRun = (ExitAttempt, Result<bool, String>);

fn missed_hold() -> HoldRun {
    let (mut attempt, _) = simulated_exit(914);
    attempt
        .checkpoints
        .insert("b52_sample_received".into(), json!(20_100));
    attempt.detail = format!("checkpoints_us={:?}", attempt.checkpoints);
    (attempt, Ok(false))
}

fn held(result: Result<bool, String>) -> HoldRun {
    let (mut attempt, _) = simulated_exit(914);
    attempt
        .checkpoints
        .insert(WRITER_HOLD_ENTERED.into(), json!(100_000));
    (attempt, result)
}

/// Trả kết quả, số lần dựng và nhật ký.
fn reach_hold_from(runs: Vec<HoldRun>) -> (std::thread::Result<HoldRun>, usize, String) {
    let mut runs = runs.into_iter();
    let mut calls = 0;
    let mut log = Vec::new();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        reach_writer_hold(&mut log, |index| {
            calls += 1;
            assert_eq!(index, calls);
            runs.next().unwrap()
        })
    }));
    (outcome, calls, String::from_utf8(log).unwrap())
}

// Nghiệm thu P-B52, Quyết định TL 28/12: thiếu mốc vào chỗ giữ thì dựng lại, có đủ mốc trong nhật ký.
#[test]
fn b52_hold_is_rebuilt_only_while_the_writer_misses_it() {
    let (outcome, calls, log) = reach_hold_from(vec![missed_hold(), missed_hold(), held(Ok(true))]);
    assert!(outcome.is_ok_and(|(_, result)| result == Ok(true)));
    assert_eq!(calls, 3);
    let lines: Vec<_> = log.lines().collect();
    assert_eq!(lines.len(), 2, "{log}");
    for (index, line) in lines.iter().enumerate() {
        assert!(line.contains(&format!("attempt={}/3", index + 1)), "{line}");
        assert!(line.contains("b52_sample_received"), "{line}");
    }
}

#[test]
fn b52_hold_missing_in_every_attempt_fails() {
    let (outcome, calls, log) = reach_hold_from(vec![
        missed_hold(),
        missed_hold(),
        missed_hold(),
        held(Ok(true)),
    ]);
    assert!(outcome.is_err());
    assert_eq!(calls, 3);
    assert_eq!(log.lines().count(), 3, "{log}");
}

// Đã vào chỗ giữ, hoặc con sai hạn: kết luận ngay ở lần đó.
#[test]
fn b52_hold_reached_or_a_late_exit_is_never_rebuilt() {
    let late_exit = hard_limit_attempt("release-slot".into(), 5_000);
    for first in [held(Ok(false)), held(Err("wrong".into())), late_exit] {
        let expected = first.1.clone();
        let (outcome, calls, log) = reach_hold_from(vec![first, held(Ok(true))]);
        assert!(outcome.is_ok_and(|(_, result)| result == expected));
        assert_eq!((calls, log.as_str()), (1, ""));
    }
}

// Nghiệm thu P-B52, Bất biến 2: con đứng trước READY thì nhật ký nêu đoạn cuối đã qua.
#[test]
fn b52_setup_stages_name_the_last_step_before_ready() {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir(directory.path().join("vault-files")).unwrap();
    let launched = close_clock();
    let _child = TestChild(
        window_child_command(directory.path(), HOLD_SETUP)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap(),
    );
    wait_for(|| read_close_marker(&directory.path().join(VAULT_OPENED)).is_some());
    let stages = setup_stages(directory.path(), launched);
    for evidence in [
        "b16.harness-started=Some(",
        "b16.vault-opened=Some(",
        "b16.run-recorded=None",
    ] {
        assert!(stages.contains(evidence), "missing {evidence}: {stages}");
    }
}

// Nghiệm thu P-B52, ca 5: mã thoát và stderr thật trước tín hiệu READY.
#[test]
fn b52_incident_exit_101_wins_on_the_poll_that_detects_it() {
    let directory = tempfile::tempdir().unwrap();
    let stderr = directory.path().join("stderr");
    let status = window_child_command(directory.path(), "b52-exit-101")
        .stderr(fs::File::create(&stderr).unwrap())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(101));
    let time = Cell::new(Duration::ZERO);
    let failure = wait_for_ready(
        "close-busy",
        "sample=1",
        Duration::ZERO..LIMIT,
        || time.get(),
        |_| time.set(if time.get().is_zero() { ms(800) } else { LIMIT }),
        || None,
        || {
            let mut reading = close_reading("close-busy", Duration::ZERO, time.get());
            if time.get() >= ms(800) {
                reading.exit = Some((ms(800), status.code(), false));
                reading.stderr = Some(stderr.clone());
            }
            reading
        },
    )
    .unwrap_err();
    assert_eq!(time.get(), ms(800), "{failure}");
    for evidence in [
        "thoat_som",
        "exited(101)",
        "last stage spawned",
        "injected startup exit",
    ] {
        assert!(failure.contains(evidence), "missing {evidence}: {failure}");
    }
}

// Nghiệm thu P-B52, ca 6: lần đọc đầu sau hạn và mốc ghi ở hai bên ranh giới.
#[test]
fn b52_incident_ready_uses_the_write_time_and_preserves_the_cutoff() {
    for (written, observed) in [(14_999, 15_010), (15_000, 15_010), (15_149, 15_157)] {
        let time = Cell::new(Duration::ZERO);
        let result = wait_for_ready(
            "close-busy",
            "sample=1",
            Duration::ZERO..LIMIT,
            || time.get(),
            |_| {
                time.set(match time.get().as_millis() {
                    0 => ms(14_990),
                    14_990 => ms(15_010),
                    _ => ms(observed),
                });
            },
            || (time.get() >= ms(written)).then(|| ms(written)),
            || {
                let mut reading = close_reading("close-busy", Duration::ZERO, time.get());
                if time.get() >= ms(written) {
                    reading.prepared = Some(ms(written));
                    reading.prepared_seen = Some(time.get());
                }
                reading
            },
        );
        if written < 15_000 {
            assert!(result.is_ok(), "{result:?}");
        } else {
            let failure = result.expect_err("READY written at or after cutoff passed");
            for evidence in [
                "cham_khoi_dong after 15000 ms".to_owned(),
                "last stage spawned".to_owned(),
                format!("late signal written at {written} ms, observed at {observed} ms"),
            ] {
                assert!(failure.contains(&evidence), "missing {evidence}: {failure}");
            }
        }
    }
}
