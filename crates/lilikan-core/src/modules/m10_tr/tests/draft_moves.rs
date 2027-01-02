//! Nghiệm thu P-G90 ca 1 đến 6: bản dịch đi theo bản gốc khi dời và khi vào Lưu trữ.
use std::num::NonZeroUsize;

use super::{
    super::types::{CreateTranslationReq, ExternalSource, RecordReviewReq, SetSourceReq},
    codec::{restored_copy, story_of},
    *,
};
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        error::AppError,
        id::{ContextId, VolumeId},
    },
    foundation::{
        n2_library::{
            DraftChapterHook, DraftMove, DraftMoveHook, LibDraftMoveReq, LibDraftToChapterReq,
            LibDraftsMoveReq, LibDraftsMoveUndoReq, VaultArchiveReq, VaultRestoreReq,
            lib_draft_move, lib_draft_to_chapter_with_hooks, lib_drafts_move, lib_drafts_move_undo,
            vault_archive_with_hooks, vault_restore_with_hooks,
        },
        n3_editor::DocTarget,
    },
    modules::m10_tr::{
        TrSourceClearReq, TrSourceClearUndoReq, TranslationDraftMoves, TranslationPlaces,
        clear_source, undo_clear_source,
    },
};

const HOOKS: &[&dyn DraftMoveHook] = &[&TranslationDraftMoves];

/// Kho mà nháp còn ở Thư viện. `f.context_id` trỏ nơi các hàm của bộ dựng đọc và ghi.
struct Desk {
    f: Fixture,
    library: ContextId,
    story: ContextId,
}

impl Desk {
    fn new() -> Self {
        let mut f = Fixture::new();
        let story = f.context_id;
        let (library, scope) = f
            .vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT context_id, scope_id FROM contexts WHERE context_kind = 'library'",
                    [],
                    |row| {
                        Ok((
                            ContextId::from_bytes(row.get(0)?),
                            crate::common::id::LibraryId::from_bytes(row.get(1)?),
                        ))
                    },
                )?)
            })
            .unwrap();
        cfg_module_set(
            &f.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Library(scope),
                change: ModuleChange::Module {
                    module_code: "m10_tr".into(),
                    level: ModuleLevel::Basic.into(),
                },
            },
            3,
        )
        .unwrap();
        f.context_id = library;
        Self { f, library, story }
    }

    /// Nháp tiếng Việt ở nơi đang đứng, đã có chữ.
    fn draft(&self, title: &str, volume_id: Option<VolumeId>) -> DocId {
        let doc = self
            .f
            .editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: self.f.context_id,
                volume_id,
                title: title.into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        self.f.save(doc, title);
        doc
    }

    fn translate(&self, source: DocId, language: &str) -> DocId {
        let doc = create_translation(
            &self.f.vault,
            &CreateTranslationReq {
                op_id: OpId::new(),
                context_id: self.f.context_id,
                source_doc_id: source,
                source_revision_id: self.f.versions(source)[0].tip_revision_id,
                language_tag: language.into(),
                title: "Windmill Bridge".into(),
            },
            30,
        )
        .unwrap()
        .doc_id;
        self.f.save(doc, language);
        doc
    }

    fn request(&self, docs: &[DocId], volume_id: Option<VolumeId>) -> LibDraftsMoveReq {
        LibDraftsMoveReq {
            op_id: OpId::new(),
            from_context_id: self.f.context_id,
            story_id: self.f.story_id,
            volume_id,
            moves: docs
                .iter()
                .map(|&doc_id| DraftMove {
                    doc_id,
                    before_doc_id: None,
                })
                .collect(),
        }
    }

    fn run(&self, req: &LibDraftsMoveReq) -> Result<u32, AppError> {
        lib_drafts_move(&self.f.editor, req.clone(), 200, HOOKS).map(|res| res.translations_moved)
    }

    /// Dời rồi chuyển bộ dựng sang Truyện. Trả mã lượt và số bản dịch đi cùng.
    fn bring(&mut self, docs: &[DocId], volume_id: Option<VolumeId>) -> (OpId, u32) {
        let req = self.request(docs, volume_id);
        let count = self.run(&req).unwrap();
        self.f.context_id = self.story;
        (req.op_id, count)
    }

    fn undo(&self, move_op_id: OpId) -> Result<(), AppError> {
        let req = LibDraftsMoveUndoReq {
            op_id: OpId::new(),
            move_op_id,
        };
        lib_drafts_move_undo(&self.f.editor, req, 300, HOOKS).map(drop)
    }

    fn archive(&self, doc: DocId, undo_of_op_id: Option<OpId>) -> Result<(), AppError> {
        let req = VaultArchiveReq {
            op_id: OpId::new(),
            object_id: doc.0,
            undo_of_op_id,
            hide_turns: None,
        };
        // Gửi lại cùng mã lượt không đổi kết quả.
        for _ in 0..2 {
            vault_archive_with_hooks(&self.f.vault, &self.f.editor, req, 400, &[], &[], HOOKS)?;
        }
        Ok(())
    }

    fn restore(&self, doc: DocId) -> Result<OpId, AppError> {
        let req = VaultRestoreReq {
            op_id: OpId::new(),
            object_id: doc.0,
            outside_volume: false,
        };
        for _ in 0..2 {
            vault_restore_with_hooks(&self.f.vault, req, 500, &[], &[], HOOKS)?;
        }
        Ok(req.op_id)
    }

    fn to_chapter(&self, doc: DocId) -> Uuid {
        let hooks: &[&dyn DraftChapterHook] = &[&TranslationPlaces];
        let req = LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id: self.story,
            doc_id: doc,
            volume_id: None,
            after_chapter_id: None,
        };
        lib_draft_to_chapter_with_hooks(&self.f.vault, req, 32, hooks)
            .unwrap()
            .chapter_id
            .0
    }

    /// Mọi dòng mà lượt dời đụng tới, để so trước và sau. Bỏ chỗ của bản thảo có sẵn trong Truyện: lượt dời
    /// cấp khóa cho nó ngay lần xếp đầu, không phải là dời.
    fn rows(&self) -> Vec<String> {
        self.f
            .vault
            .read(DbFile::Workspace, |db| {
                let mut all = db.prepare(
                    "SELECT 'head ' || hex(context_id) || hex(doc_id) FROM doc_heads
                     UNION ALL SELECT 'owner ' || hex(object_id) || hex(owner_scope_id) || lifecycle
                     FROM objects WHERE kind IN ('doc', 'doc_version')
                     UNION ALL SELECT 'place ' || hex(context_id) || hex(doc_id)
                       || coalesce(hex(volume_id), '-') || sort_key FROM doc_placements
                     WHERE doc_id <> ?1
                     UNION ALL SELECT 'source ' || hex(context_id) || hex(source_binding_id) || active
                     FROM tr_sources
                     UNION ALL SELECT 'review ' || hex(review_id) || hex(source_binding_id) FROM tr_reviews
                     ORDER BY 1",
                )?;
                Ok(all
                    .query_map([self.f.en_doc.to_bytes()], |row| row.get(0))?
                    .collect::<rusqlite::Result<_>>()?)
            })
            .unwrap()
    }

    /// Nơi, Quyển, Chương, trạng thái của bài; và nơi của mọi lần gắn nguồn.
    fn place(&self, doc: DocId) -> Place {
        self.f
            .vault
            .read(DbFile::Workspace, |db| {
                let found = db.query_row(
                    "SELECT h.context_id, p.volume_id, c.chapter_id, o.lifecycle
                     FROM doc_heads h JOIN objects o ON o.object_id = h.doc_id
                     LEFT JOIN doc_placements p USING (context_id, doc_id)
                     LEFT JOIN chapter_docs c USING (context_id, doc_id) WHERE h.doc_id = ?1",
                    [doc.to_bytes()],
                    |row| {
                        let uuid = |index| {
                            row.get::<_, Option<[u8; 16]>>(index)
                                .map(|id| id.map(Uuid::from_bytes))
                        };
                        Ok(Place {
                            context: ContextId::from_bytes(row.get(0)?),
                            volume: uuid(1)?.map(VolumeId),
                            chapter: uuid(2)?,
                            lifecycle: row.get(3)?,
                        })
                    },
                )?;
                let apart: i64 = db.query_row(
                    "SELECT count(*) FROM tr_sources WHERE translated_doc_id = ?1 AND context_id <> ?2",
                    params![doc.to_bytes(), found.context.to_bytes()],
                    |row| row.get(0),
                )?;
                assert_eq!(apart, 0);
                Ok(found)
            })
            .unwrap()
    }

    /// Bản thảo ở một chỗ của Truyện, theo thứ tự tác giả xếp.
    fn shelf(&self, volume: Option<VolumeId>) -> Vec<DocId> {
        self.f
            .vault
            .read(DbFile::Workspace, |db| {
                Ok(db
                    .prepare(
                        "SELECT doc_id FROM doc_placements WHERE context_id = ?1 AND volume_id IS ?2
                         ORDER BY sort_key",
                    )?
                    .query_map(
                        params![self.story.to_bytes(), volume.map(|id| id.to_bytes())],
                        |row| row.get(0).map(DocId::from_bytes),
                    )?
                    .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }

    fn clear(&self, doc_id: DocId) -> OpId {
        let op_id = OpId::new();
        let req = TrSourceClearReq {
            op_id,
            context_id: self.f.context_id,
            doc_id,
        };
        clear_source(&self.f.vault, &req, 70).unwrap();
        op_id
    }
}

#[derive(Debug, PartialEq)]
struct Place {
    context: ContextId,
    volume: Option<VolumeId>,
    chapter: Option<Uuid>,
    lifecycle: String,
}

fn at(context: ContextId, volume: Option<VolumeId>, lifecycle: &str) -> Place {
    Place {
        context,
        volume,
        chapter: None,
        lifecycle: lifecycle.into(),
    }
}

fn reasons(error: &AppError) -> Vec<(String, String)> {
    let fields = error.fields.iter().flatten();
    fields
        .map(|field| (field.field.clone(), field.reason_key.clone()))
        .collect()
}

fn named(doc: DocId, reason: &str) -> Vec<(String, String)> {
    vec![(doc.0.to_string(), reason.to_owned())]
}

// Ca 1: nháp kèm bản dịch đã rà vào Truyện rồi Hoàn tác; ngắt trước khi chốt thì không còn gì.
#[test]
fn case_01_a_translation_follows_its_original_and_returns_with_it() {
    let mut d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    let ja = d.translate(en, "ja");
    record_review(
        &d.f.vault,
        &RecordReviewReq {
            op_id: OpId::new(),
            context_id: d.library,
            translated_version_id: d.f.versions(en)[0].version_id,
            source_revision_id: d.f.versions(vi)[0].tip_revision_id,
            translated_revision_id: d.f.versions(en)[0].tip_revision_id,
        },
        40,
    )
    .unwrap();
    let row = list_sources(&d.f.vault, d.library, en).unwrap();
    assert!(row[0].source.as_ref().unwrap().review.is_some());
    let start = d.rows();

    let req = d.request(&[vi], None);
    let point = "n2.drafts_move.before_commit";
    let run = || d.run(&req);
    let (stopped, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], run).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), point));
    assert_eq!(d.rows(), start);

    assert_eq!(d.run(&req).unwrap(), 2);
    let moved = d.rows();
    assert_eq!(d.run(&req).unwrap(), 2);
    assert_eq!(d.rows(), moved);
    for doc in [vi, en, ja] {
        assert_eq!(d.place(doc), at(d.story, None, "active"));
    }
    let shelf = d.shelf(None);
    assert!(shelf.ends_with(&[vi, en, ja]), "{shelf:?}");
    d.f.context_id = d.story;
    let listed = list_sources(&d.f.vault, d.story, en).unwrap();
    assert_eq!(listed[0].source, row[0].source);

    d.undo(req.op_id).unwrap();
    assert_eq!(d.rows(), start);
}

// Ca 1, đường dời một bản.
#[test]
fn case_01_moving_one_draft_carries_its_translations() {
    let d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    let volume = d.f.add_volume();
    let req = LibDraftMoveReq {
        op_id: OpId::new(),
        doc_id: vi,
        from_context_id: d.library,
        story_id: d.f.story_id,
        volume_id: Some(volume),
    };
    let start = d.rows();
    let run = || lib_draft_move(&d.f.editor, req, 200, HOOKS);
    let point = "n2.draft_move.before_commit";
    let (stopped, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], run).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), point));
    assert_eq!(d.rows(), start);
    for _ in 0..2 {
        assert_eq!(run().unwrap().translations_moved, 1);
        assert_eq!(d.shelf(Some(volume)), [vi, en]);
    }

    let other = d.draft("Nháp khác", None);
    let made = d.translate(other, "en");
    let alone = LibDraftMoveReq {
        op_id: OpId::new(),
        doc_id: made,
        ..req
    };
    let error = lib_draft_move(&d.f.editor, alone, 200, HOOKS).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(reasons(&error), named(made, "translation"));
}

// Ca 1b: chọn cả hai, ở mọi thứ tự, kể cả khi bước của bản gốc nhắm vào chính bản dịch.
#[test]
fn case_01b_choosing_both_moves_them_as_one() {
    for reversed in [false, true] {
        let mut d = Desk::new();
        let vi = d.draft("Cầu Bến Gió", None);
        let en = d.translate(vi, "en");
        let other = d.draft("Nháp khác", None);
        let (docs, mut req) = if reversed {
            let mut req = d.request(&[en, vi, other], None);
            req.moves[1].before_doc_id = Some(en);
            ([en, vi], req)
        } else {
            ([vi, en], d.request(&[vi, en, other], None))
        };
        if reversed {
            req.moves[0].before_doc_id = None;
        }
        assert_eq!(d.run(&req).unwrap(), 1, "{docs:?}");
        d.f.context_id = d.story;
        assert!(d.shelf(None).ends_with(&[vi, en, other]));
        d.undo(req.op_id).unwrap();
        assert_eq!(d.place(en), at(d.library, None, "active"));
    }
}

// Ca 1b kề bên: hai bài dịch qua lại lẫn nhau vẫn dời được, chọn một hay cả hai.
#[test]
fn case_01b_documents_translated_from_each_other_still_move() {
    for both in [false, true] {
        let mut d = Desk::new();
        let vi = d.draft("Cầu Bến Gió", None);
        let en = d.translate(vi, "en");
        set_source(
            &d.f.vault,
            &SetSourceReq {
                op_id: OpId::new(),
                context_id: d.library,
                translated_doc_id: vi,
                translated_version_id: d.f.versions(vi)[0].version_id,
                source: SourceReference::Revision {
                    doc_id: en,
                    revision_id: d.f.versions(en)[0].tip_revision_id,
                },
                confirmed: false,
            },
            41,
        )
        .unwrap();
        let docs: &[DocId] = if both { &[en, vi] } else { &[en] };
        assert_eq!(d.bring(docs, None).1, 1);
        assert_eq!(d.place(vi).context, d.story);
        assert_eq!(d.place(en).context, d.story);
    }
}

// Ca 1c: bản dịch đang mở để viết, hoặc còn bản cứu, thì từ chối cả lượt và nêu đúng bản dịch.
#[test]
fn case_01c_a_busy_translation_keeps_both() {
    let d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    let start = d.rows();
    let single = || LibDraftMoveReq {
        op_id: OpId::new(),
        doc_id: vi,
        from_context_id: d.library,
        story_id: d.f.story_id,
        volume_id: None,
    };
    let check = |code: &str, reason: &str| {
        let many = d.run(&d.request(&[vi], None)).unwrap_err();
        let one = lib_draft_move(&d.f.editor, single(), 200, HOOKS).unwrap_err();
        for error in [many, one] {
            assert_eq!(error.code, code);
            assert_eq!(reasons(&error), named(en, reason));
        }
        assert_eq!(d.rows(), start);
    };
    d.f.open(en);
    let target = DocTarget {
        context_id: d.library,
        doc_id: en,
    };
    let token =
        d.f.editor
            .acquire_edit_rights(target, "translation-test")
            .unwrap();
    check("conflict.edit_rights", "editing");
    assert_eq!(
        d.archive(vi, None).unwrap_err().code,
        "conflict.edit_rights"
    );
    d.f.editor.release_edit_rights(token).unwrap();

    d.f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO local_rescue_buffers (workspace_key, pane_id, doc_id, context_id,
                                                  base_revision_id, content, saved_utc_ms)
                 SELECT 'test', 'side', doc_id, context_id, working_revision_id, '{}', 50
                 FROM doc_heads WHERE doc_id = ?1",
                [en.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    check("conflict.state", "rescue");
}

// Ca 2: dời riêng bản dịch, từ Thư viện hay trong Truyện; một bản vướng thì cả lượt ở lại.
#[test]
fn case_02_a_translation_does_not_move_alone() {
    let mut d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    let other = d.draft("Nháp khác", None);
    let start = d.rows();
    let error = d.run(&d.request(&[other, en], None)).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(reasons(&error), named(en, "translation"));
    assert_eq!(d.rows(), start);

    d.bring(&[vi], None);
    let volume = d.f.add_volume();
    let error = d.run(&d.request(&[en], Some(volume))).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(reasons(&error), named(en, "translation"));
}

// Ca 3: hai bản dịch, một bản ở Lưu trữ. Cả hai đi; bản ở Lưu trữ vẫn ở đó, lấy lại thì đúng nơi mới.
#[test]
fn case_03_an_archived_translation_goes_along_and_stays_archived() {
    let mut d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    let ja = d.translate(vi, "ja");
    d.archive(ja, None).unwrap();
    let start = d.rows();
    let volume = d.f.add_volume();
    let (moved, count) = d.bring(&[vi], Some(volume));
    assert_eq!(count, 2);
    assert_eq!(d.place(en), at(d.story, Some(volume), "active"));
    assert_eq!(d.place(ja), at(d.story, Some(volume), "archived"));
    d.undo(moved).unwrap();
    assert_eq!(d.rows(), start);

    d.f.context_id = d.library;
    let (moved, _) = d.bring(&[vi], Some(volume));
    d.restore(ja).unwrap();
    assert_eq!(d.place(ja), at(d.story, Some(volume), "active"));
    d.undo(moved).unwrap();
    assert_eq!(d.place(ja), at(d.library, None, "active"));
}

// Ca 4: liên kết đã bỏ đánh dấu, hoặc nguồn là tệp ngoài, không chặn; liên kết cũ vẫn theo bài.
#[test]
fn case_04_cleared_and_external_sources_do_not_hold_a_draft() {
    let mut d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    let cleared = d.clear(en);
    let outside = d.draft("Bản dịch từ tệp", None);
    set_source(
        &d.f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: d.library,
            translated_doc_id: outside,
            translated_version_id: d.f.versions(outside)[0].version_id,
            source: SourceReference::External(ExternalSource {
                label: "Original".into(),
                url: None,
            }),
            confirmed: false,
        },
        41,
    )
    .unwrap();
    // `place` kiểm mọi lần gắn nguồn của bài ở cùng nơi với bài.
    assert_eq!(d.bring(&[en, outside], None).1, 0);
    assert_eq!(d.place(en), at(d.story, None, "active"));
    assert_eq!(d.place(outside), at(d.story, None, "active"));
    assert_eq!(d.place(vi), at(d.library, None, "active"));

    // Bản gốc còn ở Thư viện thì không bật lại được liên kết, để hai bản không ở hai nơi.
    let undo = || TrSourceClearUndoReq {
        op_id: OpId::new(),
        target_op_id: cleared,
    };
    let error = undo_clear_source(&d.f.vault, &undo(), 80).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    // Gói của Truyện không kéo nháp ở Thư viện vào vì một liên kết đã thôi, và cả kho phục hồi được.
    assert!(!story_of(&d.f).contains(&vi.0));
    let (_root, copy) = restored_copy(&d.f);
    let kept: i64 = copy
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM tr_sources WHERE translated_doc_id = ?1 AND active = 0",
                [en.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(kept, 1);

    d.f.context_id = d.library;
    d.bring(&[vi], None);
    undo_clear_source(&d.f.vault, &undo(), 80).unwrap();
    assert!(
        list_sources(&d.f.vault, d.story, en).unwrap()[0]
            .source
            .is_some()
    );
}

// Ca 5: trần tính theo bản gốc, kết quả nêu số bản dịch.
#[test]
fn case_05_the_cap_counts_originals() {
    let d = Desk::new();
    let docs: Vec<_> = (0..200)
        .map(|index| d.draft(&format!("Nháp {index}"), None))
        .collect();
    let made = d.translate(docs[0], "en");
    let mut chosen = docs.clone();
    chosen.push(made);
    let last = d.draft("Nháp quá trần", None);
    let mut over = chosen.clone();
    over.push(last);
    let error = d.run(&d.request(&over, None)).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.fields.unwrap()[0].field, "moves");
    assert_eq!(d.run(&d.request(&chosen, None)).unwrap(), 1);
}

// Ca 5b: trong Truyện, sang Quyển khác, ra ngoài Quyển, Hoàn tác; bản dịch tạo sau lượt dời cũng về theo.
#[test]
fn case_05b_a_translation_follows_between_volumes() {
    let mut d = Desk::new();
    d.f.context_id = d.story;
    let first = d.f.add_volume();
    let vi = d.draft("Cầu Bến Gió", Some(first));
    let en = d.translate(vi, "en");
    let next = d.draft("Nháp kế", Some(first));
    assert_eq!(d.shelf(Some(first)), [vi, en, next]);
    // Quyển trống được mở lại, nên chỉ tạo Quyển sau khi Quyển trước đã có bài.
    let second = d.f.add_volume();

    let (moved, count) = d.bring(&[vi], Some(second));
    assert_eq!(count, 1);
    assert_eq!(d.shelf(Some(first)), [next]);
    assert_eq!(d.shelf(Some(second)), [vi, en]);
    let (out, _) = d.bring(&[vi], None);
    assert!(d.shelf(None).ends_with(&[vi, en]));
    d.undo(out).unwrap();
    assert_eq!(d.shelf(Some(second)), [vi, en]);

    let ja = d.translate(vi, "ja");
    d.undo(moved).unwrap();
    assert_eq!(d.shelf(Some(second)), []);
    let back = d.shelf(Some(first));
    assert_eq!(back.len(), 4);
    assert!(back.contains(&ja) && back.ends_with(&[next]), "{back:?}");

    // Kéo bản gốc xuống ngay trước bài kế: bản dịch vẫn đứng liền sau nó.
    let mut req = d.request(&[vi], Some(first));
    req.moves[0].before_doc_id = Some(next);
    d.run(&req).unwrap();
    let order = d.shelf(Some(first));
    assert_eq!(order[0], vi);
    assert_eq!(order[3], next);
}

// Ca 5b kề bên: về Thư viện khi Truyện đã có bản dịch mới thì giữ cả lượt, vì bản mới không về được.
#[test]
fn case_05b_undo_to_the_library_keeps_a_newer_translation_with_its_original() {
    let mut d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let (moved, _) = d.bring(&[vi], None);
    d.translate(vi, "en");
    let error = d.undo(moved).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(reasons(&error), named(vi, "in_use"));
    assert_eq!(d.place(vi).context, d.story);
}

// Ca 5c: lưu trữ nháp gốc rồi lấy lại, rồi hoàn tác lượt lấy lại. Bản dịch cất riêng từ trước vẫn ở Lưu trữ.
#[test]
fn case_05c_archiving_the_original_takes_the_translation() {
    let d = Desk::new();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    let ja = d.translate(vi, "ja");
    d.archive(ja, None).unwrap();
    d.archive(vi, None).unwrap();
    let states = || [vi, en, ja].map(|doc| d.place(doc).lifecycle);
    assert_eq!(states(), ["archived"; 3]);
    let restored = d.restore(vi).unwrap();
    assert_eq!(states(), ["active", "active", "archived"]);
    d.archive(vi, Some(restored)).unwrap();
    assert_eq!(states(), ["archived"; 3]);
}

// Ca 6: bản dịch ở Lưu trữ khi bản gốc thành Chương; lấy lại thì vào Chương, hoàn tác thì về Lưu trữ.
#[test]
fn case_06_a_restored_translation_joins_the_chapter_of_its_original() {
    let mut d = Desk::new();
    let volume = d.f.add_volume();
    let vi = d.draft("Cầu Bến Gió", None);
    let en = d.translate(vi, "en");
    d.bring(&[vi], Some(volume));
    d.archive(en, None).unwrap();
    let chapter = d.to_chapter(vi);
    assert_eq!(d.place(en), at(d.story, Some(volume), "archived"));

    for _ in 0..2 {
        let restored = d.restore(en).unwrap();
        let joined = Place {
            chapter: Some(chapter),
            ..at(d.story, None, "active")
        };
        assert_eq!(d.place(en), joined);
        d.archive(en, Some(restored)).unwrap();
        assert_eq!(d.place(en), at(d.story, Some(volume), "archived"));
    }

    // Chương đang ở Lưu trữ thì phải lấy Chương trước.
    super::create::put_away(&d.f, chapter);
    assert_eq!(d.restore(en).unwrap_err().code, "notfound.archived");
    assert_eq!(d.place(en).lifecycle, "archived");
}
