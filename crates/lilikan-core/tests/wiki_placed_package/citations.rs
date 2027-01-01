//! Nghiệm thu P-K20 ca 3, 6c, 7: nguồn của hồ sơ đi qua sao lưu, nhập và Sao chép thật.

use lilikan_core::modules::m02_wiki::{
    citations::{
        AddCitation, CitationPlace, CitationTarget, CitedText, ProfileCitations, add_citation,
        list_citations,
    },
    definition::{NewDefinition, ValueKind, create_definition},
    section::add_catalog_section,
    value::{AttributeValue, SetAttribute, set_attribute},
};

use super::*;

const SUMMARY: &str =
    "UPDATE wiki_profiles SET summary='Bản trong gói',updated_utc_ms=9 WHERE profile_id=?1";

impl Machine {
    fn cite(&self, target: DocTarget, word: &str, cited: CitationTarget) -> Uuid {
        let before = &CHAPTER[..CHAPTER.find(word).unwrap()];
        let start = before.chars().count() as i64;
        let point = |offset| Boundary {
            paragraph_id: "p0".into(),
            offset,
        };
        let request = AddCitation {
            op_id: OpId::new(),
            target: cited,
            place: CitationPlace::New {
                doc: target,
                span: TextSpan {
                    start: point(start),
                    end: point(start + word.chars().count() as i64),
                },
                expected_rev: self.rev(target),
            },
        };
        add_citation(&self.vault, &request, 10).unwrap().citation_id
    }

    fn cited(&self, profile: Uuid) -> ProfileCitations {
        self.read(|db| list_citations(db, profile))
    }

    fn texts(&self, profile: Uuid) -> Vec<CitedText> {
        self.cited(profile).texts
    }

    fn citations(&self) -> Vec<Vec<Cell>> {
        self.rows("SELECT * FROM wiki_citations ORDER BY citation_id")
    }

    fn field(&self, profile_id: Uuid, id: Uuid) {
        add_catalog_section(&self.vault, profile_id, "overview", 0).unwrap();
        let value = AttributeValue::Text("cụt ngón út".into());
        let request = SetAttribute {
            id,
            profile_id,
            section_code: "overview",
            attribute_code: "scar",
            position: 0,
            value: &value,
        };
        set_attribute(&self.vault, &request, 3).unwrap();
    }
}

fn whole(profile_id: Uuid) -> CitationTarget {
    CitationTarget::Profile { profile_id }
}

/// Hạnh (riêng) có nguồn cho hồ sơ và cho một trường; Ông Sáu (Dùng chung) có một nguồn.
struct Cited {
    case: Case,
    scar: Uuid,
    of_field: Uuid,
}

fn cited() -> Cited {
    let case = Case::new();
    let field = NewDefinition {
        code: "scar",
        name: "Dấu vết",
        kind: ValueKind::Text,
        unit: None,
        time_varying: false,
        sort: 0,
    };
    create_definition(&case.m.vault, case.story, &field, &[], 2).unwrap();
    let scar = Uuid::new_v4();
    case.m.field(case.hanh, scar);
    case.m.cite(case.chapter, "Hạnh", whole(case.hanh));
    let target = CitationTarget::Attribute {
        profile_id: case.hanh,
        attribute_id: scar,
    };
    let of_field = case.m.cite(case.chapter, "nhóm bếp", target);
    case.m.cite(case.chapter, "Ông Sáu", whole(case.sau));
    Cited {
        case,
        scar,
        of_field,
    }
}

fn excerpts(texts: &[CitedText]) -> Vec<(&str, bool)> {
    let mut found: Vec<_> = texts
        .iter()
        .map(|text| (text.excerpt.as_str(), text.place.is_some()))
        .collect();
    found.sort_unstable();
    found
}

// Ca 7: sao lưu và phục hồi.
#[test]
fn a_backup_restores_every_source() {
    let Cited { case, .. } = cited();
    let idea = case.m.idea(case.story);
    case.m.adopt(idea, case.hanh);
    let package = case.m.capture(PackageScope::Library);
    let here = Machine::restore(&package);
    assert_eq!(here.citations(), case.m.citations());
    for profile in [case.hanh, case.sau] {
        assert_eq!(here.cited(profile), case.m.cited(profile));
    }
    assert_eq!(
        payload(&here.capture(PackageScope::Library)),
        payload(&package)
    );
    here.assert_intact();
}

// Ca 7: nhập gói vào kho trống, rồi nhập lại chính gói đó.
#[test]
fn importing_twice_adds_sources_once() {
    let Cited { case, .. } = cited();
    let package = case.package();
    let here = Machine::empty();
    for _ in 0..2 {
        here.import(&package, &[]);
        assert_eq!(here.citations(), case.m.citations());
    }
    // Hồ sơ giống hệt mà gói có thêm nguồn thì nguồn đó vào kho, không hỏi gì.
    let more = case.m.cite(case.chapter, "chống sào", whole(case.sau));
    let package = case.package();
    let waiting: Vec<_> = here.preview(&package).items.iter().map(|i| i.id).collect();
    let choices: Vec<_> = waiting.iter().map(|id| (*id, TakeIncoming)).collect();
    here.import(&package, &choices);
    assert!(
        here.texts(case.sau)
            .iter()
            .any(|text| text.citation_id == more)
    );
}

// Ca 7, 7b: hồ sơ riêng trỏ Chương của bản sao, hồ sơ Dùng chung vẫn chỉ trỏ Truyện gốc.
#[test]
fn copying_a_story_moves_only_its_own_sources() {
    let Cited { case, scar, .. } = cited();
    let (before, shared) = (case.m.citations(), case.m.texts(case.sau));
    case.m.import(&case.package(), &[(case.story, Copy)]);
    let after = case.m.citations();
    assert_eq!(after.len(), before.len() + 2);
    assert!(before.iter().all(|row| after.contains(row)));
    assert_eq!(case.m.texts(case.sau), shared);

    let other = "SELECT story_id FROM stories WHERE story_id<>?1";
    let story = case.m.id_of(other, case.story);
    let copy = "SELECT object_id FROM objects WHERE kind='wiki_profile' AND owner_scope_id=?1";
    let texts = case.m.texts(case.m.id_of(copy, story));
    assert_eq!(excerpts(&texts), [("Hạnh", true), ("nhóm bếp", true)]);
    for text in &texts {
        assert_eq!(text.story_id.0, story);
        assert_ne!(text.doc.doc_id, case.chapter.doc_id);
    }
    let fields: Vec<_> = texts
        .iter()
        .filter_map(|text| match text.target {
            CitationTarget::Attribute { attribute_id, .. } => Some(attribute_id),
            CitationTarget::Profile { .. } => None,
        })
        .collect();
    assert_eq!(fields.len(), 1);
    assert_ne!(fields[0], scar);

    let again = Machine::empty();
    again.import(&case.m.capture(PackageScope::Story(story)), &[]);
    assert_eq!(again.citations().len(), 2);
}

// Ca 7b: nguồn của hồ sơ Dùng chung đã gỡ ở máy cũng không quay lại dưới dạng Chương của bản sao.
#[test]
fn copying_a_story_adds_nothing_to_a_shared_profile() {
    let Cited { case, .. } = cited();
    let package = case.package();
    let gone = "DELETE FROM wiki_citations WHERE profile_id=?1";
    case.m.run(gone, case.sau);
    case.m.import(&package, &[(case.story, Copy)]);
    assert_eq!(case.m.texts(case.sau), []);
    assert_eq!(case.m.citations().len(), 4);
}

// Ca 7: chép riêng một hồ sơ thì bản sao có nguồn riêng, nguồn của bản ở máy còn nguyên.
#[test]
fn copying_one_profile_brings_its_sources() {
    let Cited { case, .. } = cited();
    let here = case.twin();
    case.m.run(SUMMARY, case.hanh);
    let before = here.citations();
    here.import(&case.package(), &[(case.hanh, Copy)]);
    let copy =
        "SELECT profile_id FROM wiki_profiles WHERE summary='Bản trong gói' AND profile_id<>?1";
    let texts = here.texts(here.id_of(copy, case.hanh));
    assert_eq!(excerpts(&texts), [("Hạnh", true), ("nhóm bếp", true)]);
    assert!(texts.iter().all(|text| text.doc == case.chapter));
    let after = here.citations();
    assert_eq!(after.len(), before.len() + 2);
    assert!(before.iter().all(|row| after.contains(row)));
}

// Ca 7: gói thiếu trường mà máy đang có nguồn. Trước đây lượt Lấy bị từ chối `in_use`.
#[test]
fn taking_a_profile_without_the_field_drops_its_source() {
    let Cited {
        case,
        scar,
        of_field,
    } = cited();
    let here = case.twin();
    let gone = "DELETE FROM wiki_citations WHERE attribute_id=?1";
    case.m.run(gone, scar);
    case.m
        .run("DELETE FROM wiki_attributes WHERE attribute_id=?1", scar);
    case.m.run(SUMMARY, case.hanh);
    here.import(&case.package(), &[(case.hanh, TakeIncoming)]);
    let texts = here.texts(case.hanh);
    assert_eq!(excerpts(&texts), [("Hạnh", true)]);
    assert_ne!(texts[0].citation_id, of_field);
}

// Ca 7c: Lấy hồ sơ mà Giữ Chương thì chỉ nạp nguồn có neo ở máy, phần còn lại báo `keep_local`.
#[test]
fn keeping_the_chapter_loads_only_sources_bound_here() {
    let Cited { case, .. } = cited();
    let here = case.twin();
    let bound = here.texts(case.hanh)[0].clone();
    here.run(
        "DELETE FROM wiki_citations WHERE citation_id=?1",
        bound.citation_id,
    );
    case.m
        .write(case.chapter, &format!("{CHAPTER} Gói viết thêm."));
    let unbound = case.m.cite(case.chapter, "Người lạ", whole(case.hanh));
    case.m.run(SUMMARY, case.hanh);
    here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));

    let doc = case.chapter.doc_id.0;
    let choices = [(doc, KeepLocal), (case.hanh, TakeIncoming)];
    let (job, _) = here.import(&case.package(), &choices);
    let texts = here.texts(case.hanh);
    assert_eq!(excerpts(&texts), [("Hạnh", true), ("nhóm bếp", true)]);
    assert_eq!(item_result(&here, job, bound.citation_id), "take_incoming");
    assert_eq!(item_result(&here, job, unbound), "keep_local");
}

// Kề bên ca 7c: Giữ hồ sơ của máy thì nguồn chỉ có ở gói không vào hồ sơ đó.
#[test]
fn keeping_the_profile_keeps_its_own_sources() {
    let Cited { case, .. } = cited();
    let here = case.twin();
    let more = case.m.cite(case.chapter, "Người lạ", whole(case.hanh));
    case.m.run(SUMMARY, case.hanh);
    let before = here.citations();
    let doc = case.chapter.doc_id.0;
    let choices = [(doc, TakeIncoming), (case.hanh, KeepLocal)];
    let package = case.package();
    let waiting: BTreeSet<_> = here.preview(&package).items.iter().map(|i| i.id).collect();
    let choices: Vec<_> = choices
        .into_iter()
        .filter(|(id, _)| waiting.contains(id))
        .collect();
    let (job, _) = here.import(&package, &choices);
    assert_eq!(here.citations(), before);
    assert_eq!(item_result(&here, job, more), "keep_local");
}

// Ca 6c: gói riêng của một Truyện bỏ nguồn ở Truyện khác và báo số lượng, không lộ Chương đó.
#[test]
fn a_story_package_counts_sources_left_in_other_stories() {
    let Cited { case, .. } = cited();
    let other = lib_story_create(&case.m.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    case.m.enable(ScopeTarget::Story(other), other.0);
    case.m.share_profile(other.0, case.sau);
    let elsewhere = case.m.chapter(other.0);
    let left = ["Ông Sáu", "chống sào"].map(|word| case.m.cite(elsewhere, word, whole(case.sau)));
    // Mở từ Truyện nào cũng thấy đủ, kèm Truyện chứa đoạn.
    let texts = case.m.texts(case.sau);
    let stories: Vec<_> = texts.iter().map(|text| text.story_id.0).collect();
    assert_eq!(stories.iter().filter(|id| **id == other.0).count(), 2);
    assert_eq!(texts.len(), 3);

    let missing: BTreeSet<_> = case.missing().into_iter().collect();
    let expected = left.map(|id| (id, "wiki_citation".to_owned()));
    assert_eq!(missing, BTreeSet::from(expected));
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(here.texts(case.sau).len(), 1);
    assert_eq!(here.citations().len(), 3);
}

// Ca 3, 6: nguồn từ lượt đưa ý không ghi `wiki_citations`, và theo hồ sơ đã gộp.
#[test]
fn adopted_ideas_are_sources_too() {
    let case = Case::new();
    let idea = case.m.idea(case.story);
    let adoption = case.m.adopt(idea, case.hanh);
    let ideas = case.m.cited(case.hanh).ideas;
    assert_eq!(ideas.len(), 1);
    assert_eq!((ideas[0].adoption_id, ideas[0].idea_id), (adoption, idea));
    assert_eq!(ideas[0].excerpt.as_deref(), Some(QUOTE));
    let kept = case.m.profile(case.story, "Hạnh lớn");
    merge_profiles(&case.m.vault, OpId::new(), case.hanh, kept, 5).unwrap();
    assert_eq!(case.m.cited(kept).ideas, ideas);
    assert_eq!(case.m.citations(), Vec::<Vec<Cell>>::new());
}
