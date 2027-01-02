use uuid::Uuid;

use super::{
    DbFile, ModuleLevel, NOW, Workspace, notes_index, run, search_status, seed_note, set_level,
    stored_notes,
};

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
    let source_stamp: i64 = workspace
        .vault()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT stamp FROM fixture_wiki_profiles WHERE profile_id = ?1",
                [target.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    prune_note_events(&workspace);
    workspace
        .vault()
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "UPDATE search_meta SET analyzer_version = analyzer_version - 1;
                 UPDATE search_sources SET source_stamp = 'fixture_stale';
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
    let (generation, stamp): (i64, String) = workspace
        .vault()
        .read(DbFile::Index, |conn| {
            Ok(conn.query_row(
                "SELECT generation, source_stamp FROM search_sources WHERE source_id = ?1",
                [target.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(Some(generation), status.generation);
    assert_eq!(stamp, source_stamp.to_string());
}

// Nghiệm thu P-C13 ca 7: dựng cả nguồn Wiki tắt rồi lọc tại lúc truy vấn.
#[test]
fn p_c13_rebuilds_disabled_wiki_without_retained_events() {
    let workspace = Workspace::in_story();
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
