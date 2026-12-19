use std::{
    num::NonZeroU32,
    thread,
    time::{Duration, Instant},
};

use lilikan_core::{
    common::id::OpId,
    foundation::{
        n1_vault::opening::{VaultOpenReq, vault_open},
        n2_library::{LibStoryCreateReq, lib_story_create},
        n5_search::{SearchIndex, SearchProjectors, search_status, update_search_index},
    },
};
use serde_json::json;
use tauri::Manager;

use super::{AppState, Harness};
use crate::state::utc_now_ms;

// P-B29 vòng 1, Chặn 6: chỉ đọc trạng thái thì con trỏ vẫn chưa được xác nhận.
#[test]
fn search_status_reports_pending_work_without_draining_it() {
    let root = tempfile::tempdir().unwrap();
    let work = root.path().join("workspace");
    let destination = root.path().join("destination");
    std::fs::create_dir(&destination).unwrap();
    let (vault, opened) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: work.to_str().unwrap().into(),
        vault_folder: Some(destination.to_str().unwrap().into()),
    })
    .unwrap();
    let index = SearchIndex::bind(&vault, SearchProjectors::default()).unwrap();
    let now = utc_now_ms().unwrap();
    update_search_index(&index, NonZeroU32::MIN, now).unwrap();
    let ready = search_status(&vault).unwrap();
    assert!(!ready.updating);
    lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, now).unwrap();
    assert!(search_status(&vault).unwrap().updating);

    // Dựng phiên trực tiếp, để chưa đánh thức bộ chạy nền trong lúc kiểm lệnh đọc.
    let state = AppState::new(root.path().join("app"), Box::new(|| None), None);
    state.keep_session(opened.vault_id, vault.clone()).unwrap();
    let app = Harness::start(state);
    let result = app.call("search_status", json!({}));
    assert_eq!(result["generation"], json!(ready.generation));
    assert_eq!(result["updating"], true);
    assert!(search_status(&vault).unwrap().updating);

    let shelf = app.call("lib_shelf_list", json!({}));
    assert!(shelf["library_context_id"].is_string());
    let session = app._app.state::<AppState>().session().unwrap();
    session.request_search_update();
    // Chỉ lượt nền được tiến con trỏ sau khi được đánh thức.
    let deadline = Instant::now() + Duration::from_secs(5);
    while search_status(&vault).unwrap().updating && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(app.call("search_status", json!({}))["updating"], false);
}
