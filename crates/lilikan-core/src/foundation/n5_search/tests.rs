use std::fs;
use std::num::NonZeroU32;
use std::path::PathBuf;

use rusqlite::params;
use serde_json::json;
use uuid::Uuid;

use crate::common::id::{ContextId, LibraryId, OpId};
use crate::foundation::{
    n1_vault::{
        object_registry::create_object,
        storage::{DbFile, Vault},
    },
    n3_editor::{DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
    n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};

use super::index::consumer_state;
use super::{SearchQueryReq, SearchScope, search_query, search_status, update_search_index};

const NOW: i64 = 1_767_340_800_000;
const BATCH_LIMIT: NonZeroU32 = NonZeroU32::new(10).unwrap();
const PANE: &str = "search-test";

struct Workspace {
    directory: PathBuf,
    vault: Option<Vault>,
    library: LibraryId,
    context: ContextId,
}

impl Workspace {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!("lilikan-search-{}", Uuid::new_v4()));
        fs::create_dir(&directory).unwrap();
        let vault = Vault::open(&directory).unwrap();
        let library = LibraryId::new();
        let context = ContextId::new();
        vault
            .write(DbFile::Workspace, |tx| {
                create_object(tx, library.0, "library", None, NOW)?;
                tx.execute(
                    "INSERT INTO scopes VALUES (?1, 'library', ?2)",
                    params![library.to_bytes(), NOW],
                )?;
                create_object(tx, context.0, "context", Some(library.0), NOW)?;
                tx.execute(
                    "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
                     VALUES (?1, ?2, 'library', ?3)",
                    params![context.to_bytes(), library.to_bytes(), NOW],
                )?;
                Ok(())
            })
            .unwrap();
        Self {
            directory,
            vault: Some(vault),
            library,
            context,
        }
    }

    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }

    fn editor(&self) -> Editor {
        Editor::new(Vault::open(&self.directory).unwrap())
    }

    fn create_doc(&self, editor: &Editor, title: &str) -> DocTarget {
        let doc_id = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: self.context,
                title: title.into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        DocTarget {
            context_id: self.context,
            doc_id,
        }
    }

    fn update(&self) {
        update_search_index(self.vault(), BATCH_LIMIT, NOW).unwrap();
    }

    fn cursor(&self) -> i64 {
        self.vault()
            .read(DbFile::Workspace, |conn| {
                Ok(consumer_state(conn)?.unwrap().1)
            })
            .unwrap()
    }

    fn query(&self, text: &str) -> Vec<super::SearchHit> {
        search_query(
            self.vault(),
            SearchQueryReq {
                query: text,
                scope: SearchScope::Context(self.context),
                limit: BATCH_LIMIT,
            },
        )
        .unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        drop(self.vault.take());
        fs::remove_dir_all(&self.directory).unwrap();
    }
}

fn save(editor: &Editor, target: DocTarget, text: &str) -> Uuid {
    let edit_token = editor.acquire_edit_rights(target, PANE).unwrap();
    let expected_rev = editor
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: PANE.into(),
        })
        .unwrap()
        .revision_id;
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.into(),
            edit_token,
            expected_rev,
            content: json!({
                "type": "doc",
                "content": [{"type": "paragraph", "attrs": {"id": "p1"},
                    "content": [{"type": "text", "text": text}]}],
            }),
            save_kind: SaveKind::Manual,
        })
        .unwrap()
        .revision_id
}

#[test]
fn updates_saved_doc_before_advancing_its_cursor() {
    // Nghiệm thu P-C04: lô lỗi giữ con trỏ, thử lại lập chỉ mục đúng revision đã lưu.
    let workspace = Workspace::new();
    workspace.update();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let revision = save(&editor, target, "Đường về Hà Nội");
    let initial_seq = workspace.cursor();
    let event = workspace
        .vault()
        .read_core_events("search", BATCH_LIMIT)
        .unwrap()
        .events
        .pop()
        .unwrap();
    assert_eq!(event.event_kind, "doc.saved");
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "CREATE TEMP TRIGGER reject_posting BEFORE INSERT ON search_sources
             BEGIN SELECT raise(ABORT, 'fixture failure'); END;",
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        update_search_index(workspace.vault(), BATCH_LIMIT, NOW)
            .unwrap_err()
            .code,
        "db.integrity"
    );
    assert_eq!(workspace.cursor(), initial_seq);
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute_batch("DROP TRIGGER reject_posting")?;
            Ok(())
        })
        .unwrap();
    workspace.update();
    assert_eq!(workspace.cursor(), event.seq);
    let indexed = workspace
        .vault()
        .read(DbFile::Index, |conn| {
            Ok(conn.query_row(
                "SELECT source_revision_id, body, body_folded FROM search_sources
             JOIN search_postings ON search_postings.rowid = fts_rowid
             WHERE source_id = ?1 AND segment_key = '/content/0'",
                [target.doc_id.to_bytes()],
                |row| {
                    Ok((
                        row.get::<_, [u8; 16]>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )?)
        })
        .unwrap();
    assert_eq!(
        indexed,
        (
            revision.into_bytes(),
            "Đường về Hà Nội".into(),
            "duong ve ha noi".into()
        )
    );
}

#[test]
fn finds_saved_passages_with_and_without_accents() {
    // Nghiệm thu P-C04: "duong" và "Đường" khớp cùng đoạn; "dương" không khớp.
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let revision = save(&editor, target, "Đu\u{31b}o\u{31b}\u{300}ng về Hà Nội");
    assert!(search_status(workspace.vault()).unwrap().updating);
    assert!(workspace.query("duong").is_empty());

    workspace.update();
    let status = search_status(workspace.vault()).unwrap();
    assert!(!status.updating);
    assert_eq!(status.generation, Some(1));
    assert_eq!(
        status.analyzer_version,
        Some(super::analyzer::ANALYZER_VERSION)
    );
    let hits = workspace.query("duong");
    assert_eq!(hits, workspace.query("Đường"));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id, target.doc_id.0);
    assert_eq!(hits[0].revision_id, Some(revision));
    assert_eq!(hits[0].segment_key, "/content/0");
    assert_eq!(hits[0].excerpt, "Đường về Hà Nội");
    assert!(workspace.query("dương").is_empty());
    assert!(workspace.query("duong\" OR \"duong").is_empty());
    assert!(workspace.query("\"").is_empty());
    assert!(workspace.query(" \n ").is_empty());
    let titles = workspace.query("bản thảo");
    assert_eq!(titles.len(), 1);
    assert!(titles[0].segment_key.is_empty());

    let new_revision = save(&editor, target, "Cây cầu");
    assert!(search_status(workspace.vault()).unwrap().updating);
    workspace.update();
    assert!(!search_status(workspace.vault()).unwrap().updating);
    assert!(workspace.query("duong").is_empty());
    let hits = workspace.query("cay cau");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].revision_id, Some(new_revision));
}

#[test]
fn hides_disabled_module_sources_and_keeps_their_postings() {
    // Nghiệm thu P-C04: tắt rồi bật Wiki lọc nguồn theo cấu hình N6, giữ chỉ mục.
    let workspace = Workspace::new();
    workspace.update();
    let object = Uuid::new_v4();
    let posting = workspace.vault().write(DbFile::Index, |tx| {
        let rowid = tx.query_row(
            "INSERT INTO search_sources (
                source_part, source_kind, source_id, context_id, segment_key, source_stamp,
                generation, rule_version
             ) SELECT 'm02_wiki', 'wiki_profile', ?1, ?2, 'name', 'fixture', generation, analyzer_version
               FROM search_meta RETURNING fts_rowid",
            params![object.as_bytes(), workspace.context.to_bytes()],
            |row| row.get::<_, i64>(0),
        )?;
        tx.execute(
            "INSERT INTO search_postings (rowid, body, body_folded) VALUES (?1, 'Hồ sơ', 'ho so')",
            [rowid],
        )?;
        Ok(rowid)
    }).unwrap();
    let set_level = |level: ModuleLevel| {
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
    };
    set_level(ModuleLevel::Basic);
    let before = workspace.query("ho so");
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].source_id, object);

    set_level(ModuleLevel::Off);
    workspace.update();
    assert!(workspace.query("ho so").is_empty());
    let persisted = workspace
        .vault()
        .read(DbFile::Index, |conn| {
            Ok(conn.query_row(
                "SELECT source_id FROM search_sources JOIN search_postings
             ON search_postings.rowid = fts_rowid WHERE fts_rowid = ?1",
                [posting],
                |row| row.get::<_, [u8; 16]>(0),
            )?)
        })
        .unwrap();
    assert_eq!(persisted, object.into_bytes());

    set_level(ModuleLevel::Basic);
    assert_eq!(workspace.query("ho so"), before);
}

#[test]
fn rebuilds_a_stale_analyzer_from_saved_content() {
    // Nghiệm thu P-C04: chỉ mục khác phiên bản bộ phân tích cần dựng từ dữ liệu bền.
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let revision = save(&editor, target, "Đường về Hà Nội");
    workspace.update();
    let original = search_status(workspace.vault()).unwrap();
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute(
                "UPDATE search_meta SET analyzer_version = analyzer_version - 1",
                [],
            )?;
            tx.execute("DELETE FROM search_postings", [])?;
            Ok(())
        })
        .unwrap();
    assert!(search_status(workspace.vault()).unwrap().updating);
    assert!(workspace.query("duong").is_empty());

    workspace.update();
    let status = search_status(workspace.vault()).unwrap();
    assert!(!status.updating);
    assert_eq!(status.analyzer_version, original.analyzer_version);
    assert_eq!(
        status.generation,
        original.generation.map(|generation| generation + 1)
    );
    let hits = workspace.query("duong");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].revision_id, Some(revision));
}
