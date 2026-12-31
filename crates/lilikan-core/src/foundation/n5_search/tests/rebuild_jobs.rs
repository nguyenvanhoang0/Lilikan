use std::{
    cell::RefCell,
    num::NonZeroU32,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Instant,
};

use rusqlite::Connection;

use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::{core_events::CoreEvent, jobs::JobPhase, storage::DbFile},
        n5_search::{
            SearchIndex, SearchProjection, SearchProjector, SearchProjectors, SearchTarget,
            cancel_search_rebuild, run_search_index, search_status, start_search_after_restore,
            start_search_rebuild,
        },
    },
};

use super::{BATCH_LIMIT, NOW, WAIT, Workspace, save, support::event_head};

type ProgressObserver = Box<dyn FnMut(i64)>;
thread_local! {
    static PROGRESS: RefCell<Option<ProgressObserver>> = RefCell::new(None);
}

pub(in crate::foundation::n5_search) fn observe_rebuild_progress(items: i64) {
    PROGRESS.with_borrow_mut(|progress| {
        if let Some(progress) = progress {
            progress(items);
        }
    });
}

// Nghiệm thu P-C13 ca 5: dừng sau lô 100 Doc rồi chạy lại cùng việc từ đầu.
#[test]
fn p_c13_cancels_at_one_hundred_docs_and_restarts() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    workspace.create_doc(&editor, "Bản thảo 0");
    workspace.update();
    let cursor = workspace.cursor();
    for number in 1..250 {
        workspace.create_doc(&editor, &format!("Bản thảo {number}"));
    }
    let vault = workspace.vault();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'rebuild_needed' WHERE consumer_key = 'search'",
                [],
            )?;
            Ok(())
        })
        .unwrap();

    let cancel = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancel);
    let probe = vault.clone();
    PROGRESS.with_borrow_mut(|observer| {
        *observer = Some(Box::new(move |items| {
            assert_eq!(items, 100);
            let job = probe.unfinished_vault_job("search_index_rebuild").unwrap().unwrap();
            assert_eq!(probe.job_status(job).unwrap().item_count, 100);
            probe.write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO core_events (event_kind, committed_utc_ms) VALUES ('xyz.changed', ?1)",
                    [NOW],
                )?;
                Ok(())
            }).unwrap();
            flag.store(true, Ordering::Relaxed);
        }));
    });
    let limit = NonZeroU32::new(100).unwrap();
    let result = run_search_index(workspace.search(), limit, NOW, &cancel);
    PROGRESS.with_borrow_mut(|observer| *observer = None);
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert_eq!(workspace.cursor(), cursor);
    assert!(workspace.query("Bản thảo 99").is_empty());
    let job = vault
        .unfinished_vault_job("search_index_rebuild")
        .unwrap()
        .unwrap();
    let halted = vault.job_status(job).unwrap();
    assert_eq!(halted.phase, JobPhase::Cancelled);
    assert_eq!(halted.item_count, 100);
    assert!(workspace.directory.read_dir().unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".index-rebuild-")
    }));

    run_search_index(workspace.search(), limit, NOW, &Arc::default()).unwrap();

    let done = vault.job_status(job).unwrap();
    assert_eq!(done.phase, JobPhase::Done);
    assert_eq!(done.item_count, 250);
    assert_eq!(workspace.cursor(), event_head(vault));
    let indexed = vault
        .read(DbFile::Index, |conn| {
            Ok(conn.query_row(
            "SELECT count(*) FROM search_sources WHERE source_kind = 'doc' AND segment_key = ''",
            [],
            |row| row.get::<_, i64>(0),
        )?)
        })
        .unwrap();
    assert_eq!(indexed, 250);
}

// Nghiệm thu P-C13 ca 10 và 11: điểm gọi sau đăng ký khởi động đúng một việc.
#[test]
fn p_c13_registered_workspace_starts_one_shared_rebuild() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo phục hồi");
    save(&editor, target, "trang vừa phục hồi");
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute("DROP TABLE search_meta", [])?;
            Ok(())
        })
        .unwrap();
    let (index, gate) = paused_registry(&workspace);
    let job = start_search_after_restore(&index, BATCH_LIMIT, NOW)
        .unwrap()
        .unwrap();
    let gate = gate.enter();
    let status = workspace.vault().job_status(job).unwrap();
    assert_eq!(status.phase, JobPhase::Running);
    assert!(search_status(workspace.vault()).unwrap().updating);
    assert!(workspace.query("trang vừa phục hồi").is_empty());
    assert_eq!(
        start_search_after_restore(&index, BATCH_LIMIT, NOW).unwrap(),
        Some(job)
    );
    assert_eq!(start_search_rebuild(&index, BATCH_LIMIT, NOW).unwrap(), job);

    drop(gate);
    wait_until_idle(&index);
    assert_eq!(
        workspace.vault().job_status(job).unwrap().phase,
        JobPhase::Done
    );
    assert_eq!(
        workspace.query("trang vừa phục hồi")[0].source_id,
        target.doc_id.0
    );
    assert!(!search_status(workspace.vault()).unwrap().updating);
    assert_eq!(
        start_search_after_restore(&index, BATCH_LIMIT, NOW).unwrap(),
        None
    );
}

// Nghiệm thu P-C13 ca 6 (B1): bắt kịp lần lưu xen giữa qua điểm gọi sau đăng ký.
#[test]
fn p_c13_round_one_restore_catches_up_after_releasing_rebuild() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo phục hồi");
    save(&editor, target, "trang vừa phục hồi");
    let (index, gate) = paused_registry(&workspace);
    let vault = workspace.vault();
    let job = start_search_after_restore(&index, BATCH_LIMIT, NOW)
        .unwrap()
        .unwrap();
    gate.entered.recv_timeout(WAIT).unwrap();
    let snapshot_head = event_head(vault);
    assert_eq!(vault.job_status(job).unwrap().phase, JobPhase::Running);

    let revision = save(&editor, target, "mực tím vừa lưu");
    let head = event_head(vault);
    assert_eq!(head, snapshot_head + 1);
    drop(gate.release);
    assert_eq!(
        gate.catch_up.recv_timeout(WAIT),
        Ok((snapshot_head, head)),
        "Expected the next event after publishing the snapshot. Cursor: {}, head: {head}",
        workspace.cursor(),
    );

    let deadline = Instant::now() + WAIT;
    while search_status(vault).unwrap().updating {
        assert!(Instant::now() < deadline, "Catch-up did not finish");
        thread::yield_now();
    }
    assert_eq!(vault.job_status(job).unwrap().phase, JobPhase::Done);
    assert_eq!(workspace.cursor(), head);
    let hits = workspace.query("mực tím vừa lưu");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id, target.doc_id.0);
    assert_eq!(hits[0].revision_id, Some(revision));
}

// Nghiệm thu P-C13 ca 12: đang dựng thủ công vẫn đọc thế hệ đã công bố.
#[test]
fn p_c13_reports_manual_rebuild_while_old_generation_serves_queries() {
    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, target, "trang đang dùng");
    workspace.update();
    drop(editor);
    workspace.close();
    workspace.vault =
        Some(crate::foundation::n1_vault::storage::Vault::open(&workspace.directory).unwrap());
    let hits = workspace.query("trang đang dùng");
    assert_eq!(hits.len(), 1);
    let (index, gate) = paused_registry(&workspace);
    // P-B87: ghi sẵn tập nguồn của sổ thử, để chỉ lượt dựng thủ công làm trạng thái đổi.
    let sources = index.state().unwrap().projectors.source_set();
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute("UPDATE search_meta SET projected_sources = ?1", [sources])?;
            Ok(())
        })
        .unwrap();
    // P-C36: lượt cập nhật đầu sau khi mở lại kiểm đủ tệp chỉ mục rồi mới hết «đang cập nhật».
    run_search_index(&index, BATCH_LIMIT, NOW, &Arc::default()).unwrap();
    let old = search_status(workspace.vault()).unwrap();
    assert!(!old.updating);

    let job = start_search_rebuild(&index, BATCH_LIMIT, NOW).unwrap();
    let gate = gate.enter();
    let current = search_status(workspace.vault()).unwrap();
    assert!(current.updating);
    assert_eq!(current.generation, old.generation);
    assert_eq!(workspace.query("trang đang dùng"), hits);
    assert!(cancel_search_rebuild(&index, job).unwrap());

    drop(gate);
    wait_until_idle(&index);
    assert_eq!(
        workspace.vault().job_status(job).unwrap().phase,
        JobPhase::Cancelled
    );
    assert_eq!(search_status(workspace.vault()).unwrap(), old);
    assert_eq!(workspace.query("trang đang dùng"), hits);
}

struct RebuildGate {
    entered: mpsc::Receiver<()>,
    release: mpsc::Sender<()>,
    catch_up: mpsc::Receiver<(i64, i64)>,
}

impl RebuildGate {
    fn enter(self) -> mpsc::Sender<()> {
        self.entered.recv_timeout(WAIT).unwrap();
        self.release
    }
}

struct PauseProjector {
    entered: mpsc::Sender<()>,
    release: Mutex<mpsc::Receiver<()>>,
    catch_up: mpsc::Sender<(i64, i64)>,
}

impl SearchProjector for PauseProjector {
    fn name(&self) -> &'static str {
        "fixture rebuild gate"
    }
    fn source_part(&self) -> &'static str {
        "m02_wiki"
    }
    fn source_kind(&self) -> &'static str {
        "wiki_profile"
    }
    fn event_kinds(&self) -> &'static [&'static str] {
        &["doc.saved"]
    }

    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        let (_, cursor) = super::super::index::consumer_state(source)?.unwrap();
        let _ = self.catch_up.send((cursor, event.seq));
        Ok(Vec::new())
    }

    fn snapshot_targets(&self, _: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        self.entered.send(()).unwrap();
        assert_eq!(
            self.release.lock().unwrap().recv_timeout(WAIT),
            Err(mpsc::RecvTimeoutError::Disconnected),
        );
        Ok(Vec::new())
    }

    fn project(
        &self,
        _: &Connection,
        _: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        unreachable!("The test gate has no source rows")
    }
}

fn paused_registry(workspace: &Workspace) -> (SearchIndex, RebuildGate) {
    let (entered, reached) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let (catch_up, next_event) = mpsc::channel();
    let mut projectors = SearchProjectors::default();
    projectors
        .register(PauseProjector {
            entered,
            release: Mutex::new(wait),
            catch_up,
        })
        .unwrap();
    let index = SearchIndex::bind(workspace.vault(), projectors).unwrap();
    (
        index,
        RebuildGate {
            entered: reached,
            release,
            catch_up: next_event,
        },
    )
}

pub(super) fn wait_until_idle(index: &SearchIndex) {
    let deadline = Instant::now() + WAIT;
    while super::super::rebuild::rebuild_is_active(index.vault()).unwrap() {
        assert!(Instant::now() < deadline, "Rebuild did not finish");
        thread::yield_now();
    }
}
