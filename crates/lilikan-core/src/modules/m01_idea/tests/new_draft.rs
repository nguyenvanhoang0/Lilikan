//! Nghiệm thu P-F38 ở lõi: bản thảo có sẵn chữ của ý, kèm nơi dùng, trong một giao dịch.
use serde_json::{Value, json};

use super::{sharing::share, *};
use crate::foundation::n3_editor::{DocKind, EdDocCreateReq, EdDocOpenReq, Editor, create_doc};

type Tallies = [i64; 5];

struct Desk {
    _dir: TempDir,
    vault: Vault,
    library: Uuid,
    story: StoryId,
}

impl Desk {
    fn new() -> Self {
        let (dir, vault, library, story) = fixture();
        Self {
            _dir: dir,
            vault,
            library,
            story,
        }
    }

    fn write(&self, op_id: OpId, idea: Uuid, scope: Uuid) -> Result<IdeaDraft, AppError> {
        draft_from_idea(&self.vault, op_id, idea, scope, NOW)
    }

    fn context(&self, scope: Uuid) -> ContextId {
        self.vault
            .read(
                DbFile::Workspace,
                |db| Ok(root_context(db, scope)?.unwrap()),
            )
            .unwrap()
    }

    fn open(&self, target: DocTarget) -> Value {
        let editor = Editor::new(self.vault.clone());
        editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: "main".into(),
                is_main_pane: true,
                workspace_key: None,
            })
            .unwrap()
            .content
    }

    /// Doc, revision, lượt dùng, sự kiện và quan hệ Dùng chung đang có.
    fn tallies(&self) -> Tallies {
        self.vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT (SELECT COUNT(*) FROM docs), (SELECT COUNT(*) FROM doc_revisions),
                            (SELECT COUNT(*) FROM idea_uses), (SELECT COUNT(*) FROM core_events),
                            (SELECT COUNT(*) FROM objects)",
                    [],
                    |row| {
                        Ok([
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                        ])
                    },
                )?)
            })
            .unwrap()
    }

    fn sql(&self, sql: &str) {
        self.vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(sql)?))
            .unwrap();
    }

    fn doc(&self, target: DocTarget) -> (String, String, String) {
        self.vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT title, doc_kind, language_tag FROM docs WHERE doc_id = ?1",
                    [target.doc_id.to_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )?)
            })
            .unwrap()
    }
}

fn texts(content: &Value) -> Vec<&str> {
    content["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["content"][0]["text"].as_str().unwrap_or_default())
        .collect()
}

fn ids(content: &Value) -> Vec<&str> {
    content["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["attrs"]["id"].as_str().unwrap())
        .collect()
}

// Nghiệm thu P-F38 ca 1, 2: bản thảo ở đúng nơi nhận, mang tên của ý; ý không tên thì bản thảo để trống tên.
#[test]
fn a_draft_opens_with_the_words_of_the_idea_where_it_is_asked_for() {
    let d = Desk::new();
    let titled = create(&d.vault, d.library, Some(" Lá thư\t"), BODY);
    let untitled = create(&d.vault, d.story.0, None, BODY);
    share(&d.vault, titled, d.story).unwrap();
    for (idea, scope, title) in [
        (titled, d.library, "Lá thư"),
        (titled, d.story.0, "Lá thư"),
        (untitled, d.story.0, ""),
    ] {
        let op = OpId::new();
        let made = d.write(op, idea, scope).unwrap();
        assert_eq!(made.target.context_id, d.context(scope));
        assert_eq!((made.target.doc_id.0, made.use_id), (op.0, op.0));
        assert_eq!(
            d.doc(made.target),
            (title.into(), "prose".into(), "vi".into())
        );
        assert_eq!(
            texts(&d.open(made.target)),
            BODY.lines().collect::<Vec<_>>()
        );
        let uses = list_idea_uses(&d.vault, idea).unwrap();
        let last = uses.iter().find(|item| item.id == made.use_id).unwrap();
        assert_eq!((last.target_id, last.target_kind.as_str()), (op.0, "doc"));
        assert_eq!((last.use_code.as_str(), last.was_used), ("planned", false));
    }
}

// Nghiệm thu P-F38 ca 3, Bất biến 2: giữ đoạn và định dạng, ID đoạn mới; sửa bản thảo không chạm tới ý.
#[test]
fn formatting_survives_with_new_paragraph_ids_and_the_idea_stays_alone() {
    let d = Desk::new();
    let idea = create(&d.vault, d.library, None, BODY);
    let source = d
        .vault
        .read(DbFile::Workspace, |db| {
            Ok(DocTarget {
                context_id: root_context(db, d.library)?.unwrap(),
                doc_id: idea_target(db, idea)?.doc_id.unwrap(),
            })
        })
        .unwrap();
    let formatted = json!({"type": "doc", "content": [
        {"type": "paragraph", "attrs": {"id": "first"}, "content": [
            {"type": "text", "text": "Hạnh giấu ", "marks": [{"type": "bold"}]},
            {"type": "text", "text": "lá thư", "marks": [{"type": "italic"}]}]},
        {"type": "paragraph", "attrs": {"id": "empty"}},
        {"type": "paragraph", "attrs": {"id": "last"}, "content": [
            {"type": "text", "text": "trong mái chèo"}]}]});
    d.vault
        .write(DbFile::Workspace, |tx| {
            let revision = body::read(tx, source)?.revision_id;
            body::save(
                tx,
                source,
                OpId::new(),
                revision,
                formatted.clone(),
                &[],
                NOW,
            )
        })
        .unwrap();

    let made = d.write(OpId::new(), idea, d.library).unwrap();
    let mut content = d.open(made.target);
    let renewed: Vec<String> = ids(&content).into_iter().map(str::to_owned).collect();
    assert_eq!(renewed.len(), 3);
    for (index, id) in renewed.iter().enumerate() {
        assert!(Uuid::parse_str(id).is_ok());
        assert!(!renewed[..index].contains(id));
    }
    for (block, id) in content["content"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(["first", "empty", "last"])
    {
        block["attrs"]["id"] = json!(id);
    }
    assert_eq!(content, formatted);

    let second = d.write(OpId::new(), idea, d.library).unwrap();
    assert!(
        ids(&d.open(second.target))
            .iter()
            .all(|id| !renewed.iter().any(|known| known == id))
    );
    type_into(&d, made.target, "Chữ mới của bản thảo");
    let kept = d
        .vault
        .read(DbFile::Workspace, |db| Ok(body::read(db, source)?.content))
        .unwrap();
    assert_eq!(kept, formatted);
    assert_eq!(
        texts(&d.open(second.target)),
        ["Hạnh giấu ", "", "trong mái chèo"]
    );
}

fn type_into(d: &Desk, target: DocTarget, text: &str) {
    use crate::foundation::n3_editor::{EdDocSaveReq, SaveKind};
    let editor = Editor::new(d.vault.clone());
    let edit_token = editor.acquire_edit_rights(target, "main").unwrap();
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "main".into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "main".into(),
            edit_token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Auto,
            content: json!({"type": "doc", "content": [
                {"type": "paragraph", "attrs": {"id": "typed"},
                 "content": [{"type": "text", "text": text}]}]}),
        })
        .unwrap();
}

// Nghiệm thu P-F38 ca 4, 5: mỗi lượt bấm là một bản thảo mới, không dùng lại bản trống đang có.
#[test]
fn every_press_adds_a_draft_and_leaves_the_blank_one_blank() {
    let d = Desk::new();
    let idea = create(&d.vault, d.library, None, BODY);
    let context_id = d.context(d.library);
    let blank = d
        .vault
        .write(DbFile::Workspace, |tx| {
            create_doc(
                tx,
                EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id,
                    volume_id: None,
                    title: String::new(),
                    doc_kind: DocKind::Prose,
                    language_tag: String::new(),
                },
            )
        })
        .unwrap()
        .doc_id;
    let made = [(); 2].map(|()| d.write(OpId::new(), idea, d.library).unwrap().target);
    assert_ne!(made[0], made[1]);
    assert!(made.iter().all(|target| target.doc_id != blank));
    assert_eq!(
        texts(&d.open(DocTarget {
            context_id,
            doc_id: blank
        })),
        [""]
    );
    assert_eq!(summarize_idea_uses(&d.vault, idea).unwrap().planned, 2);
}

// Nghiệm thu P-F38 ca 6: gửi lại cho kết quả cũ, cả khi tác giả đã gõ tiếp; khác ý, nơi nhận hay lệnh thì từ chối.
#[test]
fn a_resend_returns_the_first_draft_and_never_overwrites_it() {
    let d = Desk::new();
    let idea = create(&d.vault, d.library, None, BODY);
    let other = create(&d.vault, d.library, None, BODY);
    share(&d.vault, idea, d.story).unwrap();
    let op = OpId::new();
    let made = d.write(op, idea, d.library).unwrap();
    type_into(&d, made.target, "Đã gõ tiếp");
    let before = d.tallies();
    assert_eq!(d.write(op, idea, d.library).unwrap(), made);
    for (idea, scope) in [
        (other, d.library),
        (idea, d.story.0),
        (idea, Uuid::new_v4()),
    ] {
        assert_eq!(d.write(op, idea, scope).unwrap_err().code, "conflict.state");
    }
    assert_eq!(texts(&d.open(made.target)), ["Đã gõ tiếp"]);

    // `op_id` của lệnh tạo bản thảo và lệnh gắn nơi dùng không được nhận là lượt của lệnh này.
    let taken = d
        .vault
        .write(DbFile::Workspace, |tx| super::m17::draft(tx, d.library))
        .unwrap();
    assert_eq!(
        d.write(OpId(taken), idea, d.library).unwrap_err().code,
        "conflict.state"
    );
    let attached = attach_idea_use(&d.vault, OpId::new(), idea, taken, NOW).unwrap();
    assert_eq!(
        d.write(OpId(attached), idea, d.library).unwrap_err().code,
        "conflict.state"
    );
    let after = d.tallies();
    assert_eq!([after[0], after[2]], [before[0] + 1, before[2] + 1]);
}

// Nghiệm thu P-F38 ca 6, Bất biến 1: ngắt ở từng bước ghi thì không còn gì; thử lại cùng `op_id` thì đủ cả.
#[test]
fn an_interruption_at_any_step_leaves_nothing_behind() {
    let d = Desk::new();
    let idea = create(&d.vault, d.library, None, BODY);
    let op = OpId::new();
    let before = d.tallies();
    for cut in [
        // Đã tạo Doc trắng, chưa có chữ.
        "BEFORE INSERT ON core_events WHEN NEW.event_kind = 'doc.saved'",
        // Đã có chữ, chưa ghi nơi dùng.
        "BEFORE INSERT ON idea_uses",
        // Đã ghi nơi dùng.
        "AFTER INSERT ON idea_uses",
        "BEFORE INSERT ON core_events WHEN NEW.event_kind = 'idea.changed'",
    ] {
        d.sql(&format!(
            "CREATE TRIGGER cut {cut} BEGIN SELECT RAISE(ABORT, 'cut'); END"
        ));
        assert_eq!(
            d.write(op, idea, d.library).unwrap_err().code,
            "db.integrity",
            "{cut}"
        );
        d.sql("DROP TRIGGER cut");
        assert_eq!(d.tallies(), before, "{cut}");
    }
    let made = d.write(op, idea, d.library).unwrap();
    assert_eq!(texts(&d.open(made.target)).len(), 2);
    let uses = list_idea_uses(&d.vault, idea).unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!(uses[0].use_code, "planned");
}

// Nghiệm thu P-F38, Hợp đồng và ca 7: chỉ nhận nơi của ý hay Truyện đang dùng ý, không tự thêm Dùng chung.
#[test]
fn refuses_other_places_and_ideas_that_cannot_be_used() {
    let d = Desk::new();
    let idea = create(&d.vault, d.library, None, BODY);
    let owned = create(&d.vault, d.story.0, None, BODY);
    let refused = |idea, scope, code: &str| {
        let before = d.tallies();
        assert_eq!(d.write(OpId::new(), idea, scope).unwrap_err().code, code);
        assert_eq!(d.tallies(), before);
    };
    refused(idea, d.story.0, "input.invalid");
    refused(owned, d.library, "input.invalid");
    refused(idea, Uuid::new_v4(), "input.invalid");
    refused(Uuid::new_v4(), d.library, "notfound.object");
    assert!(list_ideas(&d.vault, page(d.story.0)).unwrap().len() == 1);

    share(&d.vault, idea, d.story).unwrap();
    set_quick(&d.vault, ScopeTarget::Story(d.story), false);
    refused(idea, d.story.0, "module.off");
    d.write(OpId::new(), idea, d.library).unwrap();

    let old = create(&d.vault, d.library, Some("Ý cũ"), BODY);
    d.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE ideas SET body_doc_id = NULL WHERE idea_id = ?1",
                [old.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    refused(old, d.library, "conflict.state");

    let operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: idea,
        reason: None,
        now: NOW,
    };
    archive_idea(&d.vault, &operation).unwrap();
    refused(idea, d.library, "conflict.state");
}
