use std::sync::Mutex;

use super::{AppError, Clock, Duration, UtcMs};

struct Reading {
    utc_ms: UtcMs,
    elapsed: Duration,
}

/// Đồng hồ tách mốc lịch có thể đặt lại khỏi thời lượng do bộ thử điều khiển.
pub(crate) struct TestClock(Mutex<Reading>);

impl TestClock {
    /// Đặt mốc lịch đầu tiên, với mốc đơn điệu bằng không.
    pub(crate) fn new(utc_ms: UtcMs) -> Self {
        Self(Mutex::new(Reading {
            utc_ms,
            elapsed: Duration::ZERO,
        }))
    }

    /// Tiến cả hai mốc một lượng mili giây không âm.
    pub(crate) fn advance_ms(&self, milliseconds: u64) {
        let mut reading = self.0.lock().unwrap();
        let utc_ms = UtcMs::try_from(i128::from(reading.utc_ms) + i128::from(milliseconds))
            .expect("test clock UTC overflow");
        let elapsed = reading.elapsed + Duration::from_millis(milliseconds);
        *reading = Reading { utc_ms, elapsed };
    }

    /// Đặt mốc lịch, kể cả lùi giờ, mà không chạm mốc đơn điệu.
    pub(crate) fn set_utc_ms(&self, utc_ms: UtcMs) {
        self.0.lock().unwrap().utc_ms = utc_ms;
    }
}

impl Clock for TestClock {
    fn utc_now_ms(&self) -> Result<UtcMs, AppError> {
        Ok(self.0.lock().unwrap().utc_ms)
    }

    fn monotonic_elapsed(&self) -> Duration {
        self.0.lock().unwrap().elapsed
    }
}
