//! N6 · Khung và cấu hình.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

/// Thiết lập hiệu lực theo phạm vi, bộ công cụ và tùy chọn trên máy.
pub mod configuration;

pub mod diagnostics;

/// Bộ ghi phiên và quãng viết cục bộ của kho.
pub mod session_recorder;
