//! Bản A: `main`, không có worker.
use super::{Harness, WAIT};
use crate::state::utc_now_ms;
use lilikan_core::{
    foundation::n5_search::{SearchIndex, SearchProjectors, run_search_index, search_status},
    modules::{m01_idea::IdeaSearchProjector, m02_wiki::search::WikiSearchProjector},
};
use std::time::Instant;

pub(super) const NAME: &str = "A";

// Bản A không có ai chạy chỉ mục, nên phép đo tự dựng để hai bản cùng xuất phát từ kho đã bắt kịp.
pub(super) fn settle(app: &Harness) {
    let session = app.state().session().unwrap();
    if !search_status(&session.vault).unwrap().updating {
        return;
    }
    let mut sources = SearchProjectors::default();
    sources.register(IdeaSearchProjector).unwrap();
    sources.register(WikiSearchProjector).unwrap();
    let index = SearchIndex::bind(&session.vault, sources).unwrap();
    let start = Instant::now();
    run_search_index(
        &index,
        std::num::NonZeroU32::new(200).unwrap(),
        utc_now_ms().unwrap(),
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    assert!(start.elapsed() < WAIT);
}

pub(super) fn wait_until_busy() -> Instant {
    Instant::now()
}
