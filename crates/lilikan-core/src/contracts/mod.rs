//! Hợp đồng đọc có phiên bản giữa các mô-đun (wiki.v1, timeline.v1, lich.v1).
//!
//! Định nghĩa của TL ở `docs/phat-trien/hop-dong/`. Bên đọc chỉ dùng các kiểu của hợp đồng,
//! không đọc bảng của bên cung cấp.

mod integer;

/// Hợp đồng đọc Lịch.
pub mod calendar;
/// Bên cung cấp mẫu đọc các ca JSON của hợp đồng.
pub mod fixture;
/// Hợp đồng đọc Timeline.
pub mod timeline;
/// Hợp đồng đọc Wiki.
pub mod wiki;
