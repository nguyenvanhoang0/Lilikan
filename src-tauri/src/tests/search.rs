use std::{num::NonZeroU32, sync::atomic::AtomicBool};

use lilikan_core::{
    common::id::OpId,
    foundation::{
        n1_vault::opening::{VaultOpenReq, vault_open},
        n2_library::{LibStoryCreateReq, lib_story_create},
        n5_search::{
            SearchIndex, SearchProjectors, run_search_index, search_status, update_search_index,
        },
    },
};
use serde_json::json;

use super::{AppState, Harness, PANE_ID, journal, op, text_content};
use crate::state::utc_now_ms;

// Nghiệm thu P-B29: chuẩn bị chỉ mục trong kho thử rồi tìm và giải đích qua IPC.
#[test]
fn searches_and_resolves_a_chapter_in_a_caught_up_fixture() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let opened = app.open_main(target);
    let saved = app.call(
        "ed_doc_save",
        json!({
            "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
            "pane_id": PANE_ID, "expected_rev": opened["revision_id"], "save_kind": "auto",
            "content": text_content("🧑‍🚀 ông Sáu"),
        }),
    );

    let session = app.state().session().unwrap();
    let index = SearchIndex::bind(&session.vault, SearchProjectors::default()).unwrap();
    run_search_index(
        &index,
        NonZeroU32::MIN,
        utc_now_ms().unwrap(),
        &AtomicBool::new(false),
    )
    .unwrap();
    let status = app.call("search_status", json!({}));
    assert_eq!(status["updating"], false);
    assert!(status["generation"].is_number());

    let result = app.call(
        "search_query",
        json!({
            "query": "ông Sáu", "scope": { "kind": "context", "context_id": target["context_id"] },
            "limit": 1, "doc_kinds": ["chapter"],
        }),
    );
    assert_eq!(result["hits"].as_array().unwrap().len(), 1);
    assert_eq!(result["counts"]["segments"], 1);
    assert_eq!(result["counts"]["chapters_matched"], 1);
    assert_eq!(result["counts"]["chapters_in_scope"], 1);
    let hit = &result["hits"][0];
    assert_eq!(hit["source_id"], target["doc_id"]);
    assert_eq!(hit["revision_id"], saved["revision_id"]);
    assert_eq!(hit["match_utf16"], json!([6, 13]));

    let resolved = app.call(
        "search_target_resolve",
        json!({ "hit": hit, "version": "main_tip" }),
    );
    assert_eq!(resolved["status"], "khop");
    assert_eq!(resolved["doc_id"], target["doc_id"]);
    assert_eq!(resolved["revision_id"], saved["revision_id"]);
    assert_eq!(
        resolved["position"],
        json!({ "kind": "segment", "segment_key": "/content/1", "offset_utf16": 6 })
    );
}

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

    // Dựng phiên với một sự kiện còn chờ để kiểm lệnh đọc trạng thái.
    let state = AppState::new(root.path().join("app"), Box::new(|| None), None);
    state.keep_session(opened.vault_id, vault.clone()).unwrap();
    let app = Harness::start(state);
    for _ in 0..2 {
        let result = app.call("search_status", json!({}));
        assert_eq!(result["generation"], json!(ready.generation));
        assert_eq!(result["updating"], true);
    }
    assert!(search_status(&vault).unwrap().updating);

    let shelf = app.call("lib_shelf_list", json!({}));
    assert!(shelf["library_context_id"].is_string());
}
