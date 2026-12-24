//! Hợp đồng đọc có phiên bản giữa các mô-đun (wiki.v1, timeline.v1, lich.v1).
//!
//! Định nghĩa của TL ở `docs/phat-trien/hop-dong/`. Bên đọc chỉ dùng các kiểu của hợp đồng,
//! không đọc bảng của bên cung cấp.

/// Hợp đồng đọc Lịch.
pub mod calendar;
pub(crate) mod doc_references;
/// Bên cung cấp mẫu đọc các ca JSON của hợp đồng.
pub mod fixture;
/// Hợp đồng đọc Timeline.
pub mod timeline;
/// Hợp đồng đọc Wiki.
pub mod wiki;

/// Cận số nguyên dùng chung cho hợp đồng đọc (Hợp đồng giao tiếp §3, MHT-01).
const MAX_SAFE_INTEGER: i64 = (1_i64 << 53) - 1;

fn as_safe_integer(number: &serde_json::Number) -> Option<i64> {
    let value = number.as_i64()?;
    (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER)
        .contains(&value)
        .then_some(value)
}
/// Điểm nối ghi trong giao dịch gộp Wiki.
pub mod profile_merge;
