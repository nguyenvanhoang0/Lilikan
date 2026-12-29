//! Lõi Lilikan.
//!
//! Bố cục theo `docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md` §2 và danh mục mô-đun 02/12:
//! `common` (kiểu dùng chung), `foundation` (phần nền N1–N6), `modules` (mô-đun M1–M10),
//! `contracts` (hợp đồng đọc giữa mô-đun). Quy ước mã: `docs/quy-trinh/quy-uoc-ma.md`.
//! Lõi không phụ thuộc Tauri; adapter ở `src-tauri/`.

pub mod b54_trace;
pub mod common;
pub mod contracts;
pub mod foundation;
pub mod modules;
