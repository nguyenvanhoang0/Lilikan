//! Nghiệm thu P-K08, phần Lấy và Giữ một hồ sơ có bài ở mục.
use super::super::bodies::{HIDDEN, SHOWN, bodies, text_of, write_section};
use super::*;
use crate::foundation::n2_library::{
    LibDraftListReq, VaultArchiveListReq, lib_draft_list, vault_archive_list,
};

/// Hai máy cùng gốc. Gốc có mục hiện và mục ẩn; `written` thì mục hiện đã có bài.
fn shared_root(written: bool) -> Machines {
    let there = Fixture::new();
    let story = there.story();
    there.write(|tx| profile(tx, story, H, "Ông Sáu"));
    super::super::bodies::enable(&there, story);
    super::super::super::catalog::initialize_scope(&there.vault, story, 2).unwrap();
    for code in [SHOWN, HIDDEN] {
        super::super::super::section::add_catalog_section(&there.vault, H, code, 0).unwrap();
    }
    if written {
        write_section(&there, H, SHOWN, "Bài gốc");
    }
    let here = Fixture::restore(&there.capture(story, &WikiCodec), &WikiCodec).unwrap();
    super::super::bodies::enable(&here, story);
    Machines { here, there, story }
}

// Ca 3 và Bất biến 3: thân hồ sơ theo quyết định của hồ sơ, chữ theo quyết định của Doc.
#[test]
fn text_follows_the_choice_of_the_document() {
    for take_profile in [true, false] {
        let m = shared_root(true);
        write_section(&m.here, H, SHOWN, "Bài ở máy");
        write_section(&m.there, H, SHOWN, "Bài trong gói");
        summary(&m.here, H, "Bản ở máy", 8);
        summary(&m.there, H, "Bản trong gói", 9);
        let (doc, _) = bodies(&m.here, H)[SHOWN];
        let (profile, document) = if take_profile {
            (TakeIncoming, KeepLocal)
        } else {
            (KeepLocal, TakeIncoming)
        };
        let path = m.package();
        m.import(&path, &[(H, profile), (doc.0, document)]).unwrap();
        let line: String = m
            .here
            .read(|db| db.query_row("SELECT summary FROM wiki_profiles", [], |row| row.get(0)));
        let (expected_line, expected_text) = if take_profile {
            ("Bản trong gói", "Bài ở máy")
        } else {
            ("Bản ở máy", "Bài trong gói")
        };
        assert_eq!(line, expected_line);
        assert_eq!(bodies(&m.here, H)[SHOWN], (doc, expected_text.to_owned()));
    }
}

// Ca 4: hai máy cùng tạo bài cho một mục, hai Doc khác ID.
#[test]
fn a_local_body_never_loses_its_section() {
    for hide in [false, true] {
        let m = shared_root(false);
        let code = if hide { HIDDEN } else { SHOWN };
        let local = write_section(&m.here, H, code, "Bài ở máy").doc_id;
        let target = write_section(&m.there, H, code, "Bài trong gói");
        let incoming = target.doc_id;
        assert_ne!(local, incoming);
        if hide {
            let hidden = super::super::super::section::set_subsection_hidden;
            hidden(&m.here.vault, H, code, true).unwrap();
        }
        m.refuses(H, "body_unlinked", code);

        // Giữ: bài của gói vào kho nhưng không hồ sơ, danh sách nào dẫn tới.
        m.import(&m.package(), &[(H, KeepLocal)]).unwrap();
        assert_eq!(
            bodies(&m.here, H)[code],
            (local, "Bài ở máy".to_owned()),
            "{code}"
        );
        assert_eq!(text_of(&m.here, incoming), "Bài trong gói");
        assert_eq!(bodies(&m.here, H).len(), 1);
        let drafts = LibDraftListReq {
            context_id: target.context_id,
            volume_id: None,
            sort: None,
            offset: None,
            limit: None,
        };
        assert_eq!(lib_draft_list(&m.here.vault, drafts).unwrap().total, 0);
        let archived = VaultArchiveListReq {
            story_id: None,
            scope_id: None,
            item_kinds: None,
            after: None,
            limit: 10,
        };
        let archived = vault_archive_list(&m.here.vault, archived, &[]).unwrap();
        assert!(archived.items.is_empty());
    }
}

// Ca 5: chỉ gói có bài. Lấy thì mục trỏ đúng bài; mục chỉ máy có bài vẫn giữ bài của nó.
#[test]
fn takes_a_body_for_an_unwritten_section() {
    let m = shared_root(false);
    let local = write_section(&m.here, H, HIDDEN, "Bài ở máy").doc_id;
    let incoming = write_section(&m.there, H, SHOWN, "Bài trong gói").doc_id;
    m.take();
    let taken = bodies(&m.here, H);
    assert_eq!(taken[SHOWN], (incoming, "Bài trong gói".to_owned()));
    assert_eq!(taken[HIDDEN], (local, "Bài ở máy".to_owned()));
}
