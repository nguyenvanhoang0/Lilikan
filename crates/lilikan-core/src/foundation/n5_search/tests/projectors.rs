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
    SearchProjection, SearchProjector, SearchProjectors, SearchSegment, SearchTarget,
    run_search_index,
};
use crate::foundation::{
    n1_vault::{core_events::CoreEvent, storage::DbFile},
    n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};

use super::support::event_head;
use super::{BATCH_LIMIT, NOW, Workspace};

struct Notes {
    fail: bool,
    visits: Arc<AtomicUsize>,
}

impl SearchProjector for Notes {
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
        self.visits.fetch_add(1, Ordering::Relaxed);
        if self.fail {
            return Err(AppError::new("internal.bug").with_detail("Fixture failed"));
        }
        let (seq, text) = source.query_row(
            "SELECT seq, json_extract(payload, '$.text') FROM core_events
             WHERE event_kind = 'note.saved' AND context_id = ?1 AND object_id = ?2 ORDER BY seq DESC LIMIT 1",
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

// Ca 9 · Đỏ trên mã cũ: sự kiện riêng bị bỏ qua dù mô-đun được bật.
#[test]
fn registered_enabled_module_projects_each_target_once() {
    let workspace = Workspace::new();
    workspace.update();
    set_level(&workspace, ModuleLevel::Basic);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "hồ sơ cũ");
    seed_note(&workspace, target, "hồ sơ mới");
    let (registry, visits) = notes_registry(false);
    run(&workspace, &registry).unwrap();
    assert_eq!(stored_notes(&workspace, target), 1);
    assert_eq!(visits.load(Ordering::Relaxed), 1);
    assert_eq!(workspace.query("hồ sơ mới")[0].source_id, target);
    assert!(workspace.query("hồ sơ cũ").is_empty());
}

// Ca 10 · Đỏ trên mã cũ: kết quả rỗng đúng, nhưng Index thiếu mục phải giữ.
#[test]
fn registered_disabled_module_is_indexed_but_hidden() {
    let workspace = Workspace::new();
    workspace.update();
    set_level(&workspace, ModuleLevel::Off);
    let target = Uuid::new_v4();
    seed_note(&workspace, target, "hồ sơ cất");
    let (registry, _) = notes_registry(false);
    run(&workspace, &registry).unwrap();
    assert_eq!(stored_notes(&workspace, target), 1);
    assert!(workspace.query("hồ sơ cất").is_empty());
    set_level(&workspace, ModuleLevel::Basic);
    assert_eq!(workspace.query("hồ sơ cất")[0].source_id, target);
}

// Ca 11 · Hồi quy, xanh trên mã cũ. Bên phát thật từ chối mã chưa có trong danh mục.
#[test]
fn unknown_event_is_consumed_without_a_projection() {
    let workspace = Workspace::new();
    workspace.update();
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
    let (registry, visits) = notes_registry(false);
    run(&workspace, &registry).unwrap();
    assert_eq!(visits.load(Ordering::Relaxed), 0);
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
}

// Ca 12 · Đỏ trên mã cũ: con trỏ tiến qua sự kiện cần chiếu mà không trả lỗi.
#[test]
fn failing_projector_leaves_batch_pending_and_index_intact() {
    let workspace = Workspace::new();
    workspace.update();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Đoạn trong cùng lô");
    let note = Uuid::new_v4();
    seed_note(&workspace, note, "hồ sơ không ghi");
    let seq = workspace.cursor();
    let (registry, _) = notes_registry(true);
    let result = run(&workspace, &registry);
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

    let (working, _) = notes_registry(false);
    run(&workspace, &working).unwrap();
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
    assert_eq!(stored_notes(&workspace, note), 1);
}

fn notes_registry(fail: bool) -> (SearchProjectors, Arc<AtomicUsize>) {
    let visits = Arc::new(AtomicUsize::new(0));
    let mut registry = SearchProjectors::default();
    registry
        .register(Notes {
            fail,
            visits: Arc::clone(&visits),
        })
        .unwrap();
    (registry, visits)
}

fn run(workspace: &Workspace, registry: &SearchProjectors) -> Result<(), AppError> {
    run_search_index(
        workspace.vault(),
        registry,
        BATCH_LIMIT,
        NOW,
        &AtomicBool::new(false),
    )
}

fn seed_note(workspace: &Workspace, target: Uuid, text: &str) {
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
            "INSERT INTO core_events (event_kind, context_id, object_id, payload, committed_utc_ms)
             VALUES ('note.saved', ?1, ?2, json_object('text', ?3), ?4)",
            params![workspace.context.to_bytes(), target.as_bytes(), text, NOW],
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
