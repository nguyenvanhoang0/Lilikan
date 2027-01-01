//! Nghiệm thu P-G24: đổi ngôn ngữ của Doc và liên kết dịch còn hiệu lực.
use super::*;
use crate::{
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n3_editor::{EdDocLanguageSetReq, EdDocLanguageSetRes},
    },
    modules::m10_tr::TranslationLinks,
};

fn change(f: &Fixture, doc_id: DocId, tag: &str) -> EdDocLanguageSetRes {
    f.editor
        .ed_doc_language_set(
            EdDocLanguageSetReq {
                op_id: OpId::new(),
                context_id: f.context_id,
                doc_id,
                language_tag: tag.into(),
            },
            &[&TranslationLinks],
        )
        .unwrap()
}

fn saved(tag: &str) -> EdDocLanguageSetRes {
    EdDocLanguageSetRes::Saved {
        language_tag: tag.into(),
    }
}

fn blocked_by(res: &EdDocLanguageSetRes) -> Vec<DocId> {
    match res {
        EdDocLanguageSetRes::Blocked { docs } => docs.iter().map(|doc| doc.doc_id).collect(),
        EdDocLanguageSetRes::Saved { .. } => panic!("expected a blocked change"),
    }
}

fn languages(f: &Fixture) -> [String; 2] {
    [f.vi_doc, f.en_doc].map(|doc| f.open(doc).language_tag)
}

fn link(f: &Fixture) {
    let source = &f.versions(f.vi_doc)[0];
    let translated = f.versions(f.en_doc)[0].version_id;
    set_source(&f.vault, &f.request(translated, source), 10).unwrap();
}

// Nghiệm thu P-G24 ca 1: truyện dán vào mang nhầm tiếng Việt, đổi sang tiếng Anh thì có bản dịch tiếng Việt.
#[test]
fn a_mislabelled_original_can_be_translated_after_the_change() {
    let f = Fixture::new();
    let request = CreateTranslationReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        source_doc_id: f.vi_doc,
        source_revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
        language_tag: "vi".into(),
        title: "Bản dịch".into(),
    };
    let refused = create_translation(&f.vault, &request, 10).unwrap_err();
    assert_eq!(refused.code, "input.invalid");

    assert_eq!(change(&f, f.vi_doc, "en"), saved("en"));
    create_translation(&f.vault, &request, 11).unwrap();
}

// Nghiệm thu P-G24 ca 2, 3: chặn ở cả hai đầu, theo phần đầu của thẻ, nêu đúng Doc vướng và không ghi gì.
#[test]
fn refuses_to_make_both_ends_the_same_language() {
    let f = Fixture::new();
    link(&f);
    let vi_blocks_en = change(&f, f.en_doc, "VI-vn");
    assert_eq!(blocked_by(&vi_blocks_en), [f.vi_doc]);
    let EdDocLanguageSetRes::Blocked { docs } = change(&f, f.vi_doc, "en-GB") else {
        panic!("expected a blocked change");
    };
    assert_eq!(
        (docs[0].doc_id, docs[0].title.as_str()),
        (f.en_doc, "Translation")
    );
    assert_eq!(languages(&f), ["vi", "en"]);

    // Ca kề: ngôn ngữ thứ ba, hay biến thể vùng của chính nó, thì được.
    assert_eq!(change(&f, f.en_doc, "fr"), saved("fr"));
    assert_eq!(change(&f, f.vi_doc, "vi-VN"), saved("vi-VN"));
}

// Nghiệm thu P-G24 ca 5: liên kết vẫn còn hiệu lực trong kho khi bản dịch ở Lưu trữ hay lang.pair tắt.
#[test]
fn an_archived_translation_or_a_disabled_pair_still_blocks() {
    let f = Fixture::new();
    link(&f);
    f.set_level(ModuleLevel::Off);
    assert_eq!(blocked_by(&change(&f, f.vi_doc, "en")), [f.en_doc]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: f.en_doc.0,
                    reason: None,
                    now: 12,
                },
                &[],
            )
        })
        .unwrap();
    assert_eq!(blocked_by(&change(&f, f.vi_doc, "en")), [f.en_doc]);
}

// Nghiệm thu P-G24 bất biến 2, ca kề: liên kết đã thay không còn chặn, liên kết ở phiên bản cũ thì còn.
#[test]
fn only_links_in_effect_block() {
    let f = Fixture::new();
    link(&f);
    let first = f.versions(f.en_doc)[0].version_id;
    f.add_version(f.en_doc);
    assert_eq!(blocked_by(&change(&f, f.vi_doc, "en")), [f.en_doc]);

    let outside = SetSourceReq {
        op_id: OpId::new(),
        source: SourceReference::External(ExternalSource {
            label: "Bản in".into(),
            url: None,
        }),
        confirmed: true,
        ..f.request(first, &f.versions(f.vi_doc)[0])
    };
    set_source(&f.vault, &outside, 13).unwrap();
    assert_eq!(change(&f, f.vi_doc, "en"), saved("en"));
}
