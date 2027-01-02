//! Kiểu dùng chung cho mọi phần: ID theo loại đối tượng, lỗi chuẩn, thời điểm.
//! Quy ước ở `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` §3–4.

pub(crate) mod breakpoint;
pub mod clock;
pub mod defaults;
pub mod error;
pub(crate) mod file_ops;
pub mod id;
pub mod language;

/// Thời điểm UTC mili giây, như cột `*_utc_ms` trong SQLite. Xuất sang TypeScript là `number`.
pub type UtcMs = i64;
pub(crate) mod tag_name;
pub(crate) mod words;
