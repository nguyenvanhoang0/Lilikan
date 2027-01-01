//! Nghiệm thu P-G25 ca 11: nhập lại gói đã xuất trước khi đánh dấu, bỏ đánh dấu hay hoàn tác.
use std::path::Path;

use super::{
    super::types::{CreateTranslationReq, SetSourceReq},
    codec::{import_with_m10, reviews::story_package},
    *,
};
use crate::{
    common::file_ops::TempDir,
    foundation::{
        n1_vault::import::{ImportDecision, ImportRequest},
        n2_library::{DraftMove, LibDraftsMoveReq, lib_drafts_move},
    },
    modules::m10_tr::{TrSourceClearReq, TrSourceClearUndoReq, clear_source, undo_clear_source},
};

const DECISIONS: [ImportDecision; 2] = [ImportDecision::KeepLocal, ImportDecision::TakeIncoming];

/// Kho có bản dịch EN của Chương 1, đã có chữ.
fn translated() -> (Fixture, DocId) {
    let f = Fixture::new();
    f.save(f.vi_doc, "Chương một.");
    let made = create_translation(
        &f.vault,
        &CreateTranslationReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            source_doc_id: f.vi_doc,
            source_revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
            language_tag: "en".into(),
            title: "Mill Bridge".into(),
        },
        30,
    )
    .unwrap()
    .doc_id;
    f.save(made, "Chapter one.");
    (f, made)
}

fn clear(f: &Fixture, doc_id: DocId) -> OpId {
    let op_id = OpId::new();
    let req = TrSourceClearReq {
        op_id,
        context_id: f.context_id,
        doc_id,
    };
    clear_source(&f.vault, &req, 70).unwrap();
    op_id
}

fn import(
    f: &Fixture,
    package: &Path,
    doc: DocId,
    decision: ImportDecision,
) -> Result<(), AppError> {
    let request = ImportRequest {
        decisions: [(doc.0, decision)].into(),
        ..Default::default()
    };
    import_with_m10(&f.vault, package, &request)
}

/// Vai trong Chương, và số chỗ Doc đang đứng (Chương hoặc Bản thảo): luôn phải là một.
fn place(f: &Fixture, doc: DocId) -> (Option<String>, i64) {
    f.vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT role_code FROM chapter_docs WHERE doc_id = ?1),
                        (SELECT count(*) FROM chapter_docs WHERE doc_id = ?1)
                          + (SELECT count(*) FROM doc_placements WHERE doc_id = ?1)",
                [doc.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap()
}

fn in_chapter() -> (Option<String>, i64) {
    (Some("translation".into()), 1)
}

fn is_bound(f: &Fixture, doc: DocId) -> bool {
    list_sources(&f.vault, f.context_id, doc).unwrap()[0]
        .source
        .is_some()
}

// Ca A: gói xuất lúc EN còn là Bản thảo ở một Quyển, rồi EN được gắn vào Chương 1.
#[test]
fn a_package_from_before_the_marking_still_imports() {
    for decision in DECISIONS {
        let f = Fixture::new();
        f.save(f.vi_doc, "Chương một.");
        f.save(f.en_doc, "Chapter one.");
        lib_drafts_move(
            &f.editor,
            LibDraftsMoveReq {
                op_id: OpId::new(),
                from_context_id: f.context_id,
                story_id: f.story_id,
                volume_id: Some(f.add_volume()),
                moves: vec![DraftMove {
                    doc_id: f.en_doc,
                    before_doc_id: None,
                }],
            },
            33,
            &[],
        )
        .unwrap();
        let out = TempDir::new();
        let package = story_package(&f, &out);
        set_source(
            &f.vault,
            &SetSourceReq {
                op_id: OpId::new(),
                context_id: f.context_id,
                translated_doc_id: f.en_doc,
                translated_version_id: f.versions(f.en_doc)[0].version_id,
                source: SourceReference::Revision {
                    doc_id: f.vi_doc,
                    revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
                },
                confirmed: true,
            },
            40,
        )
        .unwrap();
        import(&f, &package, f.en_doc, decision).unwrap();
        assert_eq!(place(&f, f.en_doc), in_chapter(), "{decision:?}");
        assert!(is_bound(&f, f.en_doc), "{decision:?}");
    }
}

// Ca B: gói xuất lúc EN ở Chương, rồi EN được bỏ đánh dấu. Giữ thì EN vẫn là Bản thảo; Nhận thì từ chối
// trước khi ghi, vì Doc không đứng được hai chỗ.
#[test]
fn a_package_from_before_the_clear_imports_or_names_the_document() {
    let (f, made) = translated();
    let out = TempDir::new();
    let package = story_package(&f, &out);
    clear(&f, made);

    let error = import(&f, &package, made, ImportDecision::TakeIncoming).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert!(
        format!("{error:?}").contains(&made.0.to_string()),
        "{error:?}"
    );
    assert_eq!(place(&f, made), (None, 1));

    import(&f, &package, made, ImportDecision::KeepLocal).unwrap();
    assert_eq!(place(&f, made), (None, 1));
    assert!(!is_bound(&f, made));
}

// Ca C: gói xuất giữa lúc đã bỏ đánh dấu, rồi hoàn tác.
#[test]
fn a_package_from_before_the_undo_still_imports() {
    for decision in DECISIONS {
        let (f, made) = translated();
        let target_op_id = clear(&f, made);
        let out = TempDir::new();
        let package = story_package(&f, &out);
        let undo = TrSourceClearUndoReq {
            op_id: OpId::new(),
            target_op_id,
        };
        undo_clear_source(&f.vault, &undo, 80).unwrap();
        import(&f, &package, made, decision).unwrap();
        // Nhận thì liên kết theo gói, chỗ ở Chương là của máy này.
        assert_eq!(place(&f, made), in_chapter(), "{decision:?}");
        assert_eq!(is_bound(&f, made), decision == ImportDecision::KeepLocal);
    }
}
