use std::collections::BTreeMap;
use std::num::NonZeroU32;

use rusqlite::{params, types::Value};

use super::{DbFile, TempDir, Transaction, Uuid, Vault, load_workspace_sample};
use crate::common::{
    UtcMs,
    error::AppError,
    id::{ChapterId, OpId, StoryId, VolumeId},
};
use crate::foundation::n1_vault::{
    archive::{ArchiveOperation, archive, purge, purge_empty_volume, restore},
    object_registry::{Object, create_object},
};

fn create_story(tx: &Transaction<'_>, id: StoryId) -> Result<(), AppError> {
    create_object(tx, id.0, "story", Some(id.0), 1)?;
    tx.execute(
        "INSERT INTO scopes VALUES (?1, 'story', 1)",
        [id.0.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO stories (story_id, title, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'Story', 1, 1)",
        [id.0.as_bytes()],
    )?;
    Ok(())
}

fn create_volume_with_chapter(vault: &Vault) -> (StoryId, VolumeId, ChapterId) {
    let story = StoryId::new();
    let volume = VolumeId::new();
    let chapter = ChapterId::new();
    let context = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_story(tx, story)?;
            create_object(tx, context, "context", Some(story.0), 1)?;
            create_object(tx, volume.0, "volume", Some(story.0), 1)?;
            create_object(tx, chapter.0, "chapter", Some(story.0), 1)?;
            tx.execute(
                "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
                 VALUES (?1, ?2, 'main', 1)",
                params![context.as_bytes(), story.0.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO volumes (volume_id, story_id, title, sort_key, created_utc_ms)
                 VALUES (?1, ?2, 'Volume', 'a', 1)",
                params![volume.0.as_bytes(), story.0.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_kinds (story_id, kind_id, name)
                 VALUES (?1, 'main', 'Main')",
                [story.0.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms)
                 VALUES (?1, ?2, 'Chapter', 1)",
                params![chapter.0.as_bytes(), story.0.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_placements
                    (context_id, chapter_id, story_id, volume_id, sort_key)
                 VALUES (?1, ?2, ?3, ?4, 'a')",
                params![
                    context.as_bytes(),
                    chapter.0.as_bytes(),
                    story.0.as_bytes(),
                    volume.0.as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    (story, volume, chapter)
}

fn operation(root_object_id: Uuid, now: UtcMs) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now,
    }
}

fn other_tables(vault: &Vault) -> BTreeMap<String, Vec<Vec<Value>>> {
    vault
        .read(DbFile::Workspace, |conn| {
            // Mốc Workspace đi cùng giao dịch của sổ và sự kiện.
            let mut tables = conn.prepare(
                "SELECT name FROM sqlite_schema WHERE type = 'table'
                 AND name NOT IN ('objects', 'archive_ops', 'archive_op_items', 'core_events',
                                  'sqlite_sequence', 'workspace_marks')",
            )?;
            let mut contents = BTreeMap::new();
            for table in tables.query_map([], |row| row.get::<_, String>(0))? {
                let table = table?;
                let name = table.replace('"', "\"\"");
                let mut stmt = conn.prepare(&format!("SELECT * FROM \"{name}\""))?;
                let columns = stmt.column_count();
                let rows =
                    stmt.query_map([], |row| (0..columns).map(|col| row.get(col)).collect())?;
                contents.insert(table, rows.collect::<Result<_, _>>()?);
            }
            Ok(contents)
        })
        .unwrap()
}

// Nghiệm thu P-A02: tạo đối tượng trong giao dịch của phần sở hữu và đọc lại từ sổ.
#[test]
fn registers_objects_and_reads_their_owner() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let story = StoryId::new();
    assert_eq!(vault.read_object(story.0).unwrap(), None);
    vault
        .write(DbFile::Workspace, |tx| create_story(tx, story))
        .unwrap();

    let object = vault.read_object(story.0).unwrap().unwrap();
    assert_eq!(object.object_id, story.0);
    assert_eq!(object.owner_scope_id, Some(story.0));
    assert_eq!(object.owner_part, "n2");
    assert_eq!(object.kind, "story");
    assert_eq!(object.lifecycle, "active");
    assert_eq!(object.presence, "present");
    assert_eq!(object.archive_op_id, None);
    assert_eq!((object.created_utc_ms, object.updated_utc_ms), (1, 1));
}

// Nghiệm thu P-A02 · LT-05: chỉ sổ, lượt Lưu trữ và sự kiện đổi khi lưu trữ rồi khôi phục.
#[test]
fn archives_and_restores_a_volume_and_its_chapter() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let (story, volume, chapter) = create_volume_with_chapter(&vault);
    vault.register_event_consumer("search", 1).unwrap();
    let baseline = other_tables(&vault);

    let archiving = operation(volume.0, 2);
    vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &archiving, &[chapter.0])
        })
        .unwrap();
    assert_eq!(other_tables(&vault), baseline);
    for id in [volume.0, chapter.0] {
        let object = vault.read_object(id).unwrap().unwrap();
        assert_eq!(object.lifecycle, "archived");
        assert_eq!(object.archive_op_id, Some(archiving.op_id.0));
        assert_eq!(object.updated_utc_ms, 2);
    }
    vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &archiving, &[chapter.0])
        })
        .unwrap();
    let error = vault
        .write(DbFile::Workspace, |tx| archive(tx, &archiving, &[]))
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");

    let restoring = operation(volume.0, 3);
    let error = vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &restoring, |_, _| Err(AppError::new("conflict.state")))
        })
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(
        vault.read_object(volume.0).unwrap().unwrap().lifecycle,
        "archived"
    );
    vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &restoring, |_, items| {
                assert_eq!(
                    items.iter().map(|item| item.object_id).collect::<Vec<_>>(),
                    [volume.0, chapter.0]
                );
                Ok(())
            })
        })
        .unwrap();
    for id in [volume.0, chapter.0] {
        let object = vault.read_object(id).unwrap().unwrap();
        assert_eq!(object.lifecycle, "active");
        assert_eq!(object.archive_op_id, None);
        assert_eq!(object.updated_utc_ms, 3);
    }
    assert_eq!(other_tables(&vault), baseline);

    vault.read(DbFile::Workspace, |conn| {
        let (undo_of, done): ([u8; 16], i64) = conn.query_row(
            "SELECT undo_of_op_id, done_utc_ms FROM archive_ops WHERE op_id = ?1 AND op_kind = 'restore'",
            [restoring.op_id.0.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        assert_eq!((undo_of, done), (archiving.op_id.to_bytes(), 3));
        let mut stmt = conn.prepare(
            "SELECT item_role, prev_lifecycle FROM archive_op_items WHERE op_id = ?1 ORDER BY item_role",
        )?;
        for (op_id, lifecycle) in [(archiving.op_id, "active"), (restoring.op_id, "archived")] {
            let rows = stmt.query_map([op_id.0.as_bytes()], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            assert_eq!(rows, [("child".into(), lifecycle.into()), ("root".into(), lifecycle.into())]);
        }
        Ok(())
    }).unwrap();

    let events = vault
        .read_core_events("search", NonZeroU32::new(3).unwrap())
        .unwrap()
        .events;
    assert_eq!(events.len(), 2);
    for (event, (kind, op_id)) in events.iter().zip([
        ("object.archived", archiving.op_id),
        ("object.restored", restoring.op_id),
    ]) {
        assert_eq!(event.event_kind, kind);
        assert_eq!(event.object_id, Some(volume.0));
        assert_eq!(event.scope_id, Some(story.0));
        assert_eq!(
            event.payload,
            Some(serde_json::json!({"op_id": op_id, "items": [volume.0, chapter.0]}))
        );
    }
}

// Nghiệm thu P-A02 · LT-05: N1 chặn mục đi cùng ở phạm vi khác trước khi ghi.
#[test]
fn rejects_archiving_objects_from_another_scope() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let (story, ..) = create_volume_with_chapter(&vault);
    let other = StoryId::new();
    vault
        .write(DbFile::Workspace, |tx| create_story(tx, other))
        .unwrap();

    let error = vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &operation(story.0, 2), &[other.0])
        })
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    for id in [story.0, other.0] {
        assert_eq!(vault.read_object(id).unwrap().unwrap().lifecycle, "active");
    }
}

// Nghiệm thu P-A02 · LT-12: xóa dòng bị DDL chặn, purge giữ đầu mút cho tham chiếu cũ.
#[test]
fn purges_only_archived_objects_and_leaves_stubs() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let (story, volume, chapter) = create_volume_with_chapter(&vault);
    vault.register_event_consumer("search", 1).unwrap();
    let purge_request = operation(volume.0, 3);

    let error = vault
        .write(DbFile::Workspace, |tx| purge(tx, &purge_request, &[]))
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let error = vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM objects WHERE object_id = ?1",
                [volume.0.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert!(error.detail.unwrap().contains("purged_stub"));

    vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &operation(volume.0, 2), &[chapter.0])
        })
        .unwrap();
    for _ in 0..2 {
        vault
            .write(DbFile::Workspace, |tx| purge(tx, &purge_request, &[]))
            .unwrap();
    }
    for (id, kind) in [(volume.0, "volume"), (chapter.0, "chapter")] {
        let stub = vault.read_object(id).unwrap().unwrap();
        assert_eq!(stub.object_id, id);
        assert_eq!(stub.kind, kind);
        assert_eq!(stub.owner_scope_id, Some(story.0));
        assert_eq!(stub.lifecycle, "purged_stub");
        assert_eq!(stub.archive_op_id, None);
    }
    let error = vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &operation(volume.0, 4), |_, _| Ok(()))
        })
        .unwrap_err();
    assert_eq!(error.code, "notfound.object");
    let events = vault
        .read_core_events("search", NonZeroU32::new(3).unwrap())
        .unwrap()
        .events;
    assert_eq!(events.len(), 2);
    assert_eq!(events[1].event_kind, "object.purged");
}

fn archive_wiki_sample() -> (TempDir, Vault, Uuid, OpId) {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    load_workspace_sample(&vault).unwrap();
    let profile = Uuid::from_u128(0x22);
    let archiving = operation(profile, 9);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'paused' WHERE consumer_key = 'm04_tl'",
                [],
            )?;
            archive(tx, &archiving, &[])
        })
        .unwrap();
    (directory, vault, profile, archiving.op_id)
}

fn wiki_sample_rows(vault: &Vault, profile: Uuid) -> (i64, i64) {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT COUNT(*) FROM wiki_profiles WHERE profile_id = ?1),
                        (SELECT COUNT(*) FROM tl_mentions WHERE subject_id = ?1)",
                [profile.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap()
}

fn clean_wiki_profile(tx: &Transaction<'_>, items: &[Object]) -> Result<(), AppError> {
    assert_eq!(items.len(), 1);
    let id = items[0].object_id.as_bytes();
    tx.execute("DELETE FROM wiki_text_links WHERE profile_id = ?1", [id])?;
    tx.execute("DELETE FROM wiki_names WHERE profile_id = ?1", [id])?;
    tx.execute("DELETE FROM wiki_profile_types WHERE profile_id = ?1", [id])?;
    assert_eq!(
        tx.execute("DELETE FROM wiki_profiles WHERE profile_id = ?1", [id])?,
        1
    );
    Ok(())
}

fn clean_timeline_mentions(tx: &Transaction<'_>, items: &[Object]) -> Result<(), AppError> {
    assert_eq!(items.len(), 1);
    assert_eq!(
        tx.execute(
            "DELETE FROM tl_mentions WHERE subject_id = ?1",
            [items[0].object_id.as_bytes()],
        )?,
        1
    );
    Ok(())
}

// Nghiệm thu P-A02 · A02-1: xóa hồ sơ dọn cả tham chiếu của Timeline đang tắt.
#[test]
fn purge_removes_data_through_cleaners_even_for_paused_module() {
    let (_directory, vault, profile, _) = archive_wiki_sample();
    assert_eq!(wiki_sample_rows(&vault, profile), (1, 1));
    let request = operation(profile, 10);
    for _ in 0..2 {
        vault
            .write(DbFile::Workspace, |tx| {
                purge(
                    tx,
                    &request,
                    &[&clean_wiki_profile, &clean_timeline_mentions],
                )
            })
            .unwrap();
    }
    assert_eq!(wiki_sample_rows(&vault, profile), (0, 0));
    assert_eq!(
        vault.read_object(profile).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    let events = vault
        .read_core_events("search", NonZeroU32::new(3).unwrap())
        .unwrap()
        .events;
    assert_eq!(events.len(), 2);
    let event = &events[1];
    assert_eq!(event.event_kind, "object.purged");
    assert_eq!(event.context_id, None);
    assert_eq!(
        event.payload,
        Some(serde_json::json!({"op_id": request.op_id, "items": [profile]}))
    );
}

// Nghiệm thu P-A02 · A02-1: lỗi bộ dọn sau cùng hoàn tác cả các bước dọn đã chạy.
#[test]
fn purge_rolls_back_when_a_cleaner_fails() {
    let (_directory, vault, profile, archive_id) = archive_wiki_sample();
    let request = operation(profile, 10);
    let fail_after_cleanup = |tx: &Transaction<'_>, items: &[Object]| {
        clean_timeline_mentions(tx, items)?;
        Err(AppError::new("db.integrity"))
    };
    let error = vault
        .write(DbFile::Workspace, |tx| {
            purge(tx, &request, &[&clean_wiki_profile, &fail_after_cleanup])
        })
        .unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_eq!(wiki_sample_rows(&vault, profile), (1, 1));
    let object = vault.read_object(profile).unwrap().unwrap();
    assert_eq!(object.lifecycle, "archived");
    assert_eq!(object.archive_op_id, Some(archive_id.0));
    vault
        .read(DbFile::Workspace, |conn| {
            let ops: i64 = conn.query_row(
                "SELECT COUNT(*) FROM archive_ops WHERE root_object_id = ?1",
                [profile.as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(ops, 1);
            Ok(())
        })
        .unwrap();
    let events = vault
        .read_core_events("search", NonZeroU32::new(3).unwrap())
        .unwrap()
        .events;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_kind, "object.archived");
}

// Nghiệm thu P-A02 · Q1: mục lưu trữ riêng không chuyển vào lượt của Quyển.
#[test]
fn archiving_skips_children_already_archived_separately() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let (_, volume, chapter) = create_volume_with_chapter(&vault);
    let chapter_archive = operation(chapter.0, 2);
    let volume_archive = operation(volume.0, 3);
    vault
        .write(DbFile::Workspace, |tx| archive(tx, &chapter_archive, &[]))
        .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &volume_archive, &[chapter.0])
        })
        .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &volume_archive, &[chapter.0])
        })
        .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &operation(volume.0, 4), |_, items| {
                assert_eq!(items.len(), 1);
                assert_eq!(items[0].object_id, volume.0);
                Ok(())
            })
        })
        .unwrap();
    let chapter = vault.read_object(chapter.0).unwrap().unwrap();
    assert_eq!(chapter.archive_op_id, Some(chapter_archive.op_id.0));
}

// Nghiệm thu P-A02 · Q4: N2 chỉ cho xóa ngay Quyển rỗng và dùng đúng một lượt purge.
#[test]
fn empty_volume_can_be_purged_without_archiving() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let (_, volume, _) = create_volume_with_chapter(&vault);
    let request = operation(volume.0, 2);
    let validate_empty = |tx: &Transaction<'_>, volume: &Object| {
        let has_chapters: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM chapter_placements WHERE volume_id = ?1)",
            [volume.object_id.as_bytes()],
            |row| row.get(0),
        )?;
        if has_chapters {
            return Err(AppError::new("conflict.state"));
        }
        Ok(())
    };
    let clean_volume = |tx: &Transaction<'_>, items: &[Object]| {
        tx.execute(
            "DELETE FROM volumes WHERE volume_id = ?1",
            [items[0].object_id.as_bytes()],
        )?;
        Ok(())
    };
    let error = vault
        .write(DbFile::Workspace, |tx| {
            purge_empty_volume(tx, &request, validate_empty, &[&clean_volume])
        })
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(
        vault.read_object(volume.0).unwrap().unwrap().lifecycle,
        "active"
    );

    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapter_placements SET volume_id = NULL WHERE volume_id = ?1",
                [volume.0.as_bytes()],
            )?;
            purge_empty_volume(tx, &request, validate_empty, &[&clean_volume])
        })
        .unwrap();
    assert_eq!(
        vault.read_object(volume.0).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    vault
        .read(DbFile::Workspace, |conn| {
            let mut ops =
                conn.prepare("SELECT op_kind FROM archive_ops WHERE root_object_id = ?1")?;
            let kinds = ops
                .query_map([volume.0.as_bytes()], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            assert_eq!(kinds, ["purge"]);
            Ok(())
        })
        .unwrap();
}
