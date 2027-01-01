//! Nghiệm thu P-B50: tạo bản dịch, danh sách bản dịch và Bản thảo chưa gắn nguồn.
use std::cell::Cell;

use rusqlite::trace::{TraceEvent, TraceEventCodes};

use super::*;
use crate::{
    common::error::AppError,
    foundation::n3_editor::EdDocCreateRes,
    modules::m10_tr::{
        TrTranslationCreateRes, Translation, UnlinkedDraft,
        comparison::{read_translations, read_unlinked_drafts},
    },
};

fn request(f: &Fixture) -> CreateTranslationReq {
    CreateTranslationReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        source_doc_id: f.vi_doc,
        source_revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
        language_tag: "en".into(),
        title: "Mùa gió chướng".into(),
    }
}

fn create(f: &Fixture, req: &CreateTranslationReq) -> Result<TrTranslationCreateRes, AppError> {
    create_translation(&f.vault, req, 10)
}

fn draft(
    f: &Fixture,
    title: &str,
    language: &str,
    volume_id: Option<crate::common::id::VolumeId>,
) -> DocId {
    let EdDocCreateRes { doc_id, .. } = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            volume_id,
            title: title.into(),
            doc_kind: DocKind::Prose,
            language_tag: language.into(),
        })
        .unwrap();
    doc_id
}

fn count(f: &Fixture, sql: &str) -> i64 {
    f.vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(sql, [], |row| row.get(0))?)
        })
        .unwrap()
}

fn doc_rows(f: &Fixture) -> [i64; 3] {
    ["docs", "objects", "tr_sources"]
        .map(|table| count(f, &format!("SELECT count(*) FROM {table}")))
}

fn unlinked(f: &Fixture) -> Vec<UnlinkedDraft> {
    list_unlinked_drafts(&f.vault, f.context_id).unwrap()
}

fn translations(f: &Fixture) -> Vec<Translation> {
    list_translations(&f.vault, f.context_id, f.vi_doc)
        .unwrap()
        .translations
}

pub(super) fn put_away(f: &Fixture, object: Uuid) {
    f.vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: object,
                    reason: None,
                    now: 20,
                },
                &[],
            )
        })
        .unwrap();
}

// Ca 2: bản thảo trống không tên cùng chỗ là thứ `ed_doc_create` sẽ mở lại.
#[test]
fn creates_a_new_doc_beside_an_empty_untitled_draft() {
    let f = Fixture::new();
    let empty = draft(&f, "", "vi", None);
    let before = f.open(empty).revision_id;
    let req = CreateTranslationReq {
        title: String::new(),
        ..request(&f)
    };

    let made = create(&f, &req).unwrap();

    assert_eq!(made.doc_id.0, req.op_id.0);
    assert_ne!(made.doc_id, empty);
    assert_eq!(f.open(empty).revision_id, before);
    let rows = translations(&f);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].doc_id, made.doc_id);
    assert_eq!(rows[0].language_tag, "en");
    assert_eq!(rows[0].version.version_id, made.version_id);
    assert_eq!(rows[0].source.source_binding_id, made.source_binding_id);
    assert_eq!(rows[0].source.status, Some(SourceStatus::Current));
    assert!(
        unlinked(&f)
            .iter()
            .any(|item| item.doc_id == empty && item.language_tag == "vi")
    );
}

// Ca 3: mốc của Doc khác chỉ lộ ra ở bước gắn nguồn, sau khi Doc đã được ghi trong giao dịch.
#[test]
fn leaves_nothing_behind_when_binding_the_source_fails() {
    let f = Fixture::new();
    let before = doc_rows(&f);
    let req = CreateTranslationReq {
        source_revision_id: f.versions(f.en_doc)[0].tip_revision_id,
        ..request(&f)
    };
    let error = create(&f, &req).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.fields.unwrap()[0].field, "source_revision_id");
    assert_eq!(doc_rows(&f), before);
}

// Ca 4: gửi lại sau khi nguồn đã đổi vẫn trả kết quả cũ và không đụng nguồn hiện tại.
#[test]
fn resending_returns_the_first_result_even_after_the_source_changed() {
    let f = Fixture::new();
    let req = request(&f);
    let made = create(&f, &req).unwrap();
    assert_eq!(create(&f, &req).unwrap(), made);

    f.add_version(f.vi_doc);
    let next = f.versions(f.vi_doc)[1].tip_revision_id;
    let change = SetSourceReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        translated_doc_id: made.doc_id,
        translated_version_id: made.version_id,
        source: SourceReference::Revision {
            doc_id: f.vi_doc,
            revision_id: next,
        },
        confirmed: true,
    };
    let current = set_source(&f.vault, &change, 11).unwrap();
    let before = doc_rows(&f);
    f.set_level(ModuleLevel::Off);
    // Lượt đầu đã ghi thì gửi lại vẫn đúng, kể cả khi tính năng nay đã tắt.
    assert_eq!(create(&f, &req).unwrap(), made);
    assert_eq!(doc_rows(&f), before);
    let rows = list_sources(&f.vault, f.context_id, made.doc_id).unwrap();
    assert_eq!(rows[0].source.as_ref().unwrap().source_binding_id, current);
    assert_eq!(
        count(&f, "SELECT count(*) FROM tr_sources WHERE active = 1"),
        1
    );

    let other_language = CreateTranslationReq {
        language_tag: "fr".into(),
        ..req.clone()
    };
    assert_eq!(
        create(&f, &other_language).unwrap_err().code,
        "conflict.state"
    );
    // Mã của một Doc không phải bản dịch.
    let taken = CreateTranslationReq {
        op_id: OpId(f.en_doc.0),
        ..req
    };
    assert_eq!(create(&f, &taken).unwrap_err().code, "conflict.state");
}

// Ca 14, 16: trùng ngôn ngữ, tắt tính năng, bản gốc ở Lưu trữ đều không tạo gì.
#[test]
fn refuses_same_language_disabled_pair_and_archived_original() {
    let f = Fixture::new();
    let before = doc_rows(&f);
    for language in ["vi", "vi-VN", "VI", ""] {
        let req = CreateTranslationReq {
            language_tag: language.into(),
            ..request(&f)
        };
        let error = create(&f, &req).unwrap_err();
        assert_eq!(error.code, "input.invalid", "{language}");
        assert_eq!(error.fields.unwrap()[0].field, "language_tag");
    }
    f.set_level(ModuleLevel::Off);
    let error = create(&f, &request(&f)).unwrap_err();
    assert_eq!(
        (error.code.as_ref(), error.detail.as_deref()),
        ("module.off", Some("lang.pair"))
    );
    f.set_level(ModuleLevel::Basic);
    let req = request(&f);
    put_away(&f, f.vi_doc.0);
    assert_eq!(create(&f, &req).unwrap_err().code, "notfound.archived");
    assert_eq!(doc_rows(&f), before);
}

// Bản dịch vào đúng Quyển đang chứa bản gốc, dù bản gốc là Chương hay Bản thảo.
#[test]
fn places_the_translation_in_the_volume_of_the_original() {
    let f = Fixture::new();
    let volume = f.add_volume();
    lib_chapter_move(
        &f.vault,
        LibChapterMoveReq {
            story_id: f.story_id,
            op_id: OpId::new(),
            chapter_id: f.chapter_id,
            context_id: Some(f.context_id),
            volume_id: Some(volume),
            before_chapter_id: None,
        },
        5,
    )
    .unwrap();
    let source_draft = draft(&f, "Nháp", "vi", Some(volume));
    // Bản gốc ở Chương thì bản dịch theo Chương (P-G25), Quyển đọc qua Chương.
    for (source, table) in [
        (
            f.vi_doc,
            "chapter_docs JOIN chapter_placements USING (context_id, chapter_id)",
        ),
        (source_draft, "doc_placements"),
    ] {
        let req = CreateTranslationReq {
            source_doc_id: source,
            source_revision_id: f.versions(source)[0].tip_revision_id,
            ..request(&f)
        };
        let made = create(&f, &req).unwrap();
        let placed: [u8; 16] = f
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    &format!("SELECT volume_id FROM {table} WHERE doc_id = ?1"),
                    [made.doc_id.to_bytes()],
                    |row| row.get(0),
                )?)
            })
            .unwrap();
        assert_eq!(placed, volume.to_bytes());
    }
}

// Ca 1, 6, 15: danh sách theo phiên bản đang viết, trạng thái và giờ lưu của mốc đang so.
#[test]
fn lists_translations_with_the_compared_point_and_skips_archived_ones() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Nguồn");
    let made = create(&f, &request(&f)).unwrap();
    f.save(made.doc_id, "First line of the draft");
    let row = || translations(&f).remove(0);
    let bound = f.versions(f.vi_doc)[0].tip_revision_id;
    let saved = |revision: Uuid| {
        f.vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT saved_utc_ms FROM doc_revisions WHERE revision_id = ?1",
                    [revision.as_bytes()],
                    |row| row.get::<_, i64>(0),
                )?)
            })
            .unwrap()
    };
    assert_eq!(row().first_line, "First line of the draft");
    assert_eq!(row().title, "Mùa gió chướng");
    assert_eq!(row().source_saved_utc_ms, Some(saved(bound)));

    let edited = f.save(f.vi_doc, "Nguồn đã sửa");
    assert_eq!(row().source.status, Some(SourceStatus::NeedsReview));
    assert_eq!(row().source_saved_utc_ms, Some(saved(bound)));
    let review = RecordReviewReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        translated_version_id: made.version_id,
        source_revision_id: edited,
        translated_revision_id: row().revision_id,
    };
    record_review(&f.vault, &review, 12).unwrap();
    let reviewed = row();
    assert_eq!(reviewed.source.status, Some(SourceStatus::Current));
    assert_eq!(reviewed.source_saved_utc_ms, Some(saved(edited)));
    // Rà không đổi mốc đã gắn.
    assert_eq!(
        reviewed.source.reference,
        SourceReference::Revision {
            doc_id: f.vi_doc,
            revision_id: bound
        }
    );

    // Phiên bản dịch mới chưa gắn nguồn thì rời danh sách theo nguồn, nhưng Doc vẫn ở Chương nên không
    // thành Bản thảo chưa gắn nguồn (P-G25).
    let second = f.add_version(made.doc_id);
    assert!(translations(&f).is_empty());
    assert!(unlinked(&f).iter().all(|item| item.doc_id != made.doc_id));
    let request = SetSourceReq {
        op_id: OpId::new(),
        translated_doc_id: made.doc_id,
        ..f.request(second, &f.versions(f.vi_doc)[0])
    };
    set_source(&f.vault, &request, 13).unwrap();
    assert_eq!(row().version.version_id, second);

    put_away(&f, made.doc_id.0);
    assert!(translations(&f).is_empty());
    assert!(!unlinked(&f).iter().any(|item| item.doc_id == made.doc_id));
    put_away(&f, f.vi_doc.0);
    let error = list_translations(&f.vault, f.context_id, f.vi_doc).unwrap_err();
    assert_eq!(error.code, "notfound.archived");
}

// Ngôn ngữ trả về là của đúng Doc gốc được hỏi, cả khi Doc đó chưa có bản dịch và khi tính năng tắt.
#[test]
fn reports_the_language_of_the_original_even_without_translations() {
    let f = Fixture::new();
    f.set_level(ModuleLevel::Off);
    for (doc, language) in [(f.vi_doc, "vi"), (f.en_doc, "en")] {
        let listed = list_translations(&f.vault, f.context_id, doc).unwrap();
        assert_eq!(listed.source_language_tag, language);
        assert!(listed.translations.is_empty());
    }
}

// Danh sách Bản thảo chưa gắn: mọi Quyển, không có Chương, sửa gần nhất trước, đọc được khi tắt.
#[test]
fn lists_unlinked_drafts_of_every_volume_newest_first() {
    let f = Fixture::new();
    let inside = draft(&f, "Trong Quyển", "en", Some(f.add_volume()));
    f.save(inside, "Dòng đầu\nDòng hai");
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE docs SET updated_utc_ms = 1 WHERE doc_id = ?1",
                [f.en_doc.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    f.set_level(ModuleLevel::Off);
    let drafts = unlinked(&f);
    let ids: Vec<DocId> = drafts.iter().map(|item| item.doc_id).collect();
    assert_eq!(ids, [inside, f.en_doc]);
    assert_eq!(drafts[0].first_line, "Dòng đầu");
    assert_eq!(drafts[1].first_line, "");
    assert_eq!(
        list_unlinked_drafts(&f.vault, ContextId(Uuid::new_v4()))
            .unwrap_err()
            .code,
        "notfound.object"
    );
}

thread_local! {
    static STATEMENTS: Cell<usize> = const { Cell::new(0) };
}

/// Số câu SQL của một lượt đọc, đếm trên đúng kết nối đang đọc.
pub(super) fn statements<T>(
    f: &Fixture,
    read: impl Fn(&rusqlite::Connection) -> Result<Vec<T>, AppError>,
) -> (usize, usize) {
    f.vault
        .read(DbFile::Workspace, |conn| {
            conn.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT,
                Some(|event| {
                    if matches!(event, TraceEvent::Stmt(..)) {
                        STATEMENTS.with(|total| total.set(total.get() + 1));
                    }
                }),
            );
            STATEMENTS.with(|total| total.set(0));
            let rows = read(conn);
            let seen = STATEMENTS.with(Cell::get);
            conn.trace_v2(TraceEventCodes::empty(), None);
            Ok((rows?.len(), seen))
        })
        .unwrap()
}

// Ca 20: số câu SQL không theo số bản, ở cỡ 1.000 Bản thảo và 20 bản dịch.
#[test]
fn list_queries_do_not_grow_with_the_number_of_docs() {
    let f = Fixture::new();
    let add = |drafts: usize, translations: usize| {
        f.vault
            .write(DbFile::Workspace, |tx| {
                for _ in 0..drafts {
                    crate::foundation::n3_editor::create_doc(
                        tx,
                        EdDocCreateReq {
                            op_id: OpId::new(),
                            context_id: f.context_id,
                            volume_id: None,
                            title: String::new(),
                            doc_kind: DocKind::Prose,
                            language_tag: "en".into(),
                        },
                    )?;
                }
                Ok(())
            })
            .unwrap();
        for _ in 0..translations {
            create(&f, &request(&f)).unwrap();
        }
    };
    let measure = || {
        let translations = statements(&f, |conn| {
            Ok(read_translations(conn, f.context_id, f.vi_doc)?.translations)
        });
        (
            translations,
            statements(&f, |conn| read_unlinked_drafts(conn, f.context_id)),
        )
    };
    add(1, 1);
    let ((one, listing), (two, drafting)) = measure();
    assert_eq!((one, two), (1, 2));
    assert!(listing > 0 && drafting > 0);
    add(998, 19);
    assert_eq!(measure(), ((20, listing), (1_000, drafting)));
}
