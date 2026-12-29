//! Nhánh đo tạm của P-B54, không gộp: ghi mốc thời gian để biết worker đang ở chặng nào.
use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::Instant,
};

static MARKS: Mutex<Vec<(Instant, &'static str)>> = Mutex::new(Vec::new());

fn marks() -> MutexGuard<'static, Vec<(Instant, &'static str)>> {
    MARKS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Thêm một mốc.
pub fn mark(name: &'static str) {
    marks().push((Instant::now(), name));
}

/// Đã có mốc này trong lượt đang đo chưa.
pub fn seen(name: &str) -> bool {
    marks().iter().any(|(_, mark)| *mark == name)
}

/// Lấy và xóa mọi mốc.
pub fn take() -> Vec<(Instant, &'static str)> {
    std::mem::take(&mut *marks())
}
