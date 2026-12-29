//! Bản B2: phiếu P-B54 có kiểm cờ hủy giữa các đích.
use super::{Harness, WAIT};
use lilikan_core::b54_trace;
use std::time::{Duration, Instant};

pub(super) const NAME: &str = "B2";

pub(super) fn settle(app: &Harness) {
    crate::tests::search::drained(&app.state().session().unwrap());
}

// Đợi worker thật sự chạy lô, không chỉ mới nhận tín hiệu.
pub(super) fn wait_until_busy() -> Instant {
    let start = Instant::now();
    while !b54_trace::seen("batch_read") && !b54_trace::seen("rebuild") {
        assert!(start.elapsed() < WAIT, "worker never started");
        std::thread::sleep(Duration::from_micros(200));
    }
    Instant::now()
}
