use super::{Clock, TestClock};
use crate::common::UtcMs;

fn reading(clock: &dyn Clock) -> (UtcMs, u128) {
    (
        clock.utc_now_ms().unwrap(),
        clock.monotonic_elapsed().as_millis(),
    )
}

// Nghiệm thu P-A14, ca 1: cùng một bước tiến cập nhật hai mốc.
#[test]
fn advances_both_clocks() {
    let clock = TestClock::new(1_000);
    clock.advance_ms(200);
    assert_eq!(reading(&clock), (1_200, 200));
}

// Nghiệm thu P-A14, ca 2: chỉnh lùi UTC không làm lùi mốc đơn điệu.
#[test]
fn moving_utc_back_preserves_monotonic_elapsed() {
    let clock = TestClock::new(1_000);
    clock.advance_ms(200);
    clock.set_utc_ms(700);
    let after_change = reading(&clock);
    clock.advance_ms(1);
    assert_eq!((after_change, reading(&clock)), ((700, 200), (701, 201)));
}

// Nghiệm thu P-A14, ca 3: UTC có thể nhảy xa hơn thời lượng đã trôi.
#[test]
fn moving_utc_forward_does_not_adjust_the_monotonic_clock() {
    let clock = TestClock::new(1_000);
    clock.advance_ms(1_000);
    clock.set_utc_ms(3_601_000);
    assert_eq!(reading(&clock), (3_601_000, 1_000));
}
