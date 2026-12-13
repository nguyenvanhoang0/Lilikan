use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::common::{
    error::AppError,
    id::{ContextId, OpId},
};
use crate::foundation::n5_search::{
    SearchIndex, SearchProjection, SearchProjector, SearchProjectors, SearchSegment, SearchTarget,
    run_search_index, search_status, update_search_index,
};
use crate::foundation::{
    n1_vault::{
        core_events::CoreEvent,
        storage::{DbFile, Vault},
    },
    n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};

use super::super::index::{consumer_state, read_index_meta};
use super::support::{block_database_write, event_head};
use super::{BATCH_LIMIT, NOW, Workspace};

struct Notes {
    fail: AtomicBool,
    visits: AtomicUsize,
}

struct NoteProjector(Arc<Notes>);

impl SearchProjector for NoteProjector {
    fn name(&self) -> &'static str {
        "fixture notes"
    }

    fn source_part(&self) -> &'static str {
        "m02_wiki"
    }

    fn source_kind(&self) -> &'static str {
        "wiki_profile"
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &["note.saved"]
    }

    fn targets(
        &self,
        _source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        Ok(vec![SearchTarget {
            context_id: ContextId(event.context_id.unwrap()),
            source_id: event.object_id.unwrap(),
        }])
    }

    fn project(
        &self,
        source: &Connection,
        target: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        self.0.visits.fetch_add(1, Ordering::Relaxed);
        if self.0.fail.load(Ordering::Relaxed) {
            return Err(AppError::new("internal.bug").with_detail("Fixture failed"));
        }
        let (seq, text) = source.query_row(
            "SELECT stamp, body FROM fixture_wiki_profiles
             WHERE context_id = ?1 AND profile_id = ?2",
            params![target.context_id.to_bytes(), target.source_id.as_bytes()],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
        )?;
        Ok(Some(SearchProjection {
            revision_id: None,
            stamp: seq.to_string(),
            segments: vec![SearchSegment {
                key: "name".into(),
                text,
            }],
        }))
    }
}

// Nghiệm thu P-C13 ca 2: ID lạ buộc dựng đủ nguồn nghiệp vụ đã mất sự kiện.
#[test]
fn p_c13_foreign_index_rebuilds_pruned_wiki_source() {
    let workspace = Workspace::new();
    let (index, _) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Basic);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "hồ sơ đã lưu");
    run(&index).unwrap();
    assert_eq!(workspace.query("hồ sơ đã lưu").len(), 1);
    prune_note_events(&workspace);
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute(
                "UPDATE search_meta SET vault_id = ?1",
                [Uuid::new_v4().as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(workspace.query("hồ sơ đã lưu").is_empty());

    run(&index).unwrap();

    assert_eq!(stored_notes(&workspace, target), 1);
    assert_eq!(workspace.query("hồ sơ đã lưu")[0].source_id, target);
}

// Nghiệm thu P-C13 ca 3: đọc văn bản Wiki hiện hành sau khi đã cắt sự kiện.
#[test]
fn p_c13_stale_analyzer_does_not_reuse_wiki_postings() {
    let workspace = Workspace::new();
    let (index, _) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Basic);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "Điện Biên Phủ");
    run(&index).unwrap();
    let previous = search_status(workspace.vault()).unwrap();
    prune_note_events(&workspace);
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "UPDATE search_meta SET analyzer_version = analyzer_version - 1;
                 UPDATE search_postings SET body = 'Hồ sơ cũ', body_folded = 'ho so cu';",
            )?;
            Ok(())
        })
        .unwrap();
    assert!(search_status(workspace.vault()).unwrap().updating);

    run(&index).unwrap();

    let status = search_status(workspace.vault()).unwrap();
    assert_eq!(status.analyzer_version, previous.analyzer_version);
    assert_eq!(
        status.generation,
        previous.generation.map(|value| value + 1)
    );
    assert_eq!(workspace.query("dien bien phu").len(), 1);
    assert_eq!(workspace.query("Điện Biên Phủ")[0].source_id, target);
    assert!(workspace.query("Hồ sơ cũ").is_empty());
}

// Nghiệm thu P-C13 ca 7: dựng cả nguồn Wiki tắt rồi lọc tại lúc truy vấn.
#[test]
fn p_c13_rebuilds_disabled_wiki_without_retained_events() {
    let workspace = Workspace::new();
    let (index, _) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Off);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "Hồ sơ khuất");
    prune_note_events(&workspace);

    run(&index).unwrap();

    assert_eq!(stored_notes(&workspace, target), 1);
    assert!(workspace.query("Hồ sơ khuất").is_empty());
    set_level(&workspace, ModuleLevel::Basic);
    assert_eq!(workspace.query("Hồ sơ khuất")[0].source_id, target);
}

fn prune_note_events(workspace: &Workspace) {
    let retention_ms = env!("LILIKAN_EVENT_RETENTION_MS").parse::<i64>().unwrap();
    let vault = workspace.vault();
    assert!(vault.prune_core_events(NOW + retention_ms + 1).unwrap() > 0);
    let note_events: i64 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT count(*) FROM core_events WHERE event_kind = 'note.saved'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(note_events, 0);
}

// Ca 9 · Đỏ trên mã cũ: sự kiện riêng bị bỏ qua dù mô-đun được bật.
#[test]
fn registered_enabled_module_projects_each_target_once() {
    let workspace = Workspace::new();
    let (index, notes) = notes_index(&workspace, false);
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    set_level(&workspace, ModuleLevel::Basic);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "hồ sơ cũ");
    seed_note(&workspace, target, "hồ sơ mới");
    run(&index).unwrap();
    assert_eq!(stored_notes(&workspace, target), 1);
    assert_eq!(notes.visits.load(Ordering::Relaxed), 1);
    assert_eq!(workspace.query("hồ sơ mới")[0].source_id, target);
    assert!(workspace.query("hồ sơ cũ").is_empty());
}

// Ca 10 · Đỏ trên mã cũ: kết quả rỗng đúng, nhưng Index thiếu mục phải giữ.
#[test]
fn registered_disabled_module_is_indexed_but_hidden() {
    let workspace = Workspace::new();
    let (index, _) = notes_index(&workspace, false);
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    set_level(&workspace, ModuleLevel::Off);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "hồ sơ cất");
    run(&index).unwrap();
    assert_eq!(stored_notes(&workspace, target), 1);
    assert!(workspace.query("hồ sơ cất").is_empty());
    set_level(&workspace, ModuleLevel::Basic);
    assert_eq!(workspace.query("hồ sơ cất")[0].source_id, target);
}

// Ca 11 · Hồi quy, xanh trên mã cũ. Bên phát thật từ chối mã chưa có trong danh mục.
#[test]
fn unknown_event_is_consumed_without_a_projection() {
    let workspace = Workspace::new();
    let (index, notes) = notes_index(&workspace, false);
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO core_events (event_kind, committed_utc_ms) VALUES ('xyz.changed', ?1)",
                [NOW],
            )?;
            Ok(())
        })
        .unwrap();
    run(&index).unwrap();
    assert_eq!(notes.visits.load(Ordering::Relaxed), 0);
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
}

// Ca 12 · Đỏ trên mã cũ: con trỏ tiến qua sự kiện cần chiếu mà không trả lỗi.
#[test]
fn failing_projector_leaves_batch_pending_and_index_intact() {
    let workspace = Workspace::new();
    let (index, notes) = notes_index(&workspace, true);
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Đoạn trong cùng lô");
    let note = Uuid::new_v4();
    seed_note(&workspace, note, "hồ sơ không ghi");
    let seq = workspace.cursor();
    let result = run(&index);
    assert_eq!(workspace.cursor(), seq);
    assert!(workspace.query("Đoạn trong cùng lô").is_empty());
    let pending = workspace
        .vault()
        .read_core_events("search", BATCH_LIMIT)
        .unwrap()
        .events;
    assert_eq!(pending.len(), 2);
    assert_eq!(pending[0].object_id, Some(doc.doc_id.0));
    assert_eq!(pending[1].object_id, Some(note));
    let error = result.unwrap_err();
    assert_eq!(error.code, "internal.bug");
    assert!(error.detail.unwrap().contains("fixture notes"));
    assert_eq!(stored_notes(&workspace, note), 0);

    notes.fail.store(false, Ordering::Relaxed);
    run(&index).unwrap();
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
    assert_eq!(stored_notes(&workspace, note), 1);
}

// Nghiệm thu P-C11 B2: Index mới chiếu sự kiện đã có trước lần dựng đầu.
#[test]
fn review_round_one_projects_pending_event_on_first_build() {
    assert_rebuild_projects_pending_event(false);
}

// Nghiệm thu P-C11 B2: Index sai ID vẫn chiếu sự kiện còn chờ.
#[test]
fn review_round_one_projects_pending_event_on_foreign_index() {
    assert_rebuild_projects_pending_event(true);
}

// Nghiệm thu P-C11 B2: Lỗi bộ chiếu giữ nguyên sự kiện khi dựng Index mới.
#[test]
fn review_round_one_keeps_failed_event_pending_on_first_build() {
    assert_failed_rebuild_leaves_event_pending(false);
}

// Nghiệm thu P-C11 B2: Lỗi bộ chiếu giữ nguyên sự kiện khi Index sai ID.
#[test]
fn review_round_one_keeps_failed_event_pending_on_foreign_index() {
    assert_failed_rebuild_leaves_event_pending(true);
}

// Nghiệm thu P-C11 B2: Sổ thiếu bộ chiếu đã chốt không có quyền dịch con trỏ chung.
#[test]
fn review_round_one_rejects_a_different_registry_for_the_same_vault() {
    let workspace = Workspace::new();
    let (index, notes) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Off);
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    let before = workspace.cursor();
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "hồ sơ của đúng sổ");
    let reopened = Vault::open(workspace.directory.join(".")).unwrap();
    let wrong = SearchIndex::bind(&reopened, SearchProjectors::default())
        .and_then(|wrong| update_search_index(&wrong, BATCH_LIMIT, NOW));
    assert_eq!(workspace.cursor(), before);
    assert_eq!(wrong.unwrap_err().code, "conflict.state");
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    assert_eq!(notes.visits.load(Ordering::Relaxed), 1);
    assert_eq!(stored_notes(&workspace, target), 1);
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
    assert!(workspace.query("hồ sơ của đúng sổ").is_empty());
    set_level(&workspace, ModuleLevel::Basic);
    assert_eq!(workspace.query("hồ sơ của đúng sổ")[0].source_id, target);
}

// Nghiệm thu P-C11 ca 9b: Sổ tồn tại tới khi handle Vault cuối cùng đóng.
#[test]
fn review_round_two_keeps_registry_until_the_last_vault_handle_closes() {
    let mut workspace = Workspace::new();
    let (index, notes) = notes_index(&workspace, false);
    set_level(&workspace, ModuleLevel::Off);
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    assert_eq!(workspace.cursor(), 1);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "ghi chú còn chờ");
    assert_eq!(event_head(workspace.vault()), 2);

    let retained = Vault::open(workspace.directory.join(".")).unwrap();
    drop(index);
    workspace.close();
    workspace.vault = Some(retained);
    let wrong = SearchIndex::bind(workspace.vault(), SearchProjectors::default())
        .and_then(|wrong| update_search_index(&wrong, BATCH_LIMIT, NOW));
    assert_eq!(
        (
            workspace.cursor(),
            notes.visits.load(Ordering::Relaxed),
            stored_notes(&workspace, target)
        ),
        (1, 0, 0),
    );
    assert_eq!(wrong.unwrap_err().code, "conflict.state");

    let recovered = SearchIndex::for_vault(workspace.vault()).unwrap();
    run(&recovered).unwrap();
    assert_eq!(workspace.cursor(), 2);
    assert_eq!(notes.visits.load(Ordering::Relaxed), 1);
    assert_eq!(stored_notes(&workspace, target), 1);
    assert!(workspace.query("ghi chú còn chờ").is_empty());
    set_level(&workspace, ModuleLevel::Basic);
    assert_eq!(workspace.query("ghi chú còn chờ")[0].source_id, target);

    let old_notes = Arc::downgrade(&notes);
    drop(notes);
    drop(recovered);
    assert!(old_notes.upgrade().is_some());
    workspace.close();
    assert!(old_notes.upgrade().is_none());

    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
    assert!(matches!(
        SearchIndex::for_vault(workspace.vault()),
        Err(error) if error.code == "conflict.state"
    ));
    let new_index = SearchIndex::bind(workspace.vault(), SearchProjectors::default()).unwrap();
    update_search_index(&new_index, BATCH_LIMIT, NOW).unwrap();
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
    assert_eq!(stored_notes(&workspace, target), 1);
}

// Nghiệm thu P-C11 B2 kề bên: Dựng do cắt sự kiện chỉ xác nhận mốc snapshot.
#[test]
fn rebuild_after_pruning_leaves_events_after_the_snapshot_pending() {
    let workspace = Workspace::new();
    set_level(&workspace, ModuleLevel::Basic);
    let (index, notes) = notes_index(&workspace, false);
    update_search_index(&index, BATCH_LIMIT, NOW).unwrap();
    let vault = workspace.vault();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO core_events (event_kind, committed_utc_ms) VALUES ('xyz.changed', ?1)",
                [NOW - 1],
            )?;
            Ok(())
        })
        .unwrap();
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "ghi chú trong mốc đọc");
    let keep_ms: i64 = env!("LILIKAN_EVENT_RETENTION_MS").parse().unwrap();
    assert_eq!(vault.prune_core_events(NOW + keep_ms).unwrap(), 1);
    let before = event_head(vault);
    let (result, after) = block_database_write(
        &workspace,
        DbFile::Index,
        || update_search_index(&index, BATCH_LIMIT, NOW),
        |_| {
            seed_note(&workspace, target, "ghi chú đến sau mốc đọc");
            event_head(vault)
        },
    );
    result.unwrap();
    assert_eq!(notes.visits.load(Ordering::Relaxed), 1);
    assert_eq!(workspace.cursor(), before);
    assert_eq!(after, before + 1);
    assert!(search_status(vault).unwrap().updating);
    assert_eq!(workspace.query("ghi chú trong mốc đọc").len(), 1);
    assert!(workspace.query("ghi chú đến sau mốc đọc").is_empty());
    run(&index).unwrap();
    assert_eq!(notes.visits.load(Ordering::Relaxed), 2);
    assert_eq!(workspace.cursor(), after);
    assert_eq!(workspace.query("ghi chú đến sau mốc đọc").len(), 1);
}

fn assert_rebuild_projects_pending_event(foreign: bool) {
    let workspace = Workspace::new();
    set_level(&workspace, ModuleLevel::Basic);
    let (index, notes) = notes_index(&workspace, false);
    let target = seed_pending_rebuild(&workspace, &index, foreign);
    let head = event_head(workspace.vault());
    run(&index).unwrap();
    assert_eq!(stored_notes(&workspace, target), 1);
    assert_eq!(notes.visits.load(Ordering::Relaxed), 1);
    assert_eq!(workspace.query("hồ sơ cần chiếu")[0].source_id, target);
    assert_eq!(workspace.cursor(), head);
}

fn assert_failed_rebuild_leaves_event_pending(foreign: bool) {
    let workspace = Workspace::new();
    set_level(&workspace, ModuleLevel::Basic);
    let (index, notes) = notes_index(&workspace, true);
    let target = seed_pending_rebuild(&workspace, &index, foreign);
    let vault = workspace.vault();
    let state_before = vault.read(DbFile::Workspace, consumer_state).unwrap();
    let meta_before = vault.read(DbFile::Index, read_index_meta).unwrap();
    let head = event_head(vault);
    let result = run(&index);

    let error = result.unwrap_err();
    assert_eq!(error.code, "internal.bug");
    assert!(error.detail.unwrap().contains("fixture notes"));
    assert_eq!(notes.visits.load(Ordering::Relaxed), 1);
    assert_eq!(stored_notes(&workspace, target), 0);
    assert_eq!(
        vault.read(DbFile::Workspace, consumer_state).unwrap(),
        state_before
    );
    assert!(vault.read(DbFile::Index, read_index_meta).unwrap() == meta_before);
    assert!(search_status(vault).unwrap().updating);
    vault
        .read(DbFile::Workspace, |tx| {
            let id: [u8; 16] = tx.query_row(
                "SELECT object_id FROM core_events WHERE seq = ?1 AND event_kind = 'note.saved'",
                [head],
                |row| row.get(0),
            )?;
            assert_eq!(Uuid::from_bytes(id), target);
            Ok(())
        })
        .unwrap();
    notes.fail.store(false, Ordering::Relaxed);
    run(&index).unwrap();
    assert_eq!(notes.visits.load(Ordering::Relaxed), 2);
    assert_eq!(stored_notes(&workspace, target), 1);
    assert_eq!(workspace.cursor(), head);
}

fn seed_pending_rebuild(workspace: &Workspace, index: &SearchIndex, foreign: bool) -> Uuid {
    if foreign {
        update_search_index(index, BATCH_LIMIT, NOW).unwrap();
        workspace
            .vault()
            .write(DbFile::Index, |tx| {
                tx.execute(
                    "UPDATE search_meta SET vault_id = ?1",
                    [Uuid::new_v4().into_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }
    let target = Uuid::new_v4();
    seed_note(workspace, target, "hồ sơ cần chiếu");
    target
}

fn notes_index(workspace: &Workspace, fail: bool) -> (SearchIndex, Arc<Notes>) {
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TABLE fixture_wiki_profiles (
                    context_id BLOB NOT NULL,
                    profile_id BLOB NOT NULL,
                    stamp INTEGER NOT NULL,
                    body TEXT NOT NULL,
                    PRIMARY KEY (context_id, profile_id)
                )",
            )?;
            Ok(())
        })
        .unwrap();
    let notes = Arc::new(Notes {
        fail: AtomicBool::new(fail),
        visits: AtomicUsize::new(0),
    });
    let mut registry = SearchProjectors::default();
    registry
        .register(NoteProjector(Arc::clone(&notes)))
        .unwrap();
    (
        SearchIndex::bind(workspace.vault(), registry).unwrap(),
        notes,
    )
}

fn run(index: &SearchIndex) -> Result<(), AppError> {
    run_search_index(index, BATCH_LIMIT, NOW, &AtomicBool::new(false))
}

fn seed_note(workspace: &Workspace, target: Uuid, text: &str) {
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO core_events (event_kind, context_id, object_id, committed_utc_ms)
                 VALUES ('note.saved', ?1, ?2, ?3)",
                params![workspace.context.to_bytes(), target.as_bytes(), NOW],
            )?;
            tx.execute(
                "INSERT INTO fixture_wiki_profiles (context_id, profile_id, stamp, body)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (context_id, profile_id) DO UPDATE
                     SET stamp = excluded.stamp, body = excluded.body",
                params![
                    workspace.context.to_bytes(),
                    target.as_bytes(),
                    tx.last_insert_rowid(),
                    text,
                ],
            )?;
            Ok(())
        })
        .unwrap();
}

fn stored_notes(workspace: &Workspace, target: Uuid) -> i64 {
    workspace
        .vault()
        .read(DbFile::Index, |conn| {
            Ok(conn.query_row(
            "SELECT count(*) FROM search_sources s JOIN search_postings p ON p.rowid = s.fts_rowid
             WHERE source_part = 'm02_wiki' AND source_kind = 'wiki_profile' AND source_id = ?1",
            [target.as_bytes()], |row| row.get(0),
        )?)
        })
        .unwrap()
}

fn set_level(workspace: &Workspace, level: ModuleLevel) {
    cfg_module_set(
        workspace.vault(),
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Library(workspace.library),
            change: ModuleChange::Module {
                module_code: "m02_wiki".into(),
                level: level.into(),
            },
        },
        NOW,
    )
    .unwrap();
}
