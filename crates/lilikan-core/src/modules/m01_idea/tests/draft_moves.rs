//! Nghiệm thu P-G75: phần lõi không dựng được qua lệnh (điểm ngắt, neo, dữ liệu mô-đun khác).
use std::{
    num::NonZeroUsize,
    path::{Path, PathBuf},
};

use super::{
    m17::draft,
    package::{backup, capture_codecs, restore_codecs},
    *,
};
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::{
        n1_vault::{
            import::{
                ImportDecision, ImportRequest, stage_import_package, vault_import,
                vault_import_preview,
            },
            package::PackageScope,
        },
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

fn package(d: &Desk) -> (TempDir, PathBuf) {
    d.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT OR IGNORE INTO vault_info
                 (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, 1, 1, 'test')",
                [Uuid::new_v4().as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let path = backup(&d.vault, &out.0, PackageScope::Library).unwrap();
    (out, path)
}

/// Các ý mà lượt nhập hỏi.
fn asked(d: &Desk, path: &Path) -> Vec<Uuid> {
    vault_import_preview(&d.vault, path, &capture_codecs(), &restore_codecs())
        .unwrap()
        .items
        .iter()
        .filter(|item| item.kind == "idea")
        .map(|item| item.id)
        .collect()
}

fn take(d: &Desk, path: &Path, decisions: &[(Uuid, ImportDecision)]) {
    let codecs = restore_codecs();
    let staged = stage_import_package(&d.vault, path, Uuid::new_v4(), &codecs).unwrap();
    let request = ImportRequest {
        decisions: decisions.iter().copied().collect(),
        ..ImportRequest::default()
    };
    let receipt = vault_import(&d.vault, staged, &codecs, &request)
        .unwrap()
        .status
        .receipt
        .unwrap();
    assert_eq!(receipt["unresolved_items"], serde_json::json!([]));
}

fn rename(d: &Desk, idea: Uuid) {
    d.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE ideas SET title = 'Tên ở máy này' WHERE idea_id = ?1",
                [idea.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
}

/// Nơi của từng lượt dùng ở bài, và số ý Truyện đang dùng chung.
fn uses(d: &Desk, doc: Uuid) -> (Vec<ContextId>, i64) {
    d.vault
        .read(DbFile::Workspace, |db| {
            let contexts = db
                .prepare("SELECT context_id FROM idea_uses WHERE target_id = ?1")?
                .query_map([doc.as_bytes()], |row| {
                    row.get(0).map(ContextId::from_bytes)
                })?
                .collect::<Result<_, _>>()?;
            let shared = db.query_row("SELECT count(*) FROM scope_shared_refs", [], |row| {
                row.get(0)
            })?;
            Ok((contexts, shared))
        })
        .unwrap()
}

// Nghiệm thu P-G90 ca 12: xuất gói, đưa nháp có mười ý vào Truyện, nhập lại gói cũ; và chiều ngược lại.
#[test]
fn an_older_package_does_not_pull_ideas_back() {
    let d = Desk::new();
    let doc = d.draft();
    let ideas: Vec<_> = (0..10).map(|_| d.linked(doc).0).collect();
    let (_before, in_library) = package(&d);
    let req = d.req(&[doc]);
    lib_drafts_move(&d.editor, req.clone(), 200, HOOKS).unwrap();
    assert!(asked(&d, &in_library).is_empty());
    rename(&d, ideas[0]);
    assert_eq!(asked(&d, &in_library), [ideas[0]]);
    take(
        &d,
        &in_library,
        &[
            (ideas[0], ImportDecision::TakeIncoming),
            (doc, ImportDecision::KeepLocal),
        ],
    );
    assert_eq!(uses(&d, doc), (vec![d.context; 10], 10));
    assert!(asked(&d, &in_library).is_empty());

    let own = create(&d.vault, d.story.0, None, "Ý của Truyện");
    let link = attach_idea_use(&d.vault, OpId::new(), own, doc, NOW).unwrap();
    let (_after, in_story) = package(&d);
    detach_idea_use(&d.vault, OpId::new(), link, NOW + 1).unwrap();
    let undo = LibDraftsMoveUndoReq {
        op_id: OpId::new(),
        move_op_id: req.op_id,
    };
    lib_drafts_move_undo(&d.editor, undo, 300, HOOKS).unwrap();
    // Chỉ ý của Truyện vừa bị gỡ sau khi xuất gói là thật sự khác.
    assert_eq!(asked(&d, &in_story), [own]);
    rename(&d, ideas[1]);
    take(
        &d,
        &in_story,
        &[
            (ideas[1], ImportDecision::TakeIncoming),
            (own, ImportDecision::TakeIncoming),
            (doc, ImportDecision::KeepLocal),
        ],
    );
    let (contexts, _) = uses(&d, doc);
    assert_eq!(contexts.iter().filter(|at| **at == d.shelf).count(), 10);
    // Lượt đã gỡ của ý thuộc Truyện ở lại lịch sử của Truyện.
    assert_eq!(contexts.iter().filter(|at| **at == d.context).count(), 1);
}

// Ca 12 kề bên: ý mới gắn ở máy kia khi nháp ở đây đã vào Truyện thì vào đúng Truyện và được dùng chung.
#[test]
fn a_new_idea_of_the_package_follows_the_moved_draft() {
    let d = Desk::new();
    let doc = d.draft();
    let (idea, _) = d.linked(doc);
    let (_out, path) = package(&d);
    d.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM idea_uses WHERE idea_id = ?1",
                [idea.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    lib_drafts_move(&d.editor, d.req(&[doc]), 200, HOOKS).unwrap();
    assert_eq!(uses(&d, doc), (vec![], 0));
    assert_eq!(asked(&d, &path), [idea]);
    take(
        &d,
        &path,
        &[
            (idea, ImportDecision::TakeIncoming),
            (doc, ImportDecision::KeepLocal),
        ],
    );
    assert_eq!(uses(&d, doc), (vec![d.context], 1));
}
