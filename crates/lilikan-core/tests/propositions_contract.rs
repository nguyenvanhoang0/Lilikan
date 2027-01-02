//! Nghiệm thu P-M92 qua API công khai: `prop.v1` trên kho mẫu với Timeline và Wiki thật.
#![cfg(test)]

#[path = "common/contract_sample.rs"]
mod contract_sample;
#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::id::*,
    contracts::prop::v1::*,
    foundation::{n1_vault::storage::Vault, n2_library::*},
    modules::{
        m02_wiki::{WikiReadProvider, lifecycle::merge_profiles_with_hooks},
        m04_tl::TimelineReadProvider,
        m06_prop::{
            self as prop, PropositionMerge, PropositionReader, Reaction, Recipient, SpokenAnswer,
            TurnContent, TurnKind, TurnSubject,
        },
    },
};
use serde_json::{Value, json};
use uuid::Uuid;

use contract_sample::{Dir, STORY, call, check_shape, feature, item, read};

const CASES: &str = include_str!("../../../docs/phat-trien/hop-dong/gia/prop.v1.json");
const SCHEMA: &str = include_str!("../../../docs/phat-trien/hop-dong/json/prop.v1.schema.json");
const CONTEXT: ContextId = ContextId(Uuid::from_u128(0x11));
const CHAPTER: ChapterId = ChapterId(Uuid::from_u128(0x13));
const HANH: Uuid = Uuid::from_u128(0x21);
const OTHER: Uuid = Uuid::from_u128(0x22);
const SCENE: Uuid = Uuid::from_u128(0x26);
const LETTER: Uuid = Uuid::from_u128(0x2a);
const SAU: Uuid = Uuid::from_u128(0xe1);

const READER: PropositionReader<'static, TimelineReadProvider, WikiReadProvider> =
    PropositionReader {
        timeline: &TimelineReadProvider,
        wiki: &WikiReadProvider,
    };

fn sample() -> (Vault, Dir) {
    contract_sample::sample(&["wiki.prof", "wiki.prop", "tl.lin"])
}

fn check_schema(method: &str, actual: &Value) {
    let shape = match method {
        "propositions_get" => item("PropositionsGetResult"),
        "propositions_query" => item("PropositionPage"),
        _ => json!({"type": "array", "items": item("AnswerAt")}),
    };
    check_shape(SCHEMA, &shape, method, actual);
}

fn query(vault: &Vault, change: impl FnOnce(&mut PropositionsQueryRequest)) -> PropositionPage {
    let mut request = PropositionsQueryRequest {
        context_id: CONTEXT,
        text: None,
        profile_id: None,
        status: None,
        from_chapter_id: None,
        to_chapter_id: None,
        after: None,
        limit: 24,
    };
    change(&mut request);
    let page = read(vault, |tx| READER.propositions_query(tx, request)).unwrap();
    check_schema("propositions_query", &serde_json::to_value(&page).unwrap());
    page
}

fn card(vault: &Vault, id: Uuid) -> PropositionCard {
    let request = PropositionsGetRequest {
        context_id: CONTEXT,
        ids: vec![id],
    };
    let mut found = read(vault, |tx| READER.propositions_get(tx, request)).unwrap();
    check_schema("propositions_get", &serde_json::to_value(&found).unwrap());
    found.propositions.remove(0)
}

fn answers(vault: &Vault, chapter_id: Option<ChapterId>, scene_id: Option<Uuid>) -> Vec<AnswerAt> {
    let request = AnswersAtRequest {
        context_id: CONTEXT,
        proposition_id: LETTER,
        chapter_id,
        scene_id,
    };
    let rows = read(vault, |tx| READER.answers_at(tx, request)).unwrap();
    check_schema("answers_at", &serde_json::to_value(&rows).unwrap());
    rows
}

/// `from` nói đáp án với `to`, người nghe Tin.
fn say(
    vault: &Vault,
    proposition: Uuid,
    chapter_id: ChapterId,
    (from, to): (Uuid, Uuid),
    answer_id: Uuid,
) {
    let content = TurnContent {
        kind: TurnKind::Say,
        sort: None,
        from: vec![TurnSubject::Profile(from)],
        to: vec![Recipient {
            subject: TurnSubject::Profile(to),
            reaction: Some(Reaction::Believe),
        }],
        answer: Some(SpokenAnswer {
            answer_id,
            negated: false,
        }),
        implication: None,
        quote: String::new(),
        place: prop::NarrativePlace::Chapter(chapter_id),
    };
    prop::create_turn(
        vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        CONTEXT,
        proposition,
        OpId::new(),
        &content,
    )
    .unwrap();
}

/// Chương đầu của một Quyển mới, đứng sau Chương mẫu theo thứ tự kể.
fn next_volume(vault: &Vault) -> ChapterId {
    let story_id = StoryId(STORY);
    let op_id = OpId::new();
    let volume_id = lib_volume_create(vault, LibVolumeCreateReq { op_id, story_id }, 5)
        .unwrap()
        .volume_id;
    let request = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: Some(CONTEXT),
        volume_id: Some(volume_id),
    };
    lib_chapter_create(vault, request, 5).unwrap().chapter_id
}

fn ids(page: PropositionPage) -> Vec<Uuid> {
    page.hits.into_iter().map(|hit| hit.id).collect()
}

// Nghiệm thu P-M92: mọi ca của bản giả trên kho mẫu, kết quả trùng và đạt schema.
#[test]
fn sample_vault_matches_every_published_case() {
    let (vault, _dir) = sample();
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let cases = cases["ca"].as_array().unwrap();
    assert!(!cases.is_empty());
    read(&vault, |tx| {
        for case in cases {
            let (method, parameters) = (case["phuong_thuc"].as_str().unwrap(), &case["tham_so"]);
            let actual = match method {
                "propositions_get" => call(parameters, |q| READER.propositions_get(tx, q)),
                "propositions_query" => call(parameters, |q| READER.propositions_query(tx, q)),
                "answers_at" => call(parameters, |q| READER.answers_at(tx, q)),
                _ => panic!("unknown method: {method}"),
            };
            check_schema(method, &actual);
            assert_eq!(actual, case["ket_qua"], "{method} {parameters}");
        }
    });
}

// Nghiệm thu P-M92, Mục tiêu: mệnh đề nhắc lá thư có Hạnh tham gia, đáp án cuối, ai còn tin sai.
#[test]
fn the_letter_is_found_and_someone_still_believes_the_wrong_answer() {
    let (vault, _dir) = sample();
    prop::add_participant(&vault, &WikiReadProvider, CONTEXT, LETTER, HANH, "asker").unwrap();
    let wrong = prop::add_answer(&vault, CONTEXT, LETTER, OpId::new(), "Bà ngoại", 5).unwrap();
    let next = next_volume(&vault);
    say(&vault, LETTER, next, (OTHER, HANH), wrong);

    let page = query(&vault, |q| {
        q.text = Some("la thu".into());
        q.profile_id = Some(HANH);
    });
    assert_eq!(page.hits.len(), 1);
    assert_eq!(page.hits[0].question, "Ai đang giữ lá thư cha Hạnh để lại?");
    assert_eq!(page.hits[0].matches[0].field, MatchField::Question);

    let card = card(&vault, page.hits[0].id);
    let last: Vec<_> = card.answers.iter().filter(|a| a.is_final).collect();
    assert_eq!((last.len(), last[0].text.as_str()), (1, "Ông Sáu"));
    assert_eq!(card.start_kind, StartKind::Scene);
    assert_eq!(card.start.chapter_id, Some(CHAPTER));

    let believes = AnswerAt {
        profile_id: Some(HANH),
        label: Label::Wrong,
        held: HeldKind::Answer,
        answer_id: Some(wrong),
        negated: Some(false),
    };
    for rows in [
        answers(&vault, None, None),
        answers(&vault, Some(next), None),
    ] {
        assert!(rows.contains(&believes), "{rows:?}");
        assert_eq!(rows.last().unwrap().profile_id, None);
    }
    // Hỏi ở cảnh mẫu, trước lượt đó: Hạnh tham gia nên có dòng, nhưng chưa giữ điều gì.
    for rows in [
        answers(&vault, None, Some(SCENE)),
        answers(&vault, Some(CHAPTER), None),
    ] {
        assert_eq!(rows[0].profile_id, Some(HANH));
        assert_eq!(
            (rows[0].label, rows[0].held),
            (Label::Unknown, HeldKind::None)
        );
    }

    // Tắt Timeline thật: vẫn đọc được. Kho mẫu chỉ lưu cảnh bắt đầu nên không còn chỗ kể.
    feature(&vault, "tl.lin", false);
    assert!(answers(&vault, None, None).contains(&believes));
    assert_eq!(self::card(&vault, LETTER).start_kind, StartKind::Unplaced);
}

// Nghiệm thu P-M92: gộp hồ sơ thật ở vai, lượt và đáp án; ID cũ và ID mới cho cùng kết quả.
#[test]
fn a_merged_profile_is_found_by_both_ids() {
    let (vault, _dir) = sample();
    prop::add_participant(&vault, &WikiReadProvider, CONTEXT, LETTER, OTHER, "knower").unwrap();
    prop::add_participant(&vault, &WikiReadProvider, CONTEXT, LETTER, HANH, "asker").unwrap();
    say(&vault, LETTER, next_volume(&vault), (OTHER, OTHER), SAU);
    prop::add_profile_answer(
        &vault,
        &WikiReadProvider,
        CONTEXT,
        LETTER,
        OpId::new(),
        OTHER,
        5,
    )
    .unwrap();
    merge_profiles_with_hooks(&vault, OpId::new(), OTHER, HANH, 7, &[&PropositionMerge]).unwrap();

    for id in [OTHER, HANH] {
        assert_eq!(ids(query(&vault, |q| q.profile_id = Some(id))), [LETTER]);
    }
    let card = card(&vault, LETTER);
    assert!(card.participants.iter().all(|who| who.profile_id == HANH));
    assert!(card.answers.iter().any(|a| a.profile_id == Some(HANH)));
    let people: Vec<_> = answers(&vault, None, None)
        .iter()
        .map(|row| row.profile_id)
        .collect();
    assert_eq!(people, [Some(HANH), None]);
}

// Nghiệm thu P-M92: khoảng Chương đi qua ranh giới hai Quyển theo thứ tự kể thật.
#[test]
fn a_range_crosses_volumes() {
    let (vault, _dir) = sample();
    let next = next_volume(&vault);
    let ferry = prop::create_proposition(
        &vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        &prop::CreateProposition {
            op_id: OpId::new(),
            context_id: CONTEXT,
            question: "Ai chèo đò?".into(),
            note: String::new(),
            answers: vec!["Hạnh".into()],
            participants: vec![],
            start: prop::NarrativePlace::Chapter(next),
        },
        6,
    )
    .unwrap();
    let answer = card(&vault, ferry).answers[0].answer_id;
    say(&vault, ferry, next, (HANH, OTHER), answer);
    let range = |from, to| {
        ids(query(&vault, |q| {
            (q.from_chapter_id, q.to_chapter_id) = (from, to);
        }))
    };
    assert_eq!(range(Some(CHAPTER), Some(next)), [LETTER, ferry]);
    assert_eq!(range(Some(next), None), [ferry]);
    assert_eq!(range(None, Some(CHAPTER)), [LETTER]);
}
