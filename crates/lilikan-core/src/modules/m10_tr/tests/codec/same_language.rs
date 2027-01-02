//! Nghiệm thu P-G28 ca 10: liên kết dịch từ gói gặp hai bài mà ở máy này đang cùng ngôn ngữ.
use super::*;
use crate::{
    foundation::{
        n1_vault::import::{ImportItem, ImportPreview},
        n3_editor::{EdDocLanguageSetReq, EdDocLanguageSetRes, Editor},
    },
    modules::m10_tr::{
        TranslationLinks,
        comparison::{list_sources, list_translations},
    },
};

fn change_language(vault: &Vault, context_id: ContextId, doc_id: DocId, tag: &str) {
    let res = Editor::new(vault.clone())
        .ed_doc_language_set(
            EdDocLanguageSetReq {
                op_id: OpId::new(),
                context_id,
                doc_id,
                language_tag: tag.into(),
            },
            &[&TranslationLinks],
        )
        .unwrap();
    assert!(matches!(res, EdDocLanguageSetRes::Saved { .. }));
}

fn preview(vault: &Vault, package: &Path) -> ImportPreview {
    let mut writers = CodecRegistry::default();
    writers.register(&TrPackageCodec).unwrap();
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&TrPackageCodec).unwrap();
    vault_import_preview(vault, package, &writers, &readers).unwrap()
}

fn only_item(vault: &Vault, package: &Path) -> ImportItem {
    let mut items = preview(vault, package).items;
    assert_eq!(items.len(), 1, "{items:?}");
    items.remove(0)
}

#[test]
fn takes_the_link_and_marks_documents_of_the_same_language() {
    let f = Fixture::new();
    f.save(f.vi_doc, "Lá thư gấp tư");
    let (base_dir, linked_dir, home_dir) = (TempDir::new(), TempDir::new(), TempDir::new());
    let export = |out: &TempDir| {
        capture_with_m10(
            &f.vault,
            &out.0,
            PackageScope::Story(f.story_id.0),
            HistoryPolicy::Full,
        )
        .unwrap()
    };
    let home = restore_with_m10(&export(&base_dir), &home_dir.0);

    f.save(f.en_doc, "The folded letter");
    let source = &f.versions(f.vi_doc)[0];
    let translated = f.versions(f.en_doc)[0].version_id;
    let link = set_source(&f.vault, &f.request(translated, source), 10).unwrap();
    let package = export(&linked_dir);

    // Bản dịch thuộc Chương mà là một mục riêng (P-G90 ca 7, đổi lại kỳ vọng của P-G25). Hai bài khác ngôn ngữ: không có dấu nào.
    let item = only_item(&home, &package);
    assert_eq!((item.id, item.kept_local), (f.en_doc.0, vec![]));

    // Ở nhà chưa có liên kết nên đổi được bản dịch sang tiếng Việt.
    change_language(&home, f.context_id, f.en_doc, "vi-VN");
    let item = only_item(&home, &package);
    assert!(item.take_incoming_allowed);
    assert_eq!(item.kept_local, ["language", "same_language"]);

    let take = ImportRequest {
        decisions: [(f.en_doc.0, ImportDecision::TakeIncoming)].into(),
        ..Default::default()
    };
    import_with_m10(&home, &package, &take).unwrap();
    let rows = stored_rows(&home);
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].id, rows[0].active), (link, 1));
    let (language, text): (String, String) = home
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT d.language_tag, r.content_key FROM docs d JOIN doc_heads h USING (doc_id)
                 JOIN doc_revisions r ON r.revision_id = h.working_revision_id WHERE d.doc_id = ?1",
                [f.en_doc.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(language, "vi-VN");
    let sent: String = f
        .vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT r.content_key FROM doc_heads h
                 JOIN doc_revisions r ON r.revision_id = h.working_revision_id WHERE h.doc_id = ?1",
                [f.en_doc.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(text, sent);

    // Tab Dịch vẫn đọc được cả hai chiều.
    let sources = list_sources(&home, f.context_id, f.en_doc).unwrap();
    assert!(sources.iter().any(|version| version.source.is_some()));
    list_translations(&home, f.context_id, f.vi_doc).unwrap();

    // Ca 7: cùng gói thì không hỏi lại. Đổi một bên sang ngôn ngữ khác vẫn được.
    assert!(preview(&home, &package).items.is_empty());
    change_language(&home, f.context_id, f.en_doc, "fr");
}

// Đổi ngôn ngữ một bên trước khi nhập thì hết dấu cùng ngôn ngữ.
#[test]
fn the_mark_follows_the_languages_of_this_vault() {
    let f = Fixture::new();
    let (base_dir, linked_dir, home_dir) = (TempDir::new(), TempDir::new(), TempDir::new());
    let export = |out: &TempDir| {
        capture_with_m10(
            &f.vault,
            &out.0,
            PackageScope::Story(f.story_id.0),
            HistoryPolicy::Full,
        )
        .unwrap()
    };
    let home = restore_with_m10(&export(&base_dir), &home_dir.0);
    f.save(f.en_doc, "The folded letter");
    let source = &f.versions(f.vi_doc)[0];
    let translated = f.versions(f.en_doc)[0].version_id;
    set_source(&f.vault, &f.request(translated, source), 10).unwrap();
    let package = export(&linked_dir);
    for (tag, kept) in [
        ("vi", vec!["language", "same_language"]),
        ("fr", vec!["language"]),
        ("en", vec![]),
    ] {
        change_language(&home, f.context_id, f.en_doc, tag);
        assert_eq!(only_item(&home, &package).kept_local, kept, "{tag}");
    }
}
