//! N5 · Tìm kiếm.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

mod analyzer;
mod doc;
mod index;
mod projectors;
mod query;
mod runner;

pub use analyzer::{fold_accents, has_accents, keep_accents};
pub use index::{SearchIndex, update_search_index};
pub use projectors::{
    SearchProjection, SearchProjector, SearchProjectors, SearchSegment, SearchTarget,
};
pub use query::{
    SearchHit, SearchQueryReq, SearchScope, SearchStatus, search_query, search_status,
};
pub use runner::run_search_index;

#[cfg(test)]
mod tests;
