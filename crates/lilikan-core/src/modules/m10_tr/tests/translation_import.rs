//! Nghiệm thu P-G90 ca 7 đến 11: bản dịch là một mục riêng khi nhập gói, kèm đúng mốc nó dịch từ đó.
use std::{num::NonZeroUsize, path::PathBuf};

use super::{
    super::types::{CreateTranslationReq, SetSourceReq},
    codec::{restored_copy, reviews::story_package},
    *,
};
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        error::AppError,
        file_ops::TempDir,
    },
    foundation::{
        n1_vault::{
            archive::purge,
            import::{
                ImportDecision, ImportItem, ImportRequest, ImportResult, stage_import_package,
                vault_import, vault_import_preview,
            },
            package::{CodecRegistry, RestoreCodecRegistry},
            storage::Vault,
        },
        n2_library::{
            DraftChapterHook, LibChapterCreateReq, LibDraftToChapterReq, lib_chapter_create,
            lib_draft_to_chapter_with_hooks,
        },
        n3_editor::{EdDocRenameReq, Editor},
        n4_versions::revision_content,
    },
    modules::m10_tr::{TrPackageCodec, TrSourceClearReq, TranslationPlaces, clear_source},
};

const KEEP: ImportDecision = ImportDecision::KeepLocal;
const TAKE: ImportDecision = ImportDecision::TakeIncoming;

/// Hai máy cùng xuất phát từ một kho: máy nhà và máy xách tay, cùng mọi ID.
struct Pair {
    home: Fixture,
    laptop: Fixture,
}

impl Pair {
    fn new(start: impl FnOnce(&Fixture)) -> Self {
        let home = Fixture::new();
        home.save(home.vi_doc, "Cầu cũ.");
        // Chương trống cuối được mở lại, nên Chương hai chỉ tạo khi Chương một đã có chữ.
        start(&home);
        let (directory, vault) = restored_copy(&home);
        let laptop = Fixture {
            editor: Editor::new(vault.clone()),
            vault,
            directory,
            ..home
        };
        Self { home, laptop }
    }
}

fn translate(f: &Fixture, source: DocId, text: &str) -> DocId {
    let doc = create_translation(
        &f.vault,
        &CreateTranslationReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            source_doc_id: source,
            source_revision_id: f.versions(source)[0].tip_revision_id,
            language_tag: "en".into(),
            title: "Mill Bridge".into(),
        },
        30,
    )
    .unwrap()
    .doc_id;
    f.save(doc, text);
    doc
}

fn bind(f: &Fixture, translated: DocId, source: DocId) {
    set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: translated,
            translated_version_id: f.versions(translated)[0].version_id,
            source: SourceReference::Revision {
                doc_id: source,
                revision_id: f.versions(source)[0].tip_revision_id,
            },
            confirmed: true,
        },
        41,
    )
    .unwrap();
}

fn export(f: &Fixture) -> (TempDir, PathBuf) {
    let out = TempDir::new();
    let path = story_package(f, &out);
    (out, path)
}

fn items(f: &Fixture, package: &Path) -> Vec<ImportItem> {
    let mut capture = CodecRegistry::default();
    capture.register(&TrPackageCodec).unwrap();
    let mut restore = RestoreCodecRegistry::default();
    restore.register(&TrPackageCodec).unwrap();
    vault_import_preview(&f.vault, package, &capture, &restore)
        .unwrap()
        .items
}

fn run(
    vault: &Vault,
    package: &Path,
    job: Uuid,
    decisions: &[(Uuid, ImportDecision)],
) -> Result<ImportResult, AppError> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&TrPackageCodec).unwrap();
    let staged = stage_import_package(vault, package, job, &codecs)?;
    let request = ImportRequest {
        decisions: decisions.iter().copied().collect(),
        ..Default::default()
    };
    vault_import(vault, staged, &codecs, &request)
}

/// Nhập, ngắt ngay sau mỗi lô đã chốt rồi chạy tiếp cùng mã việc, và gửi lại khi đã xong.
fn import(f: &Fixture, package: &Path, decisions: &[(Uuid, ImportDecision)]) -> ImportResult {
    let job = Uuid::new_v4();
    let point = "import.after_batch_commit";
    let go = || run(&f.vault, package, job, decisions);
    let (stopped, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], go).unwrap();
    match stopped {
        Err(error) => assert!(is_breakpoint(&error, point), "{error:?}"),
        Ok(result) => return result,
    }
    let result = go().unwrap();
    let unresolved = &result.status.receipt.as_ref().unwrap()["unresolved_items"];
    assert_eq!(unresolved, &json!([]));
    let again = go().unwrap();
    assert_eq!(again.unsourced_translations, result.unsourced_translations);
    assert_eq!(again.status.receipt, result.status.receipt);
    result
}

fn text(f: &Fixture, sql: &str, doc: DocId) -> String {
    f.vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(sql, [doc.to_bytes()], |row| row.get(0))?)
        })
        .unwrap()
}

/// Chữ của mốc mà `sql` chọn theo Doc.
fn words(f: &Fixture, sql: &str, doc: DocId) -> String {
    f.vault
        .read(DbFile::Workspace, |db| {
            let (owner, revision) = db.query_row(sql, [doc.to_bytes()], |row| {
                Ok((
                    DocId::from_bytes(row.get(0)?),
                    Uuid::from_bytes(row.get(1)?),
                ))
            })?;
            let content = revision_content(db, f.context_id, owner, revision)?;
            Ok(content["content"][0]["content"][0]["text"]
                .as_str()
                .unwrap()
                .to_owned())
        })
        .unwrap()
}

/// Chữ đang viết của Doc.
fn working(f: &Fixture, doc: DocId) -> String {
    words(
        f,
        "SELECT doc_id, working_revision_id FROM doc_heads WHERE doc_id = ?1",
        doc,
    )
}

/// Chữ của mốc nguồn mà bản dịch đang trỏ.
fn source_text(f: &Fixture, doc: DocId) -> String {
    words(
        f,
        "SELECT source_doc_id, source_revision_id FROM tr_sources
         WHERE translated_doc_id = ?1 AND active = 1",
        doc,
    )
}

/// Các mốc của Doc có hai bản cùng chữ.
fn repeated(f: &Fixture, doc: DocId) -> String {
    text(
        f,
        "SELECT (count(*) - count(DISTINCT content_key)) || '' FROM doc_revisions WHERE doc_id = ?1",
        doc,
    )
}

fn marked(f: &Fixture, doc: DocId) -> String {
    text(
        f,
        "SELECT count(*) || '' FROM doc_pins JOIN doc_revisions USING (revision_id)
         WHERE doc_id = ?1 AND reason_code = 'review' AND reason_part = 'n1_reference'",
        doc,
    )
}

/// Vai của Doc trong Chương và số chỗ nó đứng.
fn place(f: &Fixture, doc: DocId) -> String {
    text(
        f,
        "SELECT coalesce((SELECT role_code FROM chapter_docs WHERE doc_id = ?1), 'draft') || ' '
           || ((SELECT count(*) FROM chapter_docs WHERE doc_id = ?1)
               + (SELECT count(*) FROM doc_placements WHERE doc_id = ?1))",
        doc,
    )
}

fn shown(items: &[ImportItem]) -> Vec<(Uuid, Option<i64>, Option<&str>, bool)> {
    items
        .iter()
        .map(|item| {
            (
                item.id,
                item.chapter_no,
                item.language_tag.as_deref(),
                item.take_incoming_allowed,
            )
        })
        .collect()
}

// Ca 7: hai mục «Chương 1» và «Chương 1 · en», mỗi mục một lựa chọn, ở mọi cặp lựa chọn.
#[test]
fn case_07_a_translation_is_its_own_item() {
    for (chapter, translation) in [(KEEP, TAKE), (TAKE, KEEP), (KEEP, KEEP), (TAKE, TAKE)] {
        let mut en = None;
        let pair = Pair::new(|f| en = Some(translate(f, f.vi_doc, "Old bridge.")));
        let (home, laptop, en) = (&pair.home, &pair.laptop, en.unwrap());
        home.save(home.vi_doc, "Cầu ở nhà.");
        laptop.save(home.vi_doc, "Cầu xách tay.");
        laptop.save(en, "Laptop bridge.");
        let (_out, package) = export(laptop);

        let listed = items(home, &package);
        assert_eq!(
            shown(&listed),
            [
                (home.chapter_id.0, Some(1), None, true),
                (en.0, Some(1), Some("en"), true)
            ]
        );
        assert_eq!(listed[1].title.as_deref(), Some("Mill Bridge"));
        import(
            home,
            &package,
            &[(home.chapter_id.0, chapter), (en.0, translation)],
        );
        let expected = |choice, local: &str, incoming: &str| {
            if choice == KEEP { local } else { incoming }.to_owned()
        };
        assert_eq!(
            working(home, home.vi_doc),
            expected(chapter, "Cầu ở nhà.", "Cầu xách tay.")
        );
        assert_eq!(
            working(home, en),
            expected(translation, "Old bridge.", "Laptop bridge.")
        );
        // Bản dịch vẫn dịch từ mốc cũ, và vẫn ở Chương.
        assert_eq!(source_text(home, en), "Cầu cũ.");
        assert_eq!(place(home, en), "translation 1");
    }
}

// Ca 7 kề bên: khóa của bản dịch không lan sang Chương.
#[test]
fn case_07_a_locked_translation_leaves_the_chapter_free() {
    let mut en = None;
    let pair = Pair::new(|f| en = Some(translate(f, f.vi_doc, "Old bridge.")));
    let (home, laptop, en) = (&pair.home, &pair.laptop, en.unwrap());
    let second = lib_chapter_create(
        &home.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: home.story_id,
            context_id: None,
            volume_id: None,
        },
        20,
    )
    .unwrap();
    home.save(second.doc_id, "Chương hai.");
    // Ở nhà bản tiếng Anh nay dịch Chương hai.
    bind(home, en, second.doc_id);
    laptop.save(home.vi_doc, "Cầu xách tay.");
    let (_out, package) = export(laptop);
    let listed = items(home, &package);
    assert_eq!(
        shown(&listed),
        [
            (home.chapter_id.0, Some(1), None, true),
            (en.0, Some(1), Some("en"), false)
        ]
    );
    assert_eq!(
        listed[1].take_incoming_blocked.as_deref(),
        Some("doc_moved")
    );
    import(home, &package, &[(home.chapter_id.0, TAKE), (en.0, KEEP)]);
    assert_eq!(working(home, home.vi_doc), "Cầu xách tay.");
}

// Ca 7b: sửa bản Việt rồi mới dịch ở máy xách tay; ở nhà Giữ bản Việt, Nhận bản Anh (mới hoặc đã có).
#[test]
fn case_07b_the_source_milestone_comes_with_the_translation() {
    for exists in [false, true] {
        let mut en = None;
        let pair = Pair::new(|f| en = exists.then(|| translate(f, f.vi_doc, "Old bridge.")));
        let (home, laptop) = (&pair.home, &pair.laptop);
        let kept = home.save(home.vi_doc, "Cầu ở nhà.");
        laptop.save(home.vi_doc, "Cầu xách tay.");
        let en = match en {
            Some(en) => {
                laptop.save(en, "Laptop bridge.");
                bind(laptop, en, home.vi_doc);
                en
            }
            None => translate(laptop, home.vi_doc, "Laptop bridge."),
        };
        laptop.save(home.vi_doc, "Cầu xách tay, sửa tiếp.");
        let (_out, package) = export(laptop);

        let mut choices = vec![(home.chapter_id.0, KEEP)];
        choices.extend(exists.then_some((en.0, TAKE)));
        import(home, &package, &choices);
        assert_eq!(working(home, home.vi_doc), "Cầu ở nhà.");
        assert_eq!(home.versions(home.vi_doc)[0].tip_revision_id, kept);
        assert_eq!(working(home, en), "Laptop bridge.");
        assert_eq!(source_text(home, en), "Cầu xách tay.");
        assert_eq!(marked(home, home.vi_doc), "1");
        assert_eq!(repeated(home, home.vi_doc), "0");
        let row = &list_sources(&home.vault, home.context_id, en).unwrap()[0];
        assert_eq!(
            row.source.as_ref().unwrap().status,
            Some(SourceStatus::NeedsReview)
        );

        // Nhập lại đúng gói: không hỏi lại bản dịch, không nạp mốc lần hai.
        let again = items(home, &package);
        assert_eq!(
            again.iter().map(|item| item.id).collect::<Vec<_>>(),
            [home.chapter_id.0]
        );
        import(home, &package, &[(home.chapter_id.0, KEEP)]);
        assert_eq!(marked(home, home.vi_doc), "1");
        // Gói và bản sao lưu của kho này mang đủ mốc đó.
        let (_root, copy) = restored_copy(home);
        let copied = Fixture {
            editor: Editor::new(copy.clone()),
            vault: copy,
            directory: TempDir::new(),
            ..*home
        };
        assert_eq!(source_text(&copied, en), "Cầu xách tay.");
    }
}

// Ca 7b kề bên: bản Việt dịch từ một phiên bản chỉ có ở máy xách tay.
#[test]
fn case_07b_a_milestone_of_an_unknown_version_joins_the_current_one() {
    let pair = Pair::new(|_| {});
    let (home, laptop) = (&pair.home, &pair.laptop);
    home.save(home.vi_doc, "Cầu ở nhà.");
    laptop.add_version(home.vi_doc);
    let revision = laptop.save(home.vi_doc, "Cầu bản hai.");
    let en = laptop.en_doc;
    set_source(
        &laptop.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: laptop.context_id,
            translated_doc_id: en,
            translated_version_id: laptop.versions(en)[0].version_id,
            source: SourceReference::Revision {
                doc_id: home.vi_doc,
                revision_id: revision,
            },
            confirmed: false,
        },
        41,
    )
    .unwrap();
    laptop.save(en, "Bridge two.");
    let (_out, package) = export(laptop);
    let choices = [(home.chapter_id.0, KEEP), (en.0, TAKE)];
    import(home, &package, &choices);
    assert_eq!(home.versions(home.vi_doc).len(), 1);
    assert_eq!(working(home, home.vi_doc), "Cầu ở nhà.");
    assert_eq!(source_text(home, en), "Cầu bản hai.");
    let again = items(home, &package);
    assert!(again.iter().all(|item| item.id != en.0), "{again:?}");
}

// Ca 7c: Nhận cả hai. Không lỗi, không hai mốc trùng nội dung, và nhập lại không hỏi gì.
#[test]
fn case_07c_taking_both_writes_the_text_once() {
    for continued in [false, true] {
        let pair = Pair::new(|_| {});
        let (home, laptop) = (&pair.home, &pair.laptop);
        home.save(home.vi_doc, "Cầu ở nhà.");
        laptop.save(home.vi_doc, "Cầu xách tay.");
        let en = translate(laptop, home.vi_doc, "Laptop bridge.");
        if continued {
            laptop.save(home.vi_doc, "Cầu xách tay, sửa tiếp.");
        }
        let (_out, package) = export(laptop);
        import(home, &package, &[(home.chapter_id.0, TAKE)]);
        let taken = if continued {
            "Cầu xách tay, sửa tiếp."
        } else {
            "Cầu xách tay."
        };
        assert_eq!(working(home, home.vi_doc), taken);
        assert_eq!(source_text(home, en), "Cầu xách tay.");
        assert_eq!(repeated(home, home.vi_doc), "0");
        assert_eq!(items(home, &package).len(), 0);
    }
}

// Ca 8: gói đánh dấu một bản thảo là bản dịch của Chương, ở nhà vẫn là bản thảo.
#[test]
fn case_08_a_draft_can_take_the_role_and_the_place() {
    for choice in [TAKE, KEEP] {
        let pair = Pair::new(|f| {
            f.save(f.en_doc, "Windmill.");
        });
        let (home, laptop) = (&pair.home, &pair.laptop);
        let en = home.en_doc;
        bind(laptop, en, home.vi_doc);
        laptop.save(home.vi_doc, "Cầu xách tay.");
        let (_out, package) = export(laptop);
        assert_eq!(
            shown(&items(home, &package)),
            [
                (home.chapter_id.0, Some(1), None, true),
                (en.0, Some(1), Some("en"), true)
            ]
        );
        import(home, &package, &[(home.chapter_id.0, TAKE), (en.0, choice)]);
        assert_eq!(working(home, home.vi_doc), "Cầu xách tay.");
        if choice == TAKE {
            assert_eq!(place(home, en), "translation 1");
            assert_eq!(source_text(home, en), "Cầu cũ.");
            assert_eq!(items(home, &package).len(), 0);
        } else {
            // Bản thảo này chưa từng xếp chỗ nên không có dòng vị trí.
            assert_eq!(place(home, en), "draft 0");
            let row = &list_sources(&home.vault, home.context_id, en).unwrap()[0];
            assert!(row.source.is_none());
        }
    }
}

// Ca 9: ở nhà là bản dịch, gói là bản thảo. Giữ vai ở kho, chữ và tên vẫn nhận được.
#[test]
fn case_09_the_local_role_stays_while_the_text_is_taken() {
    let pair = Pair::new(|f| {
        f.save(f.en_doc, "Windmill.");
    });
    let (home, laptop) = (&pair.home, &pair.laptop);
    let en = home.en_doc;
    bind(home, en, home.vi_doc);
    laptop.save(en, "Laptop bridge.");
    laptop
        .editor
        .ed_doc_rename(EdDocRenameReq {
            op_id: OpId::new(),
            context_id: laptop.context_id,
            doc_id: en,
            title: "Windmill Bridge".into(),
        })
        .unwrap();
    let (_out, package) = export(laptop);
    let listed = items(home, &package);
    assert_eq!(listed.len(), 1);
    assert!(listed[0].take_incoming_allowed);
    import(home, &package, &[(en.0, TAKE)]);
    assert_eq!(place(home, en), "translation 1");
    assert_eq!(working(home, en), "Laptop bridge.");
    assert_eq!(source_text(home, en), "Cầu cũ.");
    assert_eq!(
        text(home, "SELECT title FROM docs WHERE doc_id = ?1", en),
        "Windmill Bridge"
    );
}

/// Xóa hẳn khỏi kho này, như tác giả xóa vĩnh viễn ở Lưu trữ.
fn erase(f: &Fixture, root: Uuid, children: &[Uuid]) {
    let operation = |now| ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: root,
        reason: None,
        now,
    };
    f.vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &operation(50), children)?;
            purge(tx, &operation(51), &[])
        })
        .unwrap();
}

// Ca 10: bản gốc đã xóa hẳn ở nhà. Bản dịch vào thành bản thảo chưa có nguồn, và được nêu tên.
#[test]
fn case_10_a_translation_without_its_original_becomes_a_draft() {
    for in_chapter in [true, false] {
        let mut draft = None;
        let pair = Pair::new(|f| {
            let made = f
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
            f.save(made, "Nháp.");
            draft = Some(made);
        });
        let (home, laptop, draft) = (&pair.home, &pair.laptop, draft.unwrap());
        let source = if in_chapter { home.vi_doc } else { draft };
        let en = translate(laptop, source, "Laptop bridge.");
        let (_out, package) = export(laptop);
        if in_chapter {
            erase(home, home.chapter_id.0, &[home.vi_doc.0]);
        } else {
            erase(home, draft.0, &[]);
        }
        let result = import(home, &package, &[]);
        let named: Vec<_> = result
            .unsourced_translations
            .iter()
            .map(|found| {
                (
                    found.doc_id,
                    found.title.as_str(),
                    found.language_tag.as_str(),
                )
            })
            .collect();
        assert_eq!(named, [(en.0, "Mill Bridge", "en")], "{:?}", result.status);
        assert_eq!(
            result.status.receipt.as_ref().unwrap()["unsourced_translations"][0]["title"],
            "Mill Bridge"
        );
        // Chương không còn thì bản dịch được xếp chỗ ngoài Quyển; bản thảo của gói giữ chỗ như trong gói.
        let expected = if in_chapter { "draft 1" } else { "draft 0" };
        assert_eq!(place(home, en), expected);
        assert_eq!(working(home, en), "Laptop bridge.");
        let row = &list_sources(&home.vault, home.context_id, en).unwrap()[0];
        assert!(row.source.is_none());
        // Nhập lại không hỏi về liên kết không nạp được.
        assert_eq!(items(home, &package).len(), 0);
        assert_eq!(import(home, &package, &[]).unsourced_translations, []);
    }
}

// Ca 8 kề bên: ở nhà vừa bỏ đánh dấu, gói cũ còn đánh dấu. Nhận thì vai và liên kết về theo gói.
#[test]
fn case_08_taking_an_old_mark_after_a_clear() {
    let mut en = None;
    let pair = Pair::new(|f| en = Some(translate(f, f.vi_doc, "Old bridge.")));
    let (home, laptop, en) = (&pair.home, &pair.laptop, en.unwrap());
    let (_out, package) = export(laptop);
    clear_source(
        &home.vault,
        &TrSourceClearReq {
            op_id: OpId::new(),
            context_id: home.context_id,
            doc_id: en,
        },
        70,
    )
    .unwrap();
    import(home, &package, &[(en.0, TAKE)]);
    assert_eq!(place(home, en), "translation 1");
    assert_eq!(source_text(home, en), "Cầu cũ.");
}

// Ca 13: Chương chỉ bị dời chỗ, bản dịch y hệt ở hai bên. Xem trước và lượt ghi cùng nói không nhận được.
#[test]
fn case_13_a_moved_chapter_reads_the_same_in_preview_and_import() {
    let pair = Pair::new(|f| {
        translate(f, f.vi_doc, "Old bridge.");
        let made = lib_chapter_create(
            &f.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: f.story_id,
                context_id: None,
                volume_id: None,
            },
            20,
        )
        .unwrap();
        f.save(made.doc_id, "Chương hai.");
    });
    let (home, laptop) = (&pair.home, &pair.laptop);
    lib_chapter_move(
        &laptop.vault,
        LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: laptop.story_id,
            context_id: None,
            chapter_id: laptop.chapter_id,
            volume_id: None,
            before_chapter_id: None,
        },
        60,
    )
    .unwrap();
    let (_out, package) = export(laptop);
    let listed = items(home, &package);
    assert_eq!(shown(&listed), [(home.chapter_id.0, Some(1), None, false)]);
    assert_eq!(
        listed[0].take_incoming_blocked.as_deref(),
        Some("chapter_structure")
    );
    let job = Uuid::new_v4();
    let result = run(&home.vault, &package, job, &[(home.chapter_id.0, TAKE)]).unwrap();
    let left = result.status.receipt.unwrap()["unresolved_items"].clone();
    assert_eq!(left.as_array().unwrap().len(), 1, "{left}");
}

// Ca 7 kề bên: hai máy thêm bản dịch theo thứ tự khác nhau. Thứ tự không phải một câu hỏi, và không khóa mục.
#[test]
fn case_07_the_order_of_translations_is_not_a_question() {
    let pair = Pair::new(|f| {
        f.save(f.en_doc, "Windmill.");
    });
    let (home, laptop) = (&pair.home, &pair.laptop);
    translate(home, home.vi_doc, "Home bridge.");
    bind(home, home.en_doc, home.vi_doc);
    bind(laptop, home.en_doc, home.vi_doc);
    laptop.save(home.en_doc, "Laptop windmill.");
    let (_out, package) = export(laptop);
    let listed = items(home, &package);
    assert_eq!(shown(&listed), [(home.en_doc.0, Some(1), Some("en"), true)]);
    import(home, &package, &[(home.en_doc.0, TAKE)]);
    assert_eq!(working(home, home.en_doc), "Laptop windmill.");
    assert_eq!(place(home, home.en_doc), "translation 1");
}

fn new_chapter(f: &Fixture, text: &str) -> (Uuid, DocId) {
    let made = lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            context_id: None,
            volume_id: None,
        },
        20,
    )
    .unwrap();
    f.save(made.doc_id, text);
    (made.chapter_id.0, made.doc_id)
}

// Ca 8 kề bên: Chương của gói chưa có ở nhà. Bản dịch không biến Chương mới thành câu hỏi, dù ở nhà nó là bản
// thảo hay đang thuộc Chương khác.
#[test]
fn case_08_a_translation_does_not_hold_a_new_chapter() {
    for (elsewhere, choice) in [(false, TAKE), (false, KEEP), (true, KEEP)] {
        let pair = Pair::new(|f| {
            f.save(f.en_doc, "Windmill.");
        });
        let (home, laptop) = (&pair.home, &pair.laptop);
        let en = home.en_doc;
        let (_, text) = new_chapter(laptop, "Chương hai.");
        bind(laptop, en, text);
        if elsewhere {
            bind(home, en, home.vi_doc);
        }
        let (_out, package) = export(laptop);
        let listed = items(home, &package);
        assert_eq!(
            listed.iter().map(|item| item.id).collect::<Vec<_>>(),
            [en.0]
        );
        assert_eq!(listed[0].take_incoming_allowed, !elsewhere);
        import(home, &package, &[(en.0, choice)]);
        assert_eq!(place(home, text), "main 1");
        let expected = match (elsewhere, choice) {
            (true, _) => "Cầu cũ.",
            (false, TAKE) => "Chương hai.",
            _ => {
                assert_eq!(place(home, en), "draft 0");
                continue;
            }
        };
        assert_eq!(place(home, en), "translation 1");
        assert_eq!(source_text(home, en), expected);
    }
}

// Ca 8 kề bên: nháp kèm bản dịch đã thành Chương ở máy kia (P-C46). Cả hai cùng vào Chương hoặc cùng ở lại.
#[test]
fn case_08_a_draft_and_its_translation_become_a_chapter_together() {
    for choice in [TAKE, KEEP] {
        let mut found = None;
        let pair = Pair::new(|f| {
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
            f.save(draft, "Nháp.");
            found = Some((draft, translate(f, draft, "Draft.")));
        });
        let (home, laptop, (draft, en)) = (&pair.home, &pair.laptop, found.unwrap());
        let hooks: &[&dyn DraftChapterHook] = &[&TranslationPlaces];
        let chapter = lib_draft_to_chapter_with_hooks(
            &laptop.vault,
            LibDraftToChapterReq {
                op_id: OpId::new(),
                context_id: laptop.context_id,
                doc_id: draft,
                volume_id: None,
                after_chapter_id: None,
            },
            32,
            hooks,
        )
        .unwrap()
        .chapter_id
        .0;
        let (_out, package) = export(laptop);
        let listed = items(home, &package);
        assert_eq!(
            listed.iter().map(|item| item.id).collect::<Vec<_>>(),
            [chapter]
        );
        assert!(listed[0].take_incoming_allowed);
        import(home, &package, &[(chapter, choice)]);
        if choice == TAKE {
            assert_eq!(place(home, draft), "main 1");
            assert_eq!(place(home, en), "translation 1");
        } else {
            assert!(place(home, draft).starts_with("draft"));
            assert!(place(home, en).starts_with("draft"));
        }
        assert_eq!(source_text(home, en), "Nháp.");
    }
}
