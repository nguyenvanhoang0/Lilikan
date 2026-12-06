//! N1 · Kho và dữ liệu.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

pub mod archive;
pub mod core_events;
pub mod object_registry;
pub mod storage;

mod catalog {
    include!(concat!(env!("OUT_DIR"), "/vault_catalog.rs"));
}
