//! Nghiệm thu P-G44: hoàn tác «Tạo Chương từ bản thảo». Mã cũ chưa có lệnh này.
use std::num::NonZeroUsize;

use super::{
    archive_commands::{back, save},
    draft_copy::{Desk, every_table, state},
    *,
};
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n2_library::{
        ChapterSplitPoint, DraftMove, DraftReferenceHook, LibChapterMoveReq, LibChapterSplitReq,
        LibChapterSplitUndoReq, LibChapterUpdateReq, LibDraftToChapterUndoReq,
        LibDraftToChapterUndoRes, LibDraftsMoveReq, LibDraftsMoveUndoReq, NarrativeKind,
        VolumeDeleteMode, lib_chapter_move, lib_chapter_split, lib_chapter_split_undo,
        lib_chapter_update, lib_draft_to_chapter_undo, lib_drafts_move, lib_drafts_move_undo,
    },
};

impl Desk {
    /// Đưa bản thảo thành Chương đứng đầu chỗ chứa `volume`.
    fn promote(&self, doc: DocId, volume: Option<VolumeId>, after: Option<ChapterId>) -> OpId {
        let req = LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id: self.context,
            doc_id: doc,
            volume_id: volume,
            after_chapter_id: after,
        };
        lib_draft_to_chapter(self.v(), req, 20).unwrap();
        req.op_id
    }

    fn demote(&self, target: OpId) -> Result<LibDraftToChapterUndoRes, AppError> {
        demote_as(self.v(), OpId::new(), target, &[])
    }

    fn shift(&self, volume: Option<VolumeId>, moves: &[(DocId, Option<DocId>)]) -> OpId {
        let req = LibDraftsMoveReq {
            op_id: OpId::new(),
            from_context_id: self.context,
            story_id: self.story,
            volume_id: volume,
            moves: moves
                .iter()
                .map(|&(doc_id, before_doc_id)| DraftMove {
                    doc_id,
                    before_doc_id,
                })
                .collect(),
        };
        let op = req.op_id;
        lib_drafts_move(&self.editor(), req, 21, &[]).unwrap();
        op
    }

    fn place(&self, doc: DocId) -> Option<(Option<VolumeId>, String)> {
        draft_placement(self.v(), self.context, doc)
    }

    fn set_key(&self, doc: DocId, key: &str) {
        self.execute(
            "UPDATE doc_placements SET sort_key = ?1 WHERE doc_id = ?2",
            params![key, doc.to_bytes()],
        );
    }
}

fn demote_as(
    vault: &Vault,
    op_id: OpId,
    target_op_id: OpId,
    narrative: &[&dyn NarrativeChangeHook],
) -> Result<LibDraftToChapterUndoRes, AppError> {
    let req = LibDraftToChapterUndoReq {
        op_id,
        target_op_id,
    };
    lib_draft_to_chapter_undo(vault, req, 30, narrative, &[])
}

struct Told(std::cell::RefCell<Vec<NarrativeKind>>);

impl NarrativeChangeHook for Told {
    fn apply(&self, _: &Transaction<'_>, change: &NarrativeChange) -> Result<(), AppError> {
        self.0.borrow_mut().push(change.kind.clone());
        Ok(())
    }
}

// Ca 9, 10: Chương chen giữa mất đi, các Chương sau về số cũ; bản thảo về đúng Quyển, khóa, tên, kèm chữ đã
// viết thêm ở Chương. Gửi lại không ghi thêm.
#[test]
fn case_09_10_returns_the_draft_with_its_new_text() {
    let mut d = Desk::new();
    let first = chapters(d.v(), d.story, None)[0].chapter_id;
    for _ in 0..3 {
        chapter(d.v(), d.story, Some(d.volume));
    }
    let docs: Vec<_> = ["Một", "Hai", "Ba"]
        .iter()
        .map(|title| create_draft(d.v(), d.context, Some(d.volume), title))
        .collect();
    let before = chapters(d.v(), d.story, None);
    let (order, place) = (d.order(Some(d.volume)), d.place(docs[1]));

    let op = d.promote(docs[1], Some(d.volume), Some(first));
    let middle = chapters(d.v(), d.story, None);
    assert_eq!((middle.len(), middle[2].chapter_no), (5, Some(3)));
    save_draft_with_resume(d.v(), d.context, docs[1], "Viết thêm ở Chương");

    let told = Told(Default::default());
    let undo = OpId::new();
    let res = demote_as(d.v(), undo, op, &[&told]).unwrap();
    d.test.reopen();
    assert_eq!(
        res,
        LibDraftToChapterUndoRes {
            context_id: d.context,
            doc_id: docs[1],
            volume_id: Some(d.volume)
        }
    );
    assert_eq!(
        told.0.take(),
        [NarrativeKind::Archived(vec![ChapterId(op.0)])]
    );
    assert_eq!(chapters(d.v(), d.story, None), before);
    assert_eq!(d.order(Some(d.volume)), order);
    assert_eq!(d.place(docs[1]), place);
    let listed = list_drafts(d.v(), d.context, Some(d.volume));
    let back = listed.iter().find(|draft| draft.doc_id == docs[1]).unwrap();
    assert_eq!(
        (back.title.as_str(), back.first_line.as_str()),
        ("Hai", "Viết thêm ở Chương")
    );
    assert_eq!(
        d.v().read_object(op.0).unwrap().unwrap().lifecycle,
        "purged_stub"
    );

    let rows = every_table(d.v());
    assert_eq!(demote_as(d.v(), undo, op, &[]).unwrap(), res);
    assert_eq!(every_table(d.v()), rows);
    assert_eq!(d.refused(|| d.demote(op)), state(&[]));
    assert_eq!(d.refused(|| demote_as(d.v(), undo, undo, &[])), state(&[]));
    // Tạo lại được Chương từ chính bản thảo đó, rồi lại hoàn tác được.
    let again = d.promote(docs[1], Some(d.volume), Some(first));
    d.demote(again).unwrap();
    assert_eq!(chapters(d.v(), d.story, None), before);
}

// Ca 9, kề bên: bản thảo chưa từng xếp, ở ngoài Quyển, về đúng giữa các bản kề chứ không xuống cuối.
#[test]
fn case_09_returns_a_draft_that_was_never_placed() {
    let d = Desk::new();
    for title in ["Một", "Hai", "Ba"] {
        create_draft(d.v(), d.context, None, title);
    }
    let order = d.order(None);
    let op = d.promote(order[1], None, None);
    assert_eq!(d.order(None), [order[0], order[2]]);
    d.demote(op).unwrap();
    assert_eq!(d.order(None), order);
}

// Ca 9b: sau khi tạo Chương, chỗ chứa bị cấp lại khóa và xếp lại. Trên mã cũ `draft_order` bỏ qua lượt tạo Chương nên
// khóa cũ không được đổi theo và bản thảo về sai chỗ.
#[test]
fn case_09b_finds_its_place_after_keys_were_renewed() {
    let d = Desk::new();
    let docs: Vec<_> = (0..5)
        .map(|n| create_draft(d.v(), d.context, Some(d.volume), &format!("Nháp {n}")))
        .collect();
    let op = d.promote(docs[2], None, None);
    // Hai bản trùng khóa buộc lượt dời kế cấp lại khóa cho cả chỗ chứa.
    let key = d.place(docs[0]).unwrap().1;
    d.set_key(docs[1], &key);
    let order = d.order(Some(d.volume));
    d.shift(Some(d.volume), &[(docs[4], Some(order[0]))]);
    d.demote(op).unwrap();
    assert_eq!(
        d.order(Some(d.volume)),
        [docs[4], order[0], order[1], docs[2], docs[3]]
    );
}

// Ca 9b: khóa cũ đã có bản khác giữ thì đứng ngay trước bản đó.
#[test]
fn case_09b_stands_before_the_draft_holding_its_key() {
    let d = Desk::new();
    let docs: Vec<_> = (0..4)
        .map(|n| create_draft(d.v(), d.context, Some(d.volume), &format!("Nháp {n}")))
        .collect();
    let key = d.place(docs[1]).unwrap().1;
    let op = d.promote(docs[1], None, None);
    d.set_key(docs[3], &key);
    d.demote(op).unwrap();
    assert_eq!(
        d.order(Some(d.volume)),
        [docs[0], docs[1], docs[3], docs[2]]
    );
}

// Ca 9b, kề bên: lượt dời trước lúc tạo Chương vẫn hoàn tác được sau khi bản thảo trở về.
#[test]
fn case_09b_keeps_the_earlier_move_undoable() {
    let d = Desk::new();
    let docs: Vec<_> = (0..3)
        .map(|n| create_draft(d.v(), d.context, Some(d.volume), &format!("Nháp {n}")))
        .collect();
    let moved = d.shift(None, &[(docs[1], None)]);
    let op = d.promote(docs[1], None, None);
    d.demote(op).unwrap();
    let req = LibDraftsMoveUndoReq {
        op_id: OpId::new(),
        move_op_id: moved,
    };
    lib_drafts_move_undo(&d.editor(), req, 31, &[]).unwrap();
    assert_eq!(d.order(Some(d.volume)), docs);
}

// Ca 9c: Quyển cũ đã xóa hay ở Lưu trữ.
#[test]
fn case_09c_needs_the_former_volume() {
    for mode in [VolumeDeleteMode::MoveToStory, VolumeDeleteMode::Archive] {
        let d = Desk::new();
        let doc = create_draft(d.v(), d.context, Some(d.volume), "Trong Quyển");
        let op = d.promote(doc, None, None);
        lib_volume_delete(d.v(), delete_req(d.story, d.volume, Some(mode)), 25).unwrap();
        assert_eq!(d.refused(|| d.demote(op)), state(&["volume_gone"]));
    }
}

fn label(d: &Desk, chapter: OpId, stage: &str, revoked: Option<i64>) {
    d.execute(
        "INSERT INTO work_progress (progress_id, context_id, chapter_id, language_tag, stage_code, doc_id,
                                    revision_id, confirmed_utc_ms, revoked_utc_ms)
         SELECT ?1, c.context_id, c.chapter_id, 'vi', ?2, c.doc_id, h.working_revision_id, 22, ?3
         FROM chapter_docs c JOIN doc_heads h USING (context_id, doc_id) WHERE c.chapter_id = ?4",
        params![
            Uuid::new_v4().as_bytes(),
            stage,
            revoked,
            chapter.to_bytes()
        ],
    );
}

fn add_doc(d: &Desk, chapter: OpId, role: &str) {
    let doc = create_draft(d.v(), d.context, Some(d.volume), "Thêm sau");
    d.execute(
        "DELETE FROM doc_placements WHERE doc_id = ?1",
        [doc.to_bytes()],
    );
    d.execute(
        "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code, position)
         VALUES (?1, ?2, ?3, ?4, 1)",
        params![
            d.context.to_bytes(),
            chapter.to_bytes(),
            doc.to_bytes(),
            role
        ],
    );
}

fn set_main(d: &Desk, doc: DocId, auto: bool) {
    d.execute(
        "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
         VALUES (x'0000000000000000000000000000aaaa', 'doc_version', 'n4', ?1, 22, 22)",
        [d.story.to_bytes()],
    );
    for sql in [
        "INSERT INTO doc_versions (version_id, doc_id, version_no, created_utc_ms)
         VALUES (x'0000000000000000000000000000aaaa', ?1, 2, 22)",
        "INSERT INTO doc_revisions (revision_id, doc_id, version_id, context_id, content_key, save_kind,
                                    saved_utc_ms, write_seq)
         SELECT x'0000000000000000000000000000bbbb', doc_id, x'0000000000000000000000000000aaaa', context_id,
                content_key, 'manual', 22, 999 FROM doc_revisions WHERE doc_id = ?1 LIMIT 1",
        "INSERT INTO doc_version_tips SELECT context_id, doc_id, x'0000000000000000000000000000aaaa',
                x'0000000000000000000000000000bbbb' FROM doc_heads WHERE doc_id = ?1",
    ] {
        d.execute(sql, [doc.to_bytes()]);
    }
    d.execute(
        "UPDATE doc_heads SET main_version_id = x'0000000000000000000000000000aaaa', main_auto = ?2
         WHERE doc_id = ?1",
        params![doc.to_bytes(), auto],
    );
}

/// Chia Chương của `doc` giữa «Nước» và « lên».
fn split(d: &Desk, doc: DocId) -> OpId {
    let expected_rev = d
        .v()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
                params![d.context.to_bytes(), doc.to_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let req = LibChapterSplitReq {
        op_id: OpId::new(),
        point: ChapterSplitPoint {
            context_id: d.context,
            doc_id: doc,
            expected_rev,
            paragraph_id: "p1".into(),
            offset: 4,
        },
    };
    lib_chapter_split(&d.editor(), &req, 22, &[], &[]).unwrap();
    req.op_id
}

type Change = fn(&Desk, OpId, DocId);

// Ca 11, 11b, 12: mỗi điều tác giả đã làm với Chương giữ nó lại, nêu đúng lý do, không đổi hàng nào.
#[test]
fn case_11_12_keeps_a_chapter_that_was_used() {
    let cases: [(&str, &[&str], Change); 15] = [
        ("dời", &["moved"], |d, op, _| {
            let req = LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: d.story,
                context_id: None,
                chapter_id: ChapterId(op.0),
                volume_id: Some(d.volume),
                before_chapter_id: None,
            };
            lib_chapter_move(d.v(), req, 22).unwrap();
        }),
        ("đổi tên", &["renamed"], |d, op, _| {
            let req = LibChapterUpdateReq {
                op_id: OpId::new(),
                story_id: d.story,
                chapter_id: ChapterId(op.0),
                title: Some("Tên mới".into()),
            };
            lib_chapter_update(d.v(), req, 22).unwrap();
        }),
        ("lưu trữ", &["archived"], |d, op, _| {
            save(d.v(), op.0).unwrap()
        }),
        ("đổi loại", &["kind_set"], |d, op, _| {
            d.execute(
                "INSERT INTO chapter_kinds (story_id, kind_id, name) VALUES (?1, 'side', 'Ngoại truyện')
                 ON CONFLICT DO NOTHING",
                [d.story.to_bytes()],
            );
            d.execute(
                "UPDATE chapters SET kind_id = 'side' WHERE chapter_id = ?1",
                [op.to_bytes()],
            );
        }),
        ("chia", &["split"], |d, _, doc| {
            split(d, doc);
        }),
        ("xong nháp", &["stage_set"], |d, op, _| {
            label(d, op, "draft_done", None)
        }),
        ("ghi chú Chương", &["has_notes"], |d, op, _| {
            d.execute(
                "INSERT INTO chapter_notes (note_id, context_id, chapter_id, body, created_utc_ms, updated_utc_ms)
                 VALUES (?1, ?2, ?3, 'Hỏi lại', 22, 22)",
                params![
                    Uuid::new_v4().as_bytes(),
                    d.context.to_bytes(),
                    op.to_bytes()
                ],
            );
        }),
        ("chọn bản chính", &["other_main"], |d, _, doc| {
            set_main(d, doc, false)
        }),
        ("thêm phần", &["extra_docs"], |d, op, _| {
            add_doc(d, op, "part")
        }),
        ("thêm bản dịch", &["extra_docs"], |d, op, _| {
            add_doc(d, op, "translation")
        }),
        ("việc cần xử lý", &["referenced"], |d, op, _| {
            review(d, op.0, "chapter", "open")
        }),
        ("nút của tuyến", &["referenced"], |d, op, _| {
            let branch = branch_context(d.v(), d.story, d.context);
            d.execute(
                "INSERT INTO branch_meta (context_id, branch_kind, canon_code, fork_context_id,
                                          fork_after_chapter_id, created_utc_ms)
                 VALUES (?1, 'branch', 'canon', ?2, ?3, 22)",
                params![branch.to_bytes(), d.context.to_bytes(), op.to_bytes()],
            );
        }),
        ("ở cả nhánh khác", &["referenced"], |d, op, _| {
            let branch = branch_context(d.v(), d.story, d.context);
            d.execute(
                "INSERT INTO chapter_placements SELECT ?1, chapter_id, story_id, NULL, sort_key
                 FROM chapter_placements WHERE chapter_id = ?2",
                params![branch.to_bytes(), op.to_bytes()],
            );
        }),
        ("lưu trữ cả Truyện", &[], |d, _, _| {
            save(d.v(), d.story.0).unwrap()
        }),
        ("nhiều lý do", &["renamed", "stage_set"], |d, op, _| {
            label(d, op, "edited", None);
            d.execute(
                "UPDATE chapters SET title = 'Khác' WHERE chapter_id = ?1",
                [op.to_bytes()],
            );
        }),
    ];
    for (name, reasons, change) in cases {
        let d = Desk::new();
        let doc = create_draft(d.v(), d.context, None, "Bài");
        save_draft_with_resume(d.v(), d.context, doc, "Nước lên");
        let op = d.promote(doc, None, None);
        change(&d, op, doc);
        let (code, found) = d.refused(|| d.demote(op));
        assert_eq!(found, reasons, "{name}");
        let expected = if reasons.is_empty() {
            "notfound.archived"
        } else {
            "conflict.state"
        };
        assert_eq!(code, expected, "{name}");
    }
}

fn review(d: &Desk, target: Uuid, kind: &str, state: &str) {
    d.execute(
        "INSERT INTO review_queue (item_id, scope_id, source_part, item_kind, dedupe_key, target_id,
                                   target_kind, state, created_utc_ms)
         VALUES (?1, ?2, 'n2', 'k', ?3, ?4, ?5, ?6, 22)",
        params![
            Uuid::new_v4().as_bytes(),
            d.story.to_bytes(),
            Uuid::new_v4().to_string(),
            target.as_bytes(),
            kind,
            state
        ],
    );
}

// Ca 11b, 12: nhãn «Dự kiến», nhãn đã rút lại, việc đã đóng, bản chính tự theo chữ mới, và thứ gắn theo tài
// liệu thì không chặn; thứ gắn theo tài liệu còn nguyên sau khi về.
#[test]
fn case_11b_12_ignores_what_does_not_hold_the_chapter() {
    let d = Desk::new();
    let doc = create_draft(d.v(), d.context, None, "Bài");
    save_draft_with_resume(d.v(), d.context, doc, "Nước lên");
    let op = d.promote(doc, None, None);
    label(&d, op, "planned", None);
    label(&d, op, "draft_done", Some(23));
    review(&d, op.0, "chapter", "done");
    review(&d, doc.0, "doc", "open");
    set_main(&d, doc, true);
    let anchor = read_anchor(d.v(), d.context, doc);
    d.execute(
        "INSERT INTO doc_notes (note_id, doc_id, context_id, anchor_id, body, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, ?4, 'Nhớ sửa', 5, 5)",
        params![
            Uuid::new_v4().as_bytes(),
            doc.to_bytes(),
            d.context.to_bytes(),
            anchor.as_bytes()
        ],
    );
    let kept = |d: &Desk| {
        let keep = [
            "doc_notes",
            "text_anchors",
            "anchor_revisions",
            "review_queue",
            "doc_heads",
            "doc_revisions",
        ];
        let mut rows = every_table(d.v());
        rows.retain(|(table, _)| keep.contains(&table.as_str()));
        rows
    };
    let before = kept(&d);
    d.demote(op).unwrap();
    assert_eq!(kept(&d), before);
    assert_eq!(d.order(None), [doc]);
}

// Ca 11, kề bên: dời đi rồi dời về đúng chỗ, lưu trữ rồi khôi phục thì không còn gì giữ lại.
#[test]
fn case_11_allows_a_chapter_that_is_back_as_created() {
    let d = Desk::new();
    let doc = create_draft(d.v(), d.context, None, "Bài");
    let op = d.promote(doc, None, None);
    save(d.v(), op.0).unwrap();
    back(d.v(), op.0).unwrap();
    d.demote(op).unwrap();
}

// Ca 11, kề bên: Chương vừa chia thì từ chối, kể cả Chương sau do lượt chia tạo; đã hoàn tác lượt chia thì về được,
// đủ chữ của cả hai nửa.
#[test]
fn case_11_allows_a_chapter_whose_split_was_undone() {
    let d = Desk::new();
    let doc = create_draft(d.v(), d.context, None, "Bài");
    save_draft_with_resume(d.v(), d.context, doc, "Nước lên");
    let before = chapters(d.v(), d.story, None);
    let text = read_doc_text(d.v(), d.context, doc);
    let op = d.promote(doc, None, None);
    let split_op_id = split(&d, doc);
    assert_ne!(read_doc_text(d.v(), d.context, doc), text);
    assert_eq!(d.refused(|| d.demote(op)), state(&["split"]));
    assert_eq!(d.refused(|| d.demote(split_op_id)), state(&[]));

    let req = LibChapterSplitUndoReq {
        op_id: OpId::new(),
        split_op_id,
    };
    lib_chapter_split_undo(&d.editor(), req, 23, &[], &[]).unwrap();
    d.demote(op).unwrap();
    assert_eq!(read_doc_text(d.v(), d.context, doc), text);
    assert_eq!(d.order(None), [doc]);
    assert_eq!(chapters(d.v(), d.story, None), before);
}

struct Holds(&'static str);

impl DraftReferenceHook for Holds {
    fn chapter_blocker(
        &self,
        _: &rusqlite::Connection,
        _: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        Ok(Some(self.0))
    }
}

// Ca 11, 12: lý do của mô-đun ra nguyên vẹn, nhiều mô-đun cùng trỏ thì nêu một lần.
#[test]
fn case_11_12_reports_reasons_of_modules_once() {
    let d = Desk::new();
    let doc = create_draft(d.v(), d.context, None, "Bài");
    let op = d.promote(doc, None, None);
    let refused = d.refused(|| {
        let req = LibDraftToChapterUndoReq {
            op_id: OpId::new(),
            target_op_id: op,
        };
        let hooks: &[&dyn DraftReferenceHook] = &[
            &Holds("referenced"),
            &Holds("published"),
            &Holds("referenced"),
        ];
        lib_draft_to_chapter_undo(d.v(), req, 30, &[], hooks)
    });
    assert_eq!(refused, state(&["published", "referenced"]));
}

// Mã không phải lượt tạo Chương từ bản thảo, kể cả Chương tạo trắng.
#[test]
fn refuses_other_operations() {
    let d = Desk::new();
    let blank = chapters(d.v(), d.story, None)[0].chapter_id;
    let doc = create_draft(d.v(), d.context, None, "Bài");
    let moved = d.shift(Some(d.volume), &[(doc, None)]);
    for op in [OpId(blank.0), moved, OpId::new()] {
        assert_eq!(d.refused(|| d.demote(op)), state(&[]));
    }
}

// Ca 13: ngắt trước khi ghi xong, hoặc mô-đun nghe mạch kể báo lỗi, thì như chưa làm; kho chỉ đọc thì từ chối.
#[test]
fn case_13_interrupted_or_read_only_changes_nothing() {
    struct Fails;
    impl NarrativeChangeHook for Fails {
        fn apply(&self, _: &Transaction<'_>, _: &NarrativeChange) -> Result<(), AppError> {
            Err(AppError::new("db.busy"))
        }
    }
    let mut d = Desk::new();
    let doc = create_draft(d.v(), d.context, Some(d.volume), "Bài");
    let op = d.promote(doc, None, None);
    let before = every_table(d.v());
    let point = "n2.draft_to_chapter_undo.before_commit";
    let (result, _) =
        with_breakpoints(&[(point, NonZeroUsize::MIN)], || d.demote(op).map(|_| ())).unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(every_table(d.v()), before);
    let failed = d.refused(|| demote_as(d.v(), OpId::new(), op, &[&Fails]));
    assert_eq!(failed.0, "db.busy");
    d.make_read_only();
    assert_eq!(d.refused(|| d.demote(op)).0, "vault.read_only");
}

// Ca 14: sao lưu rồi phục hồi sau khi hoàn tác thì không có Chương trống sống lại, bản thảo ở đúng chỗ.
#[test]
fn case_14_backup_after_undo_has_no_chapter() {
    let test = TestVault::new();
    let (restored, (story_id, context, volume_id, doc, place, before)) =
        restore_from_files(&test, |v| {
            let story_id = story(v);
            let context = main_context(v, story_id);
            let volume_id = volume(v, story_id);
            chapter(v, story_id, Some(volume_id));
            let doc = create_draft(v, context, Some(volume_id), "Bài");
            save_draft_with_resume(v, context, doc, "Nước lên");
            let place = draft_placement(v, context, doc);
            let before = chapters(v, story_id, None);
            let req = LibDraftToChapterReq {
                op_id: OpId::new(),
                context_id: context,
                doc_id: doc,
                volume_id: None,
                after_chapter_id: None,
            };
            lib_draft_to_chapter(v, req, 20).unwrap();
            demote_as(v, OpId::new(), req.op_id, &[]).unwrap();
            (story_id, context, volume_id, doc, place, before)
        });
    assert_eq!(chapters(&restored, story_id, None), before);
    assert_eq!(draft_placement(&restored, context, doc), place);
    let listed = list_drafts(&restored, context, Some(volume_id));
    assert_eq!(
        (listed[0].title.as_str(), listed[0].first_line.as_str()),
        ("Bài", "Nước lên")
    );
}
