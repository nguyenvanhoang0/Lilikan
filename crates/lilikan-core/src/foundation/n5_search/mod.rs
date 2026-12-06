//! N5 · Tìm kiếm.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

mod analyzer;
mod index;
mod query;

pub use analyzer::{fold_accents, has_accents, keep_accents};
pub use index::update_search_index;
pub use query::{
    SearchHit, SearchQueryReq, SearchScope, SearchStatus, search_query, search_status,
};

#[cfg(test)]
mod tests;
