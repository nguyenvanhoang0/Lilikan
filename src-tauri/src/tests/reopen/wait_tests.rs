//! Các mốc điều khiển được của P-B37.

use std::{cell::Cell, time::Duration};

use super::{Failure, Reading, TICK, wait};

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn reading(role: &str, now: u64, prepared_at: u64) -> Reading {
    let prepared = (now >= prepared_at).then(|| ms(prepared_at));
    Reading {
        role: role.into(),
        elapsed: ms(now),
        prepared,
        ready: prepared.map(|at| at + ms(1)).filter(|at| *at <= ms(now)),
        ready_signal: prepared.map(|at| at + ms(1)).filter(|at| *at <= ms(now)),
        prepares: role == "A",
        exit: None,
        stderr: None,
    }
}

fn simulate(
    signal: u64,
    poll_times: impl Fn(u64, Duration) -> u64,
    inspect: impl Fn(u64) -> Vec<Reading>,
) -> (Result<(), Failure>, u64) {
    let clock = Cell::new(0);
    let result = wait(
        || ms(clock.get()),
        |delay| clock.set(poll_times(clock.get(), delay)),
        || clock.get() >= signal,
        || inspect(clock.get()),
    );
    (result, clock.get())
}

fn tick(now: u64, delay: Duration) -> u64 {
    now + u64::try_from(delay.as_millis()).unwrap()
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
    assert_eq!(failure.elapsed, ms(15_100));
    assert_eq!(failure.readings[0].prepared, Some(ms(15_100)));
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
