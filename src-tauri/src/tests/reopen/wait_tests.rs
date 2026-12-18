//! Các mốc điều khiển được của P-B37.

use std::{cell::Cell, time::Duration};

use super::{Failure, LATE_OBSERVATION, LIMIT, Reading, Signal, TICK, wait, wait_with_limit};

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn reading(role: &str, now: u64, prepared_at: u64) -> Reading {
    let prepared = (now >= prepared_at).then(|| ms(prepared_at));
    Reading {
        role: role.into(),
        elapsed: ms(now),
        started_at: Duration::ZERO,
        prepared,
        prepared_seen: prepared.map(|_| ms(now)),
        ready: prepared.map(|at| at + ms(1)).filter(|at| *at <= ms(now)),
        ready_signal: prepared.map(|at| at + ms(1)).filter(|at| *at <= ms(now)),
        ready_signal_seen: prepared.map(|_| ms(now)),
        prepares: role == "A",
        job: None,
        startup: Default::default(),
        exit: None,
        stderr: None,
    }
}

fn simulate(
    signal: u64,
    poll_times: impl Fn(u64, Duration) -> u64,
    inspect: impl Fn(u64) -> Vec<Reading>,
) -> (Result<(), Box<Failure>>, u64) {
    simulate_with_limit(LIMIT, signal, poll_times, inspect)
}

fn simulate_with_limit(
    limit: Duration,
    signal: u64,
    poll_times: impl Fn(u64, Duration) -> u64,
    inspect: impl Fn(u64) -> Vec<Reading>,
) -> (Result<(), Box<Failure>>, u64) {
    let clock = Cell::new(0);
    let result = wait_with_limit(
        Duration::ZERO,
        limit,
        || ms(clock.get()),
        |delay| clock.set(poll_times(clock.get(), delay)),
        || {
            if clock.get() >= signal {
                Signal::Written(ms(signal))
            } else {
                Signal::Unwritten
            }
        },
        || inspect(clock.get()),
    );
    (result, clock.get())
}

fn tick(now: u64, delay: Duration) -> u64 {
    now + u64::try_from(delay.as_millis()).unwrap()
}

// P-B52: một lượt đọc muộn vẫn chấp nhận marker JOB được ghi trước hạn thử.
#[test]
fn b52_job_ready_before_candidate_deadline_survives_late_read() {
    let (result, now) = simulate_with_limit(
        ms(25_000),
        24_999,
        |now, delay| {
            if now == 24_990 {
                25_010
            } else {
                tick(now, delay)
            }
        },
        |now| {
            let mut job = reading("JOB", now, 24_999);
            job.prepares = true;
            vec![job]
        },
    );
    assert_eq!(now, 25_010);
    result.unwrap();
}

#[test]
fn b52_job_ready_at_candidate_deadline_is_late() {
    let (result, _) = simulate_with_limit(ms(25_000), 25_000, tick, |now| {
        let mut job = reading("JOB", now, 25_000);
        job.prepares = true;
        vec![job]
    });
    let failure = result.unwrap_err();
    assert_eq!(failure.elapsed, ms(25_000));
    assert_eq!(failure.category, "cham_khoi_dong");
    assert_eq!(failure.readings[0].prepared, None);
    assert_eq!(failure.late_signal, Some((ms(25_000), ms(25_000))));
}

#[test]
fn b52_job_exit_after_baseline_is_reported_at_detection() {
    let (result, now) = simulate_with_limit(ms(25_000), u64::MAX, tick, |now| {
        let mut job = reading("JOB", now, u64::MAX);
        job.prepares = true;
        job.exit = (now >= 18_000).then_some((ms(now), Some(101), false));
        vec![job]
    });
    let failure = result.unwrap_err();
    assert_eq!(now, 18_000);
    assert_eq!(failure.category, "thoat_som");
    assert!(failure.to_string().contains("JOB exited(101)"));
}

// Nghiệm thu P-B37, ca 1: kiểm thoát trước khi hết hạn.
#[test]
fn exit_before_prepared_stops_at_the_poll_that_observes_it() {
    let (result, now) = simulate(u64::MAX, tick, |now| {
        let mut a = reading("A", now, u64::MAX);
        a.exit = (now >= 800).then_some((ms(800), Some(101), false));
        vec![a]
    });
    let failure = result.unwrap_err();
    assert_eq!(now, 800);
    assert_eq!(failure.elapsed, ms(800));
    assert_eq!(failure.category, "thoat_som");
    assert_eq!(failure.readings[0].exit, Some((ms(800), Some(101), false)));
    assert_eq!(failure.readings[0].ready, None);
    assert_eq!(failure.readings[0].prepared, None);
}

// Nghiệm thu P-B37, ca 2: còn sống nhưng chưa có prepared.
#[test]
fn live_child_that_never_prepares_is_slow_at_the_deadline() {
    let (result, now) = simulate(u64::MAX, tick, |now| vec![reading("A", now, u64::MAX)]);
    let failure = result.unwrap_err();
    assert_eq!(now, 15_000);
    assert_eq!(failure.elapsed, ms(15_000));
    assert_eq!(failure.category, "cham_khoi_dong");
    assert_eq!(failure.readings[0].elapsed, ms(15_000));
    assert_eq!(failure.readings[0].exit, None);
}

// Nghiệm thu P-B37, ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn prepared_just_before_the_deadline_succeeds() {
    let (result, now) = simulate(14_900, tick, |now| vec![reading("A", now, 14_900)]);
    result.unwrap();
    assert_eq!(now, 14_900);
}

// Nghiệm thu P-B37, ca 4: bộ quan sát thấy marker muộn, lượt chờ vẫn đỏ.
#[test]
fn prepared_on_a_late_poll_cannot_pass_the_deadline() {
    let (result, now) = simulate(
        15_100,
        |now, delay| {
            if now == 14_990 {
                15_100
            } else {
                tick(now, delay)
            }
        },
        |now| vec![reading("A", now, 15_100)],
    );
    let failure = result.unwrap_err();
    assert_eq!(failure.category, "cham_khoi_dong");
    assert_eq!(failure.elapsed, ms(15_000));
    assert_eq!(failure.readings[0].prepared, None);
    assert!(
        failure
            .to_string()
            .contains("late signal written at 15100 ms, observed at 15100 ms")
    );
    assert_eq!(now, 15_100);
}

// Nghiệm thu P-B37, ca 5: định danh B dù A còn sống.
#[test]
fn early_exit_of_b_reports_b_and_a() {
    let (result, now) = simulate(u64::MAX, tick, |now| {
        let mut b = reading("B", now, u64::MAX);
        b.exit = (now >= 500).then_some((ms(500), Some(3), false));
        vec![reading("A", now, 300), b]
    });
    let failure = result.unwrap_err();
    assert_eq!(now, 500);
    assert_eq!(failure.category, "thoat_som");
    assert_eq!(failure.readings[0].role, "A");
    assert_eq!(failure.readings[1].role, "B");
    assert_eq!(failure.readings[1].exit, Some((ms(500), Some(3), false)));
}

// Nghiệm thu P-B37, ca 6: A đã chuẩn bị, B vẫn thiếu tín hiệu.
#[test]
fn a_prepared_at_300_without_delivery_to_b_is_missing_signal() {
    let (result, _) = simulate(u64::MAX, tick, |now| {
        vec![reading("A", now, 300), reading("B", now, u64::MAX)]
    });
    let failure = result.unwrap_err();
    assert_eq!(failure.category, "khong_tin_hieu");
    assert_eq!(failure.readings[0].prepared, Some(ms(300)));
    assert_eq!(failure.readings[1].role, "B");
}

// Nghiệm thu P-B37, ca 9: hồi quy, xanh trên mã cũ.
#[test]
fn signal_at_40_continues_at_the_first_eligible_poll() {
    let (result, now) = simulate(40, tick, |_| Vec::new());
    result.unwrap();
    assert_eq!(now, 40);
    assert!(ms(now) < ms(200));
    assert_eq!(TICK, ms(10));
}

// Hồi quy kề ca 6: marker trang đến trước khi fixture hoàn tất prepared.
#[test]
fn observation_preserves_a_ready_marker_seen_before_prepared() {
    let (result, _) = simulate(u64::MAX, tick, |now| {
        let mut a = reading("A", now, 300);
        a.ready_signal = (now >= 270).then_some(ms(270));
        a.ready = a
            .ready_signal
            .zip(a.prepared)
            .map(|(signal, prepared)| signal.max(prepared));
        vec![a]
    });
    let failure = result.unwrap_err();
    assert_eq!(failure.category, "khong_tin_hieu");
    let message = failure.to_string();
    assert!(message.contains("last stage ready"));
    assert!(
        message.contains("prepared=Some(300) ms, ready=Some(300) ms, ready_signal=Some(270) ms")
    );
}

// Hồi quy kề ca 6: đã prepared, hết hạn chờ ready thì thiếu tín hiệu.
#[test]
fn waiting_for_ready_after_prepared_is_a_missing_signal() {
    let (result, _) = simulate(u64::MAX, tick, |now| {
        let mut a = reading("A", now, 300);
        a.ready_signal = None;
        a.ready = None;
        vec![a]
    });
    let failure = result.unwrap_err();
    assert_eq!(failure.category, "khong_tin_hieu");
    assert!(failure.to_string().contains("last stage prepared"));
}

// P-B37 B1: lượt thăm dò kế tiếp lỡ hạn, tín hiệu đã ghi trước hạn.
#[test]
fn on_time_write_survives_a_poll_after_the_deadline() {
    let (result, now) = simulate(
        14_900,
        |now, delay| {
            if now == 14_890 {
                15_010
            } else {
                tick(now, delay)
            }
        },
        |now| vec![reading("A", now, 14_900)],
    );
    assert_eq!(now, 15_010);
    result.unwrap();
}

// P-B37 B1: snapshot đúng hạn tách khỏi mốc ghi muộn.
#[test]
fn normal_poll_keeps_cutoff_snapshot_and_late_marker() {
    let clock = Cell::new(0);
    let elapsed = || ms(clock.get());
    let pause = |delay| clock.set(tick(clock.get(), delay));
    let written = || (clock.get() >= 15_100).then(|| ms(15_100));
    let mut failure = wait(
        Duration::ZERO,
        elapsed,
        pause,
        || written().map_or(Signal::Unwritten, Signal::Written),
        || vec![reading("A", clock.get(), 15_100)],
    )
    .unwrap_err();
    assert_eq!(clock.get(), 15_000);
    failure.observe_late(elapsed, pause, written, LATE_OBSERVATION);
    let now = clock.get();
    assert_eq!(failure.elapsed, ms(15_000));
    assert_eq!(now, 15_100);
    assert!(
        failure
            .to_string()
            .contains("late signal written at 15100 ms")
    );
    assert_eq!(failure.readings[0].prepared, None);
}

// P-B37 B2: B thoát trong lúc kiểm điều kiện, sau ảnh chụp đầu.
#[test]
fn unexpected_exit_during_the_signal_check_wins_over_success() {
    let clock = Cell::new(0);
    let observed_exit = Cell::new(false);
    let result = wait(
        Duration::ZERO,
        || ms(clock.get()),
        |delay| clock.set(tick(clock.get(), delay)),
        || {
            if clock.get() == 500 {
                observed_exit.set(true);
            }
            observed_exit.get()
        },
        || {
            let mut b = reading("B", clock.get(), u64::MAX);
            b.exit = observed_exit.get().then_some((ms(500), Some(3), false));
            vec![reading("A", clock.get(), 300), b]
        },
    );
    let failure = result.unwrap_err();
    assert_eq!(failure.category, "thoat_som");
    assert_eq!(failure.elapsed, ms(500));
    assert_eq!(failure.readings[0].exit, None);
    assert_eq!(failure.readings[1].exit, Some((ms(500), Some(3), false)));
}

// P-B37 B1: hạn là cận trên loại trừ, kể cả khi đã bỏ lỡ một lượt.
#[test]
fn writes_on_either_side_of_the_exact_cutoff() {
    for at in [14_999, 15_000, 15_001] {
        let (result, _) = simulate(
            at,
            |now, delay| {
                if now == 14_990 {
                    15_010
                } else {
                    tick(now, delay)
                }
            },
            |now| vec![reading("A", now, at)],
        );
        if at < 15_000 {
            result.unwrap();
        } else {
            let error = result.unwrap_err();
            assert_eq!(error.category, "cham_khoi_dong");
            assert_eq!(error.elapsed, ms(15_000));
            assert_eq!(error.readings[0].prepared, None);
        }
    }
}

// P-B37 B2: cùng lịch thăm dò, thoát mã 0 đã dự kiến vẫn đạt.
#[test]
fn expected_exit_during_the_signal_check_stays_successful() {
    let clock = Cell::new(0);
    let observed_exit = Cell::new(false);
    let result = wait(
        Duration::ZERO,
        || ms(clock.get()),
        |delay| clock.set(tick(clock.get(), delay)),
        || {
            observed_exit.set(clock.get() == 500);
            observed_exit.get()
        },
        || {
            let mut b = reading("B", clock.get(), u64::MAX);
            b.exit = observed_exit.get().then_some((ms(500), Some(0), true));
            vec![reading("A", clock.get(), 300), b]
        },
    );
    result.unwrap();
    assert_eq!(clock.get(), 500);
}

// Quyết định TL: lỗi trang dừng trước hạn và giữ ảnh chụp khi A còn sống.
#[test]
fn page_error_is_a_separate_immediate_failure() {
    let clock = Cell::new(0);
    let failure = wait(
        Duration::ZERO,
        || ms(clock.get()),
        |delay| clock.set(tick(clock.get(), delay)),
        || {
            if clock.get() >= 800 {
                Signal::PageError("original page error".into())
            } else {
                Signal::Unwritten
            }
        },
        || vec![reading("A", clock.get(), u64::MAX)],
    )
    .unwrap_err();
    assert_eq!(failure.elapsed, ms(800));
    assert_eq!(failure.category, "a-error");
    assert_eq!(failure.readings[0].exit, None);
    assert!(failure.to_string().contains("original page error"));
    assert!(failure.to_string().contains("A alive, last stage spawned"));
}

// P-B37 B1 vòng 2: marker ghi trong lúc lấy ảnh chụp vượt hạn.
#[test]
fn timely_marker_published_during_snapshot_is_accepted() {
    let time = Cell::new(14_890);
    let result = wait(
        Duration::ZERO,
        || ms(time.get()),
        |_| panic!("the cutoff poll must decide"),
        || {
            if time.get() >= 14_900 {
                Signal::Written(ms(14_900))
            } else {
                Signal::Unwritten
            }
        },
        || {
            time.set(15_010);
            vec![reading("A", time.get(), 14_900)]
        },
    );
    assert_eq!(time.get(), 15_010);
    result.unwrap();
}

// P-B37 B1 vòng 2: mốc điều kiện đúng lấy trước ảnh chụp tiến trình.
#[test]
fn successful_boolean_before_cutoff_survives_a_slow_snapshot() {
    let time = Cell::new(14_990);
    let result = wait(
        Duration::ZERO,
        || ms(time.get()),
        |_| panic!("the cutoff poll must decide"),
        || true,
        || {
            time.set(15_010);
            vec![reading("A", time.get(), 300)]
        },
    );
    assert_eq!(time.get(), 15_010);
    result.unwrap();
}

// P-B37 B1 vòng 2: lần đọc ở biên chỉ công nhận đúng marker và mốc ghi trước hạn.
#[test]
fn second_probe_requires_proof_of_a_matching_timely_write() {
    for (signal, category) in [
        (Signal::Written(ms(15_000)), "cham_khoi_dong"),
        (Signal::Seen, "khong_tin_hieu"),
        (Signal::Unwritten, "khong_tin_hieu"),
    ] {
        let time = Cell::new(14_890);
        let mut second = Some(signal);
        let result = wait(
            Duration::ZERO,
            || ms(time.get()),
            |_| panic!("the cutoff poll must decide"),
            || {
                if time.get() < 15_000 {
                    Signal::Unwritten
                } else {
                    second.take().unwrap()
                }
            },
            || {
                time.set(15_010);
                let prepared_at = if category == "cham_khoi_dong" {
                    15_000
                } else {
                    300
                };
                vec![reading("A", time.get(), prepared_at)]
            },
        );
        let error = result.unwrap_err();
        assert_eq!(error.category, category);
        assert_eq!(error.elapsed, ms(15_000));
    }
}

// P-B37 B1/B2: ảnh chụp sau lần đọc lại vẫn phát hiện tiến trình thoát.
#[test]
fn second_probe_does_not_hide_an_unexpected_exit() {
    let time = Cell::new(14_890);
    let result = wait(
        Duration::ZERO,
        || ms(time.get()),
        |_| panic!("the cutoff poll must decide"),
        || {
            if time.get() >= 14_900 {
                Signal::Written(ms(14_900))
            } else {
                Signal::Unwritten
            }
        },
        || {
            let mut b = reading("B", time.get(), u64::MAX);
            if time.get() >= 15_010 {
                b.exit = Some((ms(15_010), Some(3), false));
            }
            time.set(15_010);
            vec![reading("A", time.get(), 14_900), b]
        },
    );
    let error = result.unwrap_err();
    assert_eq!(error.category, "thoat_som");
    assert_eq!(error.readings[1].exit, Some((ms(15_010), Some(3), false)));
}

fn interrupted_marker_read(
    time: &Cell<u64>,
    written_at: u64,
    exits: bool,
) -> (Result<(), Box<Failure>>, Vec<u64>) {
    let mut reads = Vec::new();
    let result = wait(
        Duration::ZERO,
        || ms(time.get()),
        |_| panic!("the cutoff poll must decide"),
        || {
            let began = time.get();
            reads.push(began);
            if began >= written_at {
                Signal::Written(ms(written_at))
            } else {
                // Lệnh đọc đã trả về «chưa có» trước khi luồng bị tạm dừng.
                time.set(15_010);
                Signal::Unwritten
            }
        },
        || {
            let mut a = reading("A", time.get(), written_at);
            if exits {
                a.exit = Some((ms(15_010), Some(3), false));
            }
            vec![a]
        },
    );
    (result, reads)
}

// Nghiệm thu P-B37, ca 11: tạm dừng sau khi đọc marker, trước khi lấy mốc đọc.
#[test]
fn a_marker_written_during_a_stalled_read_gets_a_cutoff_read() {
    let (result, reads) = interrupted_marker_read(&Cell::new(14_890), 14_900, false);
    result.unwrap();
    assert_eq!(reads, [14_890, 15_010]);
}

#[test]
fn the_cutoff_read_preserves_an_existing_write_and_unexpected_exit() {
    let (result, reads) = interrupted_marker_read(&Cell::new(14_890), 14_850, false);
    result.unwrap();
    assert_eq!(reads, [14_890]);

    let (result, reads) = interrupted_marker_read(&Cell::new(14_890), 14_900, true);
    let failure = result.unwrap_err();
    assert_eq!(failure.category, "thoat_som");
    assert_eq!(failure.readings[0].exit, Some((ms(15_010), Some(3), false)));
    assert_eq!(reads, [14_890]);
}

#[test]
fn a_boolean_seen_after_a_stalled_read_is_late() {
    let time = Cell::new(14_890);
    let failure = wait(
        Duration::ZERO,
        || ms(time.get()),
        |_| panic!("the cutoff poll must decide"),
        || {
            time.set(15_010);
            true
        },
        || vec![reading("A", time.get(), 300)],
    )
    .unwrap_err();
    assert_eq!(failure.category, "khong_tin_hieu");
    assert_eq!(failure.elapsed, ms(15_000));
}

// Nghiệm thu P-B37, ca 12: hồi quy, xanh trên mã cũ.
#[test]
fn a_marker_written_after_a_stalled_read_remains_late() {
    let time = Cell::new(14_890);
    let (result, _) = interrupted_marker_read(&time, 15_100, false);
    let mut failure = result.unwrap_err();
    assert_eq!(failure.category, "cham_khoi_dong");
    assert_eq!(failure.elapsed, ms(15_000));
    assert_eq!(failure.readings[0].prepared, None);

    failure.observe_late(
        || ms(time.get()),
        |delay| time.set(tick(time.get(), delay)),
        || (time.get() >= 15_100).then(|| ms(15_100)),
        LATE_OBSERVATION,
    );
    assert_eq!(failure.elapsed, ms(15_000));
    assert_eq!(failure.late_signal, Some((ms(15_100), ms(15_100))));
}
