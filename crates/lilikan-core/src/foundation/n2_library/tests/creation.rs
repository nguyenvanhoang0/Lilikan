use rusqlite::params;
use serde_json::Value;

use super::{TestVault, story, volume};
use crate::{
    common::id::{LibraryId, OpId},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, lib_chapter_create,
            lib_story_create, lib_story_get,
        },
        n3_editor::{DocTarget, EdDocOpenReq, Editor},
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};

// Nghiệm thu P-A12: mở Doc chính của Chương tại revision trắng, gửi lại qua lần mở kho.
#[test]
fn opens_blank_chapter_doc_and_replays_across_reopen() {
    let mut test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
                 VALUES (?1, 'volume', 'lang.default', json_quote('en'), 2)",
                [volume_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let req = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id: Some(volume_id),
    };
    let created = lib_chapter_create(vault, req, 2).unwrap();
    assert_ne!(created.chapter_id.0, created.doc_id.0);
    let open_doc = |path: &Path| {
        Editor::new(Vault::open(path).unwrap())
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target: DocTarget {
                    context_id,
                    doc_id: created.doc_id,
                },
                pane_id: "main-pane".to_owned(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap()
    };
    let first = open_doc(&test.1);
    let schema: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/json/noi_dung.schema.json"
    )))
    .unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(&first.content)
        .unwrap();
    let nodes = first.content["content"].as_array().unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0]["type"], "paragraph");
    assert!(nodes[0].get("content").is_none());

    let path = test.1.clone();
    let reopened = test.reopen();
    assert_eq!(lib_chapter_create(reopened, req, 3).unwrap(), created);
    assert_eq!(open_doc(&path), first);

    reopened
        .read(DbFile::Workspace, |conn| {
            let (language_tag, version, content_write): (String, i64, bool) = conn.query_row(
                "SELECT d.language_tag, v.version_no, r.is_content_write
                 FROM chapter_docs c
                 JOIN docs d USING (doc_id)
                 JOIN doc_revisions r USING (doc_id, context_id)
                 JOIN doc_versions v USING (doc_id, version_id)
                 WHERE c.context_id = ?1 AND c.chapter_id = ?2 AND c.doc_id = ?3
                   AND c.role_code = 'main' AND r.revision_id = ?4",
                params![
                    context_id.to_bytes(),
                    created.chapter_id.to_bytes(),
                    created.doc_id.to_bytes(),
                    first.revision_id.as_bytes(),
                ],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
            assert_eq!(language_tag, "en");
            assert_eq!(version, 1);
            assert!(!content_write);
            let counts: (i64, i64, i64, i64, i64) = conn.query_row(
                "SELECT (SELECT count(*) FROM chapters),
                        (SELECT count(*) FROM docs),
                        (SELECT count(*) FROM doc_revisions),
                        (SELECT count(*) FROM core_events
                         WHERE event_kind = 'structure.created' AND object_kind = 'chapter'),
                        (SELECT count(*) FROM core_events WHERE event_kind = 'doc.created')",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )?;
            assert_eq!(counts, (1, 1, 1, 1, 1));
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A12: lỗi của N3 trước commit hủy cả Chương, Doc và sự kiện.
#[test]
fn doc_creation_failure_rolls_back_chapter_and_doc() {
    let mut test = TestVault::new();
    let vault = test.vault();
    let req = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id: story(vault),
        context_id: None,
        volume_id: None,
    };
    vault
        .write(DbFile::Workspace, |tx| {
            // Sự kiện là bước cuối của N3, sau khi đã ghi revision.
            tx.execute_batch(
                "CREATE TRIGGER reject_doc_created BEFORE INSERT ON core_events
                 WHEN NEW.event_kind = 'doc.created'
                 BEGIN SELECT RAISE(ABORT, 'test doc creation failure'); END;",
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        lib_chapter_create(vault, req, 2).unwrap_err().code,
        "db.integrity"
    );

    let reopened = test.reopen();
    let clean = reopened
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT NOT EXISTS (SELECT 1 FROM objects WHERE kind IN ('chapter', 'doc', 'doc_version'))
                     AND NOT EXISTS (SELECT 1 FROM chapters)
                     AND NOT EXISTS (SELECT 1 FROM chapter_placements)
                     AND NOT EXISTS (SELECT 1 FROM chapter_docs)
                     AND NOT EXISTS (SELECT 1 FROM docs)
                     AND NOT EXISTS (SELECT 1 FROM doc_revisions)
                     AND NOT EXISTS (SELECT 1 FROM content_blobs)
                     AND NOT EXISTS (SELECT 1 FROM core_events WHERE object_kind IN ('chapter', 'doc'))",
                [],
                |row| row.get::<_, bool>(0),
            )?)
        })
        .unwrap();
    assert!(clean);
    reopened
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch("DROP TRIGGER reject_doc_created")?;
            Ok(())
        })
        .unwrap();
    lib_chapter_create(reopened, req, 3).unwrap();
}

// Nghiệm thu P-A12: Truyện giữ bộ mặc định đã nhận khi Thư viện đổi và khi gửi lại.
#[test]
fn story_creation_keeps_received_defaults_across_replay() {
    let mut test = TestVault::new();
    let vault = test.vault();
    let previous = story(vault);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE stories SET title = 'Truyện trước' WHERE story_id = ?1",
                [previous.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let library = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT scope_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get(0).map(LibraryId::from_bytes),
            )?)
        })
        .unwrap();

    let set_library_level = |level: ModuleLevel, now| {
        cfg_module_set(
            vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Library(library),
                change: ModuleChange::Module {
                    module_code: "m01_idea".to_owned(),
                    level: level.into(),
                },
            },
            now,
        )
        .unwrap();
    };
    set_library_level(ModuleLevel::Basic, 2);
    let req = LibStoryCreateReq { op_id: OpId::new() };
    let created = lib_story_create(vault, req, 3).unwrap();

    let snapshot = |vault: &Vault| {
        vault
            .read(DbFile::Workspace, |conn| {
                let mut stmt = conn.prepare(
                    "SELECT setting_key, value, defaults_version, received_utc_ms
                     FROM story_received_defaults WHERE story_id = ?1 ORDER BY setting_key",
                )?;
                Ok(stmt
                    .query_map([created.story_id.to_bytes()], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?)
            })
            .unwrap()
    };
    let received = snapshot(vault);
    assert!(received.contains(&("m01_idea".to_owned(), "\"basic\"".to_owned(), 1, 3)));
    assert!(
        received
            .iter()
            .all(|(_, _, version, time)| (*version, *time) == (1, 3))
    );

    set_library_level(ModuleLevel::Off, 4);
    let reopened = test.reopen();
    assert_eq!(lib_story_create(reopened, req, 5).unwrap(), created);
    assert_eq!(snapshot(reopened), received);
    reopened
        .read(DbFile::Workspace, |conn| {
            let current_version: i64 = conn.query_row(
                "SELECT json_extract(value, '$') FROM scope_settings
                 WHERE target_id = ?1 AND setting_key = 'cfg.defaults_version'",
                [library.to_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(current_version, 2);
            let created_events: i64 = conn.query_row(
                "SELECT count(*) FROM core_events
                 WHERE event_kind = 'structure.created' AND object_id = ?1",
                [created.story_id.to_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(created_events, 1);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A12: lỗi khi N6 ghi mặc định hủy cả giao dịch tạo Truyện.
#[test]
fn snapshot_failure_rolls_back_story_creation() {
    let test = TestVault::new();
    let vault = test.vault();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER reject_story_defaults BEFORE INSERT ON story_received_defaults
                 BEGIN SELECT RAISE(ABORT, 'test defaults failure'); END;",
            )?;
            Ok(())
        })
        .unwrap();
    let req = LibStoryCreateReq { op_id: OpId::new() };
    assert_eq!(
        lib_story_create(vault, req, 1).unwrap_err().code,
        "db.integrity"
    );
    let clean: bool = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT NOT EXISTS (SELECT 1 FROM objects)
                     AND NOT EXISTS (SELECT 1 FROM scopes)
                     AND NOT EXISTS (SELECT 1 FROM contexts)
                     AND NOT EXISTS (SELECT 1 FROM stories)
                     AND NOT EXISTS (SELECT 1 FROM chapter_kinds)
                     AND NOT EXISTS (SELECT 1 FROM story_received_defaults)
                     AND NOT EXISTS (SELECT 1 FROM core_events)",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert!(clean);
}
use std::path::Path;
