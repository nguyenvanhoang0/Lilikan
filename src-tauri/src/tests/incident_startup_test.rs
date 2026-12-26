use std::{cell::Cell, fs, time::Duration};

use super::{
    ExitProbe, RELEASE_SLOT, close_reading,
    desktop_wait::{LIMIT, WINDOWS_WEBVIEW_STARTUP_LIMIT},
    try_exercise_exit_with_return, wait_for_ready, window_child_command,
};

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

// Nghiệm thu P-B52, ca 4: 480 ms giữ adapter sau xác nhận của bộ ghi, sau READY và lúc ẩn.
#[test]
fn b52_release_slot_reports_the_hold_after_recorder_confirmation() {
    let directory = tempfile::tempdir().unwrap();
    let held = directory.path().join("release-confirmed");
    let target = Duration::from_micros(480_100);
    let probe = ExitProbe::release_slot(2, 1, target, Some(&held));
    let (attempt, result) = try_exercise_exit_with_return(RELEASE_SLOT, &probe);
    let reached_at = fs::read_to_string(&held).unwrap_or_else(|error| {
        panic!(
            "the real recorder confirmation was not reached: {error}; {}",
            attempt.detail
        )
    });
    assert!(reached_at.parse::<u128>().unwrap() >= target.as_micros());
    assert!(attempt.child_running);
    assert!(result.is_err());
    for evidence in [
        "release-slot",
        "pair=2 attempt=1 target_us=480100",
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
