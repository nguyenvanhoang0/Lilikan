//! Nghiệm thu P-A78 ở đường gói: sao chép cả Truyện và nhập gộp điều đã bỏ qua.
//! Vòng sao lưu, phục hồi của cả hai loại dòng nằm ở `story_copy` (`TABLES`).
use super::*;
use crate::{
    common::id::{ContextId, DocId, StoryId},
    foundation::{
        n1_vault::rebuild::restore_package_fixture,
        n2_library::{LibStoryGetReq, lib_story_get},
        n3_editor::{
            CheckDismissal, CheckDismissalScope, DocTarget, EdCheckDismissalAddReq,
            EdCheckDismissalListReq, EdCheckDismissalRemoveReq, EdDocOpenReq, EdDocSaveReq, Editor,
            SaveKind,
        },
    },
};

struct Source {
    f: Fixture,
    story: StoryId,
    target: DocTarget,
}

impl Source {
    fn new() -> Self {
        let f = Fixture::new();
        f.initialize_vault_id();
        let v = f.vault();
        let story_id = lib_story_create(v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context_id = lib_story_get(v, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: None,
        };
        let doc_id = lib_chapter_create(v, req, 2).unwrap().doc_id;
        let target = DocTarget { context_id, doc_id };
        write(v, target, "Gió nổi.");
        Self {
            f,
            story: story_id,
            target,
        }
    }

    fn capture(&self) -> PathBuf {
        resume::capture(&self.f, self.story.0, &CodecRegistry::default())
    }

    /// Kho thứ hai dựng từ bản sao lưu, nên có cùng Truyện, cùng Doc.
    fn twin(&self, root: &Path) -> Vault {
        restore_package_fixture(&self.capture(), root).1
    }
}

fn write(v: &Vault, target: DocTarget, text: &str) {
    let editor = Editor::new(v.clone());
    let edit_token = editor.acquire_edit_rights(target, "main").unwrap();
    let open = editor
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: "main".into(),
            is_main_pane: false,
            workspace_key: None,
            continue_writing: false,
        })
        .unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "main".into(),
            edit_token,
            expected_rev: open.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({"type": "doc", "content": [{"type": "paragraph", "attrs": {"id": "p1"},
                "content": [{"type": "text", "text": text}]}]}),
        })
        .unwrap();
}

fn dismiss(v: &Vault, target: DocTarget, scope: CheckDismissalScope, key: &str) -> CheckDismissal {
    let here = scope == CheckDismissalScope::Here;
    Editor::new(v.clone())
        .ed_check_dismissal_add(EdCheckDismissalAddReq {
            op_id: OpId::new(),
            target,
            scope,
            key: key.into(),
            paragraph_ids: if here { vec!["p1".into()] } else { vec![] },
            title: key.into(),
            detail: String::new(),
        })
        .unwrap()
        .dismissal
}

fn list(v: &Vault, target: DocTarget) -> Vec<CheckDismissal> {
    Editor::new(v.clone())
        .ed_check_dismissal_list(EdCheckDismissalListReq { target })
        .unwrap()
        .dismissals
}

fn keys(v: &Vault, target: DocTarget) -> Vec<String> {
    let mut keys: Vec<_> = list(v, target).into_iter().map(|row| row.key).collect();
    keys.sort();
    keys
}

fn import(v: &Vault, path: &Path, decisions: &[(Uuid, ImportDecision)]) -> Value {
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(v, path, Uuid::new_v4(), &codecs).unwrap();
    let req = ImportRequest {
        decisions: decisions.iter().copied().collect(),
        ..Default::default()
    };
    let result = vault_import(v, staged, &codecs, &req).unwrap();
    result.status.receipt.unwrap()
}

#[test]
fn removing_in_a_copied_story_leaves_the_original() {
    let source = Source::new();
    let v = source.f.vault();
    dismiss(
        v,
        source.target,
        CheckDismissalScope::Here,
        "sentence:p1:gió nổi",
    );
    dismiss(v, source.target, CheckDismissalScope::Story, "repeat:bỗng");
    let before = list(v, source.target);
    import(
        v,
        &source.capture(),
        &[(source.story.0, ImportDecision::Copy)],
    );

    let (context_id, doc_id) = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id, doc_id FROM doc_heads WHERE doc_id <> ?1",
                [source.target.doc_id.to_bytes()],
                |row| {
                    Ok((
                        ContextId::from_bytes(row.get(0)?),
                        DocId::from_bytes(row.get(1)?),
                    ))
                },
            )?)
        })
        .unwrap();
    let copied = DocTarget { context_id, doc_id };
    let rows = list(v, copied);
    assert_eq!(rows.len(), 2);
    for row in &rows {
        // Chỉ ID của dòng và Doc đổi; khóa so và ID đoạn giữ nguyên chuỗi.
        let old = before.iter().find(|old| old.key == row.key).unwrap();
        assert_ne!(row.dismissal_id, old.dismissal_id);
        assert_eq!(row.doc_id, old.doc_id.map(|_| doc_id));
        assert_eq!(row.paragraph_ids, old.paragraph_ids);
        let req = EdCheckDismissalRemoveReq {
            op_id: OpId::new(),
            dismissal_id: row.dismissal_id,
        };
        Editor::new(v.clone())
            .ed_check_dismissal_remove(req)
            .unwrap();
    }
    assert!(list(v, copied).is_empty());
    assert_eq!(list(v, source.target), before);
}

// Hai kho cùng Doc như nhau: cùng một điều, mỗi bên một ID.
#[test]
fn merging_the_same_dismissal_keeps_the_local_row() {
    let source = Source::new();
    let other = Fixture::new();
    let twin = source.twin(&other.root);
    let v = source.f.vault();
    for scope in [
        CheckDismissalScope::Here,
        CheckDismissalScope::Doc,
        CheckDismissalScope::Story,
    ] {
        dismiss(v, source.target, scope, "repeat:gió");
        dismiss(&twin, source.target, scope, "repeat:gió");
    }
    // Điều chỉ có ở gói vẫn được nhận.
    let incoming = dismiss(v, source.target, CheckDismissalScope::Doc, "repeat:mưa");
    let mut expected = list(&twin, source.target);
    assert_eq!(expected.len(), 3);
    let path = source.capture();
    for _ in 0..2 {
        let receipt = import(&twin, &path, &[]);
        assert_eq!(receipt["unresolved_items"], json!([]), "{receipt}");
        if expected.len() == 3 {
            expected.push(incoming.clone());
        }
        let actual = list(&twin, source.target);
        assert_eq!(actual.len(), 4);
        assert!(expected.iter().all(|row| actual.contains(row)));
    }
}

// Doc hai bên khác nhau: dòng của Doc theo bản kho, dòng của cả Truyện vẫn nhận.
#[test]
fn merging_a_changed_doc_keeps_only_local_doc_rows() {
    for decision in [ImportDecision::KeepLocal, ImportDecision::TakeIncoming] {
        let source = Source::new();
        let other = Fixture::new();
        let twin = source.twin(&other.root);
        let v = source.f.vault();
        write(v, source.target, "Gió nổi ở kho nguồn.");
        write(&twin, source.target, "Gió nổi ở kho nhận.");
        dismiss(v, source.target, CheckDismissalScope::Doc, "repeat:nguồn");
        dismiss(v, source.target, CheckDismissalScope::Story, "repeat:chung");
        dismiss(
            &twin,
            source.target,
            CheckDismissalScope::Doc,
            "repeat:nhận",
        );
        let receipt = import(
            &twin,
            &source.capture(),
            &[(source.target.doc_id.0, decision)],
        );
        assert_eq!(receipt["unresolved_items"], json!([]), "{receipt}");
        assert_eq!(keys(&twin, source.target), ["repeat:chung", "repeat:nhận"]);
    }
}
