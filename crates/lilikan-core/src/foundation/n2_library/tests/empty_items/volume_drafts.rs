use std::{sync::mpsc, thread, time::Duration};

use rusqlite::{OptionalExtension, params};
use serde_json::json;

use super::{
    TestVault, archive_item, chapter, rebuild::restore_from_files, story, volume, volume_req,
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault, notify_on_next_enqueue},
        n2_library::{
            LibStoryGetReq, LibVolumeDeleteReq, lib_story_get, lib_volume_create,
            lib_volume_delete, storage::sort_key_between,
        },
        n3_editor::{DocTarget, EdDocCreateRes, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
    },
};

type Placement = (StoryId, VolumeId, String);

fn context(vault: &Vault, story_id: StoryId) -> ContextId {
    lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id
}

fn library_context(vault: &Vault) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap()
}

fn request(
    vault: &Vault,
    context_id: ContextId,
    volume_id: Option<VolumeId>,
    op_id: OpId,
    title: &str,
) -> Result<EdDocCreateRes, AppError> {
    let mut req = json!({
        "op_id": op_id, "context_id": context_id, "title": title, "doc_kind": "prose",
        "language_tag": "vi"
    });
    if let Some(volume_id) = volume_id {
        req["volume_id"] = json!(volume_id);
    }
    Editor::new(vault.clone()).ed_doc_create(serde_json::from_value(req).unwrap())
}

fn add(vault: &Vault, context_id: ContextId, volume_id: Option<VolumeId>) -> EdDocCreateRes {
    request(vault, context_id, volume_id, OpId::new(), "").unwrap()
}

fn fixture() -> (TestVault, StoryId, ContextId, VolumeId) {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = context(vault, story_id);
    let volume_id = volume(vault, story_id);
    (test, story_id, context_id, volume_id)
}

fn second_volume(vault: &Vault, story_id: StoryId, first: VolumeId) -> VolumeId {
    vault
        .write(DbFile::Workspace, move |tx| {
            tx.execute(
                "UPDATE volumes SET title = 'First' WHERE volume_id = ?1",
                [first.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let second = volume(vault, story_id);
    assert_ne!(first, second);
    second
}

fn placement(vault: &Vault, context: ContextId, doc: DocId) -> Option<Placement> {
    vault
        .read(DbFile::Workspace, move |db| {
            Ok(db
                .query_row(
                    "SELECT scope_id, volume_id, sort_key FROM doc_placements
             WHERE context_id = ?1 AND doc_id = ?2",
                    params![context.to_bytes(), doc.to_bytes()],
                    |row| {
                        Ok((
                            StoryId::from_bytes(row.get(0)?),
                            VolumeId::from_bytes(row.get(1)?),
                            row.get(2)?,
                        ))
                    },
                )
                .optional()?)
        })
        .unwrap()
}

fn legacy_draft(
    vault: &Vault,
    context_id: ContextId,
    volume: VolumeId,
    key: &str,
    time: i64,
) -> DocId {
    let doc = request(vault, context_id, None, OpId::new(), "Legacy")
        .unwrap()
        .doc_id;
    let key = key.to_owned();
    vault
        .write(DbFile::Workspace, move |tx| {
            tx.execute(
                "INSERT INTO doc_placements (context_id, doc_id, scope_id, volume_id, sort_key)
             SELECT context_id, ?2, scope_id, ?3, ?4 FROM contexts WHERE context_id = ?1",
                params![
                    context_id.to_bytes(),
                    doc.to_bytes(),
                    volume.to_bytes(),
                    key
                ],
            )?;
            tx.execute(
                "UPDATE docs SET title = '', created_utc_ms = ?2 WHERE doc_id = ?1",
                params![doc.to_bytes(), time],
            )?;
            Ok(())
        })
        .unwrap();
    doc
}

fn write(vault: &Vault, context_id: ContextId, doc_id: DocId) {
    let editor = Editor::new(vault.clone());
    let target = DocTarget { context_id, doc_id };
    let pane_id = "draft".to_owned();
    let edit_token = editor.acquire_edit_rights(target, &pane_id).unwrap();
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: pane_id.clone(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id,
            edit_token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Auto,
            content: json!({
                "type": "doc", "content": [{
                    "type": "paragraph", "attrs": {"id": "p1"},
                    "content": [{"type": "text", "text": "Chữ"}]
                }]
            }),
        })
        .unwrap();
}

fn counts(vault: &Vault) -> [i64; 8] {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT (SELECT count(*) FROM docs), (SELECT count(*) FROM doc_versions),
                    (SELECT count(*) FROM doc_revisions), (SELECT count(*) FROM doc_heads),
                    (SELECT count(*) FROM doc_placements), (SELECT count(*) FROM objects),
                    (SELECT count(*) FROM core_events), (SELECT count(*) FROM archive_ops)",
                [],
                |row| {
                    Ok([
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ])
                },
            )?)
        })
        .unwrap()
}

fn updated(vault: &Vault, doc: DocId) -> i64 {
    vault
        .read(DbFile::Workspace, move |db| {
            Ok(db.query_row(
                "SELECT updated_utc_ms FROM docs WHERE doc_id = ?1",
                [doc.to_bytes()],
                |r| r.get(0),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A30: ca 1, khóa đầu và bản trắng trong cùng lượt tạo.
#[test]
fn adds_first_draft_with_blank_v1_and_one_event() {
    let (test, story_id, context_id, volume) = fixture();
    let vault = test.vault();
    let before = counts(vault);
    let result = add(vault, context_id, Some(volume));
    assert!(!result.reused);
    let first_key = sort_key_between(None, None).unwrap();
    assert_eq!(
        placement(vault, context_id, result.doc_id),
        Some((story_id, volume, first_key))
    );
    let after = counts(vault);
    assert_eq!(
        after[..5],
        before[..5]
            .iter()
            .map(|count| count + 1)
            .collect::<Vec<_>>()
    );
    assert_eq!(after[6], before[6] + 1);
    vault
        .read(DbFile::Workspace, move |db| {
            let created: i64 = db.query_row(
                "SELECT count(*) FROM doc_versions v
             JOIN doc_revisions r USING (doc_id, version_id)
             JOIN core_events e ON e.object_id = v.doc_id AND e.context_id = r.context_id
             WHERE v.doc_id = ?1 AND r.context_id = ?2 AND v.version_no = 1
               AND r.is_content_write = 0 AND e.event_kind = 'doc.created'",
                params![result.doc_id.to_bytes(), context_id.to_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(created, 1);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A30: ca 2, mở lại lúc trống không ghi.
#[test]
fn reuses_only_the_existing_row_in_the_volume() {
    let (test, _, context_id, volume) = fixture();
    let vault = test.vault();
    let doc = legacy_draft(vault, context_id, volume, "a", 10);
    let before = (
        counts(vault),
        updated(vault, doc),
        placement(vault, context_id, doc),
    );
    assert_eq!(
        add(vault, context_id, Some(volume)),
        EdDocCreateRes {
            doc_id: doc,
            reused: true
        }
    );
    assert_eq!(
        (
            counts(vault),
            updated(vault, doc),
            placement(vault, context_id, doc)
        ),
        before
    );
}

// Nghiệm thu P-A30: ca 3, cách ly hai Quyển cùng Truyện.
#[test]
fn another_volume_does_not_supply_a_reusable_draft() {
    let (test, story_id, context_id, first) = fixture();
    let vault = test.vault();
    let second = second_volume(vault, story_id, first);
    let doc = legacy_draft(vault, context_id, first, "a", 10);
    let created = add(vault, context_id, Some(second));
    assert!(!created.reused);
    assert_ne!(created.doc_id, doc);
    assert_eq!(
        placement(vault, context_id, doc),
        Some((story_id, first, "a".to_owned()))
    );
    assert_eq!(
        placement(vault, context_id, created.doc_id).map(|p| p.1),
        Some(second)
    );
}

// Nghiệm thu P-A30: ca 4, Thêm ở Quyển không lấy Bản thảo trực tiếp ở Truyện.
#[test]
fn story_draft_is_not_a_volume_draft() {
    let (test, _, context_id, volume) = fixture();
    let vault = test.vault();
    let story_draft = add(vault, context_id, None);
    let created = add(vault, context_id, Some(volume));
    assert_ne!(created.doc_id, story_draft.doc_id);
    assert!(!created.reused);
    assert_eq!(placement(vault, context_id, story_draft.doc_id), None);
    assert_eq!(
        placement(vault, context_id, created.doc_id).map(|p| p.1),
        Some(volume)
    );
}

// Nghiệm thu P-A30: ca 4 chiều ngược, hồi quy xanh trên mã cũ.
#[test]
fn volume_draft_is_not_a_story_draft() {
    let (test, story_id, context_id, volume) = fixture();
    let vault = test.vault();
    let doc = legacy_draft(vault, context_id, volume, "a", 10);
    let created = add(vault, context_id, None);
    assert_ne!(created.doc_id, doc);
    assert!(!created.reused);
    assert_eq!(placement(vault, context_id, created.doc_id), None);
    assert_eq!(
        placement(vault, context_id, doc),
        Some((story_id, volume, "a".to_owned()))
    );
}

// Nghiệm thu P-A30: ca 5, hòa mốc thì chọn khóa lớn hơn, giữ nguyên cả ba.
#[test]
fn reuses_newest_legacy_draft_then_breaks_ties_by_order() {
    let (test, _, context_id, volume) = fixture();
    let vault = test.vault();
    let docs = [("c", 10), ("b", 20), ("a", 20)]
        .map(|(key, time)| legacy_draft(vault, context_id, volume, key, time));
    let before = counts(vault);
    assert_eq!(
        add(vault, context_id, Some(volume)),
        EdDocCreateRes {
            doc_id: docs[1],
            reused: true
        }
    );
    for (doc, key) in docs.into_iter().zip(["c", "b", "a"]) {
        assert_eq!(placement(vault, context_id, doc).unwrap().2, key);
    }
    assert_eq!(counts(vault), before);
}

// Nghiệm thu P-A30: ca 6, khóa nối ngay sau b; khóa Chương không tham gia.
#[test]
fn appends_with_exact_n2_successor_without_counting_chapters() {
    let (test, story_id, context_id, volume) = fixture();
    let vault = test.vault();
    for key in ["a", "b"] {
        let doc = legacy_draft(vault, context_id, volume, key, 10);
        write(vault, context_id, doc);
    }
    let chapter_id = chapter(vault, story_id, Some(volume));
    vault
        .write(DbFile::Workspace, move |tx| {
            tx.execute(
                "UPDATE chapter_placements SET sort_key = 'z' WHERE chapter_id = ?1",
                [chapter_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let key = sort_key_between(Some("b"), None).unwrap();
    assert_ne!(key, sort_key_between(Some("z"), None).unwrap());
    let created = add(vault, context_id, Some(volume));
    assert!(!created.reused);
    assert_eq!(
        placement(vault, context_id, created.doc_id),
        Some((story_id, volume, key))
    );
}

// Nghiệm thu P-A30: ca 7, bốn đích sai đều giữ nguyên trạng thái.
#[test]
fn validates_all_invalid_volume_targets_before_writing() {
    let (test, _, context_id, volume_id) = fixture();
    let vault = test.vault();
    let foreign = story(vault);
    let foreign_volume = volume(vault, foreign);
    vault
        .write(DbFile::Workspace, move |tx| archive_item(tx, volume_id.0))
        .unwrap();
    let before = counts(vault);
    let total_changes = |vault: &Vault| {
        vault
            .write(DbFile::Workspace, |tx| Ok(tx.total_changes()))
            .unwrap()
    };
    let before_changes = total_changes(vault);
    let cases = [
        (context_id, foreign_volume, "input.invalid"),
        (library_context(vault), foreign_volume, "input.invalid"),
        (context_id, VolumeId::new(), "notfound.object"),
        (context_id, volume_id, "notfound.archived"),
    ];
    let outcomes =
        cases.map(|(context, volume, _)| request(vault, context, Some(volume), OpId::new(), ""));
    for ((_, _, code), outcome) in cases.into_iter().zip(outcomes) {
        let error = outcome.unwrap_err();
        assert_eq!(error.code, code);
        if code == "input.invalid" {
            let fields = error.fields.unwrap();
            assert_eq!(fields.len(), 1);
            assert_eq!(fields[0].field, "volume_id");
        }
    }
    assert_eq!(counts(vault), before);
    assert_eq!(total_changes(vault), before_changes);
}

// Nghiệm thu P-A30: ca 8, buộc chạm lần chèn sau khi Doc và v1 đã có.
#[test]
fn rolls_back_doc_blank_version_and_event_when_placement_insert_fails() {
    let (test, _, context_id, volume) = fixture();
    let vault = test.vault();
    let before = counts(vault);
    vault.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "CREATE TEMP TRIGGER reject_placement BEFORE INSERT ON doc_placements
             WHEN EXISTS (SELECT 1 FROM doc_versions WHERE doc_id = NEW.doc_id AND version_no = 1)
              AND EXISTS (SELECT 1 FROM core_events WHERE object_id = NEW.doc_id AND event_kind = 'doc.created')
             BEGIN SELECT RAISE(ABORT, 'test draft placement'); END;",
        )?;
        Ok(())
    }).unwrap();
    let error = request(vault, context_id, Some(volume), OpId::new(), "").unwrap_err();
    assert_eq!(error.detail.as_deref(), Some("test draft placement"));
    assert_eq!(counts(vault), before);
}

// Nghiệm thu P-A30: ca 9, gửi lại tạo mới qua ghi chữ và đóng mở kho.
#[test]
fn replays_creation_in_the_original_container_only() {
    let (mut test, story_id, context_id, first) = fixture();
    let vault = test.vault();
    let second = second_volume(vault, story_id, first);
    let foreign_volume = volume(vault, story(vault));
    let op = OpId::new();
    let create = |vault: &Vault, volume| request(vault, context_id, volume, op, "").unwrap();
    let result = create(vault, Some(first));
    let before = counts(vault);
    assert!(!result.reused);
    assert_eq!(create(vault, Some(first)), result);
    assert_eq!(counts(vault), before);
    write(vault, context_id, result.doc_id);
    assert_eq!(create(vault, Some(first)), result);
    let vault = test.reopen();
    let before = counts(vault);
    assert_eq!(create(vault, Some(first)), result);
    let mismatches = [Some(second), Some(foreign_volume), None]
        .map(|volume| request(vault, context_id, volume, op, ""));
    for mismatch in mismatches {
        assert_eq!(mismatch.unwrap_err().code, "conflict.state");
    }
    assert_eq!(
        placement(vault, context_id, result.doc_id).map(|p| p.1),
        Some(first)
    );
    assert_eq!(counts(vault), before);
}

// Nghiệm thu P-A30: ca 10, mã mở lại được xét lại sau khi lưu chữ.
#[test]
fn rechecks_the_container_on_retry_of_a_reopen() {
    let (test, _, context_id, volume) = fixture();
    let vault = test.vault();
    let doc = legacy_draft(vault, context_id, volume, "a", 10);
    let op = OpId::new();
    let attempt = || request(vault, context_id, Some(volume), op, "").unwrap();
    let before = counts(vault);
    let reopened = attempt();
    let retried = attempt();
    let before_write = counts(vault);
    write(vault, context_id, doc);
    let created = attempt();
    assert_eq!(
        reopened,
        EdDocCreateRes {
            doc_id: doc,
            reused: true
        }
    );
    assert_eq!(retried, reopened);
    assert_eq!(before_write, before);
    assert_eq!(
        created,
        EdDocCreateRes {
            doc_id: DocId(op.0),
            reused: false
        }
    );
    assert_eq!(
        placement(vault, context_id, created.doc_id).map(|p| p.1),
        Some(volume)
    );
}

// Nghiệm thu P-A30: ca 11, Quyển chỉ có một Bản thảo trắng vẫn có nội dung.
#[test]
fn does_not_reopen_a_volume_containing_a_draft() {
    let (test, story_id, context_id, volume) = fixture();
    let vault = test.vault();
    let doc = legacy_draft(vault, context_id, volume, "a", 10);
    let created = lib_volume_create(vault, volume_req(story_id), 20).unwrap();
    assert!(!created.reused);
    assert_ne!(created.volume_id, volume);
    assert_eq!(
        placement(vault, context_id, doc),
        Some((story_id, volume, "a".into()))
    );
}

// Nghiệm thu P-A30 (cập nhật theo P-A66): xóa Quyển có bản thảo đưa bản thảo về cấp Truyện, giữ sort_key.
#[test]
fn preserves_existing_delete_protection_for_a_volume_with_drafts() {
    let (test, story_id, context_id, volume) = fixture();
    let vault = test.vault();
    let doc = legacy_draft(vault, context_id, volume, "a", 10);
    let result = lib_volume_delete(
        vault,
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id,
            volume_id: volume,
            context_id: None,
            mode: None,
            hide_turns: None,
        },
        20,
    )
    .unwrap();
    assert!(!result.archived);
    assert_eq!(
        vault.read_object(volume.0).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    let moved: (StoryId, Option<VolumeId>, String) = vault
        .read(DbFile::Workspace, move |db| {
            Ok(db.query_row(
                "SELECT scope_id, volume_id, sort_key FROM doc_placements
                 WHERE context_id = ?1 AND doc_id = ?2",
                params![context_id.to_bytes(), doc.to_bytes()],
                |row| {
                    Ok((
                        StoryId::from_bytes(row.get(0)?),
                        row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
                        row.get(2)?,
                    ))
                },
            )?)
        })
        .unwrap();
    assert_eq!(moved, (story_id, None, "a".into()));
}

// Nghiệm thu P-A30: ca 12, hai cửa sổ cùng được xếp vào hàng trước khi nhả lượt ghi giữ.
#[test]
fn queued_adds_share_one_draft_and_one_placement() {
    const WAIT: Duration = Duration::from_secs(5);
    let (test, _, context_id, volume) = fixture();
    let vault = test.vault();
    let before = counts(vault);
    let (ready, held) = mpsc::channel();
    let (release, unblocked) = mpsc::channel();
    let (enqueued, queued) = mpsc::channel();
    let (finished, results) = mpsc::channel();

    let [first, second] = thread::scope(|scope| {
        let hold = scope.spawn(move || {
            vault
                .write(DbFile::Workspace, move |_| {
                    ready.send(()).unwrap();
                    unblocked.recv_timeout(WAIT).unwrap();
                    Ok(())
                })
                .unwrap();
        });
        held.recv_timeout(WAIT).unwrap();
        for _ in 0..2 {
            let (enqueued, finished) = (enqueued.clone(), finished.clone());
            scope.spawn(move || {
                notify_on_next_enqueue(enqueued);
                finished.send(add(vault, context_id, Some(volume))).unwrap();
            });
        }
        queued.recv_timeout(WAIT).unwrap();
        queued.recv_timeout(WAIT).unwrap();
        let early = results.try_recv();
        release.send(()).unwrap();
        hold.join().unwrap();
        assert!(matches!(early, Err(mpsc::TryRecvError::Empty)));
        std::array::from_fn(|_| results.recv_timeout(WAIT).unwrap())
    });
    assert_eq!(first.doc_id, second.doc_id);
    assert_ne!(first.reused, second.reused);
    let after = counts(vault);
    assert_eq!(
        (
            after[0] - before[0],
            after[4] - before[4],
            after[6] - before[6]
        ),
        (1, 1, 1)
    );
    assert_eq!(
        placement(vault, context_id, first.doc_id).map(|p| p.1),
        Some(volume)
    );
}

fn check_rebuild(prepare: impl FnOnce(&Vault, ContextId, VolumeId) -> (DocId, String)) {
    let test = TestVault::new();
    let (restored, (story_id, ctx, volume, doc, key)) = restore_from_files(&test, |source| {
        let story_id = story(source);
        let ctx = context(source, story_id);
        let volume = volume(source, story_id);
        let (doc, key) = prepare(source, ctx, volume);
        (story_id, ctx, volume, doc, key)
    });
    assert_eq!(
        placement(&restored, ctx, doc),
        Some((story_id, volume, key))
    );
    let before = counts(&restored);
    assert_eq!(
        add(&restored, ctx, Some(volume)),
        EdDocCreateRes {
            doc_id: doc,
            reused: true
        }
    );
    assert_eq!(counts(&restored), before);
}

// Nghiệm thu P-A30: ca 13, Thêm → xuất bộ tệp → dựng lại → Thêm.
#[test]
fn restores_a_draft_added_to_a_volume() {
    check_rebuild(|vault, ctx, volume| {
        let created = add(vault, ctx, Some(volume));
        assert!(!created.reused);
        (created.doc_id, sort_key_between(None, None).unwrap())
    });
}

// Nghiệm thu P-A30: ca 13, gieo trước khi xuất để chạm đường mở lại trên mã cũ.
#[test]
fn reuses_a_restored_legacy_placement() {
    check_rebuild(|vault, ctx, volume| (legacy_draft(vault, ctx, volume, "b", 10), "b".into()));
}

// Nghiệm thu P-A30: ca 14, hồi quy xanh trên mã cũ với cả hai chỗ chứa không có Quyển.
#[test]
fn absent_volume_keeps_story_and_library_behavior() {
    let (test, _, context_id, _) = fixture();
    let vault = test.vault();
    let before = counts(vault);
    for ctx in [library_context(vault), context_id] {
        let created = add(vault, ctx, None);
        assert!(!created.reused);
        assert_eq!(
            add(vault, ctx, None),
            EdDocCreateRes {
                doc_id: created.doc_id,
                reused: true
            }
        );
        assert_eq!(placement(vault, ctx, created.doc_id), None);
    }
    let after = counts(vault);
    assert_eq!(
        (
            after[0] - before[0],
            after[4] - before[4],
            after[6] - before[6]
        ),
        (2, 0, 2)
    );
}
