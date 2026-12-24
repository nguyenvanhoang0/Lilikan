use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use super::super::chapters;
use super::{TestVault, archive_item, assert_reused, chapter, story, volume};
use crate::{
    common::id::{DocId, OpId, StoryId, VolumeId},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibChapterCreateReq, LibChapterCreateRes, LibStoryGetReq, lib_chapter_create,
            lib_story_get,
        },
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
    },
};

fn chapter_req(story_id: StoryId, volume_id: Option<VolumeId>) -> LibChapterCreateReq {
    LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        context_id: None,
    }
}

fn chapter_events(vault: &Vault, story_id: StoryId) -> (i64, i64) {
    vault.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT COUNT(*) FILTER (WHERE event_kind = 'doc.created'),
                    COUNT(*) FILTER (WHERE event_kind = 'structure.created' AND object_kind = 'chapter')
             FROM core_events WHERE scope_id = ?1",
            [story_id.to_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?)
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
    let events = chapter_events(vault, story_id);
    let second = lib_chapter_create(vault, chapter_req(story_id, None), 20).unwrap();

    assert_eq!(chapters(vault, story_id, None), before);
    assert_eq!(chapter_events(vault, story_id), events);
    assert_eq!(
        (second.chapter_id, second.doc_id),
        (first.chapter_id, first.doc_id)
    );
    assert_reused(&second, true);
}

fn write_chapter(vault: &Vault, story_id: StoryId, doc_id: DocId) {
    save_chapter_content(
        vault,
        story_id,
        doc_id,
        json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":"a"}]}]}),
    );
}

pub(in crate::foundation::n2_library::tests) fn save_chapter_content(
    vault: &Vault,
    story_id: StoryId,
    doc_id: DocId,
    content: Value,
) {
    let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let editor = Editor::new(vault.clone());
    let target = DocTarget { context_id, doc_id };
    let pane_id = "main-pane".to_owned();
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
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id,
            edit_token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Auto,
            content,
        })
        .unwrap();
    assert_ne!(saved.revision_id, opened.revision_id);
}

// Nghiệm thu P-A29: duyệt vòng 1 B1, ngắt mềm không chiếm số mới cho Doc chính.
#[test]
fn saved_soft_break_reopens_the_last_chapter() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let created = lib_chapter_create(vault, chapter_req(story_id, None), 10).unwrap();
    save_chapter_content(
        vault,
        story_id,
        created.doc_id,
        json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"hardBreak"}]}]}),
    );
    let reopened = lib_chapter_create(vault, chapter_req(story_id, None), 20).unwrap();
    assert_eq!(chapter_events(vault, story_id), (1, 1));
    assert_eq!(
        (reopened.chapter_id, reopened.doc_id),
        (created.chapter_id, created.doc_id)
    );
    assert!(reopened.reused);

    write_chapter(vault, story_id, created.doc_id);
    let next = lib_chapter_create(vault, chapter_req(story_id, None), 30).unwrap();
    assert_ne!(next.chapter_id, created.chapter_id);
    assert!(!next.reused);
}

// Nghiệm thu P-A29: ca 8 hồi quy, xanh trên mã cũ với Doc đã viết, tên, loại và nhãn Chương.
#[test]
fn rejects_chapters_with_content_or_changed_metadata() {
    for change in ["doc", "title", "kind", "label", "chapter_note"] {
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
                    "chapter_note" => {
                        tx.execute("INSERT INTO chapter_notes (note_id, context_id, chapter_id, body, created_utc_ms, updated_utc_ms)
                                    VALUES (?1, ?2, ?3, 'Góp ý', 11, 11)", params![Uuid::new_v4().as_bytes(), context_id.to_bytes(), id])?;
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

fn assert_creation_replay(vault: &Vault, req: LibChapterCreateReq, first: LibChapterCreateRes) {
    assert_eq!(first.chapter_id.0, req.op_id.0);
    let second = lib_chapter_create(vault, req, 20).unwrap();
    assert_eq!(second, first);
    assert_eq!(chapters(vault, req.story_id, None).len(), 1);
    assert_eq!(chapter_events(vault, req.story_id), (1, 1));
    assert_reused(&second, false);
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

// Nghiệm thu P-A29: ca 24, Chương lưu trữ hoặc rời mạch ngay trong Quyển được yêu cầu.
#[test]
fn creates_chapter_in_the_same_volume_when_previous_chapter_is_out_of_route() {
    for archived in [true, false] {
        let test = TestVault::new();
        let vault = test.vault();
        let story_id = story(vault);
        let volume_id = volume(vault, story_id);
        let previous = chapter(vault, story_id, Some(volume_id));
        vault
            .write(DbFile::Workspace, |tx| {
                if archived {
                    archive_item(tx, previous.0)?;
                } else {
                    tx.execute(
                        "UPDATE chapters SET detached = 1 WHERE chapter_id = ?1",
                        [previous.to_bytes()],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        let next = lib_chapter_create(vault, chapter_req(story_id, Some(volume_id)), 30).unwrap();
        assert_ne!(next.chapter_id, previous, "archived={archived}");
        assert!(!next.reused);
        let all = chapters(vault, story_id, None);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].chapter_id, next.chapter_id);
        assert_eq!(all[0].chapter_no, Some(1));
    }
}

// Nghiệm thu P-A29: ca 24 kết hợp ca 7, Chương trong Quyển đã ra khỏi mạch không che Chương cuối hiện hành.
#[test]
fn reuses_last_visible_chapter_when_a_later_volume_is_out_of_route() {
    for archived in [true, false] {
        let test = TestVault::new();
        let vault = test.vault();
        let story_id = story(vault);
        let eligible = lib_chapter_create(vault, chapter_req(story_id, None), 10).unwrap();
        let volume_id = volume(vault, story_id);
        let excluded = chapter(vault, story_id, Some(volume_id));
        vault
            .write(DbFile::Workspace, |tx| {
                if archived {
                    archive_item(tx, volume_id.0)?;
                } else {
                    tx.execute(
                        "UPDATE volumes SET detached = 1 WHERE volume_id = ?1",
                        [volume_id.to_bytes()],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        let reopened = lib_chapter_create(vault, chapter_req(story_id, None), 30).unwrap();
        assert_eq!(
            (reopened.chapter_id, reopened.doc_id),
            (eligible.chapter_id, eligible.doc_id)
        );
        assert!(reopened.reused, "archived={archived}");
        let all = chapters(vault, story_id, None);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].chapter_id, eligible.chapter_id);
        assert_eq!(all[0].chapter_no, Some(1));
        assert!(vault.read_object(excluded.0).unwrap().is_some());
    }
}
