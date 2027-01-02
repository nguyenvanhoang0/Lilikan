//! Nghiệm thu P-F21: đổi tên hồ sơ có thay chữ trong bản văn, qua đường lưu N3 thật.

use super::*;
use crate::{
    common::breakpoint::with_breakpoints,
    foundation::{
        n2_library::{LibChapterCreateReq, lib_chapter_create},
        n3_editor::anchor::{AnchorSaveHook, AnchorSaveNotice},
        n4_versions::{
            VerCreateReq, VerListReq, VerRestoreReq, VerSetMainReq, VerSetWorkingReq, ver_create,
            ver_list, ver_restore, ver_set_main, ver_set_working,
        },
    },
    modules::m02_wiki::{
        citations::{AddCitation, CitationPlace, CitationTarget, add_citation, list_citations},
        profile::{Profile, read_profile, rename_profile, restore_profile},
        rename::{
            RenameChoice, RenamePreview, RenameProfile, RenameUndone, Renamed, SkipReason,
            preview_rename, rename_with_text, undo_rename,
        },
    },
};

/// Các Chương của một Truyện, cùng hồ sơ «Ông Sáu» đã xác nhận ở mọi chỗ ghi tên đó.
struct Book {
    case: Case,
    chapters: Vec<DocTarget>,
    sau: Uuid,
}

impl Book {
    fn new(chapters: &[&[&str]]) -> Self {
        let case = Case::new();
        let sau = case.profile("Ông Sáu");
        let mut book = Self {
            case,
            chapters: Vec::new(),
            sau,
        };
        for paragraphs in chapters {
            let made = lib_chapter_create(
                &book.case.vault,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: crate::common::id::StoryId(book.case.story),
                    context_id: None,
                    volume_id: None,
                },
                3,
            )
            .unwrap();
            let target = DocTarget {
                context_id: context_of(&book.case.vault, book.case.story),
                doc_id: made.doc_id,
            };
            book.chapters.push(target);
            let index = book.chapters.len() - 1;
            book.write(index, paragraphs);
            book.confirm_all(index, "Ông Sáu", book.sau);
        }
        book
    }

    /// Chuyển `case.text` sang một Chương, ở bản đang viết.
    fn open(&mut self, chapter: usize) {
        let target = self.chapters[chapter];
        // Mỗi lần mở một trình soạn mới, vì bài trước không trả quyền sửa.
        self.case.editor =
            Editor::new_with_anchor_hooks(self.case.vault.clone(), vec![Box::new(WikiAnchorSave)]);
        let token = self.case.editor.acquire_edit_rights(target, PANE).unwrap();
        self.case.text = Text {
            target,
            token,
            rev: self.rev(chapter),
        };
    }

    fn write(&mut self, chapter: usize, paragraphs: &[&str]) {
        self.open(chapter);
        self.case.save(paragraphs);
    }

    fn confirm_all(&mut self, chapter: usize, name: &str, profile: Uuid) {
        self.open(chapter);
        for (index, text) in self.texts(chapter).iter().enumerate() {
            for nth_name in 0..text.to_lowercase().matches(&name.to_lowercase()).count() {
                let at = nth(
                    &format!("p{index}"),
                    &text.to_lowercase(),
                    &name.to_lowercase(),
                    nth_name,
                );
                self.case.decide(&at, confirm(profile)).unwrap();
            }
        }
    }

    /// Chốt v1 là bản chính rồi viết tiếp ở v2, chép từ v1. Trả v1.
    fn write_beside_main(&self, chapter: usize) -> Uuid {
        let DocTarget { context_id, doc_id } = self.chapters[chapter];
        let vault = &self.case.vault;
        let v1 = ver_list(vault, VerListReq { context_id, doc_id })
            .unwrap()
            .versions[0]
            .version_id;
        let main = VerSetMainReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            expected_rev: self.rev(chapter),
            version_id: Some(v1),
        };
        ver_set_main(vault, main, 11).unwrap();
        let v2 = VerCreateReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            expected_rev: self.rev(chapter),
            source_revision_id: None,
            label: None,
        };
        ver_create(vault, v2, 12).unwrap();
        v1
    }

    fn rev(&self, chapter: usize) -> Uuid {
        let target = self.chapters[chapter];
        self.case
            .dir
            .workspace()
            .query_row(
                "SELECT working_revision_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
                [target.context_id.to_bytes(), target.doc_id.to_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .unwrap()
    }

    fn texts(&self, chapter: usize) -> Vec<String> {
        let target = self.chapters[chapter];
        let content = self
            .case
            .vault
            .read(DbFile::Workspace, |conn| {
                crate::foundation::n4_versions::revision_content(
                    conn,
                    target.context_id,
                    target.doc_id,
                    self.rev(chapter),
                )
            })
            .unwrap();
        crate::foundation::n3_editor::prose::paragraph_texts(&content)
    }

    fn everything(&self) -> Vec<Vec<String>> {
        (0..self.chapters.len()).map(|i| self.texts(i)).collect()
    }

    fn preview(&self) -> RenamePreview {
        preview_rename(&self.case.vault, self.sau, None).unwrap()
    }

    /// Chọn các chỗ mà `keep` nhận, theo số thứ tự trong cả danh sách.
    fn choose(preview: &RenamePreview, keep: impl Fn(usize) -> bool) -> Vec<RenameChoice> {
        let mut index = 0;
        let mut choices = Vec::new();
        for doc in &preview.docs {
            let mut anchor_ids = Vec::new();
            for place in &doc.places {
                if keep(index) {
                    anchor_ids.push(place.anchor_id);
                }
                index += 1;
            }
            if !anchor_ids.is_empty() {
                choices.push(RenameChoice {
                    target: doc.doc.target,
                    expected_rev: doc.revision_id,
                    anchor_ids,
                });
            }
        }
        choices
    }

    fn request<'a>(&self, title: &'a str, places: &'a [RenameChoice]) -> RenameProfile<'a> {
        RenameProfile {
            op_id: OpId::new(),
            profile_id: self.sau,
            title,
            replaced_name: None,
            keep_old_name: true,
            places,
        }
    }

    fn send(&self, request: &RenameProfile<'_>) -> Result<Renamed, AppError> {
        rename_with_text(&self.case.vault, request, &[&WikiAnchorSave], 20)
    }

    /// Đổi tên và thay mọi chỗ trong xem trước; trả mã lượt.
    fn rename_all(&self, title: &str) -> OpId {
        let places = Self::choose(&self.preview(), |_| true);
        let request = self.request(title, &places);
        self.send(&request).unwrap();
        request.op_id
    }

    fn undo(&self, target: OpId) -> Result<RenameUndone, AppError> {
        undo_rename(
            &self.case.vault,
            OpId::new(),
            target,
            &[&WikiAnchorSave],
            30,
        )
    }

    /// Chữ ở mọi liên kết đã xác nhận của hồ sơ trong một Chương, lấy từ chính bài.
    fn linked_words(&mut self, chapter: usize, profile: Uuid) -> Vec<String> {
        self.open(chapter);
        let texts = self.texts(chapter);
        self.case
            .places()
            .into_iter()
            .filter(|(_, linked)| *linked == Some(profile))
            .map(|(span, _)| {
                let index: usize = span.start.paragraph_id[1..].parse().unwrap();
                texts[index]
                    .chars()
                    .skip(span.start.offset as usize)
                    .take((span.end.offset - span.start.offset) as usize)
                    .collect()
            })
            .collect()
    }

    fn stored(&self) -> Profile {
        self.case
            .vault
            .read(DbFile::Workspace, |conn| read_profile(conn, self.sau))
            .unwrap()
    }

    fn title(&self) -> String {
        self.stored().title
    }

    fn aliases(&self) -> Vec<String> {
        let mut names: Vec<_> = self
            .stored()
            .aliases
            .into_iter()
            .map(|alias| alias.text)
            .collect();
        names.sort();
        names
    }

    /// Hàng tên và hàng tên mà từng liên kết trỏ tới, để so trước và sau Hoàn tác.
    fn name_state(&self) -> Vec<String> {
        let conn = self.case.dir.workspace();
        let mut state = Vec::new();
        for sql in [
            "SELECT hex(name_id)||name_text||name_role FROM wiki_names ORDER BY name_id",
            "SELECT hex(link_id)||coalesce(hex(name_id),'-')||hex(profile_id) FROM wiki_text_links
             ORDER BY link_id",
        ] {
            let mut statement = conn.prepare(sql).unwrap();
            let rows = statement
                .query_map([], |row| row.get::<_, String>(0))
                .unwrap();
            state.extend(rows.map(Result::unwrap));
        }
        state
    }
}

/// Mười Chương, mỗi Chương bốn chỗ cộng hai chỗ lời kể cũ ở Chương cuối: 42 chỗ.
fn story_of_42() -> Book {
    let usual: &[&str] = &[
        "Ông Sáu chống sào. Bà Tư gọi Ông Sáu.",
        "Đêm ấy Ông Sáu thức.",
        "Gió lên.",
        "Ai cũng thương Ông Sáu, cả bến.",
    ];
    let last: &[&str] = &[
        "Ông Sáu chống sào. Bà Tư gọi Ông Sáu.",
        "Đêm ấy Ông Sáu thức.",
        "Ngày trước người ta gọi là Ông Sáu, rồi lại Ông Sáu.",
        "Ai cũng thương Ông Sáu, cả bến.",
    ];
    let mut chapters = vec![usual; 9];
    chapters.push(last);
    Book::new(&chapters)
}

#[test]
fn forty_of_forty_two_places_change_and_undo_returns_all_of_it() {
    // Ca 1, mục tiêu của phiếu; bất biến 1, 3, 4.
    let mut book = story_of_42();
    let before = book.everything();
    let names = book.name_state();
    let preview = book.preview();
    assert_eq!(preview.replaced_name, "Ông Sáu");
    assert_eq!(preview.docs.len(), 10);
    assert_eq!(preview.docs[0].doc.chapter_no, Some(1));
    assert_eq!(
        preview
            .docs
            .iter()
            .map(|doc| doc.places.len())
            .sum::<usize>(),
        42
    );
    let told = &preview.docs[9].places[3];
    assert!(told.before.ends_with("gọi là "), "{}", told.before);
    assert!(told.after.starts_with(", rồi lại "), "{}", told.after);

    // Chương cuối: chỗ 39, 40 (từ 36) là hai chỗ lời kể cũ.
    let places = Book::choose(&preview, |index| index != 39 && index != 40);
    let request = book.request("Ông Tám", &places);
    let done = book.send(&request).unwrap();
    assert_eq!((done.replaced, done.docs.len()), (40, 10));
    assert_eq!(
        (book.title(), book.aliases()),
        ("Ông Tám".into(), vec!["Ông Sáu".into()])
    );
    assert_eq!(
        book.texts(0),
        [
            "Ông Tám chống sào. Bà Tư gọi Ông Tám.",
            "Đêm ấy Ông Tám thức.",
            "Gió lên.",
            "Ai cũng thương Ông Tám, cả bến."
        ]
    );
    assert_eq!(
        book.texts(9)[2],
        "Ngày trước người ta gọi là Ông Sáu, rồi lại Ông Sáu."
    );
    // Mọi liên kết còn xác nhận và đứng đúng chữ.
    let sau = book.sau;
    assert_eq!(book.linked_words(0, sau), ["Ông Tám"; 4]);
    assert_eq!(
        book.linked_words(9, sau),
        [
            "Ông Tám",
            "Ông Tám",
            "Ông Tám",
            "Ông Sáu",
            "Ông Sáu",
            "Ông Tám"
        ]
    );
    assert!(book.case.list().lost.is_empty());
    // Mỗi Chương một mốc mới, thấy được trong Phiên bản.
    for (index, doc) in done.docs.iter().enumerate() {
        assert_eq!(doc.revision_id, book.rev(index));
        let history = ver_list(
            &book.case.vault,
            VerListReq {
                context_id: doc.target.context_id,
                doc_id: doc.target.doc_id,
            },
        )
        .unwrap();
        assert!(history.revisions.iter().any(|item| {
            item.revision_id == doc.revision_id
                && item.parent_revision_id == Some(doc.previous_revision_id)
        }));
    }

    let undone = book.undo(request.op_id).unwrap();
    assert_eq!(
        (undone.restored, undone.kept, undone.docs.len()),
        (40, 0, 10)
    );
    assert_eq!(book.everything(), before);
    assert_eq!((book.title(), book.aliases()), ("Ông Sáu".into(), vec![]));
    assert_eq!(book.name_state(), names);
    assert_eq!(book.linked_words(9, sau), ["Ông Sáu"; 6]);
}

#[test]
fn the_other_alex_keeps_his_name() {
    // Ca 2, và chỗ khớp chữ mà chưa xác nhận (bất biến 1).
    let mut book = Book::new(&[&["Alex gặp Alex. Alex cười."]]);
    let first = book.case.profile("Alex");
    let second = book.case.profile("Alex");
    book.open(0);
    let body = book.texts(0).remove(0);
    for (index, profile) in [(0, first), (1, second)] {
        let at = nth("p0", &body, "Alex", index);
        book.case.decide(&at, confirm(profile)).unwrap();
    }
    book.sau = second;
    assert_eq!(book.preview().docs[0].places.len(), 1);
    book.rename_all("Minh");
    assert_eq!(book.texts(0), ["Alex gặp Minh. Alex cười."]);
    assert_eq!(book.linked_words(0, first), ["Alex"]);
    assert_eq!(book.linked_words(0, second), ["Minh"]);
}

#[test]
fn a_place_confirmed_under_another_name_is_listed_not_replaced() {
    // Ca 3.
    let mut book = Book::new(&[&["Ông Sáu cười. Sáu Đò chống sào."]]);
    let sau = book.sau;
    add_alias(&book.case.vault, OpId::new(), sau, "Sáu Đò", 5).unwrap();
    book.confirm_all(0, "Sáu Đò", sau);
    let preview = book.preview();
    assert_eq!(preview.docs[0].places.len(), 1);
    let skipped: Vec<_> = preview
        .skipped
        .iter()
        .map(|place| (place.text.as_str(), place.reason))
        .collect();
    assert_eq!(skipped, [("Sáu Đò", SkipReason::OtherName)]);
    book.rename_all("Ông Tám");
    assert_eq!(book.texts(0), ["Ông Tám cười. Sáu Đò chống sào."]);
    assert_eq!(book.linked_words(0, sau), ["Ông Tám", "Sáu Đò"]);
}

#[test]
fn renaming_twice_replaces_every_place_both_times() {
    // Ca 3b, rồi hoàn tác lùi từng lượt.
    let mut book = story_of_42();
    let original = book.everything();
    let first = book.rename_all("Ông Tám");
    let middle = book.everything();
    assert_eq!(
        book.preview()
            .docs
            .iter()
            .map(|doc| doc.places.len())
            .sum::<usize>(),
        42
    );
    let second = book.rename_all("Ông Chín Đò");
    let sau = book.sau;
    assert_eq!(book.linked_words(9, sau), ["Ông Chín Đò"; 6]);
    assert!(!book.everything().concat().concat().contains("Ông Tám"));

    // Hoàn tác lượt đầu khi tên đã đổi tiếp thì từ chối, không đổi gì.
    assert_eq!(code(book.undo(first)), "conflict.state");
    assert_eq!(book.undo(second).unwrap().restored, 42);
    assert_eq!(
        (book.everything(), book.title()),
        (middle, "Ông Tám".into())
    );
    assert_eq!(book.undo(first).unwrap().restored, 42);
    assert_eq!(
        (book.everything(), book.title()),
        (original, "Ông Sáu".into())
    );
}

#[test]
fn text_left_behind_can_be_replaced_later() {
    // Ca 3c: quên chọn thay chữ, rồi «Thay chữ…» với tên cũ; hoàn tác chỉ trả chữ.
    let book = Book::new(&[&["Ông Sáu cười.", "Nhớ Ông Sáu."]]);
    let plain = book.request("Ông Tám", &[]);
    assert_eq!(book.send(&plain).unwrap(), Renamed::default());
    assert_eq!(book.texts(0), ["Ông Sáu cười.", "Nhớ Ông Sáu."]);
    assert!(book.preview().docs.is_empty());

    // Hộp «Đổi tên…» thấy tên cũ ở v1 nên mời thay tiếp.
    let skipped: Vec<_> = book
        .preview()
        .skipped
        .into_iter()
        .map(|place| (place.text, place.reason))
        .collect();
    assert_eq!(
        skipped,
        vec![("Ông Sáu".to_owned(), SkipReason::OtherName); 2]
    );
    let left = preview_rename(&book.case.vault, book.sau, Some("Ông Sáu")).unwrap();
    assert_eq!(left.docs[0].places.len(), 2);
    let places = Book::choose(&left, |_| true);
    let request = RenameProfile {
        replaced_name: Some("Ông Sáu"),
        ..book.request("Ông Tám", &places)
    };
    assert_eq!(book.send(&request).unwrap().replaced, 2);
    assert_eq!(book.texts(0), ["Ông Tám cười.", "Nhớ Ông Tám."]);
    assert_eq!(book.aliases(), ["Ông Sáu"]);

    assert_eq!(book.undo(request.op_id).unwrap().restored, 2);
    assert_eq!(book.texts(0), ["Ông Sáu cười.", "Nhớ Ông Sáu."]);
    assert_eq!(book.title(), "Ông Tám");
    assert_eq!(book.undo(plain.op_id).unwrap(), RenameUndone::default());
    assert_eq!((book.title(), book.aliases()), ("Ông Sáu".into(), vec![]));
}

#[test]
fn each_place_keeps_its_own_casing() {
    // Ca 4; hoàn tác trả đúng kiểu viết của từng chỗ.
    let mut book = Book::new(&[&["Ông Sáu đến. Chiều, ông Sáu về.", "TIẾNG GỌI ÔNG SÁU"]]);
    let before = book.everything();
    let op = book.rename_all("Ông Tám");
    assert_eq!(
        book.texts(0),
        ["Ông Tám đến. Chiều, ông Tám về.", "TIẾNG GỌI ÔNG TÁM"]
    );
    let sau = book.sau;
    assert_eq!(book.linked_words(0, sau), ["Ông Tám", "ông Tám", "ÔNG TÁM"]);
    book.undo(op).unwrap();
    assert_eq!(book.everything(), before);
}

#[test]
fn a_lost_place_is_listed_and_left_alone() {
    // Ca 6: chữ bị sửa giữa tên nên neo mất chỗ.
    let mut book = Book::new(&[&["Ông Sáu cười.", "Nhớ Ông Sáu."]]);
    book.write(0, &["Ông Sáu cười.", "Nhớ Ông xSáu."]);
    let preview = book.preview();
    assert_eq!(preview.docs[0].places.len(), 1);
    assert_eq!(
        (preview.skipped[0].text.as_str(), preview.skipped[0].reason),
        ("Ông Sáu", SkipReason::Lost)
    );
    book.rename_all("Ông Tám");
    assert_eq!(book.texts(0), ["Ông Tám cười.", "Nhớ Ông xSáu."]);
}

#[test]
fn archived_chapters_drafts_and_stories_without_wiki_stay_untouched() {
    // Ca 7, cộng Truyện tắt Wiki dùng chung một hồ sơ.
    let mut book = Book::new(&[&["Ông Sáu cười."], &["Nhớ Ông Sáu."], &["Ông Sáu đi."]]);
    let gone = chapter_of(&book, 1);
    // Bản thảo của Truyện, xác nhận rồi cất.
    book.case.editor =
        Editor::new_with_anchor_hooks(book.case.vault.clone(), vec![Box::new(WikiAnchorSave)]);
    let draft = open_text(
        &book.case.editor,
        context_of(&book.case.vault, book.case.story),
        DocKind::Prose,
    );
    book.case.text = draft;
    book.case.save(&["Ông Sáu trong bản thảo."]);
    book.case
        .decide(
            &word("Ông Sáu trong bản thảo.", "Ông Sáu"),
            confirm(book.sau),
        )
        .unwrap();
    assert_eq!(book.preview().docs[3].doc.chapter_id, None);
    for id in [gone, draft.target.doc_id.0] {
        put_away(&book, id, 8);
    }
    let preview = book.preview();
    assert_eq!(preview.docs.len(), 2);
    let skipped: Vec<_> = preview.skipped.iter().map(|place| place.reason).collect();
    assert_eq!(skipped, [SkipReason::Archived; 2]);
    let op = book.rename_all("Ông Tám");
    assert_eq!(
        book.everything(),
        [["Ông Tám cười."], ["Nhớ Ông Sáu."], ["Ông Tám đi."]]
    );

    // Chương vừa cất sau lượt thay thì Hoàn tác để nguyên và đếm.
    put_away(&book, chapter_of(&book, 2), 9);
    let undone = book.undo(op).unwrap();
    assert_eq!((undone.restored, undone.kept), (1, 1));
    assert_eq!(
        book.everything(),
        [["Ông Sáu cười."], ["Nhớ Ông Sáu."], ["Ông Tám đi."]]
    );
}

fn put_away(book: &Book, id: Uuid, now: i64) {
    book.case
        .vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &operation(id, now), &[])
        })
        .unwrap();
}

fn chapter_of(book: &Book, index: usize) -> Uuid {
    book.case
        .dir
        .workspace()
        .query_row(
            "SELECT chapter_id FROM chapter_docs WHERE doc_id = ?1",
            [book.chapters[index].doc_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .unwrap()
}

#[test]
fn a_story_with_wiki_off_is_named_and_kept() {
    // Ca 7, hồ sơ Dùng chung: chỗ ở Truyện tắt Wiki không đổi.
    let mut book = Book::new(&[&["Ông Sáu cười."]]);
    let shared = book.case.profile_in(book.case.library, "Bà Tư");
    book.write(0, &["Ông Sáu cười.", "Bà Tư nhóm bếp."]);
    book.confirm_all(0, "Bà Tư", shared);
    book.sau = shared;
    set_wiki_level(
        &book.case.vault,
        ScopeTarget::Story(crate::common::id::StoryId(book.case.story)),
        ModuleLevel::Off,
    );
    let preview = book.preview();
    assert!(preview.docs.is_empty());
    assert_eq!(preview.skipped[0].reason, SkipReason::WikiOff);
    book.send(&book.request("Bà Năm", &[])).unwrap();
    assert_eq!(book.texts(0)[1], "Bà Tư nhóm bếp.");
}

#[test]
fn a_shared_profile_still_changes_when_one_of_its_stories_is_stored() {
    // Ca 7, hồ sơ Dùng chung: Truyện đã cất giữ nguyên chữ và không chặn Truyện khác.
    let mut book = Book::new(&[&["Bà Tư nhóm bếp."], &["Nhớ Bà Tư."]]);
    let shared = book.case.profile_in(book.case.library, "Bà Tư");
    book.confirm_all(0, "Bà Tư", shared);
    let other = lib_story_create(
        &book.case.vault,
        LibStoryCreateReq { op_id: OpId::new() },
        1,
    )
    .unwrap()
    .story_id;
    set_wiki_level(
        &book.case.vault,
        ScopeTarget::Story(other),
        ModuleLevel::Basic,
    );
    let doc = lib_chapter_create(
        &book.case.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: other,
            context_id: None,
            volume_id: None,
        },
        3,
    )
    .unwrap()
    .doc_id;
    book.chapters[1] = DocTarget {
        context_id: context_of(&book.case.vault, other.0),
        doc_id: doc,
    };
    book.write(1, &["Nhớ Bà Tư."]);
    book.confirm_all(1, "Bà Tư", shared);
    book.sau = shared;
    assert_eq!(book.preview().docs.len(), 2);

    put_away(&book, other.0, 8);
    let preview = book.preview();
    assert_eq!(preview.docs.len(), 1);
    assert_eq!(preview.skipped[0].reason, SkipReason::Archived);
    let op = book.rename_all("Bà Năm");
    assert_eq!(book.everything(), [["Bà Năm nhóm bếp."], ["Nhớ Bà Tư."]]);
    book.undo(op).unwrap();
    assert_eq!(book.everything(), [["Bà Tư nhóm bếp."], ["Nhớ Bà Tư."]]);
}

#[test]
fn only_the_version_being_written_changes_until_the_author_switches() {
    // Ca 7b: v1 là bản chính, đang viết v2. Ca 7c: chuyển về v1 rồi thay tiếp.
    let mut book = Book::new(&[&["Ông Sáu cười.", "Nhớ Ông Sáu."]]);
    let DocTarget { context_id, doc_id } = book.chapters[0];
    let v1 = book.write_beside_main(0);
    book.write(0, &["Hôm ấy Ông Sáu cười.", "Nhớ Ông Sáu."]);

    let preview = book.preview();
    assert!(preview.docs[0].main_behind);
    let places = Book::choose(&preview, |_| true);
    let done = book.send(&book.request("Ông Tám", &places)).unwrap();
    assert_eq!(done.main_behind.len(), 1);
    assert_eq!(done.main_behind[0].chapter_no, Some(1));
    assert_eq!(book.texts(0), ["Hôm ấy Ông Tám cười.", "Nhớ Ông Tám."]);

    ver_set_working(
        &book.case.vault,
        VerSetWorkingReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            expected_rev: book.rev(0),
            version_id: v1,
        },
        13,
    )
    .unwrap();
    assert_eq!(book.texts(0), ["Ông Sáu cười.", "Nhớ Ông Sáu."]);
    let left = preview_rename(&book.case.vault, book.sau, Some("Ông Sáu")).unwrap();
    assert_eq!(left.docs[0].places.len(), 2);
    let places = Book::choose(&left, |_| true);
    let request = RenameProfile {
        replaced_name: Some("Ông Sáu"),
        ..book.request("Ông Tám", &places)
    };
    let done = book.send(&request).unwrap();
    assert!(done.main_behind.is_empty());
    assert_eq!(book.texts(0), ["Ông Tám cười.", "Nhớ Ông Tám."]);
    let sau = book.sau;
    assert_eq!(book.linked_words(0, sau), ["Ông Tám"; 2]);
}

#[test]
fn a_main_version_is_behind_only_when_it_has_the_name_as_whole_words() {
    for (name, main, behind) in [
        ("An", "Người lan man bàn chuyện.", false),
        ("Hà", "Về nhà thôi.", false),
        ("An", "Anh về.", false),
        ("An", "Lan gọi: «an!»", true),
        ("An An", "Lan An An về.", true),
        ("Ông T.", "Nhớ Ông T.", true),
    ] {
        let mut book = Book::new(&[&[main]]);
        book.sau = book.case.profile(name);
        book.write_beside_main(0);
        book.write(0, &[&format!("{name} cười.")]);
        book.confirm_all(0, name, book.sau);
        let preview = book.preview();
        assert_eq!(preview.docs[0].main_behind, behind, "{name} / {main}");
        let places = Book::choose(&preview, |_| true);
        let done = book.send(&book.request("Ông Tám", &places)).unwrap();
        assert_eq!(done.main_behind.len(), usize::from(behind), "{name}");
    }
}

#[test]
fn the_old_name_can_leave_the_other_names_and_return_on_undo() {
    // Ca 8, kể cả khi tác giả đã tự ghi tên cũ ở Tên khác.
    for recorded_before in [false, true] {
        let mut book = Book::new(&[&["Ông Sáu cười.", "Nhớ Ông Sáu."]]);
        if recorded_before {
            // Hàng tác giả tự ghi: đổi tên đi rồi về để tên cũ nằm ở Tên khác.
            rename_profile(&book.case.vault, OpId::new(), book.sau, "ông lái", 5).unwrap();
            rename_profile(&book.case.vault, OpId::new(), book.sau, "Ông Sáu", 6).unwrap();
            add_alias(&book.case.vault, OpId::new(), book.sau, "Sáu Đò", 7).unwrap();
            book.case
                .dir
                .workspace()
                .execute(
                    "INSERT INTO wiki_names (name_id, profile_id, language_tag, name_text, name_role)
                     VALUES (?1, ?2, 'vi', 'Ông Sáu', 'alias')",
                    [Uuid::new_v4().as_bytes(), book.sau.as_bytes()],
                )
                .unwrap();
        }
        let aliases = book.aliases();
        let names = book.name_state();
        // Chỉ thay chỗ đầu: chỗ còn lại mất hàng tên rồi phải được trả lại.
        let places = Book::choose(&book.preview(), |index| index == 0);
        let request = RenameProfile {
            keep_old_name: false,
            ..book.request("Ông Tám", &places)
        };
        book.send(&request).unwrap();
        assert!(!book.aliases().contains(&"Ông Sáu".to_owned()));
        assert_eq!(book.linked_words(0, book.sau), ["Ông Tám", "Ông Sáu"]);
        book.undo(request.op_id).unwrap();
        assert_eq!(book.aliases(), aliases);
        assert_eq!(
            book.name_state(),
            names,
            "recorded_before {recorded_before}"
        );
    }
}

#[test]
fn resending_an_operation_writes_once() {
    // Ca 9: gửi lại cùng op_id cho cả hai chiều, và op_id dùng cho yêu cầu khác.
    let book = Book::new(&[&["Ông Sáu cười."], &["Nhớ Ông Sáu."]]);
    let places = Book::choose(&book.preview(), |_| true);
    let request = book.request("Ông Tám", &places);
    let first = book.send(&request).unwrap();
    let revisions = book.case.count("doc_revisions");
    let events = book.case.count("core_events");
    assert_eq!(book.send(&request).unwrap(), first);
    let other = RenameProfile {
        title: "Ông Chín",
        ..request.clone()
    };
    assert_eq!(code(book.send(&other)), "conflict.state");
    let fewer = RenameProfile {
        places: &places[..1],
        ..request.clone()
    };
    assert_eq!(code(book.send(&fewer)), "conflict.state");
    assert_eq!(book.case.count("doc_revisions"), revisions);
    assert_eq!(book.case.count("core_events"), events);

    let undo = OpId::new();
    let send = |op| undo_rename(&book.case.vault, op, request.op_id, &[&WikiAnchorSave], 30);
    let first = send(undo).unwrap();
    let revisions = book.case.count("doc_revisions");
    assert_eq!(send(undo).unwrap(), first);
    assert_eq!(code(send(OpId::new())), "conflict.state");
    assert_eq!(code(book.undo(OpId::new())), "notfound.object");
    assert_eq!(book.case.count("doc_revisions"), revisions);
}

#[test]
fn a_preview_that_went_stale_changes_nothing() {
    // Bất biến 1, 2: bài đã sang mốc khác, hoặc liên kết đã bỏ từ lúc xem trước.
    let mut book = Book::new(&[&["Ông Sáu cười."], &["Nhớ Ông Sáu."]]);
    let places = Book::choose(&book.preview(), |_| true);
    book.write(1, &["Rất nhớ Ông Sáu."]);
    let before = (book.everything(), book.name_state());
    assert_eq!(
        code(book.send(&book.request("Ông Tám", &places))),
        "conflict.stale"
    );
    assert_eq!((book.everything(), book.name_state()), before);

    let places = Book::choose(&book.preview(), |_| true);
    book.open(1);
    book.case
        .change(places[1].anchor_ids[0], LinkDecision::Reject)
        .unwrap();
    assert_eq!(
        code(book.send(&book.request("Ông Tám", &places))),
        "conflict.stale"
    );
    assert_eq!(book.title(), "Ông Sáu");
    for title in ["", "  ", "Ông\nTám"] {
        assert_eq!(
            field(book.send(&book.request(title, &places[..1]))),
            invalid("title")
        );
    }
}

/// Điểm nối của phần khác hỏng ở Chương thứ hai có neo của nó.
struct FailsOnSecond(std::sync::atomic::AtomicUsize);

impl AnchorSaveHook for FailsOnSecond {
    fn owner_part(&self) -> &'static str {
        "m04_tl"
    }
    fn accepts(&self, _: &Transaction<'_>, _: DocTarget) -> Result<bool, AppError> {
        Ok(true)
    }
    fn apply(&self, _: &Transaction<'_>, _: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        match self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
            0 => Ok(()),
            _ => Err(AppError::new("db.busy")),
        }
    }
}

#[test]
fn a_failure_in_any_chapter_rolls_everything_back() {
    // Bất biến 2: hỏng ở chủ neo khác, ở từng điểm ngắt của M2, cả hai chiều.
    let mut book = Book::new(&[&["Ông Sáu cười."], &["Nhớ Ông Sáu."]]);
    for chapter in 0..2 {
        book.open(chapter);
        let text = book.texts(chapter).remove(0);
        let whole = span("p0", 0, text.chars().count() as i64);
        book.case
            .vault
            .write(DbFile::Workspace, |tx| {
                anchor::create(
                    tx,
                    book.chapters[chapter],
                    "scene",
                    "m04_tl",
                    &anchor::AnchorRange {
                        revision_id: book.case.text.rev,
                        start: whole.start.clone(),
                        end: whole.end.clone(),
                    },
                    1,
                )
            })
            .unwrap();
    }
    let places = Book::choose(&book.preview(), |_| true);
    let before = (book.everything(), book.name_state(), book.title());
    let request = book.request("Ông Tám", &places);
    let hook = FailsOnSecond(Default::default());
    assert_eq!(
        code(rename_with_text(
            &book.case.vault,
            &request,
            &[&WikiAnchorSave, &hook],
            20
        )),
        "db.busy"
    );
    for (point, hit) in [
        ("m02_wiki.rename.after_names", 1),
        ("m02_wiki.rename.after_doc", 1),
        ("m02_wiki.rename.after_doc", 2),
    ] {
        let hit = std::num::NonZeroUsize::new(hit).unwrap();
        with_breakpoints(&[(point, hit)], || assert!(book.send(&request).is_err())).unwrap();
        assert_eq!((book.everything(), book.name_state(), book.title()), before);
        assert_eq!(book.case.count("local_wiki_rename_ops"), 0);
    }

    book.send(&request).unwrap();
    let after = (book.everything(), book.name_state(), book.title());
    for (point, hit) in [
        ("m02_wiki.rename.after_undo_names", 1),
        ("m02_wiki.rename.after_doc", 2),
    ] {
        let hit = std::num::NonZeroUsize::new(hit).unwrap();
        with_breakpoints(&[(point, hit)], || {
            assert!(book.undo(request.op_id).is_err());
        })
        .unwrap();
        assert_eq!((book.everything(), book.name_state(), book.title()), after);
    }
    book.undo(request.op_id).unwrap();
    assert_eq!((book.everything(), book.name_state(), book.title()), before);
}

#[test]
fn undo_keeps_what_the_author_changed_by_hand() {
    // Bất biến 4: một chỗ sửa tay, một chỗ thành của người khác, gõ thêm ở đoạn khác, và Tên khác sửa tay.
    let mut book = Book::new(&[&["Ông Sáu cười. Ông Sáu về.", "Nhớ Ông Sáu.", "Ông Sáu đi."]]);
    let other = book.case.profile("Ông Tám");
    let op = book.rename_all("Ông Tám");
    book.write(
        0,
        &[
            "Rồi Ông Tám cười. Lão Tám về.",
            "Nhớ Ông Tám.",
            "Ông Tám đi.",
        ],
    );
    let taken = book
        .case
        .list()
        .links
        .into_iter()
        .find(|link| link.span.start.paragraph_id == "p2")
        .unwrap()
        .anchor_id;
    book.case.change(taken, confirm(other)).unwrap();
    add_alias(&book.case.vault, OpId::new(), book.sau, "Lão Tám", 25).unwrap();

    let undone = book.undo(op).unwrap();
    assert_eq!((undone.restored, undone.kept), (2, 2));
    assert_eq!(
        book.texts(0),
        [
            "Rồi Ông Sáu cười. Lão Tám về.",
            "Nhớ Ông Sáu.",
            "Ông Tám đi."
        ]
    );
    assert_eq!(book.aliases(), ["Lão Tám"]);
    assert_eq!(book.linked_words(0, other), ["Ông Tám"]);
}

#[test]
fn a_source_that_quotes_the_name_follows_it() {
    // Kề bất biến 3: nguồn trích có tên ở trong, và tên khác cùng đoạn, không mất chỗ.
    let mut book = Book::new(&[&["Hôm ấy Ông Sáu gãy tay. Bà Tư khóc."]]);
    let tu = book.case.profile("Bà Tư");
    book.confirm_all(0, "Bà Tư", tu);
    let body = book.texts(0).remove(0);
    add_citation(
        &book.case.vault,
        &AddCitation {
            op_id: OpId::new(),
            target: CitationTarget::Profile { profile_id: tu },
            place: CitationPlace::New {
                doc: book.chapters[0],
                span: word(&body, "Ông Sáu gãy tay"),
                expected_rev: book.rev(0),
            },
        },
        12,
    )
    .unwrap();
    let cited = |book: &Book| {
        let text = book
            .case
            .vault
            .read(DbFile::Workspace, |conn| list_citations(conn, tu))
            .unwrap()
            .texts
            .remove(0);
        (text.excerpt, text.place.is_some())
    };
    let op = book.rename_all("Ông Tám Đò");
    assert_eq!(cited(&book), ("Ông Tám Đò gãy tay".into(), true));
    assert_eq!(book.linked_words(0, tu), ["Bà Tư"]);
    // Lượt lưu kế tiếp không làm neo nào rơi.
    book.write(0, &["Sáng, hôm ấy Ông Tám Đò gãy tay. Bà Tư khóc."]);
    assert!(book.case.list().lost.is_empty());
    assert_eq!(cited(&book), ("Ông Tám Đò gãy tay".into(), true));
    book.undo(op).unwrap();
    assert_eq!(cited(&book), ("Ông Sáu gãy tay".into(), true));
}

#[test]
fn restoring_the_text_before_the_rename_brings_the_links_back() {
    // Hợp đồng: khôi phục bản trước lượt thay, kể cả tên mới có tên cũ ở đuôi, rồi khôi phục bản sau. Ở
    // tên có đuôi trùng, khôi phục bản sau thì liên kết đứng ở phần «Ông Sáu» của «Bé Ông Sáu».
    for (title, body, again) in [
        ("Ông Tám", "Ông Sáu cười, nhớ Ông Sáu", "Ông Tám"),
        ("Bé Ông Sáu", "Ông Sáu", "Ông Sáu"),
    ] {
        let mut book = Book::new(&[&[body, "Đêm ấy Ông Sáu thức."]]);
        let (old, before) = (book.rev(0), book.texts(0));
        book.rename_all(title);
        let (new, after) = (book.rev(0), book.texts(0));
        let sau = book.sau;
        let count = book.linked_words(0, sau).len();
        for (source, texts, name) in [(old, &before, "Ông Sáu"), (new, &after, again)] {
            let target = book.chapters[0];
            ver_restore(
                &book.case.editor,
                VerRestoreReq {
                    op_id: OpId::new(),
                    context_id: target.context_id,
                    doc_id: target.doc_id,
                    expected_rev: book.rev(0),
                    source_revision_id: source,
                },
                40,
            )
            .unwrap();
            assert_eq!(&book.texts(0), texts);
            assert_eq!(book.linked_words(0, sau), vec![name; count], "{title}");
        }
    }
}

#[test]
fn a_restored_chapter_and_a_purged_profile_leave_no_trace_behind() {
    // Xóa vĩnh viễn hồ sơ bỏ cả tên và chữ cũ còn trong nhật ký đổi tên.
    let book = Book::new(&[&["Ông Sáu cười."]]);
    book.rename_all("Ông Tám");
    assert_eq!(book.case.count("local_wiki_rename_ops"), 1);
    archive_profile(&book.case.vault, &operation(book.sau, 41)).unwrap();
    assert_eq!(
        code(preview_rename(&book.case.vault, book.sau, None)),
        "notfound.archived"
    );
    restore_profile(&book.case.vault, &operation(book.sau, 42)).unwrap();
    book.case.purge(book.sau);
    assert_eq!(book.case.count("local_wiki_rename_ops"), 0);
}

#[test]
#[ignore = "3000 chapters, timing only"]
fn three_thousand_chapters_and_five_thousand_places() {
    // Ca 10: một giao dịch. Số đo ghi ở Bàn giao.
    let filler = "chữ thường của một đoạn văn dài vừa phải trong bài. ".repeat(20);
    let one = format!("Ông Sáu {filler}");
    let two = format!("Ông Sáu và ông Sáu {filler}");
    let chapters: Vec<[&str; 4]> = (0..3000)
        .map(|index| {
            let first = if index < 2000 {
                two.as_str()
            } else {
                one.as_str()
            };
            [first, filler.as_str(), filler.as_str(), filler.as_str()]
        })
        .collect();
    let chapters: Vec<&[&str]> = chapters.iter().map(<[_; 4]>::as_slice).collect();
    let book = Book::new(&chapters);
    let mut report = String::new();
    let mut measure = |name: &str, started: Instant| {
        report += &format!("{name}: {:?}\n", started.elapsed());
    };
    let started = Instant::now();
    let preview = book.preview();
    measure("preview", started);
    let places = Book::choose(&preview, |_| true);
    assert_eq!(
        places.iter().map(|doc| doc.anchor_ids.len()).sum::<usize>(),
        5000
    );
    let request = book.request("Ông Tám", &places);
    let started = Instant::now();
    assert_eq!(book.send(&request).unwrap().replaced, 5000);
    measure("rename", started);
    let started = Instant::now();
    assert_eq!(book.undo(request.op_id).unwrap().restored, 5000);
    measure("undo", started);
    eprintln!("{report}");
}
