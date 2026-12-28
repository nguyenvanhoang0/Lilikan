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
        n5_search::{SearchIndex, SearchProjectors, search_status, update_search_index},
    },
};
use serde_json::{Value, json};

use super::{AppState, Harness, PANE_ID, journal, op, text_content};
use crate::state::utc_now_ms;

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

fn wal_size(path: &std::path::Path, name: &str) -> u64 {
    std::fs::metadata(path.join(format!("{name}-wal")))
        .map(|m| m.len())
        .unwrap_or(0)
}

fn noop_json(vault: &Vault, file: DbFile) -> String {
    match vault.probe77_checkpoint(file, "NOOP") {
        Ok((busy, log, ckpt)) => {
            let rem = if busy < 0 || log < 0 || ckpt < 0 {
                "null".into()
            } else {
                (log - ckpt).to_string()
            };
            format!("{{\"ok\":true,\"busy\":{busy},\"log\":{log},\"ckpt\":{ckpt},\"rem\":{rem}}}")
        }
        Err(err) => format!("{{\"ok\":false,\"err\":\"{}\"}}", err.code),
    }
}

fn pct(sorted: &[u64], num: usize, den: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (sorted.len() * num).div_ceil(den).saturating_sub(1);
    sorted[idx.min(sorted.len() - 1)]
}

fn large_content(seed: usize) -> Value {
    let para: String = (0..220).map(|i| format!("đoạn_{seed}_{i} ")).collect();
    json!({
        "type": "doc",
        "content": [
            { "type": "paragraph", "content": [{ "type": "text", "text": para }] },
            { "type": "paragraph", "content": [{ "type": "text", "text": para }] },
            { "type": "paragraph", "content": [{ "type": "text", "text": para }] },
            { "type": "paragraph", "content": [{ "type": "text", "text": format!("Bão tuyết {seed}") }] }
        ]
    })
}

fn save_large_chapter(
    app: &Harness,
    target: &Value,
    rev: &Value,
    seed: usize,
) -> Result<Value, String> {
    let payload = json!({
        "op_id": op(),
        "context_id": target["context_id"],
        "doc_id": target["doc_id"],
        "pane_id": PANE_ID,
        "expected_rev": rev,
        "save_kind": "auto",
        "content": large_content(seed)
    });
    match app.invoke("ed_doc_save", payload) {
        Ok(val) => Ok(val["revision_id"].clone()),
        Err(err) => Err(err["code"].as_str().unwrap_or("unknown").to_string()),
    }
}

// Đo Bước 1 P-A77: giữ nguyên dữ liệu PR #484 + ba đối chứng + Hướng 2 song song.
#[test]
fn a77_measure_close() {
    use lilikan_core::foundation::n1_vault::storage::probe77;
    let Ok(mode) = std::env::var("A77_MODE") else {
        return;
    };
    let idle = matches!(
        mode.as_str(),
        "idle" | "no_probe_idle" | "empty_wal_idle" | "stale_reader_idle" | "parallel_idle"
    );
    let parked = mode == "parked";
    let empty_wal = mode == "empty_wal_idle";
    let stale_reader = mode == "stale_reader_idle";
    let vfs = probe77::vfs_enabled();
    let parallel = probe77::parallel_close_enabled();

    let root = tempfile::tempdir().unwrap();
    let (app, id) = journal::start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let rev = app.open_main(target)["revision_id"].clone();
    let session = app.state().session().unwrap();
    drained(&session);
    let before = cursor(&session.vault);

    let data = root.path().join("data");
    let id_str = id.as_str().unwrap();
    let path = data.join("vaults").join(id_str);

    let held_reader = if stale_reader {
        let conn = rusqlite::Connection::open_with_flags(
            path.join("workspace.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        conn.execute_batch("BEGIN;").unwrap();
        let _: i64 = conn
            .query_row("SELECT count(*) FROM event_consumers", [], |r| r.get(0))
            .unwrap();
        Some(conn)
    } else {
        None
    };

    let (hit, held) = mpsc::channel();
    let (resume, release) = mpsc::channel();
    session
        .vault
        .write(DbFile::Index, |tx| {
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
    let probe = session.search_probe();
    probe.suppress.store(idle || parked, Ordering::Release);
    let (unpark, wait) = mpsc::channel();
    if parked {
        *probe.park.lock().unwrap() = Some(wait);
    }
    save_chapter(&app, target, &rev, "Bão tuyết");
    if idle || parked {
        assert!(search_status(&session.vault).unwrap().updating);
        assert!(held.try_recv().is_err());
    } else {
        held.recv_timeout(WAIT).unwrap();
    }

    let mut empty_wal_ok = true;
    let mut trunc_res = "null".to_string();
    if empty_wal {
        let (b, l, c) = session
            .vault
            .probe77_checkpoint(DbFile::Workspace, "TRUNCATE")
            .unwrap();
        trunc_res = format!("[{b},{l},{c}]");
        let (nb, nl, nc) = session
            .vault
            .probe77_checkpoint(DbFile::Workspace, "NOOP")
            .unwrap();
        empty_wal_ok = nb == 0 && nl == 0 && nc == 0;
    }

    let noop_ws = noop_json(&session.vault, DbFile::Workspace);
    let noop_jr = noop_json(&session.vault, DbFile::Journal);
    let noop_ix = if idle || parked {
        noop_json(&session.vault, DbFile::Index)
    } else {
        "{\"ok\":false,\"err\":\"held_by_test\"}".into()
    };
    let wal_ws = wal_size(&path, "workspace.sqlite3");
    let wal_jr = wal_size(&path, "journal.sqlite3");
    let wal_ix = wal_size(&path, "index.sqlite3");

    let soft = Duration::from_millis(
        crate::default_parameter("tim", "cho_dong_worker_tim").unwrap() as u64,
    );
    let state = app.state();

    let (reopened, timing, start_inst) = std::thread::scope(|scope| {
        let (done, returned) = mpsc::channel();
        let state = &state;
        let stages = session.observe_search_close();
        let mut retained = Some(session);
        if idle {
            drop(retained.take());
        }
        let closing = scope.spawn(move || {
            probe77::begin_close_trace();
            let start = Instant::now();
            state.close_vault();
            let closed = start.elapsed();
            drop(super::hold_vault_lock(&data, id_str));
            let lock_elapsed = start.elapsed();
            probe77::stop_external_monitor();
            probe77::set_recording(false);
            done.send((start, closed, lock_elapsed)).unwrap();
            let reopened = Vault::open(&path).unwrap();
            (reopened, start.elapsed())
        });
        let cancelled_at = stages.recv_timeout(WAIT).unwrap();
        let held_for = if idle {
            Duration::ZERO
        } else {
            assert_eq!(
                returned.recv_timeout(soft.saturating_sub(cancelled_at.elapsed())),
                Err(mpsc::RecvTimeoutError::Timeout)
            );
            drop(retained.take());
            let held_for = cancelled_at.elapsed();
            assert!(held_for >= soft);
            if parked {
                unpark.send(()).unwrap();
            } else {
                resume.send(()).unwrap();
            }
            held_for
        };
        let (start, closed, lock_elapsed) = returned.recv_timeout(WAIT).unwrap();
        let cancelled = cancelled_at.duration_since(start);
        let journal = stages.recv_timeout(WAIT).unwrap().duration_since(start);
        let joined = stages.recv_timeout(WAIT).unwrap().duration_since(start);
        let released = cancelled + held_for;
        let (reopened, reopen_elapsed) = closing.join().unwrap();
        assert!(released <= joined && joined <= closed);
        assert!(idle || lock_elapsed > soft);
        let timing = (
            cancelled.as_micros() as u64,
            journal.as_micros() as u64,
            released.as_micros() as u64,
            joined.as_micros() as u64,
            closed.as_micros() as u64,
            lock_elapsed.as_micros() as u64,
            reopen_elapsed.as_micros() as u64,
        );
        (reopened, timing, start)
    });

    if let Some(reader) = held_reader {
        drop(reader);
    }
    let hits: i64 = reopened
        .read(DbFile::Index, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM search_postings WHERE search_postings MATCH 'tuyết'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!((hits, cursor(&reopened)), (0, before));
    let over_900 = timing.5 >= 900_000;
    let json = format!(
        "{{\"kind\":\"close\",\"mode\":\"{mode}\",\"vfs\":{vfs},\"parallel\":{parallel},\"sqlite\":\"{}\",\"cycles_per_ms\":{},\"empty_wal_ok\":{empty_wal_ok},\"truncate\":{trunc_res},\"wal_bytes\":{{\"ws\":{wal_ws},\"jr\":{wal_jr},\"ix\":{wal_ix}}},\"noop\":{{\"ws\":{noop_ws},\"jr\":{noop_jr},\"ix\":{noop_ix}}},\"timing\":{{\"cancel_us\":{},\"journal_us\":{},\"release_us\":{},\"joined_us\":{},\"closed_us\":{},\"lock_us\":{},\"reopen_us\":{},\"over_900\":{over_900}}},\"trace\":{},\"drops\":{{\"ws\":{},\"jr\":{},\"ix\":{}}},\"external\":{},\"vfs_stats\":{}}}",
        probe77::sqlite_version(),
        probe77::cycles_per_ms(),
        timing.0,
        timing.1,
        timing.2,
        timing.3,
        timing.4,
        timing.5,
        timing.6,
        probe77::trace_json(start_inst),
        probe77::drop_span_json(DbFile::Workspace, start_inst),
        probe77::drop_span_json(DbFile::Journal, start_inst),
        probe77::drop_span_json(DbFile::Index, start_inst),
        probe77::external_json(),
        probe77::stats_json(),
    );
    eprintln!("A77_JSON {json}");
}

// Đo Bước 1 P-A77 (Hướng 1): thời gian lưu Doc p50/p95/max và đóng kho khi dùng PASSIVE.
#[test]
fn a77_measure_h1() {
    use lilikan_core::foundation::n1_vault::storage::probe77;
    let Ok(mode) = std::env::var("A77_H1_MODE") else {
        return;
    };
    let with_writer_passive = mode == "writer_passive";
    let with_sep_passive = mode == "sep_conn_passive" || mode == "sep_conn_passive_reader";
    let with_reader = mode == "sep_conn_passive_reader";
    let saves = 40usize;

    let root = tempfile::tempdir().unwrap();
    let (app, id) = journal::start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let mut rev = app.open_main(target)["revision_id"].clone();
    let session = app.state().session().unwrap();
    drained(&session);
    session.search_probe().suppress.store(true, Ordering::Release);

    let data = root.path().join("data");
    let id_str = id.as_str().unwrap();
    let path = data.join("vaults").join(id_str);
    let ws_path = path.join("workspace.sqlite3");

    let (ckpt_tx, ckpt_rx) = mpsc::channel::<()>();
    let sep_stop = Arc::new(AtomicBool::new(false));
    let sep_stop_bg = sep_stop.clone();
    let sep_path = ws_path.clone();
    let bg_handle = if with_writer_passive || with_sep_passive {
        let sep_vault = session.vault.clone();
        Some(std::thread::spawn(move || {
            let mut durs = Vec::new();
            let mut busies = 0usize;
            let mut last = (0i32, 0i32, 0i32);
            let sep_conn = if with_sep_passive {
                let c = rusqlite::Connection::open(&sep_path).unwrap();
                c.busy_timeout(Duration::from_millis(500)).unwrap();
                Some(c)
            } else {
                None
            };
            while ckpt_rx.recv().is_ok() {
                if sep_stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let t0 = Instant::now();
                let res = if let Some(ref conn) = sep_conn {
                    conn.query_row("PRAGMA main.wal_checkpoint(PASSIVE)", [], |r| {
                        Ok((r.get::<_, i32>(0)?, r.get::<_, i32>(1)?, r.get::<_, i32>(2)?))
                    })
                    .map_err(|e| e.to_string())
                } else {
                    sep_vault
                        .probe77_checkpoint(DbFile::Workspace, "PASSIVE")
                        .map_err(|e| e.code)
                };
                durs.push(t0.elapsed().as_micros() as u64);
                if let Ok(triple) = res {
                    if triple.0 != 0 {
                        busies += 1;
                    }
                    last = triple;
                } else {
                    busies += 1;
                }
            }
            drop(sep_conn);
            (durs, busies, last)
        }))
    } else {
        None
    };

    let mut held_reader = None;
    let mut save_us = Vec::with_capacity(saves);
    let mut save_busy = 0usize;
    for i in 0..saves {
        if with_reader && i == saves / 2 {
            let conn = rusqlite::Connection::open_with_flags(
                &ws_path,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            conn.execute_batch("BEGIN;").unwrap();
            let _: i64 = conn
                .query_row("SELECT count(*) FROM event_consumers", [], |r| r.get(0))
                .unwrap();
            held_reader = Some(conn);
        }
        let t0 = Instant::now();
        match save_large_chapter(&app, target, &rev, i) {
            Ok(next_rev) => rev = next_rev,
            Err(code) => {
                if code == "db.busy" {
                    save_busy += 1;
                }
            }
        }
        save_us.push(t0.elapsed().as_micros() as u64);
        if (with_writer_passive || with_sep_passive) && (i + 1) % 5 == 0 {
            let _ = ckpt_tx.send(());
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    let join_t0 = Instant::now();
    sep_stop.store(true, Ordering::Release);
    drop(ckpt_tx);
    let (passive_durs, passive_busy, passive_last) = bg_handle
        .map(|h| h.join().unwrap())
        .unwrap_or_else(|| (Vec::new(), 0, (0, 0, 0)));
    let sep_join_us = join_t0.elapsed().as_micros() as u64;

    let noop_ws = noop_json(&session.vault, DbFile::Workspace);
    let wal_ws = wal_size(&path, "workspace.sqlite3");
    let wal_jr = wal_size(&path, "journal.sqlite3");
    let wal_ix = wal_size(&path, "index.sqlite3");

    let state = app.state();
    drop(session);
    probe77::begin_close_trace();
    let start_inst = Instant::now();
    state.close_vault();
    let closed_us = start_inst.elapsed().as_micros() as u64;
    drop(super::hold_vault_lock(&data, id_str));
    let lock_us = start_inst.elapsed().as_micros() as u64;
    probe77::stop_external_monitor();
    probe77::set_recording(false);
    let drop_ws = probe77::drop_span_json(DbFile::Workspace, start_inst);
    let drop_jr = probe77::drop_span_json(DbFile::Journal, start_inst);
    let drop_ix = probe77::drop_span_json(DbFile::Index, start_inst);
    let ext_json = probe77::external_json();
    let reopened = Vault::open(&path).unwrap();
    let reopen_us = start_inst.elapsed().as_micros() as u64;
    drop(held_reader);
    drop(reopened);

    save_us.sort_unstable();
    let mut pd = passive_durs;
    pd.sort_unstable();
    let mean_save_us = if save_us.is_empty() {
        0
    } else {
        save_us.iter().sum::<u64>() / save_us.len() as u64
    };
    let json = format!(
        "{{\"kind\":\"h1\",\"mode\":\"{mode}\",\"saves\":{saves},\"save_busy\":{save_busy},\"save_p50_us\":{},\"save_p95_us\":{},\"save_max_us\":{},\"save_mean_us\":{mean_save_us},\"passive_n\":{},\"passive_busy\":{passive_busy},\"passive_p50_us\":{},\"passive_p95_us\":{},\"passive_max_us\":{},\"passive_last\":[{},{},{}],\"sep_join_us\":{sep_join_us},\"wal_bytes\":{{\"ws\":{wal_ws},\"jr\":{wal_jr},\"ix\":{wal_ix}}},\"noop_ws\":{noop_ws},\"timing\":{{\"closed_us\":{closed_us},\"lock_us\":{lock_us},\"reopen_us\":{reopen_us}}},\"drops\":{{\"ws\":{drop_ws},\"jr\":{drop_jr},\"ix\":{drop_ix}}},\"external\":{ext_json},\"sqlite\":\"{}\",\"cycles_per_ms\":{}}}",
        pct(&save_us, 50, 100),
        pct(&save_us, 95, 100),
        pct(&save_us, 100, 100),
        pd.len(),
        pct(&pd, 50, 100),
        pct(&pd, 95, 100),
        pct(&pd, 100, 100),
        passive_last.0,
        passive_last.1,
        passive_last.2,
        probe77::sqlite_version(),
        probe77::cycles_per_ms(),
    );
    eprintln!("A77_JSON {json}");
}
