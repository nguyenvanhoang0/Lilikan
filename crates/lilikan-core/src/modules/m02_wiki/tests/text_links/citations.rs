//! Nghiệm thu P-K20: nguồn của hồ sơ đi theo chữ qua đường lưu N3 thật.

use super::*;
use crate::{
    common::id::{ChapterId, StoryId},
    foundation::n2_library::{
        LibChapterCreateReq, LibChapterMoveReq, LibDraftToChapterReq, lib_chapter_create,
        lib_chapter_move, lib_draft_to_chapter,
    },
    modules::m02_wiki::{
        catalog::initialize_scope,
        citations::{
            AddCitation, AddedCitation, CitationPlace, CitationTarget, CitedText, add_citation,
            add_citation_in, list_citations, remove_citation,
        },
        copy::{CopyOutcome, copy_profile},
        definition::{NewDefinition, ValueKind, create_definition},
        section::add_catalog_section,
        value::{AttributeValue, WriteAttribute, write_attribute},
    },
};

const LOST_FINGER: &str = "Ông Sáu mất ngón út bàn tay trái.";

impl Case {
    fn cite_place(&self, at: TextSpan) -> CitationPlace {
        CitationPlace::New {
            doc: self.text.target,
            span: at,
            expected_rev: self.text.rev,
        }
    }

    fn cite(&self, target: CitationTarget, at: TextSpan) -> AddedCitation {
        self.try_cite(OpId::new(), target, self.cite_place(at))
            .unwrap()
    }

    fn try_cite(
        &self,
        op_id: OpId,
        target: CitationTarget,
        place: CitationPlace,
    ) -> Result<AddedCitation, AppError> {
        let request = AddCitation {
            op_id,
            target,
            place,
        };
        // Mỗi neo một mốc giờ để thứ tự đọc theo lúc gắn kiểm được.
        add_citation(&self.vault, &request, 10 + self.count("text_anchors"))
    }

    fn cited(&self, profile: Uuid) -> Vec<CitedText> {
        self.vault
            .read(DbFile::Workspace, |conn| list_citations(conn, profile))
            .unwrap()
            .texts
    }

    /// Đoạn và chữ trích của nguồn duy nhất; đoạn trống là đã đổi.
    fn only(&self, profile: Uuid) -> (Option<usize>, String) {
        let [text] = <[_; 1]>::try_from(self.cited(profile)).unwrap();
        (text.place.map(|place| place.paragraph_no), text.excerpt)
    }

    fn define(&self, scope: Uuid) {
        initialize_scope(&self.vault, scope, 1).unwrap();
        let field = NewDefinition {
            code: "scar",
            name: "Dấu vết",
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 0,
        };
        create_definition(&self.vault, scope, &field, &[], 2).unwrap();
    }

    fn field(&self, id: Uuid, profile_id: Uuid, value: Option<&str>) {
        if self.count("wiki_sections") == 0 {
            add_catalog_section(&self.vault, profile_id, "overview", 0).unwrap();
        }
        let value = value.map(|text| AttributeValue::Text(text.into()));
        let request = WriteAttribute {
            id,
            profile_id,
            section_code: "overview",
            attribute_code: "scar",
            position: None,
            exact: false,
            value: value.as_ref(),
        };
        write_attribute(&self.vault, OpId::new(), &request, 3).unwrap();
    }

    /// Quyền sửa của bản văn trước còn ở editor cũ nên bản văn thứ hai mở bằng editor mới.
    fn new_editor(&self) -> Editor {
        Editor::new_with_anchor_hooks(self.vault.clone(), vec![Box::new(WikiAnchorSave)])
    }

    fn archive_object(&self, root: Uuid) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                archive(tx, &operation(root, 6), &[])
            })
            .unwrap();
    }
}

fn whole(profile_id: Uuid) -> CitationTarget {
    CitationTarget::Profile { profile_id }
}

fn part(profile_id: Uuid, attribute_id: Uuid) -> CitationTarget {
    CitationTarget::Attribute {
        profile_id,
        attribute_id,
    }
}

#[test]
fn a_source_follows_its_paragraph() {
    // Ca 1, 4: chèn đoạn phía trước thì số đoạn đổi, sửa đúng câu thì mất chỗ, trả chữ thì về.
    let mut case = Case::with(&[BODY, LOST_FINGER]);
    let sau = case.profile("Ông Sáu");
    let at = nth("p1", LOST_FINGER, "mất ngón út", 0);
    let added = case.cite(whole(sau), at.clone());
    assert_eq!(case.only(sau), (Some(2), "mất ngón út".into()));

    let first = |text: &str| {
        let paragraph = |id: &str, text: &str| {
            json!({"type": "paragraph", "attrs": {"id": id},
                   "content": [{"type": "text", "text": text}]})
        };
        json!({"type": "doc", "content": [
            paragraph("new", "Mở đầu."), paragraph("p0", BODY), paragraph("p1", text)]})
    };
    case.save_tree(first(&format!("Ai cũng biết {LOST_FINGER}")));
    assert_eq!(case.only(sau), (Some(3), "mất ngón út".into()));
    case.save_tree(first("Ông Sáu còn đủ mười ngón."));
    assert_eq!(case.only(sau), (None, "mất ngón út".into()));
    assert_eq!(case.count("wiki_citations"), 1);
    case.save_tree(first(&format!("Ai cũng biết {LOST_FINGER}")));
    assert_eq!(case.only(sau), (Some(3), "mất ngón út".into()));

    let (profile, revisions) = (case.profile_row(sau), case.count("doc_revisions"));
    for _ in 0..2 {
        remove_citation(&case.vault, OpId::new(), added.citation_id).unwrap();
    }
    assert_eq!(case.cited(sau), []);
    assert_eq!(case.profile_row(sau), profile);
    assert_eq!(case.count("doc_revisions"), revisions);
}

// Nghiệm thu P-G63 ca 7: nguồn trích đi theo đoạn bị tách, nối, cắt dán như tên đã nối.
#[test]
fn a_source_follows_a_split_joined_or_moved_paragraph() {
    const SAID: &str = "Bà Tư kể lại chuyện cũ.";
    let doc = |paragraphs: &[(&str, &str)]| {
        let nodes: Vec<_> = paragraphs
            .iter()
            .map(|(id, text)| {
                json!({"type": "paragraph", "attrs": {"id": id},
                       "content": [{"type": "text", "text": text}]})
            })
            .collect();
        json!({"type": "doc", "content": nodes})
    };
    let both = format!("{SAID} {LOST_FINGER}");
    let full = [("p0", both.as_str()), ("p1", "Gió lên."), ("p2", "Hết.")];
    let said = format!("{SAID} ");
    let split = [
        ("p0", said.as_str()),
        ("new", LOST_FINGER),
        ("p1", "Gió lên."),
        ("p2", "Hết."),
    ];
    let mut case = Case::with(&["Mở.", "Gió lên.", "Hết."]);
    case.save_tree(doc(&full));
    let (sau, other) = (case.profile("Ông Sáu"), case.profile("Bà Tư"));
    case.cite(whole(sau), nth("p0", &both, "mất ngón út", 0));
    case.cite(whole(other), nth("p0", &both, "kể lại", 0));
    let places = |case: &Case| [case.only(sau).0, case.only(other).0];

    // Tách, hoàn tác, rồi tách lại.
    for (saved, found) in [(&split[..], 2), (&full, 1), (&split, 2)] {
        case.save_tree(doc(saved));
        assert_eq!(places(&case), [Some(found), Some(1)]);
        assert_eq!(case.only(sau).1, "mất ngón út");
    }
    // Nối đoạn đó lên một đoạn khác.
    let joined = format!("{LOST_FINGER}Gió lên.");
    case.save_tree(doc(&[("p0", &said), ("new", &joined), ("p2", "Hết.")]));
    assert_eq!(places(&case), [Some(2), Some(1)]);
    // Cắt cả đoạn dán xuống cuối, đoạn dán mang ID mới; lượt tự lưu chen vào giữa thì nguồn đổi chỗ rồi trở lại.
    case.save_tree(doc(&[("p0", &said), ("p2", "Hết."), ("moved", &joined)]));
    assert_eq!(places(&case), [Some(3), Some(1)]);
    case.save_tree(doc(&[("p0", &said), ("p2", "Hết.")]));
    assert_eq!(places(&case), [None, Some(1)]);
    case.save_tree(doc(&[("pasted", &joined), ("p0", &said), ("p2", "Hết.")]));
    assert_eq!(places(&case), [Some(1), Some(2)]);
}

// Nghiệm thu P-G63 ca 7, kề ca 8 của P-K20: đoạn có nguồn đã mất được dán đúng vào chỗ mà nguồn khác của cùng hồ
// sơ đang giữ thì không thành hai nguồn một chỗ.
#[test]
fn a_pasted_source_does_not_land_on_another_of_the_same_profile() {
    let mut case = Case::with(&[BODY, LOST_FINGER]);
    let sau = case.profile("Ông Sáu");
    let doc = |id: &str| {
        json!({"type": "doc", "content": [
            {"type": "paragraph", "attrs": {"id": "p0"}, "content": [{"type": "text", "text": BODY}]},
            {"type": "paragraph", "attrs": {"id": id}, "content": [{"type": "text", "text": LOST_FINGER}]}]})
    };
    let first = case.cite(whole(sau), nth("p1", LOST_FINGER, "mất ngón út", 0));
    case.save(&[BODY]);
    assert_eq!(case.only(sau).0, None);
    case.save_tree(doc("x"));
    assert_eq!(case.only(sau).0, Some(2));
    // Cắt lần nữa, rồi tác giả gắn nguồn mới ở bản chép khác của câu đó.
    case.save(&[BODY]);
    case.save(&[LOST_FINGER]);
    let again = nth("p0", LOST_FINGER, "mất ngón út", 0);
    let live: Vec<_> = case
        .cited(sau)
        .into_iter()
        .filter(|text| text.place.is_some())
        .map(|text| text.citation_id)
        .collect();
    assert_eq!(live, [first.citation_id]);
    // Gắn lại đúng vùng ấy là nguồn đã có.
    assert_eq!(case.cite(whole(sau), again).citation_id, first.citation_id);
    assert_eq!(case.cited(sau).len(), 1);
}

impl Case {
    fn save_tree(&mut self, content: Value) {
        self.text.rev = self
            .editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target: self.text.target,
                pane_id: PANE.into(),
                edit_token: self.text.token,
                expected_rev: self.text.rev,
                save_kind: SaveKind::Auto,
                content,
            })
            .unwrap()
            .revision_id;
    }

    fn profile_row(&self, id: Uuid) -> (String, i64) {
        self.dir
            .workspace()
            .query_row(
                "SELECT title, updated_utc_ms FROM wiki_profiles WHERE profile_id = ?1",
                [id.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
    }
}

#[test]
fn two_sources_never_return_to_one_place() {
    // Ca 4, 8: nguồn cũ mất chỗ, tác giả gắn nguồn mới ở đúng vùng đó, rồi cả hai cùng mất và chữ
    // trở về. Nguồn gắn trước được trở lại, nguồn sau giữ chữ trích.
    let body = "Ông Sáu gọi Ông Sáu.";
    let mut case = Case::with(&[body]);
    let (sau, other) = (case.profile("Ông Sáu"), case.profile("Sáu lái đò"));
    let first = case.cite(whole(sau), word(body, "Ông Sáu"));
    case.save(&["Bác Hai gọi Ông Sáu."]);
    case.save(&["Ông Sáu."]);
    assert_eq!(case.only(sau).0, None);
    let second = case.cite(whole(sau), word("Ông Sáu.", "Ông Sáu"));
    assert_ne!(second.citation_id, first.citation_id);
    // Hồ sơ khác lấy cùng đoạn thì không tranh chỗ.
    case.cite(whole(other), word("Ông Sáu.", "Ông Sáu"));
    case.save(&["Bà Tư về."]);
    case.save(&[body]);
    let live = |profile| -> Vec<Uuid> {
        let cited = case.cited(profile).into_iter();
        let live = cited.filter(|text| text.place.is_some());
        live.map(|text| text.citation_id).collect()
    };
    assert_eq!(live(sau), [first.citation_id]);
    assert_eq!(live(other).len(), 1);
    assert_eq!(case.cited(sau).len(), 2);
}

#[test]
fn a_profile_and_its_field_keep_separate_sources() {
    // Ca 2, 2b: xóa giá trị thì nguồn của trường đi theo; Hoàn tác trả lại cả nguồn đã mất chỗ.
    let mut case = Case::new();
    let sau = case.profile("Ông Sáu");
    case.define(case.story);
    let scar = Uuid::new_v4();
    case.field(scar, sau, Some("cụt ngón út"));
    let profile = case.cite(whole(sau), word(BODY, "Ông Sáu"));
    let live = case.cite(part(sau, scar), word(BODY, "Ông Sáu"));
    let lost = case.cite(part(sau, scar), word(BODY, "Bà Tư"));
    assert_ne!(profile.anchor_id, live.anchor_id);
    case.save(&[&BODY.replace("Bà Tư", "Cô Ba")]);

    let before = case.cited(sau);
    let targets: Vec<_> = before.iter().map(|text| text.target).collect();
    assert_eq!(targets, [whole(sau), part(sau, scar), part(sau, scar)]);
    assert!(before[2].place.is_none());

    case.field(scar, sau, None);
    assert_eq!(case.cited(sau).len(), 1);
    case.field(scar, sau, Some("cụt ngón út"));
    for source in [live, lost] {
        let place = CitationPlace::Anchor(source.anchor_id);
        case.try_cite(OpId::new(), part(sau, scar), place).unwrap();
    }
    let seen = |texts: &[CitedText]| -> Vec<_> {
        let texts = texts.iter();
        texts
            .map(|text| {
                (
                    text.target,
                    text.anchor_id,
                    text.excerpt.clone(),
                    text.place.clone(),
                )
            })
            .collect()
    };
    let after = case.cited(sau);
    assert_eq!(after.len(), 3);
    assert!(seen(&before).iter().all(|text| seen(&after).contains(text)));

    let foreign = part(case.profile("Bà Tư"), scar);
    let place = case.cite_place(word(BODY, "Ông Sáu"));
    let refused = case.try_cite(OpId::new(), foreign, place);
    assert_eq!(field(refused), invalid("attribute_id"));
}

#[test]
fn a_repeated_source_stays_one_row() {
    // Ca 8: cùng op_id, rồi op_id khác ở đúng vùng đó; câu khác trong cùng đoạn là nguồn khác.
    let mut case = Case::new();
    let sau = case.profile("Ông Sáu");
    let (op, place) = (OpId::new(), case.cite_place(word(BODY, "Ông Sáu")));
    let first = case.try_cite(op, whole(sau), place.clone()).unwrap();
    assert_eq!(first.citation_id, op.0);
    assert_eq!(
        case.try_cite(OpId::new(), whole(sau), place.clone())
            .unwrap(),
        first
    );
    case.cite(whole(sau), word(BODY, "Bà Tư"));
    assert_eq!(case.count("wiki_citations"), 2);
    assert_eq!(case.count("text_anchors"), 2);

    // Gửi lại sau khi đã gõ tiếp vẫn nhận ra; đổi nội dung thì từ chối.
    case.save(&[&format!("Chiều. {BODY}")]);
    assert_eq!(case.try_cite(op, whole(sau), place).unwrap(), first);
    let other = case.cite_place(word(BODY, "Bà Tư"));
    assert_eq!(code(case.try_cite(op, whole(sau), other)), "conflict.state");
}

#[test]
fn only_words_of_a_story_can_be_a_source() {
    // Ca 8b, 8c.
    let case = Case::with(&["Ông Sáu ngồi.", "Rồi ông đứng dậy.", "…"]);
    let sau = case.profile("Ông Sáu");
    let across = TextSpan {
        start: Boundary {
            paragraph_id: "p0".into(),
            offset: 8,
        },
        end: Boundary {
            paragraph_id: "p1".into(),
            offset: 3,
        },
    };
    case.cite(whole(sau), across.clone());
    let [text] = <[_; 1]>::try_from(case.cited(sau)).unwrap();
    let place = text.place.unwrap();
    assert_eq!((place.paragraph_no, place.span), (1, across));

    let place = case.cite_place(span("p2", 0, 1));
    let refused = case.try_cite(OpId::new(), whole(sau), place);
    assert_eq!(field(refused), invalid("place"));

    let editor = case.new_editor();
    let draft = open_text(
        &editor,
        context_of(&case.vault, case.library),
        DocKind::Prose,
    );
    let shared = case.profile_in(case.library, "Bà Tư");
    let place = CitationPlace::New {
        doc: draft.target,
        span: span("p0", 0, 1),
        expected_rev: draft.rev,
    };
    let refused = case.try_cite(OpId::new(), whole(shared), place);
    assert_eq!(field(refused), invalid("target"));

    // Neo của liên kết tên không phải một nguồn.
    let name = case
        .decide(&span("p0", 0, 7), confirm(sau))
        .unwrap()
        .anchor_id;
    let refused = case.try_cite(OpId::new(), whole(sau), CitationPlace::Anchor(name));
    assert_eq!(field(refused), invalid("anchor_id"));
    assert_eq!(case.count("wiki_citations"), 1);
}

#[test]
fn a_source_names_its_chapter_as_it_is_now() {
    // Ca 5: bản thảo thành Chương, dời Chương, cất rồi khôi phục đều tính lúc đọc.
    let case = Case::new();
    let sau = case.profile("Ông Sáu");
    let added = case.cite(whole(sau), word(BODY, "Ông Sáu"));
    let one = |case: &Case| <[_; 1]>::try_from(case.cited(sau)).unwrap()[0].clone();
    assert_eq!((one(&case).chapter, one(&case).archived), (None, false));

    let story_id = StoryId(case.story);
    let opening = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id: None,
    };
    let opening = lib_chapter_create(&case.vault, opening, 11)
        .unwrap()
        .chapter_id;
    let request = LibDraftToChapterReq {
        op_id: OpId::new(),
        context_id: case.text.target.context_id,
        doc_id: case.text.target.doc_id,
        volume_id: None,
        after_chapter_id: Some(opening),
    };
    let chapter = lib_draft_to_chapter(&case.vault, request, 12)
        .unwrap()
        .chapter_id;
    let number = |case: &Case| {
        let chapter = one(case).chapter.unwrap();
        (ChapterId(chapter.chapter_id), chapter.number)
    };
    assert_eq!(number(&case), (chapter, Some(2)));
    let request = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        chapter_id: chapter,
        volume_id: None,
        before_chapter_id: Some(opening),
    };
    lib_chapter_move(&case.vault, request, 13).unwrap();
    assert_eq!(number(&case), (chapter, Some(1)));

    case.archive_object(chapter.0);
    assert_eq!(number(&case), (chapter, None));
    let archived = one(&case);
    assert!(archived.archived);
    assert_eq!(archived.place.unwrap().paragraph_no, 1);
    // Hoàn tác gỡ nguồn vẫn chạy khi Chương đang cất, còn gắn mới thì không.
    remove_citation(&case.vault, OpId::new(), added.citation_id).unwrap();
    let again = CitationPlace::Anchor(added.anchor_id);
    case.try_cite(OpId::new(), whole(sau), again).unwrap();
    let place = case.cite_place(word(BODY, "Bà Tư"));
    let refused = case.try_cite(OpId::new(), whole(sau), place);
    assert_eq!(code(refused), "notfound.archived");
    assert_eq!(case.cited(sau).len(), 1);
}

#[test]
fn sources_follow_merged_profiles() {
    // Ca 6: gộp A vào B, B vào C, rồi hoàn tác từng lượt.
    let case = Case::new();
    let [a, b, c] = ["Sáu", "Ông Sáu", "Sáu lái đò"].map(|title| case.profile(title));
    case.define(case.story);
    let scar = Uuid::new_v4();
    case.field(scar, a, Some("cụt ngón út"));
    let of_field = case.cite(part(a, scar), word(BODY, "Ông Sáu"));
    let of_b = case.cite(whole(b), word(BODY, "Bà Tư"));
    let ids = |profile| -> Vec<(Uuid, CitationTarget)> {
        let texts = case.cited(profile).into_iter();
        texts.map(|text| (text.citation_id, text.target)).collect()
    };
    let first = merge_profiles(&case.vault, OpId::new(), a, b, 4).unwrap();
    let second = merge_profiles(&case.vault, OpId::new(), b, c, 5).unwrap();
    // P-K22 ca 7b: trường theo sang C nên nguồn của nó hiện ở đúng trường đó.
    let moved = case
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT attribute_id FROM wiki_attributes WHERE profile_id = ?1",
                [c.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let both = [
        (of_field.citation_id, part(c, moved)),
        (of_b.citation_id, whole(c)),
    ];
    for profile in [a, b, c] {
        assert_eq!(ids(profile), both);
    }
    // Nguồn của hồ sơ đã gộp vào cũng tính là đã có.
    let again = case.cite(whole(c), word(BODY, "Bà Tư"));
    assert_eq!(again.citation_id, of_b.citation_id);
    let again = case.cite(part(c, moved), word(BODY, "Ông Sáu"));
    assert_eq!(again.citation_id, of_field.citation_id);
    undo_merge(&case.vault, second, 6).unwrap();
    assert_eq!(ids(c), []);
    assert_eq!(ids(b).len(), 2);
    undo_merge(&case.vault, first, 7).unwrap();
    assert_eq!(ids(a), [(of_field.citation_id, part(a, scar))]);
    assert_eq!(ids(b), [(of_b.citation_id, whole(b))]);
}

#[test]
fn copying_a_profile_keeps_only_sources_of_the_new_story() {
    // Ca 6b, 6c: hồ sơ Dùng chung có nguồn ở hai Truyện, chép vào một Truyện.
    let case = Case::new();
    let sau = case.profile_in(case.library, "Ông Sáu");
    case.define(case.library);
    let scar = Uuid::new_v4();
    case.field(scar, sau, Some("cụt ngón út"));
    let other = lib_story_create(&case.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    set_wiki_level(&case.vault, ScopeTarget::Story(other), ModuleLevel::Basic);
    let kept = case.cite(part(sau, scar), word(BODY, "Ông Sáu"));

    let editor = case.new_editor();
    let mut elsewhere = open_text(&editor, context_of(&case.vault, other.0), DocKind::Prose);
    let request = EdDocSaveReq {
        op_id: OpId::new(),
        target: elsewhere.target,
        pane_id: PANE.into(),
        edit_token: elsewhere.token,
        expected_rev: elsewhere.rev,
        save_kind: SaveKind::Auto,
        content: tree(&[BODY]),
    };
    elsewhere.rev = editor.ed_doc_save(request).unwrap().revision_id;
    let place = CitationPlace::New {
        doc: elsewhere.target,
        span: word(BODY, "Bà Tư"),
        expected_rev: elsewhere.rev,
    };
    let left = case.try_cite(OpId::new(), whole(sau), place).unwrap();
    let stories: Vec<_> = case.cited(sau).iter().map(|text| text.story_id.0).collect();
    assert_eq!(stories, [case.story, other.0]);

    let copy = OpId::new();
    let report = copy_profile(&case.vault, copy, sau, case.story, 9).unwrap();
    let CopyOutcome::Created(omissions) = report.outcome else {
        panic!("copy must be new");
    };
    assert_eq!(omissions.omitted_citations, [left.citation_id]);
    let [text] = <[_; 1]>::try_from(case.cited(copy.0)).unwrap();
    assert_eq!(text.anchor_id, kept.anchor_id);
    let CitationTarget::Attribute { attribute_id, .. } = text.target else {
        panic!("source must stay on the field");
    };
    assert_ne!(attribute_id, scar);
    assert_eq!(case.cited(sau).len(), 2);
}

/// Chương dài với `count` nguồn rải `per_paragraph` nguồn một đoạn.
fn cited_chapter(count: usize, per_paragraph: usize, words: usize) -> (Case, Vec<String>, Uuid) {
    let body = long_chapter(count, per_paragraph, words);
    let texts: Vec<_> = body.iter().map(String::as_str).collect();
    let case = Case::with(&texts);
    let profile = case.profile("Sáu");
    let step = (body[0].chars().count() / per_paragraph) as i64;
    case.vault
        .write(DbFile::Workspace, |tx| {
            for index in 0..count {
                let start = (index % per_paragraph) as i64 * step;
                let at = span(&format!("p{}", index / per_paragraph), start, start + 3);
                let request = AddCitation {
                    op_id: OpId::new(),
                    target: whole(profile),
                    place: case.cite_place(at),
                };
                add_citation_in(tx, &request, 10)?;
            }
            Ok(())
        })
        .unwrap();
    (case, body, profile)
}

#[test]
#[ignore = "500 sources against 500 links in 20000 words, timing only"]
fn saves_500_sources_as_fast_as_500_links() {
    // Ca 9: lấy lượt nhanh nhất trong năm lượt để bớt nhiễu của máy.
    let fastest = |case: &mut Case, body: &[String]| {
        (0..5)
            .map(|turn| {
                let mut body = body.to_vec();
                body[0].insert_str(0, &"Ơi, ".repeat(turn + 1));
                let texts: Vec<_> = body.iter().map(String::as_str).collect();
                let started = Instant::now();
                case.save(&texts);
                started.elapsed()
            })
            .min()
            .unwrap()
    };
    let (mut linked, body) = linked_chapter(500, 10, 20_000);
    let links = fastest(&mut linked, &body);
    let (mut cited, body, profile) = cited_chapter(500, 10, 20_000);
    let sources = fastest(&mut cited, &body);
    let started = Instant::now();
    let texts = cited.cited(profile);
    let read = started.elapsed();
    assert_eq!(texts.len(), 500);
    assert!(texts.iter().all(|text| text.place.is_some()));
    let report = format!("save links {links:?}, save sources {sources:?}, list {read:?}\n");
    std::fs::write(std::env::temp_dir().join("p-k20-timing.txt"), &report).unwrap();
    assert!(
        sources.as_secs_f64() < links.as_secs_f64() * 1.5,
        "{report}"
    );
}
