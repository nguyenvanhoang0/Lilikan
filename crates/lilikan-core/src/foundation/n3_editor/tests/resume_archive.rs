//! Nghiệm thu P-F20 Phần 2: điểm Viết tiếp khi Chương, Quyển hay bản thảo của nó đã vào Lưu trữ.
use super::{
    DbFile, DocTarget, EdDocOpenReq, Editor, OpId, TempDir, Uuid, create_request, opened, save,
    text_content,
};
use crate::{
    common::id::{ChapterId, StoryId, VolumeId},
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, LibVolumeCreateReq,
            LibVolumeDeleteReq, VaultArchiveListReq, VaultArchiveReq, VaultRestoreReq,
            VolumeDeleteMode, lib_chapter_create, lib_story_create, lib_story_get,
            lib_volume_create, lib_volume_delete, vault_archive, vault_archive_list, vault_restore,
        },
        n3_editor::{
            EdResumeGetReq, EdResumeGetRes, EdResumeSetReq, LostArchiveItem, ResumePoint,
            ResumeScope, ResumeSource,
        },
    },
};

const SPACE: &str = "writing";

struct Case {
    editor: Editor,
    story_id: StoryId,
    _directory: TempDir,
}

impl Case {
    fn new() -> Self {
        let directory = TempDir::new();
        let editor = directory.open();
        let req = LibStoryCreateReq { op_id: OpId::new() };
        let story_id = lib_story_create(&editor.vault, req, 1).unwrap().story_id;
        Self {
            editor,
            story_id,
            _directory: directory,
        }
    }

    fn volume(&self) -> VolumeId {
        let req = LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: self.story_id,
        };
        lib_volume_create(&self.editor.vault, req, 2)
            .unwrap()
            .volume_id
    }

    fn chapter(&self, volume_id: Option<VolumeId>) -> (ChapterId, DocTarget) {
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: self.story_id,
            context_id: None,
            volume_id,
        };
        let made = lib_chapter_create(&self.editor.vault, req, 3).unwrap();
        // Chương trống thì lượt tạo sau mở lại chính nó, nên viết vào một câu.
        let target = self.target(made.doc_id);
        self.write(target, "Gió lại về bến.");
        (made.chapter_id, target)
    }

    fn draft(&self, volume_id: Option<VolumeId>) -> DocTarget {
        let story = LibStoryGetReq {
            story_id: self.story_id,
        };
        let context_id = lib_story_get(&self.editor.vault, story).unwrap().context_id;
        let mut req = create_request(context_id, OpId::new());
        req.volume_id = volume_id;
        self.target(self.editor.ed_doc_create(req).unwrap().doc_id)
    }

    fn target(&self, doc_id: crate::common::id::DocId) -> DocTarget {
        let req = LibStoryGetReq {
            story_id: self.story_id,
        };
        DocTarget {
            context_id: lib_story_get(&self.editor.vault, req).unwrap().context_id,
            doc_id,
        }
    }

    fn write(&self, target: DocTarget, text: &str) {
        let token = self
            .editor
            .acquire_edit_rights(target, super::PANE)
            .unwrap();
        let old = opened(&self.editor, target).revision_id;
        save(&self.editor, target, token, old, text_content(text));
        self.editor.release_edit_rights(token).unwrap();
    }

    /// Mở ở khung chính, để Doc này là đích dự phòng và có trong Mở gần nhất.
    fn open_main(&self, target: DocTarget) {
        self.editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: "main".into(),
                is_main_pane: true,
                workspace_key: Some(SPACE.into()),
            })
            .unwrap();
    }

    /// Đặt điểm của không gian và điểm của Doc vào chỗ đang viết.
    fn resume_at(&self, target: DocTarget) {
        let current = opened(&self.editor, target);
        for scope in [ResumeScope::Doc(target), ResumeScope::Space] {
            self.editor
                .ed_resume_set(EdResumeSetReq {
                    op_id: OpId::new(),
                    workspace_key: SPACE.into(),
                    scope,
                    point: ResumePoint {
                        target,
                        version_id: current.version_id,
                        revision_id: current.revision_id,
                        caret: None,
                        scroll_ratio: None,
                    },
                })
                .unwrap();
        }
    }

    fn get(&self, scope: ResumeScope) -> EdResumeGetRes {
        self.editor
            .ed_resume_get(EdResumeGetReq {
                workspace_key: SPACE.into(),
                scope,
            })
            .unwrap()
    }

    fn archive(&self, object_id: Uuid) {
        let req = VaultArchiveReq {
            object_id,
            op_id: OpId::new(),
            undo_of_op_id: None,
            hide_turns: None,
        };
        vault_archive(&self.editor.vault, &self.editor, req, 10, &[], &[]).unwrap();
    }

    fn restore(&self, object_id: Uuid) {
        let req = VaultRestoreReq {
            object_id,
            op_id: OpId::new(),
            outside_volume: false,
        };
        vault_restore(&self.editor.vault, req, 20, &[], &[]).unwrap();
    }

    fn archive_volume(&self, volume_id: VolumeId) {
        let req = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: self.story_id,
            volume_id,
            context_id: None,
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        };
        lib_volume_delete(&self.editor.vault, req, 10).unwrap();
    }

    /// Mục trả về phải là một hàng có thật của trang Lưu trữ.
    fn assert_listed(&self, item: &LostArchiveItem) {
        let req = VaultArchiveListReq {
            story_id: None,
            scope_id: None,
            item_kinds: None,
            limit: 50,
            after: None,
        };
        let rows = vault_archive_list(&self.editor.vault, req, &[]).unwrap();
        assert!(
            rows.items
                .iter()
                .any(|row| row.item_kind == item.kind && row.object_id == item.id)
        );
    }

    fn assert_lost(&self, target: DocTarget, kind: &str, id: Uuid) {
        let expected = LostArchiveItem {
            kind: kind.into(),
            id,
        };
        for scope in [ResumeScope::Doc(target), ResumeScope::Space] {
            let found = self.get(scope);
            assert_eq!(found.reason.unwrap().code, "notfound.archived");
            assert_eq!(found.lost_version_id, None);
            assert_eq!(found.lost_archive_item.as_ref(), Some(&expected));
            assert!(found.recent.iter().all(|doc| doc.target != target));
        }
        self.assert_listed(&expected);
    }
}

// Ca 8b: cất đúng Chương đang mở, không còn tài liệu nào khác.
#[test]
fn an_archived_chapter_leaves_no_point_but_names_its_row() {
    let case = Case::new();
    let (chapter, target) = case.chapter(None);
    case.open_main(target);
    case.resume_at(target);
    let before = case.get(ResumeScope::Space);
    assert_eq!(before.point.unwrap().target, target);
    assert_eq!(before.lost_archive_item, None);

    case.archive(chapter.0);
    case.assert_lost(target, "chapter", chapter.0);
    // Khung chính cũng đang giữ Chương này, nên không còn gì để mở.
    let space = case.get(ResumeScope::Space);
    assert!(space.point.is_none());
    assert!(space.recent.is_empty());

    // Lấy lại thì điểm trở lại như cũ.
    case.restore(chapter.0);
    let after = case.get(ResumeScope::Space);
    assert_eq!(after.point.unwrap().target, target);
    assert_eq!(after.point_source, Some(ResumeSource::SavedPoint));
    assert!(after.reason.is_none());
    assert_eq!(after.lost_archive_item, None);
}

// Ca 8: khung chính còn tài liệu khác để mở.
#[test]
fn the_main_pane_stands_in_for_an_archived_chapter() {
    let case = Case::new();
    let (chapter, target) = case.chapter(None);
    let (_, other) = case.chapter(None);
    case.resume_at(target);
    case.open_main(other);
    case.archive(chapter.0);
    case.assert_lost(target, "chapter", chapter.0);
    let space = case.get(ResumeScope::Space);
    assert_eq!(space.point.unwrap().target, other);
    assert_eq!(space.point_source, Some(ResumeSource::MainPane));
}

// Khung chính giữ Chương đã vào Lưu trữ thì không phải đích dự phòng, dù không gian chưa có điểm.
#[test]
fn an_archived_chapter_in_the_main_pane_is_not_a_fallback() {
    let case = Case::new();
    let (chapter, target) = case.chapter(None);
    case.open_main(target);
    case.archive(chapter.0);
    let space = case.get(ResumeScope::Space);
    assert!(space.point.is_none());
    assert!(space.reason.is_none());
    assert_eq!(space.lost_archive_item, None);
}

// Ca 9: bản thảo thì tô bản thảo; cả Quyển thì tô Quyển, cho Chương lẫn bản thảo trong Quyển.
#[test]
fn drafts_and_volumes_name_the_row_that_holds_them() {
    let case = Case::new();
    let draft = case.draft(None);
    case.resume_at(draft);
    case.archive(draft.doc_id.0);
    case.assert_lost(draft, "doc", draft.doc_id.0);

    let volume = case.volume();
    let (early, early_target) = case.chapter(Some(volume));
    let (_, target) = case.chapter(Some(volume));
    let inside = case.draft(Some(volume));
    // Chương đã cất riêng trước đó giữ hàng của chính nó.
    case.resume_at(early_target);
    case.archive(early.0);
    for doc in [target, inside] {
        case.resume_at(doc);
    }
    case.archive_volume(volume);
    let kept = case.get(ResumeScope::Doc(early_target));
    assert_eq!(kept.lost_archive_item.unwrap().id, early.0);
    case.assert_lost(inside, "volume", volume.0);
    let found = case
        .get(ResumeScope::Doc(target))
        .lost_archive_item
        .unwrap();
    assert_eq!((found.kind.as_str(), found.id), ("volume", volume.0));
}

// Ca 8c: cả Truyện vào Lưu trữ thì chỉ tới Truyện, kể cả khi Chương đã cất riêng từ trước (P-G31).
#[test]
fn an_archived_story_is_named_before_its_chapter() {
    let archive_object = |case: &Case, id: Uuid| {
        case.editor
            .vault
            .write(DbFile::Workspace, |tx| {
                let op = ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: id,
                    reason: None,
                    now: 10,
                };
                archive(tx, &op, &[])
            })
            .unwrap();
    };
    let case = Case::new();
    let (chapter, target) = case.chapter(None);
    case.resume_at(target);
    case.archive(chapter.0);
    archive_object(&case, case.story_id.0);
    let found = case.get(ResumeScope::Space);
    assert_eq!(found.reason.unwrap().code, "notfound.archived");
    let item = found.lost_archive_item.unwrap();
    assert_eq!((item.kind.as_str(), item.id), ("story", case.story_id.0));
}

// Hồi quy, xanh trên mã cũ: chữ chưa kịp lưu của Chương vừa vào Lưu trữ vẫn ghi được.
#[test]
fn a_chapter_archived_while_open_still_saves() {
    let case = Case::new();
    let (chapter, target) = case.chapter(None);
    let token = case
        .editor
        .acquire_edit_rights(target, super::PANE)
        .unwrap();
    let old = opened(&case.editor, target).revision_id;
    case.archive(chapter.0);
    let next = save(&case.editor, target, token, old, text_content("Còn kịp."));
    assert_ne!(next, old);
}
