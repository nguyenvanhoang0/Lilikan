//! N1 · Kho và dữ liệu.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

pub mod archive;
pub mod assets;
pub mod backup;
pub(super) mod chapter_notes;
pub mod core_events;
pub mod export;
mod file_errors;
pub mod import;
pub mod jobs;
mod link_address;
pub mod manuscript;
pub mod object_registry;
pub mod opening;
pub mod package;
pub mod provenance;
pub mod rebuild;
pub mod storage;

mod catalog {
    include!(concat!(env!("OUT_DIR"), "/vault_catalog.rs"));
}
