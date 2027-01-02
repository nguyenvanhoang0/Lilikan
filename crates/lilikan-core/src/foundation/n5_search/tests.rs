use std::cell::RefCell;
use std::fs;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::{Connection, TransactionBehavior, params};
use serde_json::json;
use uuid::Uuid;

use crate::common::id::{ContextId, LibraryId, OpId};
use crate::foundation::{
    n1_vault::{
        archive::{ArchiveOperation, archive, restore},
        object_registry::create_object,
        storage::{DbFile, Vault},
    },
    n3_editor::{DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
    n4_versions::{VerCreateReq, VerSetMainReq, ver_create, ver_set_main},
    n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};

use super::index::consumer_state;
use super::{
    SearchCounts, SearchDocKind, SearchIndex, SearchProjectors, SearchQueryReq, SearchScope,
    search_query, search_status, update_search_index,
};

mod cancel_targets;
mod chapter_titles;
mod common_words;
mod counts;
mod index_check;
mod lost_batches;
mod projectors;
mod rebuild_faults;
mod rebuild_jobs;
mod rebuild_speed;
mod row_by_row;
mod runner;
mod scopes;
mod support;
mod target;
mod tone_styles;
mod unicode;
mod workflows;

pub(super) use cancel_targets::after_target;
pub(super) use rebuild_jobs::observe_rebuild_progress;
pub(super) use runner::{after_event, before_commit, observe_batch, observe_batch_wait};

const NOW: i64 = 1_767_340_800_000;
const BATCH_LIMIT: NonZeroU32 = NonZeroU32::new(10).unwrap();
const PANE: &str = "search-test";

struct Workspace {
    directory: PathBuf,
    vault: Option<Vault>,
    search: OnceLock<SearchIndex>,
    library: LibraryId,
    context: ContextId,
    // Nơi bật tắt mô-đun của `context`.
    tools: ScopeTarget,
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
        write_vault_id(&vault, Uuid::new_v4());
        Self {
            directory,
            vault: Some(vault),
            search: OnceLock::new(),
            library,
            context,
            tools: ScopeTarget::Library(library),
        }
    }

    /// Như [`Self::new`] với ngữ cảnh của một Truyện: Wiki của Thư viện luôn bật (P-F62 hàng 11).
    fn in_story() -> Self {
        let mut workspace = Self::new();
        let scopes::StoryContext { story, context } = scopes::StoryContext::new(&workspace);
        workspace.context = context;
        workspace.tools = ScopeTarget::Story(story);
        workspace
    }

    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }

    fn search(&self) -> &SearchIndex {
        self.search
            .get_or_init(|| SearchIndex::bind(self.vault(), SearchProjectors::default()).unwrap())
    }

    fn close(&mut self) {
        drop(self.search.take());
        drop(self.vault.take());
    }

    /// Luồng dựng nền còn giữ Vault một lúc sau khi việc dựng đã xong. Windows không xóa được tệp
    /// SQLite đang mở; N1 đóng hết kết nối rồi mới nhả khóa này.
    fn wait_until_released(&self) {
        let lock = fs::File::options()
            .write(true)
            .open(self.directory.join("workspace.sqlite3.lock"))
            .unwrap();
        let deadline = Instant::now() + WAIT;
        while fs2::FileExt::try_lock_exclusive(&lock).is_err() {
            assert!(Instant::now() < deadline, "Vault is still open");
            thread::yield_now();
        }
    }

    fn editor(&self) -> Editor {
        Editor::new(Vault::open(&self.directory).unwrap())
    }

    fn create_doc(&self, editor: &Editor, title: &str) -> DocTarget {
        let doc_id = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: self.context,
                volume_id: None,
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
        update_search_index(self.search(), BATCH_LIMIT, NOW).unwrap();
    }

    fn cursor(&self) -> i64 {
        self.vault()
            .read(DbFile::Workspace, |conn| {
                Ok(consumer_state(conn)?.unwrap().1)
            })
            .unwrap()
    }

    fn query(&self, text: &str) -> Vec<super::SearchHit> {
        self.query_with_limit(text, BATCH_LIMIT)
    }

    fn query_with_limit(&self, text: &str, limit: NonZeroU32) -> Vec<super::SearchHit> {
        search_query(
            self.vault(),
            SearchQueryReq {
                query: text,
                scope: SearchScope::Context(self.context),
                limit,
                doc_kinds: None,
                sources: None,
            },
        )
        .unwrap()
        .hits
    }
}

fn write_vault_id(vault: &Vault, id: Uuid) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_info
                    (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, 1, ?2, ?3)",
                params![id.as_bytes(), NOW, env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        })
        .unwrap();
}

const WAIT: Duration = Duration::from_secs(10);

thread_local! {
    static INDEX_WAIT: RefCell<Option<(Sender<()>, Receiver<()>)>> = const { RefCell::new(None) };
}

fn wait_for_index_lock(_: i32) -> bool {
    INDEX_WAIT.with(|wait| {
        wait.borrow_mut().take().is_some_and(|(waiting, resume)| {
            waiting.send(()).is_ok() && resume.recv_timeout(WAIT).is_ok()
        })
    })
}

#[test]
fn review_c04_b1_saves_while_index_write_is_blocked() {
    // Nghiệm thu C04-B1: khóa Index báo đúng lúc SQLite bắt đầu chờ ghi.
    for incremental in [false, true] {
        let workspace = Workspace::new();
        let vault = workspace.vault();
        if incremental {
            workspace.update();
        }
        let editor = workspace.editor();
        let target = workspace.create_doc(&editor, "Bản thảo");
        save(&editor, target, "Đường cũ");
        let head: i64 = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row("SELECT max(seq) FROM core_events", [], |row| row.get(0))?)
            })
            .unwrap();
        vault
            .write(DbFile::Index, |tx| {
                tx.busy_handler(Some(wait_for_index_lock))?;
                Ok(())
            })
            .unwrap();
        let search = workspace.search();
        let new_revision = thread::scope(|scope| {
            let mut locker = Connection::open(workspace.directory.join("index.sqlite3")).unwrap();
            let lock = locker
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .unwrap();
            let (waiting, blocked) = mpsc::channel();
            let (resume, resumed) = mpsc::channel();
            let updating = scope.spawn(move || {
                INDEX_WAIT.with(|wait| wait.replace(Some((waiting, resumed))));
                update_search_index(search, BATCH_LIMIT, NOW)
            });
            blocked.recv_timeout(WAIT).unwrap();
            let (finished, saved) = mpsc::channel();
            let editor = &editor;
            let writing = scope.spawn(move || {
                let _ = finished.send(save(editor, target, "Bản mới"));
            });
            let saved_while_blocked = saved.recv_timeout(Duration::from_secs(2));
            lock.rollback().unwrap();
            // Tái hiện kết nối nhường cả giao dịch lẫn handle trước công bố.
            drop(locker);
            resume.send(()).unwrap();
            updating.join().unwrap().unwrap();
            writing.join().unwrap();
            saved_while_blocked.expect("Workspace must commit while Index is blocked")
        });
        assert_eq!(workspace.cursor(), head);
        assert!(search_status(vault).unwrap().updating);
        assert!(workspace.query("bản mới").is_empty());
        workspace.update();
        assert_eq!(
            workspace.query("bản mới")[0].revision_id,
            Some(new_revision)
        );
    }
}

#[test]
fn review_c04_b2_indexes_restored_doc_from_group_items() {
    // Nghiệm thu C04-B2: doc.saved đã qua con trỏ khi Doc còn lưu trữ.
    let workspace = Workspace::new();
    workspace.update();
    let editor = workspace.editor();
    let root = workspace.create_doc(&editor, "Mục gốc");
    let target = workspace.create_doc(&editor, "Bản thảo");
    let revision = save(&editor, target, "Đường về Hà Nội");
    let archive_request = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: root.doc_id.0,
        reason: None,
        now: NOW,
    };
    let vault = workspace.vault();
    vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &archive_request, &[target.doc_id.0])
        })
        .unwrap();
    workspace.update();
    assert!(!search_status(vault).unwrap().updating);
    assert!(workspace.query("duong").is_empty());

    vault
        .write(DbFile::Workspace, |tx| {
            restore(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    ..archive_request
                },
                |_, _| Ok(()),
            )
        })
        .unwrap();
    workspace.update();
    assert!(!search_status(vault).unwrap().updating);
    let hits = workspace.query("duong");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id, target.doc_id.0);
    assert_eq!(hits[0].revision_id, Some(revision));
}

#[test]
fn review_c04_b3_indexes_committed_title_before_first_content_save() {
    // Nghiệm thu C04-B3: dựng đầu và lô doc.created đều thấy tiêu đề Doc trắng.
    for incremental in [false, true] {
        let workspace = Workspace::new();
        if incremental {
            workspace.update();
        }
        let editor = workspace.editor();
        let target = workspace.create_doc(&editor, "Bình minh");
        let open = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: PANE.into(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap();
        workspace.update();
        let hits = workspace.query("bình minh");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source_id, target.doc_id.0);
        assert_eq!(hits[0].revision_id, Some(open.revision_id));
        assert!(hits[0].segment_key.is_empty());
    }
}

#[test]
fn review_c04_b4_prioritizes_exact_title_and_original_accents() {
    // Nghiệm thu C04-B4: chữ hoa/thường và đúng dấu được xét trước khi giới hạn.
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let street = workspace.create_doc(&editor, "Đường");
    save(&editor, street, "Sớm mai");
    let body_match = workspace.create_doc(&workspace.editor(), "Một lời");
    save(&workspace.editor(), body_match, "đường đường đường đường");
    workspace.update();
    let first = NonZeroU32::MIN;
    for query in ["đường", "Đường", "ĐƯỜNG"] {
        let hits = workspace.query_with_limit(query, first);
        assert_eq!(hits[0].source_id, street.doc_id.0, "{query}");
        assert!(hits[0].segment_key.is_empty());
    }
    assert!(workspace.query("dương").is_empty());

    let accented = workspace.create_doc(&editor, "Hòa");
    save(&workspace.editor(), accented, "Sớm mai");
    workspace.update();
    let flower = workspace.create_doc(&editor, "Hoa");
    save(&workspace.editor(), flower, "Sớm mai");
    workspace.update();
    assert_eq!(
        workspace.query_with_limit("hoa", first)[0].source_id,
        flower.doc_id.0
    );
}

impl Drop for Workspace {
    fn drop(&mut self) {
        self.close();
        self.wait_until_released();
        fs::remove_dir_all(&self.directory).unwrap();
    }
}

fn save(editor: &Editor, target: DocTarget, text: &str) -> Uuid {
    save_content(
        editor,
        target,
        json!([{"type": "paragraph", "attrs": {"id": "p1"},
        "content": [{"type": "text", "text": text}]}]),
    )
}

fn save_content(editor: &Editor, target: DocTarget, paragraphs: serde_json::Value) -> Uuid {
    save_content_as(editor, target, paragraphs, SaveKind::Manual)
}

fn save_content_as(
    editor: &Editor,
    target: DocTarget,
    paragraphs: serde_json::Value,
    save_kind: SaveKind,
) -> Uuid {
    let edit_token = editor.acquire_edit_rights(target, PANE).unwrap();
    let expected_rev = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.into(),
            is_main_pane: false,
            workspace_key: None,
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
            content: json!({"type": "doc", "content": paragraphs}),
            save_kind,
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
        update_search_index(workspace.search(), BATCH_LIMIT, NOW)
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
    assert_eq!(hits[0].excerpt, "Đu\u{31b}o\u{31b}\u{300}ng về Hà Nội");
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
    let workspace = Workspace::in_story();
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
                target: workspace.tools,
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
    let filtered = search_query(
        workspace.vault(),
        SearchQueryReq {
            query: "ho so",
            scope: SearchScope::Context(workspace.context),
            limit: BATCH_LIMIT,
            doc_kinds: Some(vec![SearchDocKind::Chapter]),
            sources: None,
        },
    )
    .unwrap();
    assert_eq!(filtered.hits, before);
    assert_eq!(filtered.counts, SearchCounts::default());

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
    let later = workspace.create_doc(&editor, "Bến nước");
    save(&workspace.editor(), later, "Mưa đầu mùa");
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

    update_search_index(workspace.search(), NonZeroU32::MIN, NOW).unwrap();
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
    assert_eq!(workspace.query("mua dau mua")[0].source_id, later.doc_id.0);
}

#[test]
fn waits_for_permanent_vault_id_and_rebuilds_foreign_index() {
    // Nghiệm thu C04-2: ID Thư viện không thay thế vault_info của luồng mở kho.
    // Nghiệm thu P-C11 ca 13: hồi quy, xanh trên mã cũ.
    let mut workspace = Workspace::new();
    let vault = workspace.vault();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("DELETE FROM vault_info", [])?;
            Ok(())
        })
        .unwrap();
    workspace.create_doc(&workspace.editor(), "Bình minh");
    workspace.update();
    assert!(!search_status(vault).unwrap().updating);
    assert!(search_status(vault).unwrap().generation.is_none());
    assert!(
        vault
            .read(DbFile::Workspace, consumer_state)
            .unwrap()
            .is_none()
    );
    assert!(workspace.query("bình minh").is_empty());

    let id = Uuid::new_v4();
    write_vault_id(vault, id);
    workspace.update();
    assert_eq!(workspace.query("bình minh").len(), 1);

    vault
        .write(DbFile::Index, |tx| {
            tx.execute(
                "UPDATE search_meta SET vault_id = ?1",
                [Uuid::new_v4().into_bytes()],
            )?;
            tx.execute("DELETE FROM search_postings", [])?;
            Ok(())
        })
        .unwrap();
    workspace.close();
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
    let vault = workspace.vault();
    assert!(search_status(vault).unwrap().updating);
    assert!(workspace.query("bình minh").is_empty());
    workspace.update();
    let indexed_id: [u8; 16] = vault
        .read(DbFile::Index, |conn| {
            Ok(conn.query_row("SELECT vault_id FROM search_meta", [], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!(indexed_id, id.into_bytes());
    assert!(!search_status(vault).unwrap().updating);
    assert_eq!(workspace.query("bình minh").len(), 1);
}

#[test]
fn follows_main_version_changes_and_retries_failed_index_write() {
    // Nghiệm thu P-C08: đổi bản chính hai chiều và thử lại khi ghi Index lỗi.
    let workspace = Workspace::new();
    let vault = workspace.vault();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let v1_tip = save(&editor, target, "hải đăng");
    let v1 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT main_version_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
                params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
                |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    workspace.update();
    let v2 = ver_create(
        vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: target.context_id,
            doc_id: target.doc_id,
            expected_rev: v1_tip,
            source_revision_id: None,
            label: None,
        },
        NOW,
    )
    .unwrap();
    let v2_tip = save(&editor, target, "mưa ngâu");
    workspace.update();
    let assert_main = |present: &str, absent: &str, revision| {
        let hits = workspace.query(present);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source_id, target.doc_id.0);
        assert_eq!(hits[0].revision_id, Some(revision));
        assert!(workspace.query(absent).is_empty());
    };
    assert_main("mưa ngâu", "hải đăng", v2_tip);
    let set_main = |version_id, expected_rev| {
        ver_set_main(
            vault,
            VerSetMainReq {
                op_id: OpId::new(),
                context_id: target.context_id,
                doc_id: target.doc_id,
                expected_rev,
                version_id: Some(version_id),
            },
            NOW,
        )
        .unwrap();
    };
    let initial_seq = workspace.cursor();
    set_main(v1, v2_tip);
    let event = vault
        .read_core_events("search", BATCH_LIMIT)
        .unwrap()
        .events
        .pop()
        .unwrap();
    assert_eq!(event.event_kind, "doc.main_changed");
    vault
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "CREATE TEMP TRIGGER reject_posting BEFORE INSERT ON search_sources
             BEGIN SELECT raise(ABORT, 'fixture failure'); END;",
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        update_search_index(workspace.search(), BATCH_LIMIT, NOW)
            .unwrap_err()
            .code,
        "db.integrity"
    );
    assert_eq!(workspace.cursor(), initial_seq);
    vault
        .write(DbFile::Index, |tx| {
            tx.execute_batch("DROP TRIGGER reject_posting")?;
            Ok(())
        })
        .unwrap();
    workspace.update();
    assert_eq!(workspace.cursor(), event.seq);
    assert_main("hải đăng", "mưa ngâu", v1_tip);

    set_main(v2.version_id, v2_tip);
    workspace.update();
    assert_main("mưa ngâu", "hải đăng", v2_tip);
}
