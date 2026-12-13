use std::env;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use rusqlite::params;
use uuid::Uuid;

use crate::common::{
    breakpoint::{is_breakpoint, with_breakpoints},
    id::{ContextId, DocId, OpId},
};
use crate::foundation::n1_vault::storage::{DbFile, Vault};
use crate::foundation::n3_editor::{DocTarget, EdDocOpenReq, Editor};
use crate::foundation::n4_versions::{
    VerCreateReq, VerRestoreReq, VerSetMainReq, ver_create, ver_restore, ver_set_main,
};

use super::support::{assert_segments, block_database_write, event_head, index_snapshot};
use super::{BATCH_LIMIT, NOW, PANE, Workspace, save};
use crate::foundation::n5_search::{
    SearchIndex, SearchProjectors, search_status, update_search_index,
};

const CHILD_DIR: &str = "LILIKAN_C11_TEST_DIRECTORY";
const SOURCE: &str = "LILIKAN_C11_TEST_SOURCE";
const INTERRUPTED: i32 = 73;
const AFTER_INDEX_COMMIT: &str = "search.after_index_commit";

// Nghiệm thu P-C13 ca 1: sau khi mất Index, chỉ công bố khi đủ mọi Doc.
#[test]
fn p_c13_recreates_a_missing_index_before_publishing_all_docs() {
    if let Some(directory) = child_directory() {
        interrupt_rebuild_at_durable_boundary(&directory);
    }

    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let first = workspace.create_doc(&editor, "Bản thảo đầu");
    save(&editor, first, "mưa trên mái lá");
    editor
        .release_edit_rights(editor.acquire_edit_rights(first, PANE).unwrap())
        .unwrap();
    let second = workspace.create_doc(&editor, "Bản thảo sau");
    save(&editor, second, "nắng ngoài hiên");
    workspace.update();
    drop(editor);
    workspace.close();
    std::fs::remove_file(workspace.directory.join("index.sqlite3")).unwrap();

    interrupt_child(
        &mut workspace,
        "p_c13_recreates_a_missing_index_before_publishing_all_docs",
        None,
    );

    let staged = search_status(workspace.vault()).unwrap();
    assert_eq!(
        staged.generation, None,
        "generation published before rename"
    );
    assert!(staged.updating);
    assert!(workspace.query("mưa trên mái lá").is_empty());
    assert!(workspace.query("nắng ngoài hiên").is_empty());

    workspace.update();
    let ready = search_status(workspace.vault()).unwrap();
    assert!(!ready.updating);
    assert!(ready.generation.is_some());
    assert_eq!(
        workspace.query("mưa trên mái lá")[0].source_id,
        first.doc_id.0
    );
    assert_eq!(
        workspace.query("nắng ngoài hiên")[0].source_id,
        second.doc_id.0
    );
}

// Nghiệm thu P-C13 ca 1 kề: giữ kho nghiệp vụ mở được khi Index của nó bị hỏng.
#[test]
fn p_c13_rebuilds_when_existing_index_is_unreadable() {
    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, target, "chữ còn trong bản làm việc");
    workspace.update();
    drop(editor);
    workspace.close();

    // Giữ header SQLite và application_id, cắt các trang của tệp do Lilikan tạo.
    std::fs::OpenOptions::new()
        .write(true)
        .open(workspace.directory.join("index.sqlite3"))
        .unwrap()
        .set_len(100)
        .unwrap();
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
    assert!(search_status(workspace.vault()).unwrap().updating);
    assert!(workspace.query("chữ còn trong bản làm việc").is_empty());

    workspace.update();

    assert_eq!(
        workspace.query("chữ còn trong bản làm việc")[0].source_id,
        target.doc_id.0
    );
}

// Nghiệm thu P-C13 ca 4: ngắt sau commit dựng và trước đổi tên tệp đích.
#[test]
fn p_c13_interrupted_rebuild_leaves_published_generation_unchanged() {
    if let Some(directory) = child_directory() {
        interrupt_rebuild_at_durable_boundary(&directory);
    }

    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, target, "bản đã công bố");
    workspace.update();
    let cursor = workspace.cursor();
    let revision = save(&editor, target, "bản đang dựng");
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'rebuild_needed'
                 WHERE consumer_key = 'search'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    let before = workspace
        .vault()
        .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
        .unwrap();
    drop(editor);

    interrupt_child(
        &mut workspace,
        "p_c13_interrupted_rebuild_leaves_published_generation_unchanged",
        None,
    );

    assert_eq!(workspace.cursor(), cursor);
    assert!(search_status(workspace.vault()).unwrap().updating);
    let published = workspace
        .vault()
        .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
        .unwrap();
    assert_eq!(published, before);

    workspace.update();
    assert_segments(workspace.vault(), target, revision);
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
}

fn interrupt_rebuild_at_durable_boundary(directory: &Path) -> ! {
    let vault = Vault::open(directory).unwrap();
    let search = SearchIndex::bind(&vault, SearchProjectors::default()).unwrap();
    let (result, visits) = with_breakpoints(&[(AFTER_INDEX_COMMIT, NonZeroUsize::MIN)], || {
        update_search_index(&search, BATCH_LIMIT, NOW)
    })
    .unwrap();
    assert_eq!(visits[AFTER_INDEX_COMMIT], 1);
    assert!(is_breakpoint(&result.unwrap_err(), AFTER_INDEX_COMMIT));
    process::exit(INTERRUPTED);
}

// Nghiệm thu P-C13 ca 4 kề: thế hệ 42 vừa dựng phải nhường thế hệ 43.
#[test]
fn p_c13_stale_rebuild_preserves_winning_generation_and_cursor() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, target, "bản đầu");
    workspace.update();
    let cursor = workspace.cursor();
    save(&editor, target, "bản đến sau");
    let vault = workspace.vault();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'rebuild_needed'
                 WHERE consumer_key = 'search'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    vault
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "UPDATE search_meta SET generation = 41;
                 UPDATE search_sources SET generation = 41;",
            )?;
            Ok(())
        })
        .unwrap();
    let (result, winner) = block_database_write(
        &workspace,
        DbFile::Index,
        || update_search_index(workspace.search(), BATCH_LIMIT, NOW),
        |tx| {
            tx.execute_batch(
                "UPDATE search_meta SET generation = 43;
                 UPDATE search_sources SET generation = 43, source_stamp = 'fixture43';",
            )
            .unwrap();
            index_snapshot(tx)
        },
    );

    assert_eq!(
        vault
            .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
            .unwrap(),
        winner,
    );
    assert_eq!(workspace.cursor(), cursor);
    assert_eq!(result.unwrap_err().code, "conflict.state");
}

// Ca 1 · Hồi quy, xanh trên mã cũ. Đếm tác dụng ghi đoạn, không chỉ đếm số dòng cuối.
#[test]
fn three_saves_project_the_doc_once() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    workspace.update();
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "CREATE TEMP TABLE projection_count (writes INTEGER);
             INSERT INTO projection_count VALUES (0);
             CREATE TEMP TRIGGER count_segment AFTER INSERT ON search_sources
             WHEN new.segment_key = '/content/0'
             BEGIN UPDATE projection_count SET writes = writes + 1; END;",
            )?;
            Ok(())
        })
        .unwrap();

    save(&editor, target, "một chữ");
    save(&editor, target, "hai chữ");
    let revision = save(&editor, target, "ba chữ");
    workspace.update();

    let writes: i64 = workspace
        .vault()
        .write(DbFile::Index, |tx| {
            Ok(tx.query_row("SELECT writes FROM projection_count", [], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!(writes, 1);
    assert!(workspace.query("một chữ").is_empty());
    assert!(workspace.query("hai chữ").is_empty());
    assert_eq!(workspace.query("ba chữ")[0].revision_id, Some(revision));
    assert_segments(workspace.vault(), target, revision);
}

// Ca 2 · Hồi quy, xanh trên mã cũ. Tiến trình con thoát ngay sau điểm ngắt P-A14.
#[test]
fn replays_after_index_commit_before_acknowledgement() {
    if let Some(directory) = child_directory() {
        let vault = Vault::open(directory).unwrap();
        let search = SearchIndex::bind(&vault, SearchProjectors::default()).unwrap();
        let (result, visits) = with_breakpoints(&[(AFTER_INDEX_COMMIT, NonZeroUsize::MIN)], || {
            update_search_index(&search, BATCH_LIMIT, NOW)
        })
        .unwrap();
        assert_eq!(visits[AFTER_INDEX_COMMIT], 1);
        assert!(is_breakpoint(&result.unwrap_err(), AFTER_INDEX_COMMIT));
        process::exit(INTERRUPTED);
    }

    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    workspace.update();
    let initial_seq = workspace.cursor();
    save(&editor, target, "xanh");
    save(&editor, target, "đỏ");
    let revision = save(&editor, target, "tím");
    let head = event_head(workspace.vault());
    drop(editor);
    interrupt_child(
        &mut workspace,
        "replays_after_index_commit_before_acknowledgement",
        None,
    );

    assert_eq!(workspace.cursor(), initial_seq);
    assert!(search_status(workspace.vault()).unwrap().updating);
    assert_segments(workspace.vault(), target, revision);
    workspace.update();
    assert_eq!(workspace.cursor(), head);
    assert_segments(workspace.vault(), target, revision);
}

// Ca 3 · Đỏ trên mã cũ: lỗi xác nhận xảy ra sau khi FTS đã bị lượt 41 ghi đè.
#[test]
fn stale_generation_cannot_write_or_acknowledge() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, target, "bản đã chiếu");
    workspace.update();
    let initial_seq = workspace.cursor();
    let revision = save(&editor, target, "lượt cũ");
    let vault = workspace.vault();
    vault
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "UPDATE search_meta SET generation = 41;
                          UPDATE search_sources SET generation = 41;",
            )?;
            Ok(())
        })
        .unwrap();

    let (result, published) = block_database_write(
        &workspace,
        DbFile::Index,
        || update_search_index(workspace.search(), BATCH_LIMIT, NOW),
        |tx| {
            tx.execute_batch(
                "UPDATE search_meta SET generation = 42, built_utc_ms = built_utc_ms + 1;
                 UPDATE search_sources SET generation = 42, source_stamp = 'fixture42';
                 UPDATE search_postings SET body = 'mốc mới', body_folded = 'moc moi'
                 WHERE rowid IN (SELECT fts_rowid FROM search_sources WHERE segment_key = '/content/0');",
            ).unwrap();
            tx.execute(
                "UPDATE search_sources SET source_revision_id = ?1",
                [revision.as_bytes()],
            )
            .unwrap();
            index_snapshot(tx)
        },
    );

    let current = vault
        .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
        .unwrap();
    assert_eq!(workspace.cursor(), initial_seq);
    assert_eq!(result.unwrap_err().code, "conflict.state");
    assert_eq!(current, published);
    assert_eq!(workspace.query("mốc mới").len(), 1);
    assert!(workspace.query("lượt cũ").is_empty());
    workspace.update();
    assert_eq!(workspace.cursor(), event_head(vault));
}

// Ca 4 · Hồi quy, xanh trên mã cũ. SQLite chặn thật ở bước xác nhận Workspace.
#[test]
fn acknowledgement_leaves_newer_work_pending() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    workspace.update();
    let initial_seq = workspace.cursor();
    let revision = save(&editor, target, "dòng bốn mươi mốt");
    let first = event_head(workspace.vault());
    let vault = workspace.vault();
    let (result, next) = block_database_write(
        &workspace,
        DbFile::Workspace,
        || update_search_index(workspace.search(), BATCH_LIMIT, NOW),
        |tx| {
            assert_eq!(workspace.cursor(), initial_seq);
            assert_segments(vault, target, revision);
            tx.query_row(
                "INSERT INTO core_events (event_kind, context_id, object_id, committed_utc_ms)
                 VALUES ('doc.saved', ?1, ?2, ?3) RETURNING seq",
                params![target.context_id.to_bytes(), target.doc_id.to_bytes(), NOW],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
        },
    );

    result.unwrap();
    assert_eq!(workspace.cursor(), first);
    assert_eq!(next, first + 1);
    assert!(search_status(vault).unwrap().updating);
    let pending = vault
        .read_core_events("search", BATCH_LIMIT)
        .unwrap()
        .events;
    assert_eq!(
        pending.iter().map(|event| event.seq).collect::<Vec<_>>(),
        [next]
    );
    workspace.update();
    assert_eq!(workspace.cursor(), next);
}

// Ca 5 · Hồi quy, xanh trên mã cũ. Thoát sau khi khôi phục đã commit, Index còn ở mốc trước.
#[test]
fn catches_up_to_restored_revision_after_reopen() {
    if let Some(directory) = child_directory() {
        let vault = Vault::open(&directory).unwrap();
        let editor = Editor::new(Vault::open(&directory).unwrap());
        let (target, _, expected_rev) = main_tip(&vault);
        let source_revision_id = child_source();
        let restored = ver_restore(
            &editor,
            VerRestoreReq {
                op_id: OpId::new(),
                context_id: target.context_id,
                doc_id: target.doc_id,
                expected_rev,
                source_revision_id,
            },
            NOW,
        )
        .unwrap();
        assert_eq!(main_tip(&vault).2, restored.revision_id);
        assert_ne!(restored.revision_id, source_revision_id);
        assert_segments(&vault, target, expected_rev);
        process::exit(INTERRUPTED);
    }

    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let source = save(&editor, target, "nội dung gốc");
    let previous = save(&editor, target, "nội dung đang viết");
    workspace.update();
    let initial_seq = workspace.cursor();
    drop(editor);
    interrupt_child(
        &mut workspace,
        "catches_up_to_restored_revision_after_reopen",
        Some(source),
    );

    let (restored_revision, document) = open_doc(&workspace, target);
    assert_ne!(restored_revision, previous);
    assert_ne!(restored_revision, source);
    assert!(document.to_string().contains("nội dung gốc"));
    assert_eq!(workspace.cursor(), initial_seq);
    assert_eq!(event_head(workspace.vault()), initial_seq + 1);
    assert_segments(workspace.vault(), target, previous);
    workspace.update();
    assert_eq!(workspace.cursor(), initial_seq + 1);
    assert_segments(workspace.vault(), target, restored_revision);
    assert_eq!(
        workspace.query("nội dung gốc")[0].revision_id,
        Some(restored_revision)
    );
}

// Ca 6 · Đỏ trên mã cũ: tìm được đoạn thuộc bản chính trước khi Index bắt kịp.
#[test]
fn hides_previous_main_tip_immediately_after_reopen() {
    if let Some(directory) = child_directory() {
        let vault = Vault::open(directory).unwrap();
        let (target, _, expected_rev) = main_tip(&vault);
        set_main(&vault, target, child_source(), expected_rev);
        assert_eq!(main_tip(&vault).1, child_source());
        assert_segments(&vault, target, expected_rev);
        process::exit(INTERRUPTED);
    }

    let mut workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let old_tip = save(&editor, target, "hải đăng");
    let old_version = main_tip(workspace.vault()).1;
    let new_version = ver_create(
        workspace.vault(),
        VerCreateReq {
            op_id: OpId::new(),
            context_id: target.context_id,
            doc_id: target.doc_id,
            expected_rev: old_tip,
            source_revision_id: None,
            label: None,
        },
        NOW,
    )
    .unwrap()
    .version_id;
    let new_tip = save(&editor, target, "mưa ngâu");
    set_main(workspace.vault(), target, old_version, new_tip);
    workspace.update();
    assert_eq!(workspace.query("hải đăng")[0].revision_id, Some(old_tip));
    let initial_seq = workspace.cursor();
    drop(editor);
    interrupt_child(
        &mut workspace,
        "hides_previous_main_tip_immediately_after_reopen",
        Some(new_version),
    );

    assert_eq!(main_tip(workspace.vault()).2, new_tip);
    assert_eq!(workspace.cursor(), initial_seq);
    assert_segments(workspace.vault(), target, old_tip);
    let before_catch_up = workspace.query("hải đăng");
    workspace.update();
    assert_eq!(workspace.cursor(), event_head(workspace.vault()));
    assert_eq!(workspace.query("mưa ngâu")[0].revision_id, Some(new_tip));
    assert!(before_catch_up.is_empty(), "{before_catch_up:?}");
}

// Ca 14 · Hồi quy, xanh trên mã cũ. Tiến trình B bị từ chối trước khi có Vault để cập nhật.
#[test]
fn second_process_cannot_update_the_owned_vault() {
    if let Some(directory) = child_directory() {
        let opened = Vault::open(directory)
            .and_then(|vault| SearchIndex::bind(&vault, SearchProjectors::default()))
            .and_then(|search| update_search_index(&search, BATCH_LIMIT, NOW));
        assert_eq!(opened.unwrap_err().code, "vault.locked");
        return;
    }
    let workspace = Workspace::new();
    workspace.update();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let revision = save(&editor, target, "chỉ người giữ kho ghi");
    let initial_seq = workspace.cursor();
    let before = workspace
        .vault()
        .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
        .unwrap();
    let child = child_command(
        "second_process_cannot_update_the_owned_vault",
        &workspace.directory,
    )
    .output()
    .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
    assert_eq!(workspace.cursor(), initial_seq);
    assert_eq!(
        workspace
            .vault()
            .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
            .unwrap(),
        before,
    );
    workspace.update();
    assert_segments(workspace.vault(), target, revision);
}

fn child_directory() -> Option<PathBuf> {
    env::var_os(CHILD_DIR).map(PathBuf::from)
}

fn child_source() -> Uuid {
    Uuid::parse_str(&env::var(SOURCE).unwrap()).unwrap()
}

fn child_command(name: &str, directory: &Path) -> Command {
    let (_, module) = module_path!().split_once("::").unwrap();
    let mut child = Command::new(env::current_exe().unwrap());
    child
        .args(["--exact", &format!("{module}::{name}")])
        .env(CHILD_DIR, directory);
    child
}

fn interrupt_child(workspace: &mut Workspace, name: &str, source: Option<Uuid>) {
    workspace.close();
    let mut child = child_command(name, &workspace.directory);
    if let Some(source) = source {
        child.env(SOURCE, source.to_string());
    }
    let result = child.output().unwrap();
    assert_eq!(
        result.status.code(),
        Some(INTERRUPTED),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
}

fn main_tip(vault: &Vault) -> (DocTarget, Uuid, Uuid) {
    vault.read(DbFile::Workspace, |conn| {
        Ok(conn.query_row(
            "SELECT h.context_id, h.doc_id, t.version_id, t.revision_id
             FROM doc_heads h JOIN doc_version_tips t ON
               (h.context_id, h.doc_id, h.main_version_id) = (t.context_id, t.doc_id, t.version_id)",
            [],
            |row| Ok((
                DocTarget {
                    context_id: ContextId::from_bytes(row.get(0)?),
                    doc_id: DocId::from_bytes(row.get(1)?),
                },
                Uuid::from_bytes(row.get(2)?),
                Uuid::from_bytes(row.get(3)?),
            )),
        )?)
    }).unwrap()
}

fn set_main(vault: &Vault, target: DocTarget, version_id: Uuid, expected_rev: Uuid) {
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
}

fn open_doc(workspace: &Workspace, target: DocTarget) -> (Uuid, serde_json::Value) {
    let doc = workspace
        .editor()
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: PANE.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    (doc.revision_id, doc.content)
}
