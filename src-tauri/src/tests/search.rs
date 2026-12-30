use std::{
    num::NonZeroU32,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

use lilikan_core::{
    common::id::OpId,
    foundation::{
        n1_vault::{
            opening::{VaultOpenReq, vault_open},
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
        n5_search::{SearchIndex, search_status, update_search_index},
    },
};
use serde_json::{Value, json};

use super::{AppState, Harness, PANE_ID, journal, op, text_content};
use crate::{backup::search_projectors, state::utc_now_ms};

// Chỉ mục lỗi để lại dấu, tự thử lại, không chặn kho (P-G26).
mod faults;

// Nghiệm thu P-B54 ca 1, P-B29: đợi worker sau commit rồi tìm và giải đích qua IPC.
#[test]
fn b54_searches_and_resolves_a_chapter_after_save() {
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
    drained(&session);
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
    app.state().close_vault();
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
    let index = SearchIndex::bind(&vault, search_projectors().unwrap()).unwrap();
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

const WAIT: Duration = Duration::from_secs(10);

fn save_chapter(app: &Harness, target: &Value, rev: &Value, text: &str) -> Value {
    app.call(
        "ed_doc_save",
        json!({
            "op_id":op(), "context_id":target["context_id"],"doc_id":target["doc_id"],
            "pane_id":PANE_ID,"expected_rev":rev,"save_kind":"auto","content":text_content(text)
        }),
    )["revision_id"]
        .clone()
}

fn cursor(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT last_seq FROM event_consumers WHERE consumer_key='search'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-B54 ca 5: lỗi commit Index đúng một lần, lần ghi sau đánh thức lại.
#[test]
fn b54_failed_write_waits_for_next_commit() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let mut rev = app.open_main(target)["revision_id"].clone();
    let session = app.state().session().unwrap();
    let vault = &session.vault;
    drained(&session);
    let worker = session.search_cancellation();
    for n in cursor(vault)..41 {
        rev = save_chapter(&app, target, &rev, &format!("Chương {n}"));
        drained(&session);
    }
    assert_eq!(cursor(vault), 41);
    let armed = Arc::new(AtomicBool::new(false));
    let fail = armed.clone();
    vault
        .write(DbFile::Index, |tx| {
            tx.commit_hook(Some(move || fail.swap(false, Ordering::SeqCst)))?;
            Ok(())
        })
        .unwrap();
    armed.store(true, Ordering::SeqCst);
    rev = save_chapter(&app, target, &rev, "Mùa đông");
    let start = Instant::now();
    while session.search_diagnostic().is_none() {
        assert!(start.elapsed() < WAIT, "missing diagnostics");
        std::thread::yield_now();
    }
    assert_eq!(
        session.search_diagnostic().as_deref(),
        Some("Search index update failed: db.integrity")
    );
    assert!(!armed.load(Ordering::SeqCst));
    for _ in 0..2 {
        assert_eq!(app.call("search_status", json!({}))["updating"], true);
        assert_eq!(cursor(vault), 41);
    }
    save_chapter(&app, target, &rev, "Mùa xuân");
    drained(&session);
    assert_eq!(cursor(vault), 43);
    assert!(Arc::ptr_eq(&worker, &session.search_cancellation()));
    app.state().close_vault();
}

// Nghiệm thu P-B54 ca 2, 3, 7, 8: giữ lượt thật khi SQLite đã ghi đoạn cuối.
#[test]
fn b54_close_during_index_write() {
    let root = tempfile::tempdir().unwrap();
    let (app, id) = journal::start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let rev = app.open_main(target)["revision_id"].clone();
    let session = app.state().session().unwrap();
    drained(&session);
    let before = cursor(&session.vault);
    let (hit, held) = mpsc::channel();
    let (resume, release) = mpsc::channel();
    session
        .vault
        .write(DbFile::Index, |tx| {
            // text_content có hai đoạn. SQLite báo ghi docsize khi chèn từng đoạn FTS.
            let mut segments = 0;
            tx.update_hook(Some(
                move |action: rusqlite::hooks::Action, _: &str, table: &str, _: i64| {
                    if table == "search_postings_docsize"
                        && action == rusqlite::hooks::Action::SQLITE_INSERT
                    {
                        segments += 1;
                        if segments == 2 {
                            let _ = hit.send(());
                            let _ = release.recv_timeout(WAIT);
                        }
                    }
                },
            ))?;
            Ok(())
        })
        .unwrap();
    save_chapter(&app, target, &rev, "Bão tuyết");
    held.recv_timeout(WAIT).unwrap();
    let soft = Duration::from_millis(
        crate::default_parameter("tim", "cho_dong_worker_tim").unwrap() as u64,
    );
    let state = app.state();
    let data = root.path().join("data");
    let id = id.as_str().unwrap();
    let path = data.join("vaults").join(id);
    let vault = std::thread::scope(|scope| {
        let (done, returned) = mpsc::channel();
        let state = &state;
        let stages = session.observe_search_close();
        let closing = scope.spawn(move || {
            let start = Instant::now();
            state.close_vault();
            let closed = start.elapsed();
            // Mở trong cùng tiến trình có thể dùng lại Vault còn sống (MHT-05).
            // Lấy thử khóa đúng một lần để chứng minh handle cuối đã nhả.
            drop(super::hold_vault_lock(&data, id));
            done.send((start, closed, start.elapsed())).unwrap();
            Vault::open(&path).unwrap()
        });
        let cancelled_at = stages.recv_timeout(WAIT).unwrap();
        assert_eq!(
            returned.recv_timeout(soft.saturating_sub(cancelled_at.elapsed())),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        let held_for = cancelled_at.elapsed();
        assert!(held_for >= soft);
        drop(session);
        resume.send(()).unwrap();
        let (start, closed, elapsed) = returned.recv_timeout(WAIT).unwrap();
        let cancelled = cancelled_at.duration_since(start);
        let journal = stages.recv_timeout(WAIT).unwrap().duration_since(start);
        let joined = stages.recv_timeout(WAIT).unwrap().duration_since(start);
        let released = cancelled + held_for;
        let trace = format!(
            "cancel={cancelled:?} release={released:?} journal={journal:?} joined={joined:?} closed={closed:?} lock={elapsed:?}"
        );
        assert!(released <= joined && joined <= closed, "{trace}");
        // P-A77 ca 9 kiểm hạn nhả khóa 900 ms. P-B54 vẫn phải chờ worker và mở lại ngay.
        eprintln!("{trace}");
        assert!(elapsed > soft, "{trace}");
        closing.join().unwrap()
    });
    let hits: i64 = vault
        .read(DbFile::Index, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM search_postings WHERE search_postings MATCH 'tuyết'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!((hits, cursor(&vault)), (0, before));
}

// Nghiệm thu P-B54 ca 4: hồi quy b17, xanh trên mã cũ. Tiến trình con thử đúng một lần.
#[test]
fn b54_other_process_cannot_open_live_vault() {
    const CHILD: &str = "LILIKAN_B54_TEST_VAULT";
    if let Some(path) = std::env::var_os(CHILD) {
        assert_eq!(Vault::open(path).err().unwrap().code, "vault.locked");
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let (app, id) = journal::start(root.path());
    let path = root.path().join("data/vaults").join(id.as_str().unwrap());
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::search::b54_other_process_cannot_open_live_vault",
        ])
        .env(CHILD, path)
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && report.contains("1 passed"),
        "{report}"
    );
    app.state().close_vault();
}

// Đợi mọi tín hiệu đã nhận kết thúc. Con trỏ bằng đầu sự kiện vẫn có thể còn một tín hiệu chờ.
pub(super) fn drained(session: &crate::state::Session) -> usize {
    let probe = session.search_probe();
    let start = Instant::now();
    loop {
        let done = probe.completed.load(Ordering::Acquire);
        if done == probe.sent.load(Ordering::Acquire) {
            assert!(
                !search_status(&session.vault).unwrap().updating,
                "index still behind after all wakes"
            );
            return done;
        }
        assert!(start.elapsed() < WAIT, "worker did not become idle");
        std::thread::yield_now();
    }
}

// Nghiệm thu P-B54: chỉ commit có đổi dữ liệu mới báo, con trỏ của worker không tự đánh thức.
#[test]
fn b54_worker_rests_after_changed_commit() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let session = app.state().session().unwrap();
    let before = drained(&session);
    lib_story_create(
        &session.vault,
        LibStoryCreateReq { op_id: OpId::new() },
        utc_now_ms().unwrap(),
    )
    .unwrap();
    assert_eq!(drained(&session), before + 1);
    session.vault.write(DbFile::Workspace, |_| Ok(())).unwrap();
    assert_eq!(drained(&session), before + 1);
    app.state().close_vault();
}

// Nghiệm thu P-B54: bản sao Vault của việc nền ghi trước và sau khi đóng phiên.
#[test]
fn b54_background_commit_stops_notifying_at_close() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let session = app.state().session().unwrap();
    let before = drained(&session);
    let probe = session.search_probe();
    let vault = session.vault.clone();
    let (ready, seen) = mpsc::channel();
    let (release, resume) = mpsc::channel();
    let background = std::thread::spawn(move || {
        let create = || {
            lib_story_create(
                &vault,
                LibStoryCreateReq { op_id: OpId::new() },
                utc_now_ms().unwrap(),
            )
            .unwrap()
        };
        create();
        ready.send(()).unwrap();
        resume.recv_timeout(WAIT).unwrap();
        create();
        assert!(search_status(&vault).unwrap().updating);
    });
    seen.recv_timeout(WAIT).unwrap();
    let accepted = probe.sent.load(Ordering::Acquire);
    let attempts = probe.attempted.load(Ordering::Acquire);
    drop(session);
    app.state().close_vault();
    release.send(()).unwrap();
    background.join().unwrap();
    assert_eq!(accepted, before + 1);
    assert_eq!(probe.attempted.load(Ordering::Acquire), attempts);
    assert_eq!(probe.sent.load(Ordering::Acquire), accepted);
}
