// Nghiệm thu P-A82: lưu chữ của Doc còn dùng khi Quyển chứa nó ở Lưu trữ.

use super::*;
use crate::{
    common::id::{ChapterId, StoryId, VolumeId},
    foundation::{
        n2_library::{
            LibChapterCreateReq, LibVolumeCreateReq, LibVolumeDeleteReq, LifecycleReq,
            VaultArchiveReq, VolumeDeleteMode, lib_chapter_create, lib_volume_create,
            lib_volume_delete, restore_volume, vault_archive,
        },
        n3_editor::{EdDocSaveReq, SaveKind},
    },
};

struct Fixture {
    editor: Editor,
    vault: Vault,
    directory: TestDirectory,
    story: StoryId,
    volume: VolumeId,
    chapter: ChapterId,
    target: DocTarget,
}

impl Fixture {
    /// Một Truyện có một Quyển, trong đó một Chương đã có chữ.
    fn new() -> Self {
        let directory = TestDirectory::new();
        let vault = directory.open();
        let editor = Editor::new(directory.open());
        let op_id = OpId::new();
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id }, 1)
            .unwrap()
            .story_id;
        let context_id = lib_story_get(&vault, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        let req = LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        };
        let volume = lib_volume_create(&vault, req, 2).unwrap().volume_id;
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            volume_id: Some(volume),
            context_id: None,
        };
        let created = lib_chapter_create(&vault, req, 3).unwrap();
        let target = DocTarget {
            context_id,
            doc_id: created.doc_id,
        };
        write_text(&editor, target, "Chữ trước khi Lưu trữ");
        Self {
            editor,
            vault,
            directory,
            story,
            volume,
            chapter: created.chapter_id,
            target,
        }
    }

    fn archive_volume(&self) {
        let req = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: self.story,
            volume_id: self.volume,
            context_id: None,
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        };
        assert!(lib_volume_delete(&self.vault, req, 10).unwrap().archived);
        assert_eq!(self.lifecycle(self.volume.0), "archived");
    }

    fn restore_volume(&self) {
        let req = LifecycleReq {
            op_id: OpId::new(),
            story_id: self.story,
            context_id: None,
            id: self.volume,
        };
        restore_volume(&self.vault, req, 20, &[], &[]).unwrap();
        assert_eq!(self.lifecycle(self.volume.0), "active");
    }

    fn archive_chapter(&self) {
        let req = VaultArchiveReq {
            op_id: OpId::new(),
            object_id: self.chapter.0,
            undo_of_op_id: None,
            hide_turns: None,
        };
        vault_archive(&self.vault, &self.editor, req, 9, &[], &[]).unwrap();
        assert_eq!(self.lifecycle(self.chapter.0), "archived");
    }

    fn lifecycle(&self, id: Uuid) -> String {
        self.vault.read_object(id).unwrap().unwrap().lifecycle
    }

    /// Ghi `ver.main_auto` ở đúng một phạm vi.
    fn set_main_auto(&self, id: Uuid, kind: &str, enabled: bool) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
                     VALUES (?1, ?2, 'ver.main_auto', ?3, 4)",
                    params![id.as_bytes(), kind, enabled.to_string()],
                )?;
                Ok(())
            })
            .unwrap();
    }
}

fn try_save(
    editor: &Editor,
    target: DocTarget,
    edit_token: Uuid,
    expected_rev: Uuid,
    text: &str,
) -> Result<Uuid, AppError> {
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.to_owned(),
            edit_token,
            expected_rev,
            save_kind: SaveKind::Auto,
            content: serde_json::json!({
                "type": "doc",
                "content": [{ "type": "paragraph", "attrs": { "id": "p1" },
                              "content": [{ "type": "text", "text": text }] }]
            }),
        })
        .map(|saved| saved.revision_id)
}

fn text_of(editor: &Editor, target: DocTarget) -> serde_json::Value {
    opened(editor, target).content["content"][0]["content"][0]["text"].clone()
}

// Ca 1: ô viết mở từ trước vẫn tự lưu được, khôi phục Quyển rồi mở lại kho thì đủ chữ.
#[test]
fn autosave_reaches_the_chapter_after_its_volume_is_archived() {
    let test = Fixture::new();
    let token = test.editor.acquire_edit_rights(test.target, PANE).unwrap();
    let before = opened(&test.editor, test.target).revision_id;

    test.archive_volume();
    let first = try_save(
        &test.editor,
        test.target,
        token,
        before,
        "Gõ tiếp sau Lưu trữ",
    )
    .unwrap();
    let second = try_save(
        &test.editor,
        test.target,
        token,
        first,
        "Gõ tiếp sau Lưu trữ, lần hai",
    )
    .unwrap();
    assert_eq!(
        history(&test.vault, test.target).working_revision_id,
        second
    );

    test.restore_volume();
    let reopened = Editor::new(test.directory.open());
    assert_eq!(opened(&reopened, test.target).revision_id, second);
    assert_eq!(
        text_of(&reopened, test.target),
        "Gõ tiếp sau Lưu trữ, lần hai"
    );
}

// Ca 2, hồi quy: Doc của bản thảo thành `archived` cùng Quyển nên vẫn bị từ chối.
#[test]
fn draft_in_an_archived_volume_still_refuses_the_save() {
    let test = Fixture::new();
    // Phiên sửa riêng, vì phiên của Fixture đang giữ quyền sửa Chương.
    let editor = Editor::new(test.directory.open());
    let draft = DocTarget {
        doc_id: editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: test.target.context_id,
                volume_id: Some(test.volume),
                title: "Bản thảo".to_owned(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".to_owned(),
            })
            .unwrap()
            .doc_id,
        ..test.target
    };
    let revision = write_text(&editor, draft, "Chữ của bản thảo");
    let token = editor.acquire_edit_rights(draft, PANE).unwrap();

    test.archive_volume();
    let err = try_save(&editor, draft, token, revision, "Không được vào kho").unwrap_err();
    assert_eq!(err.code, "notfound.archived");

    test.restore_volume();
    assert_eq!(opened(&editor, draft).revision_id, revision);
    assert_eq!(text_of(&editor, draft), "Chữ của bản thảo");
}

// Ca 3, hồi quy: chỉ Chương ở Lưu trữ, Quyển còn dùng.
#[test]
fn chapter_archived_alone_keeps_saving() {
    let test = Fixture::new();
    test.archive_chapter();
    let saved = write_text(&test.editor, test.target, "Chương ở Lưu trữ");
    assert_eq!(history(&test.vault, test.target).working_revision_id, saved);
}

// Ca kề bên của 1 và 3: Chương vào Lưu trữ trước, sau đó tới Quyển.
#[test]
fn chapter_and_volume_both_archived_keep_saving() {
    let test = Fixture::new();
    test.archive_chapter();
    test.archive_volume();
    let saved = write_text(&test.editor, test.target, "Cả hai ở Lưu trữ");
    assert_eq!(history(&test.vault, test.target).working_revision_id, saved);
}

// Ca 4: thiết lập riêng của Quyển vẫn thắng thiết lập của Truyện, theo cả hai chiều.
#[test]
fn archived_volume_keeps_its_own_main_auto() {
    for volume_auto in [false, true] {
        let test = Fixture::new();
        test.set_main_auto(test.story.0, "story", !volume_auto);
        test.set_main_auto(test.volume.0, "volume", volume_auto);
        let v1 = history(&test.vault, test.target).main_version_id;
        let v2 = ver_create(&test.vault, create_req(&test.editor, test.target), 5)
            .unwrap()
            .version_id;

        test.archive_volume();
        let saved = write_text(&test.editor, test.target, "Viết ở bản số 2");
        let after = history(&test.vault, test.target);
        assert_eq!(after.working_revision_id, saved);
        assert!(after.main_auto);
        assert_eq!(after.main_version_id, if volume_auto { v2 } else { v1 });
    }
}

// Ca kề bên của 4: Quyển không đặt riêng thì vẫn theo Truyện.
#[test]
fn archived_volume_without_its_own_choice_follows_the_story() {
    let test = Fixture::new();
    test.set_main_auto(test.story.0, "story", false);
    let v1 = history(&test.vault, test.target).main_version_id;
    ver_create(&test.vault, create_req(&test.editor, test.target), 5).unwrap();

    test.archive_volume();
    write_text(&test.editor, test.target, "Viết ở bản số 2");
    assert_eq!(history(&test.vault, test.target).main_version_id, v1);
}

// Ca 5: khôi phục một mốc khác chữ khi Quyển ở Lưu trữ.
#[test]
fn restores_an_older_revision_while_the_volume_is_archived() {
    let test = Fixture::new();
    let source = opened(&test.editor, test.target).revision_id;
    let current = write_text(&test.editor, test.target, "Chữ mới hơn");

    test.archive_volume();
    let req = VerRestoreReq {
        op_id: OpId::new(),
        context_id: test.target.context_id,
        doc_id: test.target.doc_id,
        expected_rev: current,
        source_revision_id: source,
    };
    let restored = ver_restore(&test.editor, req, 11).unwrap();
    assert_eq!(
        opened(&test.editor, test.target).revision_id,
        restored.revision_id
    );
    assert_eq!(text_of(&test.editor, test.target), "Chữ trước khi Lưu trữ");
}

// Ca 5, hồi quy: tạo phiên bản và đặt bản chính không đọc thiết lập nên vẫn chạy.
#[test]
fn creates_a_version_and_sets_main_while_the_volume_is_archived() {
    let test = Fixture::new();
    test.archive_volume();
    let v2 = ver_create(&test.vault, create_req(&test.editor, test.target), 11)
        .unwrap()
        .version_id;
    let req = main_req(&test.editor, test.target, Some(v2));
    let selected = ver_set_main(&test.vault, req, 12).unwrap();
    assert_eq!(selected.main_version_id, v2);
    assert!(!selected.main_auto);
}

// Ca 7, hồi quy: bản chính đã chọn bằng tay được giữ, lần lưu không cần thiết lập của Quyển.
#[test]
fn manual_main_keeps_saving_while_the_volume_is_archived() {
    let test = Fixture::new();
    let v1 = history(&test.vault, test.target).main_version_id;
    let req = main_req(&test.editor, test.target, Some(v1));
    ver_set_main(&test.vault, req, 5).unwrap();
    ver_create(&test.vault, create_req(&test.editor, test.target), 6).unwrap();

    test.archive_volume();
    let saved = write_text(&test.editor, test.target, "Viết ở bản số 2");
    let after = history(&test.vault, test.target);
    assert_eq!(after.working_revision_id, saved);
    assert_eq!(after.main_version_id, v1);
    assert!(!after.main_auto);
}
