//! Nghiệm thu P-B87: tập nguồn đã chiếu và bộ lọc `source_parts`.

use std::num::NonZeroU32;

use crate::foundation::{
    n1_vault::jobs::JobPhase,
    n5_search::{
        SearchHit, SearchQueryReq, SearchQueryRes, SearchScope, SearchSources, search_query,
        start_search_after_restore,
    },
};
use serde_json::json;

use super::super::{rebuild_jobs::wait_until_idle, save};
use super::{
    AppError, Arc, AtomicBool, AtomicUsize, BATCH_LIMIT, Connection, CoreEvent, DbFile,
    ModuleLevel, Mutex, NOW, NoteProjector, Notes, SearchIndex, SearchProjection, SearchProjector,
    SearchProjectors, SearchTarget, SnapshotPause, Uuid, Vault, WAIT, Workspace, mpsc, notes_index,
    run, search_status, seed_note, set_level, stored_notes, thread,
};

/// Nguồn thứ hai không có đích, chỉ để đổi thứ tự đăng ký.
struct EmptySource;

impl SearchProjector for EmptySource {
    fn name(&self) -> &'static str {
        "fixture empty"
    }

    fn source_part(&self) -> &'static str {
        "m01_idea"
    }

    fn source_kind(&self) -> &'static str {
        "idea"
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &[]
    }

    fn targets(&self, _: &Connection, _: &CoreEvent) -> Result<Vec<SearchTarget>, AppError> {
        Ok(Vec::new())
    }

    fn snapshot_targets(&self, _: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        Ok(Vec::new())
    }

    fn project(
        &self,
        _: &Connection,
        _: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        Ok(None)
    }
}

/// Chỉ mục như bản cũ để lại: chỉ có bản văn, chưa có cột và dòng sổ của index/0002.
const OLD_INDEX: &str = "DELETE FROM search_postings WHERE rowid IN
       (SELECT fts_rowid FROM search_sources WHERE source_part <> 'n3');
     DELETE FROM search_sources WHERE source_part <> 'n3';
     ALTER TABLE search_meta DROP COLUMN projected_sources;
     DELETE FROM schema_migrations WHERE seq = 2;";

const DOC_TEXT: &str = "bến đò chiều";
const NOTE_TEXT: &str = "ông Sáu lái đò";

/// Kho có một Doc và một hồ sơ, chỉ mục là của bản cũ, con trỏ đã ở đầu sự kiện.
fn old_index(read_only: bool) -> (Workspace, Uuid) {
    let mut workspace = Workspace::new();
    let (index, _) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Basic);
    let doc = workspace.create_doc(&workspace.editor(), "Nháp");
    save(&workspace.editor(), doc, DOC_TEXT);
    let note = Uuid::new_v4();
    seed_note(&workspace, note, NOTE_TEXT);
    run(&index).unwrap();
    if read_only {
        workspace
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_capabilities
                     VALUES ('future.testing', 'future', 1, 0, 1, 'future', 1)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
    }
    drop(index);
    workspace.close();
    Connection::open(workspace.directory.join("index.sqlite3"))
        .unwrap()
        .execute_batch(OLD_INDEX)
        .unwrap();
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
    assert_eq!(workspace.vault().is_read_only(), read_only);
    (workspace, note)
}

pub(super) fn notes() -> Arc<Notes> {
    Arc::new(Notes {
        fail: AtomicBool::new(false),
        visits: AtomicUsize::new(0),
        snapshot_pause: Mutex::new(None),
    })
}

fn bind(workspace: &Workspace, notes: &Arc<Notes>, notes_first: bool) -> SearchIndex {
    let mut registry = SearchProjectors::default();
    if notes_first {
        registry.register(NoteProjector(Arc::clone(notes))).unwrap();
        registry.register(EmptySource).unwrap();
    } else {
        registry.register(EmptySource).unwrap();
        registry.register(NoteProjector(Arc::clone(notes))).unwrap();
    }
    SearchIndex::bind(workspace.vault(), registry).unwrap()
}

// Ca 0 · Chỉ mục cũ dựng lại đúng một lần; mở lần hai với thứ tự đăng ký khác không dựng nữa.
#[test]
fn p_b87_old_index_rebuilds_once_for_added_sources() {
    let (mut workspace, note) = old_index(false);
    let before = search_status(workspace.vault()).unwrap();
    let index = bind(&workspace, &notes(), true);
    assert!(search_status(workspace.vault()).unwrap().updating);
    run(&index).unwrap();
    let built = search_status(workspace.vault()).unwrap();
    assert!(!built.updating);
    assert_eq!(built.generation, before.generation.map(|value| value + 1));
    assert_eq!(stored_notes(&workspace, note), 1);
    assert_eq!(workspace.query(NOTE_TEXT)[0].source_id, note);

    drop(index);
    workspace.close();
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
    let notes = notes();
    let index = bind(&workspace, &notes, false);
    // P-C36: chỉ còn phép kiểm tệp của lượt mở này.
    let reopened = search_status(workspace.vault()).unwrap();
    assert!(reopened.updating);
    assert_eq!(reopened.generation, built.generation);
    assert_eq!(
        start_search_after_restore(&index, BATCH_LIMIT, NOW).unwrap(),
        None
    );
    run(&index).unwrap();
    assert_eq!(search_status(workspace.vault()).unwrap(), built);
    assert_eq!(notes.visits.load(super::Ordering::Relaxed), 0);
}

// Ca 0 kề · Đường sau phục hồi cũng nhận ra chỉ mục thiếu nguồn.
#[test]
fn p_b87_restore_start_rebuilds_an_index_missing_sources() {
    let (workspace, note) = old_index(false);
    let index = bind(&workspace, &notes(), true);
    let job = start_search_after_restore(&index, BATCH_LIMIT, NOW)
        .unwrap()
        .unwrap();
    // Việc chỉ báo xong sau khi công bố, nên chờ theo việc thì không mở Index trong lúc thay tệp: mở đúng
    // lúc đó, SQLite trên Windows có thể trả «locking protocol» (P-C19, P-C52).
    let started = std::time::Instant::now();
    loop {
        match workspace.vault().job_status(job).unwrap().phase {
            JobPhase::Done => break,
            JobPhase::Queued | JobPhase::Running => {}
            phase => panic!("index rebuild ended as {phase:?}"),
        }
        assert!(started.elapsed() < WAIT, "index rebuild is stuck");
        thread::yield_now();
    }
    wait_until_idle(&index);
    assert!(!search_status(workspace.vault()).unwrap().updating);
    assert_eq!(stored_notes(&workspace, note), 1);
}

// Ca 0 kề (B2) · Dọn kho thử chờ luồng nền nhả Vault, để Windows xóa được tệp.
#[test]
fn p_b87_fixture_cleanup_waits_for_background_vault() {
    let workspace = Workspace::new();
    let directory = workspace.directory.clone();
    let database = directory.join("workspace.sqlite3");
    let held = workspace.vault().clone();
    let (close, closing) = mpsc::channel();
    let holder = thread::spawn(move || {
        closing.recv_timeout(WAIT).unwrap();
        thread::sleep(std::time::Duration::from_millis(100));
        let kept = database.exists();
        drop(held);
        kept
    });
    close.send(()).unwrap();
    drop(workspace);
    assert!(holder.join().unwrap(), "fixture was removed while open");
    assert!(!directory.exists());
}

// Ca 0d · Đang dựng lại vì đổi nguồn: bản văn vẫn tìm được từ thế hệ cũ.
#[test]
fn p_b87_document_search_keeps_working_during_source_rebuild() {
    let (workspace, note) = old_index(false);
    let notes = notes();
    let (reached, wait_reached) = mpsc::channel();
    let (resume, wait_resume) = mpsc::channel();
    *notes.snapshot_pause.lock().unwrap() = Some(SnapshotPause {
        reached,
        resume: wait_resume,
    });
    let index = bind(&workspace, &notes, true);
    thread::scope(|scope| {
        let running = scope.spawn(|| run(&index));
        wait_reached.recv_timeout(WAIT).unwrap();
        let hits = workspace.query(DOC_TEXT);
        let updating = search_status(workspace.vault()).unwrap().updating;
        resume.send(()).unwrap();
        running.join().unwrap().unwrap();
        assert_eq!(hits.len(), 1);
        assert!(updating);
    });
    assert_eq!(workspace.query(DOC_TEXT).len(), 1);
    assert_eq!(workspace.query(NOTE_TEXT)[0].source_id, note);
}

// Kho chỉ đọc không chạy index/0002: chưa biết tập nguồn thì không lỗi, không báo cập nhật mãi.
#[test]
fn p_b87_read_only_vault_treats_old_index_as_ready() {
    let (workspace, _) = old_index(true);
    let index = bind(&workspace, &notes(), true);
    assert!(!search_status(workspace.vault()).unwrap().updating);
    assert_eq!(workspace.query(DOC_TEXT).len(), 1);
    run(&index).unwrap();
    update_is_quiet(&index);
}

fn update_is_quiet(index: &SearchIndex) {
    super::update_search_index(index, BATCH_LIMIT, NOW).unwrap();
    assert_eq!(
        start_search_after_restore(index, BATCH_LIMIT, NOW).unwrap(),
        None
    );
}

fn from_parts(workspace: &Workspace, limit: u32, parts: Option<&[&str]>) -> SearchQueryRes {
    search_query(
        workspace.vault(),
        SearchQueryReq {
            query: "ông Sáu",
            scope: SearchScope::Context(workspace.context),
            limit: NonZeroU32::new(limit).unwrap(),
            doc_kinds: None,
            sources: parts.map(|parts| SearchSources {
                parts: parts.iter().map(|part| (*part).into()).collect(),
                docs: Vec::new(),
            }),
        },
    )
    .unwrap()
}

fn count_part(hits: &[SearchHit], part: &str) -> usize {
    hits.iter().filter(|hit| hit.source_part == part).count()
}

// Ca 4, 6 · 100 đoạn và 10 hồ sơ cùng khớp: lọc trước khi cắt giới hạn, vắng bộ lọc thì như cũ.
#[test]
fn p_b87_source_parts_filter_before_limit() {
    let workspace = Workspace::new();
    let (index, _) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Basic);
    let doc = workspace.create_doc(&workspace.editor(), "Nháp");
    let paragraphs: Vec<_> = (0..100)
        .map(|i| {
            json!({"type": "paragraph", "attrs": {"id": format!("p{i}")},
            "content": [{"type": "text", "text": "Hôm ấy ông Sáu đưa khách qua bến"}]})
        })
        .collect();
    super::super::save_content(&workspace.editor(), doc, json!(paragraphs));
    // Doc của Thư viện phải có chỗ đứng thì mới tính là bản thảo rời trong số đếm.
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT OR IGNORE INTO doc_placements (context_id, doc_id, scope_id, sort_key)
                 VALUES (?1, ?2, ?3, 'a')",
                [
                    doc.context_id.to_bytes(),
                    doc.doc_id.to_bytes(),
                    workspace.library.to_bytes(),
                ],
            )?;
            Ok(())
        })
        .unwrap();
    for _ in 0..10 {
        seed_note(&workspace, Uuid::new_v4(), "ông Sáu");
    }
    run(&index).unwrap();

    let everything = from_parts(&workspace, 100, None);
    assert_eq!(count_part(&everything.hits, "m02_wiki"), 10);
    assert_eq!(count_part(&everything.hits, "n3"), 90);
    assert_eq!(everything.counts.segments, 100);

    let docs = from_parts(&workspace, 100, Some(&["n3"]));
    assert_eq!(docs.hits.len(), 100);
    assert_eq!(count_part(&docs.hits, "n3"), 100);
    assert_eq!(docs.counts, everything.counts);
    let first = from_parts(&workspace, 5, Some(&["n3"]));
    assert_eq!(first.hits.as_slice(), &docs.hits[..5]);
    assert_eq!(first.counts, everything.counts);

    let both = from_parts(&workspace, 100, Some(&["m02_wiki", "n3"]));
    assert_eq!(both.hits, everything.hits);
    let wiki = from_parts(&workspace, 100, Some(&["m02_wiki"]));
    assert_eq!(count_part(&wiki.hits, "m02_wiki"), wiki.hits.len());
    assert_eq!((wiki.hits.len(), wiki.counts.segments), (10, 0));
    for none in [&[][..], &["m99_la"][..]] {
        let empty = from_parts(&workspace, 100, Some(none));
        assert!(empty.hits.is_empty());
        assert_eq!(empty.counts.segments, 0);
    }
}
