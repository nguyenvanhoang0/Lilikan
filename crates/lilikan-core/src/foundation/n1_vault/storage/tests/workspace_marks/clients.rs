use rusqlite::params;
use serde_json::json;

use super::{COPY_REVISION, DbFile, TempDir, Uuid, Vault, mark, seed, seeded_sample};
use crate::common::{
    clock::{Clock, TestClock},
    id::{ContextId, OpId},
};
use crate::foundation::{
    n2_library::{LibStoryCreateReq, lib_story_create},
    n3_editor::{DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
    n4_versions::prune_history,
};

// Nghiệm thu P-A22, ca 14: dọn revision thật dù không phát sự kiện.
#[test]
fn pruning_history_advances_mark_without_events() {
    let (_directory, vault) = seeded_sample(42);
    let pruned = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                tx.execute(COPY_REVISION, params![pruned.as_bytes(), "auto"])?,
                1
            );
            Ok(())
        })
        .unwrap();
    seed(&vault, 42);
    let events = || {
        vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT count(*) FROM core_events", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                )
            })
            .unwrap()
    };
    let previous_events = events();
    let clock = TestClock::new(2 * 24 * 60 * 60 * 1000);
    assert_eq!(
        prune_history(&vault, clock.utc_now_ms().unwrap())
            .unwrap()
            .revisions_deleted,
        1
    );
    assert_eq!(events(), previous_events);
    assert_eq!(mark(&vault), 43);
}

// Nghiệm thu P-A22, ca 17: gọi API N2 tạo Truyện và API N3 lưu Doc.
#[test]
fn story_creation_and_editor_save_advance_the_mark() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    seed(&vault, 41);
    let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1).unwrap();
    let story_mark = mark(&vault);
    let context_id = vault
        .read(DbFile::Workspace, |conn| {
            let id: Vec<u8> = conn.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1",
                [story.story_id.to_bytes()],
                |row| row.get(0),
            )?;
            Ok(ContextId(Uuid::from_slice(&id).unwrap()))
        })
        .unwrap();
    let editor = Editor::new(vault.clone());
    let doc = editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            title: "Doc".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap();
    let target = DocTarget {
        context_id,
        doc_id: doc.doc_id,
    };
    let open = editor
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: "main".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    let token = editor.acquire_edit_rights(target, "main").unwrap();
    let before_save = mark(&vault);
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "main".into(),
            edit_token: token,
            expected_rev: open.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({"type": "doc", "content": [{"type": "paragraph",
            "content": [{"type": "text", "text": "N3 workspace mark"}]}]}),
        })
        .unwrap();
    assert_ne!(open.revision_id, saved.revision_id);
    assert_eq!((story_mark, mark(&vault) - before_save), (42, 1));
}
