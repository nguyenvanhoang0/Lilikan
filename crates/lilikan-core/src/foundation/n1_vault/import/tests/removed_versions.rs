//! Nghiệm thu P-G19 ca 7, 7b: tên và dấu đã bỏ của phiên bản khi phục hồi, nhập gói và Sao chép Truyện.
use super::*;
use crate::{
    common::id::{ContextId, DocId},
    foundation::{
        n1_vault::rebuild::restore_package_fixture,
        n2_library::{LibStoryGetReq, lib_story_get},
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
        n4_versions::{
            VerCreateReq, VerCreateRes, VerCreateUndoReq, VerListReq, VerListRes, VerRenameReq,
            VerSetMainReq, VerSetWorkingReq, has_empty_history, ver_create, ver_create_undo,
            ver_list, ver_rename, ver_set_main, ver_set_working,
        },
    },
};

const PANE: &str = "main";

struct Story {
    f: Fixture,
    story: Uuid,
    chapter: Uuid,
    target: DocTarget,
}

impl Story {
    /// v1 và v2 có chữ, đang viết ở v2 mang tên «Sửa đoạn kết».
    fn new() -> Self {
        let f = empty();
        let story_id = lib_story_create(f.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let chapter = lib_chapter_create(
            f.vault(),
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id,
                context_id: None,
                volume_id: None,
            },
            2,
        )
        .unwrap();
        let context_id = lib_story_get(f.vault(), LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let story = Self {
            f,
            story: story_id.0,
            chapter: chapter.chapter_id.0,
            target: DocTarget {
                context_id,
                doc_id: chapter.doc_id,
            },
        };
        let v = story.f.vault();
        write(v, story.target, "Chữ của v1");
        let v2 = create(v, story.target);
        rename(v, story.target, v2.version_id, Some("Sửa đoạn kết"));
        write(v, story.target, "Chữ của v2");
        story
    }

    fn capture(&self) -> PathBuf {
        resume::capture(&self.f, self.story, &CodecRegistry::default())
    }
}

fn empty() -> Fixture {
    let f = Fixture::new();
    f.initialize_vault_id();
    f
}

fn list(vault: &Vault, target: DocTarget) -> VerListRes {
    let req = VerListReq {
        context_id: target.context_id,
        doc_id: target.doc_id,
    };
    ver_list(vault, req).unwrap()
}

// Danh sách phải có sau khi v3 bị bỏ: như trước lúc tạo, trừ số kế tiếp vì số của v3 không cấp lại.
fn list_without_v3(vault: &Vault, target: DocTarget) -> VerListRes {
    VerListRes {
        next_version_no: Some(4),
        ..list(vault, target)
    }
}

fn write(vault: &Vault, target: DocTarget, text: &str) -> Uuid {
    let editor = Editor::new(vault.clone());
    let edit_token = editor.acquire_edit_rights(target, PANE).unwrap();
    let req = EdDocSaveReq {
        op_id: OpId::new(),
        target,
        pane_id: PANE.to_owned(),
        edit_token,
        expected_rev: list(vault, target).working_revision_id,
        save_kind: SaveKind::Manual,
        content: json!({ "type": "doc", "content": [{
            "type": "paragraph", "attrs": { "id": "p1" },
            "content": [{ "type": "text", "text": text }]
        }] }),
    };
    editor.ed_doc_save(req).unwrap().revision_id
}

fn text(vault: &Vault, target: DocTarget) -> String {
    let req = EdDocOpenReq {
        continue_writing: false,
        target,
        pane_id: PANE.to_owned(),
        workspace_key: None,
        is_main_pane: false,
    };
    let opened = Editor::new(vault.clone()).ed_doc_open(req).unwrap();
    opened.content["content"][0]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn create(vault: &Vault, target: DocTarget) -> VerCreateRes {
    let req = VerCreateReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev: list(vault, target).working_revision_id,
        source_revision_id: None,
        label: None,
    };
    ver_create(vault, req, 5).unwrap()
}

fn undo(vault: &Vault, target: DocTarget, version_id: Uuid, return_revision_id: Uuid) {
    let req = VerCreateUndoReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        version_id,
        return_revision_id,
    };
    ver_create_undo(&Editor::new(vault.clone()), req, 6).unwrap();
}

fn rename(vault: &Vault, target: DocTarget, version_id: Uuid, label: Option<&str>) {
    let saved = list(vault, target);
    let version = saved
        .versions
        .iter()
        .find(|item| item.version_id == version_id);
    let req = VerRenameReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        version_id,
        expected_label: version.unwrap().label.clone(),
        label: label.map(str::to_owned),
    };
    ver_rename(vault, req, 7).unwrap();
}

fn select(vault: &Vault, target: DocTarget, version_id: Uuid) {
    let req = VerSetMainReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev: list(vault, target).working_revision_id,
        version_id: Some(version_id),
    };
    ver_set_main(vault, req, 6).unwrap();
    let working = VerSetWorkingReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev: req.expected_rev,
        version_id,
    };
    ver_set_working(vault, working, 6).unwrap();
}

/// Kết quả của từng mục, bỏ cột ID đích.
fn receive(
    f: &Fixture,
    path: &Path,
    choice: Option<(Uuid, ImportDecision)>,
) -> Vec<(String, String)> {
    let job = Uuid::new_v4();
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(f.vault(), path, job, &codecs).unwrap();
    let req = ImportRequest {
        decisions: choice.into_iter().collect(),
        ..Default::default()
    };
    vault_import(f.vault(), staged, &codecs, &req).unwrap();
    resume::items(f, job)
        .into_iter()
        .map(|(key, result, _)| (key, result))
        .collect()
}

fn assert_settled(items: &[(String, String)]) {
    assert!(!items.is_empty());
    assert!(
        items.iter().all(|(_, result)| result != "conflict.state"),
        "{items:?}"
    );
}

fn labels(list: &VerListRes) -> Vec<(i64, Option<&str>)> {
    list.versions
        .iter()
        .map(|item| (item.version_no, item.label.as_deref()))
        .collect()
}

/// Dấu của từng phiên bản trong sổ, kể cả phiên bản mà danh sách không hiện.
fn marks(vault: &Vault, target: DocTarget) -> Vec<(i64, String)> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut query = db.prepare(
                "SELECT v.version_no, o.lifecycle FROM doc_versions v
                 JOIN objects o ON o.object_id = v.version_id
                 WHERE v.doc_id = ?1 ORDER BY v.version_no",
            )?;
            Ok(query
                .query_map([target.doc_id.to_bytes()], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?
                .collect::<Result<_, _>>()?)
        })
        .unwrap()
}

/// v3 mang dấu đã bỏ, không còn đầu và không còn ghim nguồn.
fn assert_third_removed(vault: &Vault, target: DocTarget) {
    let expected = [(1, "active"), (2, "active"), (3, "purged_stub")];
    assert_eq!(
        marks(vault, target),
        expected.map(|(no, mark)| (no, mark.to_owned()))
    );
    let left: (i64, i64) = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT (SELECT count(*) FROM doc_version_tips WHERE version_id = v.version_id),
                        (SELECT count(*) FROM doc_pins WHERE reason_ref = v.version_id)
                 FROM doc_versions v WHERE doc_id = ?1 AND version_no = 3",
                [target.doc_id.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(left, (0, 0));
}

const KEPT: [(i64, Option<&str>); 2] = [(1, None), (2, Some("Sửa đoạn kết"))];

// Ca 7, Bất biến 3: phục hồi giữ tên, không làm v3 đã bỏ hiện lại và không cấp lại số 3.
#[test]
fn restore_keeps_labels_and_the_removed_mark() {
    let s = Story::new();
    let v = s.f.vault();
    let before = list_without_v3(v, s.target);
    let v3 = create(v, s.target);
    undo(v, s.target, v3.version_id, before.working_revision_id);

    let (_, restored) = restore_package_fixture(&s.capture(), &s.f.root);
    assert_eq!(list(&restored, s.target), before);
    assert_third_removed(&restored, s.target);
    assert_eq!(create(&restored, s.target).version_no, 4);
}

// Ca 7: nhập gói vào kho chưa có Truyện, rồi nhập lại lần nữa.
#[test]
fn import_into_another_vault_keeps_the_removed_mark() {
    let s = Story::new();
    let v = s.f.vault();
    let before = list_without_v3(v, s.target);
    let v3 = create(v, s.target);
    undo(v, s.target, v3.version_id, before.working_revision_id);
    let path = s.capture();

    let other = empty();
    for _ in 0..2 {
        assert_settled(&receive(&other, &path, None));
        assert_eq!(list(other.vault(), s.target), before);
        assert_third_removed(other.vault(), s.target);
    }
    assert_eq!(create(other.vault(), s.target).version_no, 4);
}

// Ca 7: Sao chép Truyện ngay trong kho có phiên bản đã bỏ.
#[test]
fn story_copy_keeps_labels_and_the_removed_mark() {
    let s = Story::new();
    let v = s.f.vault();
    let before = list_without_v3(v, s.target);
    let v3 = create(v, s.target);
    undo(v, s.target, v3.version_id, before.working_revision_id);

    let items = receive(&s.f, &s.capture(), Some((s.story, ImportDecision::Copy)));
    assert_settled(&items);
    let (context_id, doc_id): ([u8; 16], [u8; 16]) = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id, doc_id FROM doc_heads WHERE doc_id <> ?1",
                [s.target.doc_id.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    let copied = DocTarget {
        context_id: ContextId::from_bytes(context_id),
        doc_id: DocId::from_bytes(doc_id),
    };
    assert_eq!(labels(&list(v, copied)), KEPT);
    assert_eq!(text(v, copied), "Chữ của v2");
    assert_third_removed(v, copied);
    assert_eq!(create(v, copied).version_no, 4);
    assert_eq!(list(v, s.target), before);
}

// Ca 7, TL 30/12: gói đã bỏ v3 mà kho này còn v3 thì giữ v3 của kho (hồi quy, mã cũ không mang dấu trong gói).
#[test]
fn a_removed_mark_does_not_remove_the_local_version() {
    let s = Story::new();
    let v = s.f.vault();
    let v2 = list(v, s.target).versions[1].version_id;
    let v3 = create(v, s.target);
    select(v, s.target, v2);
    let other = empty();
    receive(&other, &s.capture(), None);
    let before = list(other.vault(), s.target);
    assert_eq!(before.versions.len(), 3);

    let tip = list(v, s.target).working_revision_id;
    undo(v, s.target, v3.version_id, tip);
    let path = s.capture();
    for choice in [
        None,
        Some(ImportDecision::KeepLocal),
        Some(ImportDecision::TakeIncoming),
    ] {
        let choice = choice.map(|decision| (s.chapter, decision));
        assert_settled(&receive(&other, &path, choice));
        assert_eq!(list(other.vault(), s.target), before);
    }
}

// Ca 7: Chương trống từng tạo v2 rồi hoàn tác vẫn là lịch sử trống sau khi phục hồi và nhập gói.
#[test]
fn an_empty_history_stays_empty_after_the_package() {
    let s = Story::new();
    let v = s.f.vault();
    let chapter = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id: crate::common::id::StoryId(s.story),
        context_id: None,
        volume_id: None,
    };
    let blank = DocTarget {
        doc_id: lib_chapter_create(v, chapter, 3).unwrap().doc_id,
        ..s.target
    };
    let tip = list(v, blank).working_revision_id;
    let v2 = create(v, blank);
    undo(v, blank, v2.version_id, tip);
    let path = s.capture();

    let (_, restored) = restore_package_fixture(&path, &s.f.root);
    let other = empty();
    receive(&other, &path, None);
    for vault in [v, &restored, other.vault()] {
        let is_empty = vault.read(DbFile::Workspace, |db| has_empty_history(db, blank.doc_id));
        assert!(is_empty.unwrap());
    }
}

// Ca 7: gói cũ còn v3 mà Doc không đổi gì khác thì không có câu hỏi, và v3 không hiện lại.
#[test]
fn an_unchanged_document_does_not_bring_back_a_removed_version() {
    let s = Story::new();
    let v = s.f.vault();
    let v2 = list(v, s.target).versions[1].version_id;
    let v3 = create(v, s.target);
    select(v, s.target, v2);
    let path = s.capture();
    let tip = list(v, s.target).working_revision_id;
    undo(v, s.target, v3.version_id, tip);
    let before = list(v, s.target);

    assert_settled(&receive(&s.f, &path, None));
    assert_eq!(list(v, s.target), before);
    assert_third_removed(v, s.target);
}

// Ca 7: gói cũ còn v3 không dựng lại v3 mà kho đã bỏ, dù gói đang viết ở v3 và v3 đã có chữ (hồi quy).
#[test]
fn an_older_package_does_not_bring_back_a_removed_version() {
    let s = Story::new();
    let v = s.f.vault();
    let before = list_without_v3(v, s.target);
    let v3 = create(v, s.target);
    let other = empty();
    receive(&other, &s.capture(), None);
    write(other.vault(), s.target, "Chữ viết ở máy kia");
    let path = resume::capture(&other, s.story, &CodecRegistry::default());
    undo(v, s.target, v3.version_id, before.working_revision_id);

    let kept = receive(&s.f, &path, Some((s.chapter, ImportDecision::KeepLocal)));
    assert_settled(&kept);
    assert_eq!(list(v, s.target), before);

    receive(&s.f, &path, Some((s.chapter, ImportDecision::TakeIncoming)));
    let taken = list(v, s.target);
    assert_eq!(labels(&taken), KEPT);
    assert_eq!(taken.versions[1].tip_revision_id, taken.working_revision_id);
    assert_eq!(text(v, s.target), "Chữ viết ở máy kia");
    assert_third_removed(v, s.target);
    assert_eq!(create(v, s.target).version_no, 4);
}

// Ca 7b: gói khác tên phiên bản không phải xung đột. Chỉ Lấy bản gói mới đổi tên ở máy.
#[test]
fn a_different_label_follows_the_document_decision() {
    let s = Story::new();
    let v = s.f.vault();
    let path = s.capture();
    let versions = list(v, s.target).versions;
    let (v1, v2) = (versions[0].version_id, versions[1].version_id);
    rename(v, s.target, v1, Some("Bản gửi thi"));
    rename(v, s.target, v2, Some("Tên ở máy"));
    let before = list(v, s.target);

    let codecs = RestoreCodecRegistry::default();
    let preview = vault_import_preview(v, &path, &CodecRegistry::default(), &codecs).unwrap();
    let item = &preview.items[..];
    assert_eq!(item.len(), 1);
    assert_eq!(item[0].id, s.chapter);
    assert!(item[0].take_incoming_allowed && !item[0].identity_conflict);

    for choice in [None, Some((s.chapter, ImportDecision::KeepLocal))] {
        assert_settled(&receive(&s.f, &path, choice));
        assert_eq!(list(v, s.target), before);
    }

    let taken = receive(&s.f, &path, Some((s.chapter, ImportDecision::TakeIncoming)));
    assert_settled(&taken);
    let mut expected = before;
    expected.versions[0].label = None;
    expected.versions[1].label = Some("Sửa đoạn kết".to_owned());
    assert_eq!(list(v, s.target), expected);
    let events: i64 = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM core_events e JOIN op_jobs j
                   ON j.job_id = unhex(replace(json_extract(e.payload, '$.op_id'), '-', ''))
                 WHERE e.event_kind = 'version.renamed' AND e.object_id IN (?1, ?2)",
                [v1.as_bytes(), v2.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(events, 2);

    let preview = vault_import_preview(v, &path, &CodecRegistry::default(), &codecs).unwrap();
    assert!(preview.items.is_empty());
    let again = receive(&s.f, &path, Some((s.chapter, ImportDecision::TakeIncoming)));
    assert!(
        again.iter().all(|(_, result)| result == "reuse"),
        "{again:?}"
    );
}

// Ca 7b: Doc khác cả chữ lẫn tên thì Lấy bản gói nhận cả hai.
#[test]
fn taking_the_package_brings_both_text_and_label() {
    let s = Story::new();
    let v = s.f.vault();
    let path = s.capture();
    let v2 = list(v, s.target).versions[1].version_id;
    rename(v, s.target, v2, Some("Tên ở máy"));
    write(v, s.target, "Chữ mới ở máy");

    let kept = Some((s.chapter, ImportDecision::KeepLocal));
    assert_settled(&receive(&s.f, &path, kept));
    assert_eq!(labels(&list(v, s.target))[1], (2, Some("Tên ở máy")));
    assert_eq!(text(v, s.target), "Chữ mới ở máy");

    receive(&s.f, &path, Some((s.chapter, ImportDecision::TakeIncoming)));
    assert_eq!(labels(&list(v, s.target)), KEPT);
    assert_eq!(text(v, s.target), "Chữ của v2");
}

// Ca 7b: v3 đã bỏ ở một bên thì tên khác của nó không làm Doc thành khác nhau.
#[test]
fn a_removed_version_offers_no_label_choice() {
    let s = Story::new();
    let v = s.f.vault();
    let v2 = list(v, s.target).versions[1].version_id;
    let v3 = create(v, s.target);
    select(v, s.target, v2);
    let named = s.capture();
    rename(v, s.target, v3.version_id, Some("Tên khác"));
    let other = empty();
    receive(&other, &s.capture(), None);
    let tip = list(v, s.target).working_revision_id;
    undo(v, s.target, v3.version_id, tip);
    rename(other.vault(), s.target, v3.version_id, Some("Tên ở máy"));

    let codecs = RestoreCodecRegistry::default();
    let take = Some((s.chapter, ImportDecision::TakeIncoming));
    for (f, path) in [(&s.f, &named), (&other, &s.capture())] {
        let before = list(f.vault(), s.target);
        let preview = vault_import_preview(f.vault(), path, &CodecRegistry::default(), &codecs);
        assert!(preview.unwrap().items.is_empty());
        assert_settled(&receive(f, path, take));
        assert_eq!(list(f.vault(), s.target), before);
    }
}
