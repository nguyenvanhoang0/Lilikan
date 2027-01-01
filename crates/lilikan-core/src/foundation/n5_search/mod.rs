//! N5 · Tìm kiếm.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

mod analyzer;
mod doc;
mod index;
mod matches;
mod object_hits;
mod objects;
mod positions;
mod projectors;
mod query;
mod rebuild;
mod runner;
mod target;

pub use analyzer::{fold_accents, has_accents, keep_accents};
pub use doc::read_segment;
pub use index::{SearchIndex, update_search_index};
pub use object_hits::{ObjectHit, TermMatcher, candidate_sources, search_object_hits};
pub use objects::{SearchObject, search_objects, split_terms};
pub use projectors::{
    SearchProjection, SearchProjector, SearchProjectors, SearchSegment, SearchTarget,
};
pub use query::{
    SearchCounts, SearchDocKind, SearchHit, SearchQueryReq, SearchQueryRes, SearchScope,
    SearchSources, SearchStatus, search_query, search_status,
};
pub use rebuild::{cancel_search_rebuild, start_search_after_restore, start_search_rebuild};
pub use runner::run_search_index;
pub use target::{
    ResolvedSearchTarget, SearchTargetPosition, SearchTargetStatus, SearchTargetVersion,
    resolve_search_target, resolve_search_target_for_open,
};

#[cfg(test)]
mod tests;
