//! Nghiệm thu P-G25: bản dịch giữ vai `translation` ở đúng Chương của bản gốc.
use super::{
    super::types::{CreateTranslationReq, SetSourceReq},
    codec::{reviews::copy_story, sources::restore_story},
    create::{put_away, statements},
    *,
};
use crate::{
    common::{
        error::AppError,
        file_ops::TempDir,
        id::{ChapterId, VolumeId},
    },
    foundation::{
        n2_library::{
            DraftMove, LibChapterCreateReq, LibChapterMoveReq, LibDocPlaceGetReq,
            LibDocPlaceGetRes, LibDraftListReq, LibDraftToChapterReq, LibDraftsMoveReq,
            lib_chapter_create, lib_chapter_move, lib_doc_place_get, lib_draft_list,
            lib_draft_to_chapter_with_hooks, lib_drafts_move,
        },
        n2_library::{LibStoryCreateReq, LibStoryGetReq, lib_story_create, lib_story_get},
        n3_editor::EdDocRenameReq,
        n4_versions::{
            VerCreateReq, VerCreateUndoReq, VerListReq, ver_create_undo_with_hooks,
            ver_create_with_hooks, ver_list,
        },
    },
    modules::m10_tr::{
        TrSourceClearReq, TrSourceClearUndoReq, TrStoryStatusReq, TrStoryTranslation,
        TrTranslationStatus, TranslationPlaces, TranslationVersions, clear_source, story_status,
        undo_clear_source,
    },
};

type Role = Option<(Uuid, String)>;

fn role(f: &Fixture, doc: DocId) -> Role {
    f.vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn
                .prepare("SELECT chapter_id, role_code FROM chapter_docs WHERE doc_id = ?1")?
                .query_map([doc.to_bytes()], |row| {
                    Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?))
                })?
                .next()
                .transpose()?)
        })
        .unwrap()
}

fn translation_in(chapter: ChapterId) -> Role {
    Some((chapter.0, "translation".to_owned()))
}

fn drafts(f: &Fixture, volume_id: Option<VolumeId>) -> Vec<DocId> {
    lib_draft_list(
        &f.vault,
        LibDraftListReq {
            context_id: f.context_id,
            volume_id,
            offset: None,
            limit: None,
            sort: None,
        },
    )
    .unwrap()
    .drafts
    .into_iter()
    .map(|draft| draft.doc_id)
    .collect()
}

fn chapter(f: &Fixture, volume_id: Option<VolumeId>) -> (ChapterId, DocId) {
    // Chương cuối còn trống thì được mở lại, nên viết vào nó trước khi tạo Chương kế.
    let made = lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            context_id: None,
            volume_id,
        },
        20,
    )
    .unwrap();
    f.save(made.doc_id, "Chương mới có chữ.");
    (made.chapter_id, made.doc_id)
}

fn make(f: &Fixture, source: DocId, language: &str) -> DocId {
    create_translation(
        &f.vault,
        &CreateTranslationReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            source_doc_id: source,
            source_revision_id: f.versions(source)[0].tip_revision_id,
            language_tag: language.into(),
            title: "Mill Bridge".into(),
        },
        30,
    )
    .unwrap()
    .doc_id
}

fn bind(f: &Fixture, translated: DocId, version: Uuid, source: DocId) -> Result<Uuid, AppError> {
    set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: translated,
            translated_version_id: version,
            source: SourceReference::Revision {
                doc_id: source,
                revision_id: f.versions(source)[0].tip_revision_id,
            },
            confirmed: true,
        },
        40,
    )
}

fn new_version(f: &Fixture, doc: DocId) -> Uuid {
    let history = ver_list(
        &f.vault,
        VerListReq {
            context_id: f.context_id,
            doc_id: doc,
        },
    )
    .unwrap();
    ver_create_with_hooks(
        &f.vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            doc_id: doc,
            expected_rev: history.working_revision_id,
            source_revision_id: None,
            label: None,
        },
        50,
        &[&TranslationVersions],
    )
    .unwrap()
    .version_id
}

fn review(f: &Fixture, doc: DocId, version: Uuid, source: DocId) {
    let tip = |doc: DocId, version: Option<Uuid>| {
        f.versions(doc)
            .into_iter()
            .find(|item| version.is_none_or(|id| item.version_id == id))
            .unwrap()
            .tip_revision_id
    };
    record_review(
        &f.vault,
        &RecordReviewReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_version_id: version,
            source_revision_id: tip(source, None),
            translated_revision_id: tip(doc, Some(version)),
        },
        60,
    )
    .unwrap();
}

fn status(f: &Fixture) -> Vec<(ChapterId, Vec<TrStoryTranslation>)> {
    story_status(
        &f.vault,
        &TrStoryStatusReq {
            context_id: f.context_id,
            story_id: f.story_id,
        },
    )
    .unwrap()
    .chapters
    .into_iter()
    .map(|item| (item.chapter_id, item.translations))
    .collect()
}

fn status_of(f: &Fixture, doc: DocId) -> TrStoryTranslation {
    status(f)
        .into_iter()
        .flat_map(|(_, items)| items)
        .find(|item| item.doc_id == doc)
        .unwrap()
}

fn clear(f: &Fixture, doc: DocId) -> TrSourceClearReq {
    let req = TrSourceClearReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        doc_id: doc,
    };
    clear_source(&f.vault, &req, 70).unwrap();
    req
}

fn undo(f: &Fixture, req: TrSourceClearReq) -> TrSourceClearUndoReq {
    let undo = TrSourceClearUndoReq {
        op_id: OpId::new(),
        target_op_id: req.op_id,
    };
    undo_clear_source(&f.vault, &undo, 80).unwrap();
    undo
}

fn field_reason(error: &AppError) -> (String, String) {
    let field = &error.fields.as_ref().unwrap()[0];
    (field.field.clone(), field.reason_key.clone())
}

// Ca 1: tạo mới, và đánh dấu một bản thảo có sẵn.
#[test]
fn new_and_marked_translations_join_the_chapter() {
    let f = Fixture::new();
    let made = make(&f, f.vi_doc, "en");
    assert_eq!(role(&f, made), translation_in(f.chapter_id));
    assert_eq!(drafts(&f, None), [f.en_doc]);

    let version = f.versions(f.en_doc)[0].version_id;
    bind(&f, f.en_doc, version, f.vi_doc).unwrap();
    assert_eq!(role(&f, f.en_doc), translation_in(f.chapter_id));
    assert_eq!(drafts(&f, None), []);
    assert_eq!(role(&f, f.vi_doc).unwrap().1, "main");
}

// Bất biến 1: Doc chính của một Chương không đánh dấu thành bản dịch được.
#[test]
fn a_main_doc_cannot_become_a_translation() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Có chữ.");
    let made = make(&f, f.vi_doc, "en");
    let vi_version = f.versions(f.vi_doc)[0].version_id;
    let error = bind(&f, f.vi_doc, vi_version, made).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(field_reason(&error).0, "translated_doc_id");
    assert_eq!(role(&f, f.vi_doc).unwrap().1, "main");
}

// Ca 2: bản gốc là bản thảo thì bản dịch là bản thảo, rồi theo vào Chương, kể cả bản dịch của bản dịch.
#[test]
fn translations_of_a_draft_follow_it_into_its_chapter() {
    let f = Fixture::new();
    let draft = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            volume_id: None,
            title: "Nháp".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let en = make(&f, draft, "en");
    let ja = make(&f, en, "ja");
    assert_eq!(role(&f, en), None);
    assert!(drafts(&f, None).contains(&en));

    let request = |doc| LibDraftToChapterReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        doc_id: doc,
        volume_id: None,
        after_chapter_id: None,
    };
    let hooks: &[&dyn crate::foundation::n2_library::DraftChapterHook] = &[&TranslationPlaces];
    // Ca 5: bản dịch không tự thành Chương.
    let error = lib_draft_to_chapter_with_hooks(&f.vault, request(en), 31, hooks).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(field_reason(&error).1, "translation");

    let chapter = lib_draft_to_chapter_with_hooks(&f.vault, request(draft), 32, hooks)
        .unwrap()
        .chapter_id;
    assert_eq!(role(&f, en), translation_in(chapter));
    assert_eq!(role(&f, ja), translation_in(chapter));
    assert_eq!(role(&f, draft).unwrap().1, "main");
    let recorded: i64 = f
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT count(*) FROM structure_op_items translation JOIN structure_op_items main USING (op_id)
                 WHERE main.object_id = ?1 AND json_extract(main.after, '$.role_code') = 'main'
                   AND json_extract(translation.after, '$.role_code') = 'translation'",
                [draft.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(recorded, 2);
}

// Ca 5: dời nhiều bản thảo từ chối bản dịch trong Chương và nêu đúng bản đó.
#[test]
fn moving_drafts_rejects_a_translation() {
    let f = Fixture::new();
    let made = make(&f, f.vi_doc, "en");
    let error = lib_drafts_move(
        &f.editor,
        LibDraftsMoveReq {
            op_id: OpId::new(),
            from_context_id: f.context_id,
            story_id: f.story_id,
            volume_id: None,
            moves: vec![DraftMove {
                doc_id: made,
                before_doc_id: None,
            }],
        },
        33,
        &[],
    )
    .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(
        field_reason(&error),
        (made.0.to_string(), "translation".to_owned())
    );
}

// Ca 3, 3b: đổi nguồn sang Chương khác chỉ khi mọi phiên bản cùng Doc gốc.
#[test]
fn rebinding_moves_the_translation_unless_another_version_disagrees() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let (second, second_doc) = chapter(&f, None);
    let made = make(&f, f.vi_doc, "en");
    let v1 = f.versions(made)[0].version_id;
    bind(&f, made, v1, second_doc).unwrap();
    assert_eq!(role(&f, made), translation_in(second));

    let v2 = new_version(&f, made);
    let error = bind(&f, made, v2, f.vi_doc).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(
        field_reason(&error),
        (v1.to_string(), "other_source".to_owned())
    );
    assert_eq!(role(&f, made), translation_in(second));
}

// Ca 3, 3c: bỏ đánh dấu đưa về bản thảo ở Quyển của Chương; Hoàn tác giữ dấu đã rà của cả hai phiên bản.
#[test]
fn clearing_returns_to_drafts_and_undo_restores_reviews() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let volume = f.add_volume();
    let (second, source) = chapter(&f, Some(volume));
    let made = make(&f, source, "en");
    f.save(made, "Chapter two.");
    let v1 = f.versions(made)[0].version_id;
    review(&f, made, v1, source);
    let v2 = new_version(&f, made);
    review(&f, made, v2, source);
    let before = list_sources(&f.vault, f.context_id, made).unwrap();

    let req = clear(&f, made);
    assert_eq!(role(&f, made), None);
    assert_eq!(drafts(&f, Some(volume)), [made]);
    assert!(
        list_sources(&f.vault, f.context_id, made)
            .unwrap()
            .iter()
            .all(|item| item.source.is_none())
    );
    // Gửi lại: cùng tài liệu thì như cũ, khác tài liệu thì từ chối.
    clear_source(&f.vault, &req, 71).unwrap();
    let other = TrSourceClearReq {
        doc_id: f.en_doc,
        ..req
    };
    assert_eq!(
        clear_source(&f.vault, &other, 71).unwrap_err().code,
        "conflict.state"
    );

    let undone = undo(&f, req);
    assert_eq!(role(&f, made), translation_in(second));
    assert_eq!(list_sources(&f.vault, f.context_id, made).unwrap(), before);
    assert_eq!(status_of(&f, made).status, TrTranslationStatus::Reviewed);

    // Mất phản hồi rồi gửi lại: không ghi thêm. Lượt bỏ đã hoàn tác thì không chạy lại.
    undo_clear_source(&f.vault, &undone, 81).unwrap();
    assert_eq!(role(&f, made), translation_in(second));
    assert_eq!(
        clear_source(&f.vault, &req, 82).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(role(&f, made), translation_in(second));
}

#[test]
fn undoing_a_clear_after_rebinding_is_refused() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let (second, second_doc) = chapter(&f, None);
    let made = make(&f, f.vi_doc, "en");
    let req = clear(&f, made);
    bind(&f, made, f.versions(made)[0].version_id, second_doc).unwrap();
    let undo = TrSourceClearUndoReq {
        op_id: OpId::new(),
        target_op_id: req.op_id,
    };
    assert_eq!(
        undo_clear_source(&f.vault, &undo, 90).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(role(&f, made), translation_in(second));
}

// Ca 3d: phiên bản mới giữ nguồn, chưa rà; hoàn tác lượt tạo phiên bản vẫn được.
#[test]
fn a_new_version_keeps_the_source_unreviewed() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let made = make(&f, f.vi_doc, "en");
    let first = f.save(made, "Chapter one.");
    f.save(f.vi_doc, "Chương một, đã sửa.");
    let v1 = f.versions(made)[0].version_id;
    review(&f, made, v1, f.vi_doc);

    let v2 = new_version(&f, made);
    ver_create_undo_with_hooks(
        &f.editor,
        VerCreateUndoReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            doc_id: made,
            version_id: v2,
            return_revision_id: first,
        },
        51,
        &[&TranslationVersions],
    )
    .unwrap();
    assert_eq!(status_of(&f, made).status, TrTranslationStatus::Reviewed);

    new_version(&f, made);
    f.save(made, "Chapter one, again.");
    assert_eq!(role(&f, made), translation_in(f.chapter_id));
    assert_eq!(status_of(&f, made).status, TrTranslationStatus::Unreviewed);
}

// Ca 4: dời Chương sang Quyển khác, Lưu trữ và khôi phục Chương thì bản dịch đi cùng.
#[test]
fn the_translation_moves_and_archives_with_its_chapter() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let made = make(&f, f.vi_doc, "en");
    let volume = f.add_volume();
    lib_chapter_move(
        &f.vault,
        LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            context_id: None,
            chapter_id: f.chapter_id,
            volume_id: Some(volume),
            before_chapter_id: None,
        },
        41,
    )
    .unwrap();
    assert_eq!(role(&f, made), translation_in(f.chapter_id));
    assert_eq!(drafts(&f, None), [f.en_doc]);

    put_away(&f, f.chapter_id.0);
    assert_eq!(role(&f, made), translation_in(f.chapter_id));
    assert_eq!(drafts(&f, None), [f.en_doc]);
    assert_eq!(drafts(&f, Some(volume)), []);
    assert_eq!(status(&f), []);
}

// Ca 6, 9, 9b, 9c: mọi ngôn ngữ, theo lúc tạo, trạng thái theo phiên bản đang viết.
#[test]
fn story_status_lists_every_translation_with_its_state() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let (second, _) = chapter(&f, None);
    let empty = make(&f, f.vi_doc, "en");
    let written = make(&f, f.vi_doc, "en");
    let japanese = make(&f, f.vi_doc, "ja");
    f.save(written, "Chapter one.");
    let unreviewed = TrTranslationStatus::Unreviewed;
    let states = |f: &Fixture| {
        [empty, written, japanese].map(|doc| {
            let item = status_of(f, doc);
            (item.status, item.has_text, item.source_has_newer_version)
        })
    };
    assert_eq!(
        states(&f),
        [
            (unreviewed, false, false),
            (unreviewed, true, false),
            (unreviewed, false, false)
        ]
    );
    let all = status(&f);
    assert_eq!(
        all.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        [f.chapter_id, second]
    );
    assert_eq!(
        all[0].1.iter().map(|item| item.doc_id).collect::<Vec<_>>(),
        [empty, written, japanese]
    );
    assert_eq!(all[1].1, []);

    // 9b: v2 của bản gốc vừa tạo thì chưa bắt rà lại, sửa ở v2 mới thành «cần rà».
    let version = f.versions(written)[0].version_id;
    review(&f, written, version, f.vi_doc);
    f.add_version(f.vi_doc);
    assert_eq!(states(&f)[1], (TrTranslationStatus::Reviewed, true, true));
    f.save(f.vi_doc, "Chương một, bản hai.");
    assert_eq!(
        states(&f),
        [
            (unreviewed, false, true),
            (TrTranslationStatus::NeedsReview, true, true),
            (unreviewed, false, true)
        ]
    );
}

// Ca 9d, 9e: gõ rồi xóa, chữ y như mốc đang so thì không có gì đổi, ở cả khung lẫn danh sách. Chữ bản dịch
// đổi sau lượt rà thì vẫn là đã rà, kèm dấu đã sửa.
#[test]
fn text_typed_and_removed_changes_no_state() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let made = make(&f, f.vi_doc, "en");
    f.save(made, "Chapter one.");
    let version = f.versions(made)[0].version_id;
    let seen = || {
        let listed = status_of(&f, made);
        let panel = list_sources(&f.vault, f.context_id, made).unwrap()[0]
            .source
            .take()
            .unwrap();
        let bound = list_translations(&f.vault, f.context_id, f.vi_doc).unwrap();
        assert_eq!(bound.translations[0].source, panel);
        (
            (listed.status, listed.translation_changed),
            (
                panel.status.unwrap(),
                panel
                    .review
                    .is_some_and(|review| review.translation_changed),
            ),
        )
    };
    let retype = |doc: DocId, text: &str| {
        let before = f.versions(doc)[0].tip_revision_id;
        f.save(doc, &format!("{text}x"));
        let typed = seen();
        f.save(doc, text);
        assert_ne!(f.versions(doc)[0].tip_revision_id, before);
        typed
    };
    let needs_review = (TrTranslationStatus::NeedsReview, SourceStatus::NeedsReview);

    // Chưa rà: so với mốc đã gắn.
    let unreviewed = (
        (TrTranslationStatus::Unreviewed, false),
        (SourceStatus::Current, false),
    );
    assert_eq!(seen(), unreviewed);
    let typed = retype(f.vi_doc, "Chương một.");
    assert_eq!((typed.0.0, typed.1.0), needs_review);
    assert_eq!(seen(), unreviewed);
    retype(made, "Chapter one.");
    assert_eq!(seen(), unreviewed);

    // Đã rà: so với mốc của lượt rà.
    f.save(f.vi_doc, "Chương một, sửa.");
    review(&f, made, version, f.vi_doc);
    let reviewed = (
        (TrTranslationStatus::Reviewed, false),
        (SourceStatus::Current, false),
    );
    assert_eq!(seen(), reviewed);
    let typed = retype(f.vi_doc, "Chương một, sửa.");
    assert_eq!((typed.0.0, typed.1.0), needs_review);
    assert_eq!(seen(), reviewed);
    let edited = retype(made, "Chapter one.");
    assert_eq!(
        edited,
        (
            (TrTranslationStatus::Reviewed, true),
            (SourceStatus::Current, true)
        )
    );
    assert_eq!(seen(), reviewed);

    // Trả bản gốc về chữ lúc gắn: lượt rà so với chữ đã sửa nên vẫn cần rà.
    f.save(f.vi_doc, "Chương một.");
    let back = seen();
    assert_eq!((back.0.0, back.1.0), needs_review);
}

// Ca 8: liên kết có trước phiếu này, Doc còn ở Bản thảo.
#[test]
fn a_binding_older_than_this_change_is_still_reported() {
    let f = Fixture::new();
    let version = f.versions(f.en_doc)[0].version_id;
    let source = f.versions(f.vi_doc).remove(0);
    f.seed_binding(&f.request(version, &source));
    assert_eq!(role(&f, f.en_doc), None);
    assert_eq!(status(&f)[0].1[0].doc_id, f.en_doc);

    // Gắn lại đúng nguồn đó thì chỗ của bản dịch cũng được sửa.
    set_source(&f.vault, &f.request(version, &source), 45).unwrap();
    assert_eq!(role(&f, f.en_doc), translation_in(f.chapter_id));
}

// Ca 10c: bản dịch giữ tên riêng, Chương giữ tên của nó.
#[test]
fn renaming_a_translation_keeps_its_own_title() {
    let f = Fixture::new();
    let made = make(&f, f.vi_doc, "en");
    f.editor
        .ed_doc_rename(EdDocRenameReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            doc_id: made,
            title: "Windmill Bridge".into(),
        })
        .unwrap();
    let place = |doc_id| match lib_doc_place_get(
        &f.vault,
        LibDocPlaceGetReq {
            context_id: f.context_id,
            doc_id,
        },
    )
    .unwrap()
    {
        LibDocPlaceGetRes::Chapter {
            title, role_code, ..
        } => (title, role_code),
        LibDocPlaceGetRes::Draft { .. } => panic!("expected a chapter"),
    };
    assert_eq!(
        place(made),
        ("Windmill Bridge".into(), Some("translation".into()))
    );
    assert_eq!(place(f.vi_doc), (String::new(), None));
    assert_eq!(status_of(&f, made).title, "Windmill Bridge");
}

// Chương có bản chính trống mà đã có bản dịch thì không được mở lại như Chương trống.
#[test]
fn an_empty_chapter_with_a_translation_is_not_reused() {
    let f = Fixture::new();
    make(&f, f.vi_doc, "en");
    let (next, _) = chapter(&f, None);
    assert_ne!(next, f.chapter_id);
}

// Đồng hồ lùi giữa hai lần gắn: gửi lại lượt tạo vẫn trả lần gắn đầu.
#[test]
fn replaying_a_creation_ignores_the_clock() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let req = CreateTranslationReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        source_doc_id: f.vi_doc,
        source_revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
        language_tag: "en".into(),
        title: String::new(),
    };
    let made = create_translation(&f.vault, &req, 1_000).unwrap();
    f.save(f.vi_doc, "Chương một, sửa.");
    bind(&f, made.doc_id, made.version_id, f.vi_doc).unwrap();
    assert_eq!(create_translation(&f.vault, &req, 2_000).unwrap(), made);
}

// Việc còn lại của duyệt #1175: gửi lại lượt tạo từ ngữ cảnh khác thì từ chối, không trả Doc của nơi kia.
#[test]
fn replaying_a_creation_from_another_context_is_refused() {
    let f = Fixture::new();
    let req = CreateTranslationReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        source_doc_id: f.vi_doc,
        source_revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
        language_tag: "en".into(),
        title: String::new(),
    };
    create_translation(&f.vault, &req, 10).unwrap();
    let story = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 11)
        .unwrap()
        .story_id;
    let elsewhere = lib_story_get(&f.vault, LibStoryGetReq { story_id: story })
        .unwrap()
        .context_id;
    let again = CreateTranslationReq {
        context_id: elsewhere,
        ..req
    };
    let error = create_translation(&f.vault, &again, 12).unwrap_err();
    assert_eq!(error.code, "conflict.state");
}

// Việc còn lại của duyệt #1175: mốc nguồn không còn thì giờ lưu của nó trống, bản dịch vẫn hiện.
#[test]
fn a_missing_source_revision_has_no_saved_time() {
    let f = Fixture::new();
    let bound = f.save(f.vi_doc, "Chương một.");
    let made = make(&f, f.vi_doc, "en");
    f.save(f.vi_doc, "Chương một, đã sửa.");
    f.simulate_missing_revision(bound);
    let rows = list_translations(&f.vault, f.context_id, f.vi_doc)
        .unwrap()
        .translations;
    assert_eq!(rows[0].doc_id, made);
    assert_eq!(rows[0].source_saved_utc_ms, None);
    assert_eq!(rows[0].source.status, Some(SourceStatus::SourceMissing));
    assert_eq!(
        status_of(&f, made).status,
        TrTranslationStatus::SourceMissing
    );
}

// Ca 9: số câu SQL không theo số Chương hay số bản dịch.
#[test]
fn story_status_queries_do_not_grow() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let req = TrStoryStatusReq {
        context_id: f.context_id,
        story_id: f.story_id,
    };
    let read = |f: &Fixture| {
        statements(f, |conn| {
            Ok(super::super::story_status::read_story_status(conn, &req)?.chapters)
        })
    };
    let (few, before) = read(&f);
    for _ in 0..5 {
        let (_, doc) = chapter(&f, None);
        make(&f, doc, "en");
        make(&f, doc, "ja");
    }
    let (many, after) = read(&f);
    assert_eq!((few, many), (1, 6));
    assert_eq!(before, after);
}

// Ca 11: phục hồi giữ vai và liên kết, kể cả lượt bỏ đánh dấu còn hoàn tác được.
#[test]
fn a_restored_package_keeps_roles_and_cleared_sources() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let kept = make(&f, f.vi_doc, "en");
    let cleared = make(&f, f.vi_doc, "ja");
    let req = clear(&f, cleared);
    let root = TempDir::new();
    let vault = restore_story(&f, &root.0);
    let restored = Fixture { vault, ..f };
    assert_eq!(role(&restored, kept), translation_in(restored.chapter_id));
    assert_eq!(role(&restored, cleared), None);
    undo(&restored, req);
    assert_eq!(
        role(&restored, cleared),
        translation_in(restored.chapter_id)
    );
}

// Ca 3c, 11: nhập gói bằng Sao chép mang cả lượt bỏ đánh dấu, nhưng Hoàn tác chỉ là của tài liệu gốc.
#[test]
fn undoing_a_clear_leaves_the_copied_story_alone() {
    type Link = (Uuid, bool, bool);
    let links = |f: &Fixture| -> Vec<Link> {
        f.vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn
                    .prepare(
                        "SELECT translated_doc_id, active, cleared_op_id IS NOT NULL
                         FROM tr_sources ORDER BY rowid",
                    )?
                    .query_map([], |row| {
                        Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?, row.get(2)?))
                    })?
                    .collect::<Result<_, _>>()?)
            })
            .unwrap()
    };
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let made = make(&f, f.vi_doc, "en");
    f.save(made, "Chapter one.");
    let req = clear(&f, made);
    copy_story(&f);
    let before = links(&f);
    let copied = before[1].0;
    assert_ne!(copied, made.0);
    assert_eq!(before, [(made.0, false, true), (copied, false, true)]);

    undo(&f, req);
    assert_eq!(links(&f), [(made.0, true, false), (copied, false, true)]);
    assert_eq!(role(&f, made), translation_in(f.chapter_id));
    assert_eq!(role(&f, DocId(copied)), None);

    // Bản gốc đã hoàn tác thì một lượt Hoàn tác nữa không được rơi sang bản chép.
    let again = TrSourceClearUndoReq {
        op_id: OpId::new(),
        target_op_id: req.op_id,
    };
    assert_eq!(
        undo_clear_source(&f.vault, &again, 90).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(links(&f)[1], (copied, false, true));
}

// Nghiệm thu P-G25: số đo lượt đọc trạng thái ở 1.000 Chương, 20 bản dịch mỗi Chương.
#[test]
#[ignore = "1000 chapters, timing only"]
fn story_status_at_scale() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let first = make(&f, f.vi_doc, "en");
    f.save(first, "Chapter one.");
    f.vault
        .write(DbFile::Workspace, |tx| {
            for index in 0..1_000 {
                let create = |language: &str| {
                    crate::foundation::n3_editor::create_doc(
                        tx,
                        EdDocCreateReq {
                            op_id: OpId::new(),
                            context_id: f.context_id,
                            volume_id: None,
                            title: format!("{index}"),
                            doc_kind: DocKind::Prose,
                            language_tag: language.into(),
                        },
                    )
                    .map(|made| made.doc_id)
                };
                let source = create("vi")?;
                let translated = (0..20)
                    .map(|_| create("en"))
                    .collect::<Result<Vec<_>, _>>()?;
                // Gieo thẳng Chương để ca đo không tốn thời gian đi qua từng lượt tạo.
                let chapter = OpId::new();
                tx.execute(
                    "INSERT INTO objects SELECT ?1, kind, owner_part, owner_scope_id, lifecycle, archive_op_id,
                         presence, created_utc_ms, updated_utc_ms FROM objects WHERE object_id = ?2",
                    rusqlite::params![chapter.to_bytes(), f.chapter_id.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO chapters (chapter_id, story_id, title, kind_id, created_utc_ms)
                     SELECT ?1, story_id, '', kind_id, created_utc_ms FROM chapters WHERE chapter_id = ?2",
                    rusqlite::params![chapter.to_bytes(), f.chapter_id.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO chapter_placements (context_id, chapter_id, story_id, sort_key)
                     SELECT context_id, ?1, story_id, sort_key || ?3 FROM chapter_placements WHERE chapter_id = ?2",
                    rusqlite::params![chapter.to_bytes(), f.chapter_id.to_bytes(), format!("{index:04}")],
                )?;
                for (doc, role) in std::iter::once((source, "main"))
                    .chain(translated.into_iter().map(|doc| (doc, "translation")))
                {
                    tx.execute("DELETE FROM doc_placements WHERE doc_id = ?1", [doc.to_bytes()])?;
                    tx.execute(
                        "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
                         VALUES (?1, ?2, ?3, ?4)",
                        rusqlite::params![f.context_id.to_bytes(), chapter.to_bytes(), doc.to_bytes(), role],
                    )?;
                    if role == "translation" {
                        tx.execute(
                            "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                                 translated_version_id, source_doc_id, source_revision_id, confirmed_utc_ms)
                             SELECT ?1, ?2, ?3, h.main_version_id, ?4, sh.working_revision_id, 1
                             FROM doc_heads h, doc_heads sh WHERE h.doc_id = ?3 AND sh.doc_id = ?4",
                            rusqlite::params![
                                Uuid::new_v4().as_bytes(),
                                f.context_id.to_bytes(),
                                doc.to_bytes(),
                                source.to_bytes()
                            ],
                        )?;
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    for _ in 0..3 {
        let start = std::time::Instant::now();
        let rows = status(&f);
        let count: usize = rows.iter().map(|(_, items)| items.len()).sum();
        eprintln!(
            "{} chapters, {count} translations: {:?}",
            rows.len(),
            start.elapsed()
        );
        assert_eq!((rows.len(), count), (1_001, 20_001));
    }
}
