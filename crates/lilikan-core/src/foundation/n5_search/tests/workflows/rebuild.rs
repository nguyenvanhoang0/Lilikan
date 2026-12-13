use std::{num::NonZeroUsize, path::Path, process};

use super::{
    AFTER_INDEX_COMMIT, BATCH_LIMIT, DbFile, INTERRUPTED, NOW, PANE, SearchIndex, SearchProjectors,
    Vault, Workspace, assert_segments, block_database_write, child_directory, event_head,
    index_snapshot, interrupt_child, is_breakpoint, save, search_status, update_search_index,
    with_breakpoints,
};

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
        "rebuild::p_c13_recreates_a_missing_index_before_publishing_all_docs",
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
        "rebuild::p_c13_interrupted_rebuild_leaves_published_generation_unchanged",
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
