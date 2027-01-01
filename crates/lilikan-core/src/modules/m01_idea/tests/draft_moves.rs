//! Nghiệm thu P-G75: phần lõi không dựng được qua lệnh (điểm ngắt, neo, dữ liệu mô-đun khác).
use std::num::NonZeroUsize;

use super::{m17::draft, *};
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::{
        n2_library::{
            DraftMove, DraftMoveHook, LibDraftMoveReq, LibDraftsMoveReq, LibDraftsMoveUndoReq,
            lib_draft_move, lib_drafts_move, lib_drafts_move_undo,
        },
        n3_editor::{
            EdDocOpenReq, Editor,
            anchor::{self, AnchorRange, Boundary},
        },
    },
};

const HOOKS: &[&dyn DraftMoveHook] = &[&IdeaDraftMoves];

struct Desk {
    _dir: TempDir,
    vault: Vault,
    editor: Editor,
    library: Uuid,
    story: StoryId,
    shelf: ContextId,
    context: ContextId,
}

impl Desk {
    fn new() -> Self {
        let (dir, vault, library, story) = fixture();
        let [shelf, context] = [library, story.0].map(|scope| {
            vault
                .read(DbFile::Workspace, |db| root_context(db, scope))
                .unwrap()
                .unwrap()
        });
        Self {
            editor: Editor::new(vault.clone()),
            _dir: dir,
            vault,
            library,
            story,
            shelf,
            context,
        }
    }

    fn draft(&self) -> Uuid {
        self.vault
            .write(DbFile::Workspace, |tx| draft(tx, self.library))
            .unwrap()
    }

    fn linked(&self, doc: Uuid) -> (Uuid, Uuid) {
        let idea = create(&self.vault, self.library, None, BODY);
        let link = attach_idea_use(&self.vault, OpId::new(), idea, doc, NOW).unwrap();
        (idea, link)
    }

    fn req(&self, docs: &[Uuid]) -> LibDraftsMoveReq {
        LibDraftsMoveReq {
            op_id: OpId::new(),
            from_context_id: self.shelf,
            story_id: self.story,
            volume_id: None,
            moves: docs
                .iter()
                .map(|doc| DraftMove {
                    doc_id: DocId(*doc),
                    before_doc_id: None,
                })
                .collect(),
        }
    }

    /// Lượt dùng, dùng chung, và ngày giờ của ý: mọi thứ lượt dời có thể làm hỏng.
    fn rows(&self) -> Vec<String> {
        self.vault
            .read(DbFile::Workspace, |db| {
                let mut all = db.prepare(
                    "SELECT 'use ' || hex(use_id) || hex(idea_id) || hex(context_id) || hex(target_id)
                            || use_code || created_utc_ms || '/' || coalesce(detached_utc_ms, '-')
                            || coalesce(hex(anchor_id), '-') || coalesce(binding_no, '-')
                     FROM idea_uses
                     UNION ALL SELECT 'share ' || hex(using_scope_id) || hex(object_id) || added_utc_ms
                     FROM scope_shared_refs
                     UNION ALL SELECT 'idea ' || hex(idea_id) || lifecycle_code || updated_utc_ms
                     FROM ideas
                     UNION ALL SELECT 'head ' || hex(context_id) || hex(doc_id) FROM doc_heads
                     ORDER BY 1",
                )?;
                Ok(all
                    .query_map([], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?)
            })
            .unwrap()
    }
}

// Ca 6: ngắt sau khi ý đã chuyển mà chưa chốt thì không còn gì của lượt; gửi lại ra một kết quả.
#[test]
fn case_06_an_interrupted_move_leaves_nothing_and_a_retry_changes_nothing() {
    let d = Desk::new();
    let docs = [d.draft(), d.draft()];
    for doc in docs {
        d.linked(doc);
    }
    let stopped = |point, run: &dyn Fn() -> Result<(), AppError>| {
        let before = d.rows();
        let (result, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], run).unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), point));
        assert_eq!(d.rows(), before);
    };
    let one = LibDraftMoveReq {
        op_id: OpId::new(),
        doc_id: DocId(docs[0]),
        from_context_id: d.shelf,
        story_id: d.story,
        volume_id: None,
    };
    stopped("n2.draft_move.before_commit", &|| {
        lib_draft_move(&d.editor, one, 200, HOOKS).map(|_| ())
    });

    let start = d.rows();
    let req = d.req(&docs);
    let run = || lib_drafts_move(&d.editor, req.clone(), 200, HOOKS);
    stopped("n2.drafts_move.before_commit", &|| run().map(|_| ()));
    let moved = run().unwrap();
    let after = d.rows();
    assert_ne!(after, start);
    assert_eq!(run().unwrap(), moved);
    assert_eq!(d.rows(), after);

    let undo = LibDraftsMoveUndoReq {
        op_id: OpId::new(),
        move_op_id: req.op_id,
    };
    let run = || lib_drafts_move_undo(&d.editor, undo, 300, HOOKS).map(|_| ());
    stopped("n2.drafts_move_undo.before_commit", &run);
    run().unwrap();
    assert_eq!(d.rows(), start);
    run().unwrap();
    assert_eq!(d.rows(), start);
}

// Ca 7: lượt gắn vào đoạn. Lệnh gắn theo đoạn chưa có nên dựng sẵn dòng có neo.
#[test]
fn case_07_a_paragraph_link_keeps_its_anchor() {
    let d = Desk::new();
    let doc = d.draft();
    let (_, link) = d.linked(doc);
    let source = DocTarget {
        context_id: d.shelf,
        doc_id: DocId(doc),
    };
    let opened = d
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: source,
            pane_id: "main".into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap();
    let paragraph_id = opened.content["content"][0]["attrs"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let anchor_id = d
        .vault
        .write(DbFile::Workspace, |tx| {
            let edge = || Boundary {
                paragraph_id: paragraph_id.clone(),
                offset: 0,
            };
            let range = AnchorRange {
                revision_id: opened.revision_id,
                start: edge(),
                end: edge(),
            };
            let id = anchor::create(tx, source, "idea_use", "m01_idea", &range, NOW)?;
            tx.execute(
                "UPDATE idea_uses SET anchor_id = ?2, binding_no = 1 WHERE use_id = ?1",
                params![link.as_bytes(), id.as_bytes()],
            )?;
            Ok(id)
        })
        .unwrap();
    // Ngữ cảnh của lượt dùng, của neo, và đoạn neo đang trỏ.
    let place = || {
        d.vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT u.context_id, a.context_id, a.doc_id, u.binding_no
                     FROM idea_uses u JOIN text_anchors a USING (anchor_id)
                     JOIN anchor_revisions r ON r.anchor_id = u.anchor_id AND r.binding_no = u.binding_no
                     WHERE u.use_id = ?1 AND u.anchor_id = ?2",
                    params![link.as_bytes(), anchor_id.as_bytes()],
                    |row| {
                        Ok((
                            ContextId::from_bytes(row.get(0)?),
                            ContextId::from_bytes(row.get(1)?),
                            Uuid::from_bytes(row.get(2)?),
                            row.get::<_, i64>(3)?,
                        ))
                    },
                )?)
            })
            .unwrap()
    };
    let req = d.req(&[doc]);
    lib_drafts_move(&d.editor, req.clone(), 200, HOOKS).unwrap();
    assert_eq!(place(), (d.context, d.context, doc, 1));
    let undo = LibDraftsMoveUndoReq {
        op_id: OpId::new(),
        move_op_id: req.op_id,
    };
    lib_drafts_move_undo(&d.editor, undo, 300, HOOKS).unwrap();
    assert_eq!(place(), (d.shelf, d.shelf, doc, 1));
}

// Ca 9: còn dữ liệu của mô-đun chưa có điểm nối thì từ chối, chỉ nêu mô-đun đó.
#[test]
fn case_09_other_modules_still_block_and_ideas_are_not_named() {
    let d = Desk::new();
    let doc = d.draft();
    d.linked(doc);
    let raw = Connection::open(d._dir.0.join("workspace/workspace.sqlite3")).unwrap();
    raw.pragma_update(None, "foreign_keys", false).unwrap();
    raw.execute(
        "INSERT INTO wiki_suggestion_marks (context_id, doc_id, suggestion_key, mark)
         VALUES (?1, ?2, 'k', 'later')",
        params![d.shelf.to_bytes(), doc.as_bytes()],
    )
    .unwrap();
    let before = d.rows();
    let req = LibDraftMoveReq {
        op_id: OpId::new(),
        doc_id: DocId(doc),
        from_context_id: d.shelf,
        story_id: d.story,
        volume_id: None,
    };
    let error = lib_draft_move(&d.editor, req, 200, HOOKS).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let named: Vec<_> = error.fields.unwrap().into_iter().map(|f| f.field).collect();
    assert_eq!(named, ["m02_wiki"]);
    let error = lib_drafts_move(&d.editor, d.req(&[doc]), 200, HOOKS).unwrap_err();
    assert_eq!(error.fields.unwrap()[0].reason_key, "in_use");
    assert_eq!(d.rows(), before);
}
