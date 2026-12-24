use rusqlite::{Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{TestVault, volume};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, LibVolumeCreateReq,
            lib_chapter_create, lib_story_create, lib_story_get, lib_volume_create,
        },
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, Editor},
    },
};

pub(super) mod chapters;
pub(super) mod rebuild;
mod volume_drafts;
mod volumes;

fn story(vault: &Vault) -> StoryId {
    lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
}

fn chapter(vault: &Vault, story_id: StoryId, volume_id: Option<VolumeId>) -> ChapterId {
    lib_chapter_create(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id,
        },
        3,
    )
    .unwrap()
    .chapter_id
}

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

pub(super) fn archive_item(tx: &Transaction<'_>, object_id: Uuid) -> Result<(), AppError> {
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

pub(super) fn cover(tx: &Transaction<'_>, scope_id: Uuid) -> Result<Uuid, AppError> {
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
            volume_id: None,
            title: String::new(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".to_owned(),
        })
        .unwrap()
        .doc_id;

    let empty_story_id = story(test.vault());
    assert_ne!(empty_story_id, story_id);
    let empty_req = LibStoryGetReq {
        story_id: empty_story_id,
    };
    let empty_context = lib_story_get(test.vault(), empty_req).unwrap().context_id;
    assert_eq!(
        story_object_kinds(test.vault(), empty_story_id),
        ["context", "story"]
    );
    let vault = test.reopen();
    let empty_story = lib_story_get(vault, empty_req).unwrap();
    assert_eq!(empty_story.story.story_id, empty_story_id);
    assert_eq!(empty_story.context_id, empty_context);
    assert!(empty_story.story.title.is_empty());
    assert_eq!(
        story_object_kinds(vault, empty_story_id),
        ["context", "story"]
    );
    let story = lib_story_get(vault, LibStoryGetReq { story_id }).unwrap();
    assert_eq!(story.story.story_id, story_id);
    assert_eq!(story.volumes[0].volume_id, volume_id);
    assert!(
        Editor::new(vault.clone())
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target: DocTarget { context_id, doc_id },
                pane_id: "main-pane".to_owned(),
                is_main_pane: true,
                workspace_key: None,
            })
            .is_ok()
    );
}

fn story_object_kinds(vault: &Vault, story_id: StoryId) -> Vec<String> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut rows =
                db.prepare("SELECT kind FROM objects WHERE owner_scope_id = ?1 ORDER BY kind")?;
            let kinds = rows.query_map([story_id.to_bytes()], |row| row.get(0))?;
            Ok(kinds.collect::<Result<_, _>>()?)
        })
        .unwrap()
}
