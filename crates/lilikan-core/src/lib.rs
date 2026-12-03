//! Lõi Lilikan.
//!
//! Bố cục theo `docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md` §2 và danh mục mô-đun 02/12:
//! `chung` (kiểu dùng chung), `nen` (N1–N6), `mo_dun` (M1–M10), `hop_dong` (hợp đồng đọc giữa mô-đun).
//! Lõi không phụ thuộc Tauri; adapter ở `src-tauri/`.

pub mod chung;
pub mod hop_dong;
pub mod mo_dun;
pub mod nen;
