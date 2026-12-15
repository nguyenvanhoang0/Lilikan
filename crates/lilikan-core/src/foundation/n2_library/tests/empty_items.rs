use std::{fs, path::PathBuf, sync::mpsc, thread, time::Duration};

use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{TestVault, chapter, chapters, story, volume};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            object_registry::create_object,
            opening::{VaultOpenReq, vault_open},
            package::{CodecRegistry, RestoreCodecRegistry},
            rebuild::{
                RebuildFolderRequest, RestoreIdentity, RestoreRegistration, RestoreRegistry,
                RestoreVaultRequest, VerifiedWorkspace, vault_backup_restore, vault_rebuild_folder,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, LibVolumeCreateReq,
            LibVolumeCreateRes, lib_chapter_create, lib_story_create, lib_story_get,
            lib_volume_create,
        },
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
        },
    },
};

fn volume_req(story_id: StoryId) -> LibVolumeCreateReq {
    LibVolumeCreateReq {
        op_id: OpId::new(),
        story_id,
    }
}

fn volume_state(vault: &Vault, story_id: StoryId, volume_id: VolumeId) -> (i64, i64, i64) {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT (SELECT COUNT(*) FROM volumes WHERE story_id = ?1),
                    (SELECT COUNT(*) FROM core_events WHERE scope_id = ?1
                     AND event_kind = 'structure.created' AND object_kind = 'volume'),
                    (SELECT updated_utc_ms FROM objects WHERE object_id = ?2)",
                params![story_id.to_bytes(), volume_id.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?)
        })
        .unwrap()
}

fn assert_reused(result: &impl serde::Serialize, expected: bool) {
    assert_eq!(
        serde_json::to_value(result).unwrap()["reused"],
        Value::Bool(expected)
    );
}

fn archive_item(tx: &Transaction<'_>, object_id: Uuid) -> Result<(), AppError> {
    archive(
        tx,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: object_id,
            reason: None,
            now: 11,
        },
        &[],
    )
}

fn cover(tx: &Transaction<'_>, scope_id: Uuid) -> Result<Uuid, AppError> {
    let asset_id = Uuid::new_v4();
    create_object(tx, asset_id, "asset", Some(scope_id), 11)?;
    tx.execute(
        "INSERT INTO asset_items (asset_id, owner_scope_id, display_name, created_utc_ms)
         VALUES (?1, ?2, 'Bìa', 11)",
        params![asset_id.as_bytes(), scope_id.as_bytes()],
    )?;
    Ok(asset_id)
}

// Nghiệm thu P-A29: ca 1 hồi quy, xanh trên mã cũ về số Quyển và sự kiện.
#[test]
fn first_volume_creates_one_row_and_event() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let req = volume_req(story_id);
    let first = lib_volume_create(vault, req, 10).unwrap();
    assert_eq!(first.volume_id.0, req.op_id.0);
    assert_eq!(volume_state(vault, story_id, first.volume_id), (1, 1, 10));
}

// Nghiệm thu P-A29: ca 2 mở lại Quyển, không đổi số dòng, sự kiện hay thời gian sửa.
#[test]
fn reuses_volume_without_writing() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let first = lib_volume_create(vault, volume_req(story_id), 10).unwrap();
    let before = volume_state(vault, story_id, first.volume_id);
    let second = lib_volume_create(vault, volume_req(story_id), 20).unwrap();

    assert_eq!(volume_state(vault, story_id, first.volume_id), before);
    assert_eq!(second.volume_id, first.volume_id);
    assert_reused(&first, false);
    assert_reused(&second, true);
}

// Nghiệm thu P-A29: ca 3–4 hồi quy, xanh trên mã cũ khi mỗi vế riêng làm Quyển hết trống.
#[test]
fn rejects_each_nonempty_volume() {
    for change in ["title", "chapter", "cover", "archived", "detached"] {
        let test = TestVault::new();
        let vault = test.vault();
        let story_id = story(vault);
        let first = volume(vault, story_id);
        if change == "chapter" {
            chapter(vault, story_id, Some(first));
        } else {
            vault
                .write(DbFile::Workspace, |tx| {
                    let id = first.to_bytes();
                    match change {
                        "title" => {
                            tx.execute(
                                "UPDATE volumes SET title = 'Phần 1' WHERE volume_id = ?1",
                                [id],
                            )?;
                        }
                        "cover" => {
                            tx.execute(
                                "UPDATE volumes SET cover_asset_id = ?2 WHERE volume_id = ?1",
                                params![id, cover(tx, story_id.0)?.as_bytes()],
                            )?;
                        }
                        "archived" => archive_item(tx, first.0)?,
                        "detached" => {
                            tx.execute(
                                "UPDATE volumes SET detached = 1 WHERE volume_id = ?1",
                                [id],
                            )?;
                        }
                        _ => unreachable!(),
                    }
                    Ok(())
                })
                .unwrap();
        }
        assert_ne!(volume(vault, story_id), first, "{change}");
    }
}

fn story_state(vault: &Vault) -> (i64, i64, i64) {
    vault.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT (SELECT COUNT(*) FROM stories),
                    (SELECT COUNT(*) FROM core_events WHERE event_kind = 'structure.created' AND object_kind = 'story'),
                    (SELECT COUNT(*) FROM story_received_defaults)",
            [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?)
    }).unwrap()
}

// Nghiệm thu P-A29: ca 5 giữ nguyên Truyện và bản chụp mặc định N6.
#[test]
fn reuses_story_without_receiving_defaults_again() {
    let test = TestVault::new();
    let vault = test.vault();
    let first = story(vault);
    let before = story_state(vault);
    assert!(before.2 > 0, "first creation did not receive defaults");
    let second = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 2).unwrap();
    assert_eq!(story_state(vault), before);
    assert_eq!(second.story_id, first);
    assert_reused(&second, true);
}

// Nghiệm thu P-A29: ca 6 hồi quy, xanh trên mã cũ với mỗi thay đổi riêng của Truyện.
#[test]
fn rejects_each_nonempty_story_with_v0_storage() {
    for change in [
        "title",
        "description",
        "cover",
        "archived",
        "scoped_object",
        "settings",
    ] {
        let test = TestVault::new();
        let vault = test.vault();
        let first = story(vault);
        vault.write(DbFile::Workspace, |tx| {
            let id = first.to_bytes();
            match change {
                "title" => { tx.execute("UPDATE stories SET title = 'Truyện viết dở' WHERE story_id = ?1", [id])?; }
                "description" => { tx.execute("UPDATE stories SET description = 'Một câu tóm tắt' WHERE story_id = ?1", [id])?; }
                // Bìa có ở Thư viện, để riêng vế đối tượng thuộc phạm vi Truyện.
                "cover" => {
                    let scope: [u8; 16] = tx.query_row("SELECT scope_id FROM scopes WHERE scope_kind = 'library'", [], |row| row.get(0))?;
                    tx.execute("UPDATE stories SET cover_asset_id = ?2 WHERE story_id = ?1", params![id, cover(tx, Uuid::from_bytes(scope))?.as_bytes()])?;
                }
                "archived" => archive_item(tx, first.0)?,
                "scoped_object" => create_object(tx, Uuid::new_v4(), "wiki_profile", Some(first.0), 11)?,
                "settings" => {
                    tx.execute("INSERT INTO scope_settings (setting_key, target_id, target_kind, value, updated_utc_ms)
                                VALUES ('lang.default', ?1, 'story', json_quote('en'), 11)", [id])?;
                }
                _ => unreachable!(),
            }
            Ok(())
        }).unwrap();
        assert_ne!(story(vault), first, "{change}");
    }
}

fn chapter_req(story_id: StoryId, volume_id: Option<VolumeId>) -> LibChapterCreateReq {
    LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        context_id: None,
    }
}

fn doc_events(vault: &Vault, story_id: StoryId) -> i64 {
    vault.read(DbFile::Workspace, |db| {
        Ok(db.query_row("SELECT COUNT(*) FROM core_events WHERE event_kind = 'doc.created' AND scope_id = ?1",
            [story_id.to_bytes()], |row| row.get(0))?)
    }).unwrap()
}

// Nghiệm thu P-A29: ca 7 giữ Chương, Doc, số Chương và sự kiện.
#[test]
fn reuses_chapter_and_its_main_doc_without_consuming_a_number() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let first = lib_chapter_create(vault, chapter_req(story_id, None), 10).unwrap();
    let before = chapters(vault, story_id, None);
    let events = doc_events(vault, story_id);
    let second = lib_chapter_create(vault, chapter_req(story_id, None), 20).unwrap();

    assert_eq!(chapters(vault, story_id, None), before);
    assert_eq!(doc_events(vault, story_id), events);
    assert_eq!(
        (second.chapter_id, second.doc_id),
        (first.chapter_id, first.doc_id)
    );
    assert_reused(&second, true);
}

fn write_chapter(vault: &Vault, story_id: StoryId, doc_id: crate::common::id::DocId) {
    let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let editor = Editor::new(vault.clone());
    let target = DocTarget { context_id, doc_id };
    let pane_id = "main-pane".to_owned();
    let edit_token = editor.acquire_edit_rights(target, &pane_id).unwrap();
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: pane_id.clone(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap();
    editor.ed_doc_save(EdDocSaveReq { op_id: OpId::new(), target, pane_id, edit_token,
        expected_rev: opened.revision_id, save_kind: SaveKind::Auto,
        content: json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":"a"}]}]}),
    }).unwrap();
}

// Nghiệm thu P-A29: ca 8 hồi quy, xanh trên mã cũ với Doc đã viết, tên, loại và nhãn Chương.
#[test]
fn rejects_chapters_with_content_or_changed_metadata() {
    for change in ["doc", "title", "kind", "label"] {
        let test = TestVault::new();
        let vault = test.vault();
        let story_id = story(vault);
        let first = lib_chapter_create(vault, chapter_req(story_id, None), 10).unwrap();
        if change == "doc" {
            write_chapter(vault, story_id, first.doc_id);
        } else {
            let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
                .unwrap()
                .context_id;
            vault.write(DbFile::Workspace, |tx| {
                let id = first.chapter_id.to_bytes();
                match change {
                    "title" => { tx.execute("UPDATE chapters SET title = 'Chương viết dở' WHERE chapter_id = ?1", [id])?; }
                    "kind" => {
                        tx.execute("INSERT INTO chapter_kinds (story_id, kind_id, name) VALUES (?1, 'extra', 'Ngoại truyện')", [story_id.to_bytes()])?;
                        tx.execute("UPDATE chapters SET kind_id = 'extra' WHERE chapter_id = ?1", [id])?;
                    }
                    "label" => {
                        tx.execute("INSERT INTO work_progress (progress_id, context_id, chapter_id, language_tag, stage_code, confirmed_utc_ms)
                                    VALUES (?1, ?2, ?3, 'vi', 'writing', 11)", params![Uuid::new_v4().as_bytes(), context_id.to_bytes(), id])?;
                    }
                    _ => unreachable!(),
                }
                Ok(())
            }).unwrap();
        }
        let second = lib_chapter_create(vault, chapter_req(story_id, None), 20).unwrap();
        assert_ne!(second.chapter_id, first.chapter_id, "{change}");
        assert_eq!(
            chapters(vault, story_id, None).last().unwrap().chapter_no,
            Some(2)
        );
    }
}

// Nghiệm thu P-A29: ca 9 hồi quy, Chương cuối ở Quyển khác không được nhận lại.
#[test]
fn creates_chapter_when_the_last_chapter_is_in_another_volume() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_a = volume(vault, story_id);
    let in_a = chapter(vault, story_id, Some(volume_a));
    let volume_b = volume(vault, story_id);
    let in_b = chapter(vault, story_id, Some(volume_b));
    assert_ne!(in_b, in_a);
    let after = chapters(vault, story_id, None);
    assert_eq!(after[0].chapter_id, in_a);
    assert_eq!(after[0].volume_id, Some(volume_a));
    assert_eq!(after[1].chapter_id, in_b);
    assert_eq!(after[1].volume_id, Some(volume_b));
}

// Nghiệm thu P-A29: ca 14 giữ một giao dịch ghi, hai lượt Thêm cùng hàng đợi.
#[test]
fn queued_volume_creates_share_one_empty_volume() {
    const WAIT: Duration = Duration::from_secs(5);
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let (ready, held) = mpsc::channel();
    let (unblock, release) = mpsc::channel();
    let (started, starting) = mpsc::channel();
    let (finished, finishing) = mpsc::channel();

    let results: Vec<LibVolumeCreateRes> = thread::scope(|scope| {
        let hold = scope.spawn(move || {
            vault
                .write(DbFile::Workspace, |_| {
                    ready.send(()).unwrap();
                    release.recv_timeout(WAIT).unwrap();
                    Ok(())
                })
                .unwrap();
        });
        held.recv_timeout(WAIT).unwrap();
        for now in [10, 20] {
            let started = started.clone();
            let finished = finished.clone();
            scope.spawn(move || {
                started.send(()).unwrap();
                finished
                    .send(lib_volume_create(vault, volume_req(story_id), now))
                    .unwrap();
            });
        }
        starting.recv_timeout(WAIT).unwrap();
        starting.recv_timeout(WAIT).unwrap();
        let early = finishing.recv_timeout(Duration::from_millis(100));
        unblock.send(()).unwrap();
        hold.join().unwrap();
        assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
        (0..2)
            .map(|_| finishing.recv_timeout(WAIT).unwrap().unwrap())
            .collect()
    });

    let first_id = results[0].volume_id;
    let (rows, events, _) = volume_state(vault, story_id, first_id);
    assert_eq!((rows, events), (1, 1));
    assert_eq!(results[1].volume_id, first_id);
    let reused: Vec<_> = results
        .iter()
        .map(|result| serde_json::to_value(result).unwrap()["reused"].clone())
        .collect();
    assert!(reused.contains(&Value::Bool(false)) && reused.contains(&Value::Bool(true)));
}

// Nghiệm thu P-A29: ca 15, gửi lại lượt tạo mới sau khi viết vào Doc.
#[test]
fn replays_creation_after_writing() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let req = chapter_req(story_id, None);
    let first = lib_chapter_create(vault, req, 10).unwrap();
    write_chapter(vault, story_id, first.doc_id);
    assert_creation_replay(vault, req, first);
}

// Nghiệm thu P-A29: ca 16, gửi lại lượt tạo mới sau khi đóng rồi mở lại kho.
#[test]
fn replays_creation_after_reopening() {
    let mut test = TestVault::new();
    let story_id = story(test.vault());
    let req = chapter_req(story_id, None);
    let first = lib_chapter_create(test.vault(), req, 10).unwrap();
    assert_creation_replay(test.reopen(), req, first);
}

fn assert_creation_replay(
    vault: &Vault,
    req: LibChapterCreateReq,
    first: crate::foundation::n2_library::LibChapterCreateRes,
) {
    assert_eq!(first.chapter_id.0, req.op_id.0);
    let second = lib_chapter_create(vault, req, 20).unwrap();
    assert_eq!(second, first);
    assert_eq!(chapters(vault, req.story_id, None).len(), 1);
    assert_eq!(doc_events(vault, req.story_id), 1);
    assert_reused(&second, false);
}

fn legacy_volume(
    tx: &Transaction<'_>,
    story_id: StoryId,
    sort_key: &str,
    now: UtcMs,
) -> Result<VolumeId, AppError> {
    let id = VolumeId::new();
    create_object(tx, id.0, "volume", Some(story_id.0), now)?;
    tx.execute("INSERT INTO volumes (volume_id, story_id, title, sort_key, created_utc_ms) VALUES (?1, ?2, '', ?3, ?4)",
        params![id.to_bytes(), story_id.to_bytes(), sort_key, now])?;
    Ok(id)
}

// Nghiệm thu P-A29: ca 17 giữ cả ba Quyển cũ, chọn theo lúc tạo rồi khóa thứ tự.
#[test]
fn selects_newest_legacy_volume_without_removing_others() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let (older, earlier_key, expected) = vault
        .write(DbFile::Workspace, |tx| {
            Ok((
                legacy_volume(tx, story_id, "d", 10)?,
                legacy_volume(tx, story_id, "a", 20)?,
                legacy_volume(tx, story_id, "b", 20)?,
            ))
        })
        .unwrap();
    let first = lib_volume_create(vault, volume_req(story_id), 30).unwrap();
    assert_eq!(first.volume_id, expected);
    let volumes = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .volumes;
    assert_eq!(
        volumes
            .iter()
            .map(|item| item.volume_id)
            .collect::<Vec<_>>(),
        [earlier_key, expected, older]
    );
    assert_reused(&first, true);
}

// Nghiệm thu P-A29: ca 18 hồi quy, xanh trên mã cũ. Kho mở lại vẫn có đủ ba mục trống.
#[test]
fn keeps_empty_story_volume_and_draft_across_reopen() {
    let mut test = TestVault::new();
    let story_id = story(test.vault());
    let volume_id = volume(test.vault(), story_id);
    let context_id = lib_story_get(test.vault(), LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let doc_id = Editor::new(test.vault().clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            title: String::new(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".to_owned(),
        })
        .unwrap()
        .doc_id;

    let vault = test.reopen();
    let story = lib_story_get(vault, LibStoryGetReq { story_id }).unwrap();
    assert_eq!(story.story.story_id, story_id);
    assert_eq!(story.volumes[0].volume_id, volume_id);
    assert!(
        Editor::new(vault.clone())
            .ed_doc_open(EdDocOpenReq {
                target: DocTarget { context_id, doc_id },
                pane_id: "main-pane".to_owned(),
                is_main_pane: true,
                workspace_key: None,
            })
            .is_ok()
    );
}

struct TestPublication(PathBuf);

impl RestoreRegistry for TestPublication {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(
            identity.source_vault_id.unwrap(),
        ))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        fs::rename(workspace.directory(), &self.0)?;
        Ok(())
    }
}

// Nghiệm thu P-A29: ca 19 dựng lại qua P-A17, sau đó Thêm nhận đúng Quyển từ bộ tệp.
#[test]
fn reuses_empty_volume_in_a_workspace_restored_from_files() {
    let test = TestVault::new();
    let original = test.1.join("original-files");
    fs::create_dir(&original).unwrap();
    let (source, opened) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: test.1.join("source").to_str().unwrap().to_owned(),
        vault_folder: Some(original.to_str().unwrap().to_owned()),
    })
    .unwrap();
    let story_id = story(&source);
    let expected = volume(&source, story_id);
    let library_id: Uuid = source
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let destination = test.1.join("rebuilt-files");
    fs::create_dir(&destination).unwrap();
    let job_id = Uuid::new_v4();
    vault_rebuild_folder(
        &source,
        &RebuildFolderRequest {
            destination: &destination,
            job_id,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
    )
    .unwrap();
    let package = destination
        .join("backup")
        .join(opened.vault_id.unwrap().to_string())
        .join("library")
        .join(library_id.to_string())
        .join(format!("1-{job_id}"))
        .join("package");
    drop(source);

    let restored_path = test.1.join("restored");
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &package,
            vault_folder: &destination,
            staging_root: &test.1.join("staging"),
        },
        &RestoreCodecRegistry::default(),
        &TestPublication(restored_path.clone()),
    )
    .unwrap();
    let restored = Vault::open(restored_path).unwrap();
    let before = volume_state(&restored, story_id, expected);
    assert_eq!(before.0, 1);
    let result = lib_volume_create(&restored, volume_req(story_id), 30).unwrap();
    assert_eq!(result.volume_id, expected);
    assert_eq!(volume_state(&restored, story_id, expected), before);
    assert_reused(&result, true);
}

// Nghiệm thu P-A29: ca 20 MHT-06, gửi lại lượt mở lại ngay trong cùng lần chạy.
#[test]
fn immediate_retry_of_reopen_still_does_not_write() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let initial = volume(vault, story_id);
    let before = volume_state(vault, story_id, initial);
    let req = volume_req(story_id);
    let reopened = lib_volume_create(vault, req, 10).unwrap();
    let retried = lib_volume_create(vault, req, 20).unwrap();
    assert_eq!(reopened, retried);
    assert_eq!(retried.volume_id, initial);
    assert_eq!(volume_state(vault, story_id, initial), before);
    assert_reused(&retried, true);
}

// Nghiệm thu P-A29: ca 21, gửi lại lượt mở lại sau khi Quyển đã có Chương.
#[test]
fn retry_of_reopen_creates_when_previous_volume_is_no_longer_empty() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let initial = volume(vault, story_id);
    let req = volume_req(story_id);
    let reopened = lib_volume_create(vault, req, 10).unwrap();
    let original_chapter = chapter(vault, story_id, Some(initial));
    let result = lib_volume_create(vault, req, 20).unwrap();
    let retry = lib_volume_create(vault, req, 30).unwrap();

    assert_eq!(reopened.volume_id, initial);
    assert_eq!(result.volume_id.0, req.op_id.0);
    assert_eq!(retry, result);
    assert_eq!(
        chapters(vault, story_id, Some(initial))[0].chapter_id,
        original_chapter
    );
    assert_eq!(volume_state(vault, story_id, initial).0, 2);
    assert_reused(&reopened, true);
    assert_reused(&result, false);
}

// Nghiệm thu P-A29: ca 23 hồi quy, Chương trống đứng giữa mạch phải giữ nguyên.
#[test]
fn creates_the_next_chapter_even_with_an_empty_earlier_chapter() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let empty = chapter(vault, story_id, None);
    let volume_id = volume(vault, story_id);
    let last = lib_chapter_create(vault, chapter_req(story_id, Some(volume_id)), 20).unwrap();
    write_chapter(vault, story_id, last.doc_id);
    let next = chapter(vault, story_id, None);

    let all = chapters(vault, story_id, None);
    assert_eq!(
        all.iter().map(|item| item.chapter_id).collect::<Vec<_>>(),
        [empty, last.chapter_id, next]
    );
    assert_eq!(
        all.iter().map(|item| item.chapter_no).collect::<Vec<_>>(),
        [Some(1), Some(2), Some(3)]
    );
}

// Nghiệm thu P-A29: ca 24 hồi quy, bỏ qua Chương hoặc Quyển lưu trữ hay rời mạch.
#[test]
fn creates_chapter_when_previous_chapter_is_out_of_the_route() {
    for change in [
        "archived_chapter",
        "detached_chapter",
        "archived_volume",
        "detached_volume",
    ] {
        let test = TestVault::new();
        let vault = test.vault();
        let story_id = story(vault);
        let volume_id = volume(vault, story_id);
        let previous = chapter(vault, story_id, Some(volume_id));
        vault
            .write(DbFile::Workspace, |tx| {
                match change {
                    "archived_chapter" => archive_item(tx, previous.0)?,
                    "detached_chapter" => {
                        tx.execute(
                            "UPDATE chapters SET detached = 1 WHERE chapter_id = ?1",
                            [previous.to_bytes()],
                        )?;
                    }
                    "archived_volume" => archive_item(tx, volume_id.0)?,
                    "detached_volume" => {
                        tx.execute(
                            "UPDATE volumes SET detached = 1 WHERE volume_id = ?1",
                            [volume_id.to_bytes()],
                        )?;
                    }
                    _ => unreachable!(),
                }
                Ok(())
            })
            .unwrap();
        let next = chapter(vault, story_id, None);
        assert_ne!(next, previous, "{change}");
        let all = chapters(vault, story_id, None);
        assert_eq!(all.len(), 1, "{change}");
        assert_eq!(all[0].chapter_id, next);
        assert_eq!(all[0].chapter_no, Some(1));
    }
}
