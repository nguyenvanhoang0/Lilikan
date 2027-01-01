//! Nghiệm thu P-A52 ca 8 và 11: sao lưu Truyện sau khi dời, và nhập lại gói mục Thư viện cũ.

use super::*;
use crate::{
    common::id::{ContextId, DocId, StoryId},
    foundation::{
        n2_library::{LibDraftMoveReq, lib_draft_move},
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
        },
        n4_versions::{VerCompareReq, VerListReq, VerListRes, ver_compare, ver_list},
    },
};

struct Draft {
    /// Hủy trước `fixture`: Windows không xóa được thư mục khi `Editor` còn giữ kho mở.
    editor: Editor,
    fixture: Fixture,
    source: DocTarget,
    story: StoryId,
    context: ContextId,
}

impl Draft {
    fn new() -> Self {
        let fixture = Fixture::new();
        fixture.initialize_vault_id();
        let vault = fixture.vault();
        let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context = context_of(vault, story.0);
        let library = vault
            .read(DbFile::Workspace, |db| Ok(library_scope(db)))
            .unwrap();
        let editor = Editor::new(vault.clone());
        let doc_id = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: context_of(vault, library),
                volume_id: None,
                title: "Cảnh đoàn tụ".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        let draft = Self {
            source: DocTarget {
                context_id: context_of(vault, library),
                doc_id,
            },
            editor,
            story,
            context,
            fixture,
        };
        for number in 2..=8 {
            draft.write(draft.source, &format!("Bản {number}"));
        }
        draft
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO doc_pins (revision_id, reason_code, reason_part, pinned_utc_ms)
                     SELECT working_revision_id, 'author_pin', 'n4', 5 FROM doc_heads WHERE doc_id = ?1",
                    [doc_id.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        draft
    }

    fn vault(&self) -> &Vault {
        self.fixture.vault()
    }

    fn write(&self, target: DocTarget, text: &str) {
        let edit_token = self.editor.acquire_edit_rights(target, "draft").unwrap();
        let open = self
            .editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: "draft".into(),
                workspace_key: None,
                is_main_pane: false,
            })
            .unwrap();
        self.editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: "draft".into(),
                edit_token,
                expected_rev: open.revision_id,
                save_kind: SaveKind::Manual,
                content: json!({"type": "doc", "content": [
                    {"type": "paragraph", "attrs": {"id": "p1"},
                     "content": [{"type": "text", "text": text}]}
                ]}),
            })
            .unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
    }

    fn source_in_story(&self) -> DocTarget {
        DocTarget {
            context_id: self.context,
            ..self.source
        }
    }

    fn move_draft(&self) {
        let req = LibDraftMoveReq {
            op_id: OpId::new(),
            doc_id: self.source.doc_id,
            from_context_id: self.source.context_id,
            story_id: self.story,
            volume_id: None,
        };
        lib_draft_move(&self.editor, req, 20, &[]).unwrap();
    }

    fn import(&self, package: &Path, decision: Option<ImportDecision>) -> Result<Uuid, AppError> {
        let job = Uuid::new_v4();
        let decisions = decision
            .map(|decision| (self.source.doc_id.0, decision))
            .into_iter()
            .collect();
        import_into(self.vault(), package, job, decisions).map(|_| job)
    }

    /// Các ngữ cảnh có đầu và vị trí của Doc, cùng phạm vi sở hữu.
    fn places(&self) -> (Vec<Uuid>, Vec<Uuid>, Uuid) {
        let id = self.source.doc_id.to_bytes();
        self.vault()
            .read(DbFile::Workspace, |db| {
                let contexts = |table: &str| -> Result<Vec<Uuid>, AppError> {
                    Ok(db
                        .prepare(&format!(
                            "SELECT context_id FROM {table} WHERE doc_id = ?1 ORDER BY context_id"
                        ))?
                        .query_map([id], |row| row.get(0).map(Uuid::from_bytes))?
                        .collect::<Result<_, _>>()?)
                };
                let owner = db.query_row(
                    "SELECT owner_scope_id FROM objects WHERE object_id = ?1",
                    [id],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?;
                Ok((contexts("doc_heads")?, contexts("doc_version_tips")?, owner))
            })
            .unwrap()
    }
}

fn context_of(vault: &Vault, scope: Uuid) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1",
                [scope.as_bytes()],
                |row| row.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap()
}

fn history(vault: &Vault, context_id: ContextId, doc_id: DocId) -> VerListRes {
    ver_list(vault, VerListReq { context_id, doc_id }).unwrap()
}

// Nghiệm thu P-A52 ca 8: kho mới có ID Thư viện khác mà vẫn đọc đủ tám mốc từ Truyện.
#[test]
fn story_backup_restores_moved_draft_with_history() {
    let draft = Draft::new();
    draft.move_draft();
    let doc = draft.source.doc_id;
    let before = history(draft.vault(), draft.context, doc);
    assert_eq!(before.revisions.len(), 8);
    let package = capture_story(
        draft.vault(),
        &draft.fixture.root.join("story"),
        draft.story.0,
    );

    let target = Fixture::new();
    let restored = restore_vault(&target, &package, "restored").unwrap();
    assert_eq!(history(&restored, draft.context, doc), before);

    // Kho đích đã có Thư viện riêng: ngữ cảnh cũ được ánh xạ, quy tắc đọc phải theo ID mới.
    let other = Draft::new();
    assert_ne!(other.source.context_id, draft.source.context_id);
    import_into(other.vault(), &package, Uuid::new_v4(), BTreeMap::new()).unwrap();
    assert_eq!(history(other.vault(), draft.context, doc), before);
    for vault in [&restored, other.vault()] {
        ver_compare(
            vault,
            VerCompareReq {
                context_id: draft.context,
                doc_id: doc,
                before_revision_id: before.revisions[2].revision_id,
                after_revision_id: before.working_revision_id,
            },
        )
        .unwrap();
        let pins: i64 = vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT count(*) FROM doc_pins WHERE reason_code = 'author_pin' AND revision_id = ?1",
                    [before.working_revision_id.as_bytes()],
                    |row| row.get(0),
                )?)
            })
            .unwrap();
        assert_eq!(pins, 1);
    }
}

// Nghiệm thu P-A52 ca 11: Giữ bản kho, hoặc chưa quyết định, đều không dựng lại đầu ở Thư viện.
#[test]
fn old_library_package_keeps_moved_draft_in_story() {
    let draft = Draft::new();
    let package = capture_library_item(
        draft.vault(),
        &draft.fixture.root.join("item"),
        draft.source.doc_id.0,
    );
    draft.move_draft();
    draft.write(draft.source_in_story(), "Bản 9");
    let places = draft.places();
    assert_eq!(places.0, [draft.context.0]);
    let before = history(draft.vault(), draft.context, draft.source.doc_id);
    assert_eq!(before.revisions.len(), 9);
    for decision in [Some(ImportDecision::KeepLocal), None] {
        draft.import(&package, decision).unwrap();
        assert_eq!(draft.places(), places, "{decision:?}");
        assert_eq!(
            history(draft.vault(), draft.context, draft.source.doc_id),
            before
        );
    }
}

// Nghiệm thu P-A52 ca 11: Sao chép tạo Doc và mốc mới ở Thư viện, Doc đã dời giữ nguyên.
#[test]
fn old_library_package_copies_to_a_new_draft() {
    let draft = Draft::new();
    let package = capture_library_item(
        draft.vault(),
        &draft.fixture.root.join("item"),
        draft.source.doc_id.0,
    );
    draft.move_draft();
    let places = draft.places();
    draft.import(&package, Some(ImportDecision::Copy)).unwrap();
    assert_eq!(draft.places(), places);
    let copy = draft
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT doc_id FROM doc_heads WHERE context_id = ?1",
                [draft.source.context_id.to_bytes()],
                |row| row.get(0).map(DocId::from_bytes),
            )?)
        })
        .unwrap();
    assert_ne!(copy, draft.source.doc_id);
    let copied = history(draft.vault(), draft.source.context_id, copy);
    let original = history(draft.vault(), draft.context, draft.source.doc_id);
    assert_eq!(copied.revisions.len(), 8);
    assert!(copied.revisions.iter().all(|new| {
        original
            .revisions
            .iter()
            .all(|old| old.revision_id != new.revision_id)
    }));
}

// Nghiệm thu P-A52 ca 11: Lấy bản gói là dời ngược, nên từ chối trước khi ghi bất cứ dòng nào.
#[test]
fn old_library_package_cannot_take_back_the_draft() {
    let draft = Draft::new();
    let package = capture_library_item(
        draft.vault(),
        &draft.fixture.root.join("item"),
        draft.source.doc_id.0,
    );
    draft.move_draft();
    // Nghiệm thu P-A64 ca 4: đầu của Doc dời chỗ không thể lấy từ gói.
    let preview = basic_preview(&draft.fixture, &package).unwrap();
    assert_eq!(preview.items.len(), 1);
    assert_eq!(preview.items[0].id, draft.source.doc_id.0);
    assert!(!preview.items[0].take_incoming_allowed);
    assert!(preview.story_title.is_none());
    let before = draft.fixture.workspace().1;
    let error = draft
        .import(&package, Some(ImportDecision::TakeIncoming))
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(draft.fixture.workspace().1, before);
    assert_eq!(draft.places().0, [draft.context.0]);
}

// Nghiệm thu P-A52 ca 11, chiều kề bên: gói Truyện sau khi dời nhập vào kho mà Doc còn ở Thư viện.
#[test]
fn story_package_does_not_pull_a_library_draft_into_two_places() {
    let draft = Draft::new();
    let old = capture_library_item(
        draft.vault(),
        &draft.fixture.root.join("item"),
        draft.source.doc_id.0,
    );
    draft.move_draft();
    let story = capture_story(
        draft.vault(),
        &draft.fixture.root.join("story"),
        draft.story.0,
    );
    // Dựng kho từ gói cũ giữ nguyên ID Thư viện, nên các mốc trùng khớp và chỉ chủ của Doc khác.
    let target = Fixture::new();
    let vault = restore_vault(&target, &old, "restored").unwrap();
    import_into(&vault, &story, Uuid::new_v4(), BTreeMap::new()).unwrap();
    let heads: Vec<Uuid> = vault
        .read(DbFile::Workspace, |db| {
            Ok(db
                .prepare("SELECT context_id FROM doc_heads WHERE doc_id = ?1")?
                .query_map([draft.source.doc_id.to_bytes()], |row| {
                    row.get(0).map(Uuid::from_bytes)
                })?
                .collect::<Result<_, _>>()?)
        })
        .unwrap();
    assert_eq!(heads, [draft.source.context_id.0]);
}

// Nghiệm thu P-A64 ca 11: không đặt nhãn thay cho bản thảo chưa có tên.
#[test]
fn preview_untitled_draft() {
    for keep in [true, false] {
        let draft = Draft::new();
        draft
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE docs SET title='' WHERE doc_id=?1",
                    [draft.source.doc_id.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        let package = capture_library_item(
            draft.vault(),
            &draft.fixture.root.join("untitled"),
            draft.source.doc_id.0,
        );
        draft.write(draft.source, "Bản mới");
        let p = basic_preview(&draft.fixture, &package).unwrap();
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.items[0].kind, "doc");
        assert!(p.items[0].title.is_none());
        assert!(p.items[0].local_utc_ms.is_some() && p.items[0].incoming_utc_ms.is_some());
        assert!(p.items[0].take_incoming_allowed);
        assert_eq!(p.items[0].id, draft.source.doc_id.0);
        let job = draft
            .import(&package, keep.then_some(ImportDecision::KeepLocal))
            .unwrap();
        let report = draft.vault().job_status(job).unwrap().receipt.unwrap();
        let pending = report["unresolved_items"].as_array().unwrap();
        assert_eq!(pending.is_empty(), keep);
        if !keep {
            let key = format!(
                "doc_head:{}",
                json!({"context_id":draft.source.context_id.0,"doc_id":draft.source.doc_id.0})
            );
            assert!(pending.iter().any(|i| i["item_key"] == key), "{pending:?}");
        }
    }
}
