//! M2 · Wiki.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

mod restore;

pub use restore::{WikiProfileRecord, load_wiki_profile};
