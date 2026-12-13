//! Đồng hồ dùng chung cho mốc lịch và thời lượng trong một tiến trình (MHT-04).

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::{UtcMs, error::AppError};

/// Nguồn mốc UTC và mốc đơn điệu có cùng gốc trong suốt vòng đời của đồng hồ.
pub trait Clock {
    /// Đọc mốc lịch UTC mili giây. Trả `internal.bug` nếu mốc vượt miền biểu diễn.
    fn utc_now_ms(&self) -> Result<UtcMs, AppError>;

    /// Đọc thời lượng từ gốc đơn điệu của đồng hồ. Mốc này không lùi khi chỉnh giờ lịch.
    fn monotonic_elapsed(&self) -> Duration;

    /// Chờ theo cùng nguồn thời lượng dùng để đo thời gian của thao tác.
    fn wait(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

/// Đồng hồ thật lấy mốc lịch từ hệ thống và đo thời lượng từ lúc tạo.
pub struct SystemClock {
    origin: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn utc_now_ms(&self) -> Result<UtcMs, AppError> {
        let millis = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(elapsed) => elapsed.as_millis() as i128,
            Err(error) => -(error.duration().as_nanos().div_ceil(1_000_000) as i128),
        };
        UtcMs::try_from(millis)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
    }

    fn monotonic_elapsed(&self) -> Duration {
        self.origin.elapsed()
    }
}

#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use testing::TestClock;
