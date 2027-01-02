//! Nghiệm thu P-M92 qua API công khai: `prop.v1` trên kho mẫu với Timeline và Wiki thật.
#![cfg(test)]

use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::prop::v1::*,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::*,
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
        n6_framework::configuration::*,
    },
    modules::{
        m02_wiki::{WikiReadProvider, lifecycle::merge_profiles_with_hooks},
        m04_tl::TimelineReadProvider,
        m06_prop::{
            self as prop, PropositionMerge, PropositionReader, Reaction, Recipient, SpokenAnswer,
            TurnContent, TurnKind, TurnSubject,
        },
    },
};
use rusqlite::{Connection, Transaction};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use uuid::Uuid;

const SAMPLE: &str = include_str!("../../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql");
const CASES: &str = include_str!("../../../docs/phat-trien/hop-dong/gia/prop.v1.json");
const SCHEMA: &str = include_str!("../../../docs/phat-trien/hop-dong/json/prop.v1.schema.json");
const STORY: Uuid = Uuid::from_u128(0x10);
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

struct Dir(std::path::PathBuf);
impl Dir {
    fn open() -> (Vault, Self) {
        let dir = Self(std::env::temp_dir().join(format!("lilikan-prop-{}", Uuid::new_v4())));
        (Vault::open(&dir.0).unwrap(), dir)
    }
    fn workspace(&self) -> Connection {
        Connection::open(self.0.join("workspace.sqlite3")).unwrap()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn feature(vault: &Vault, key: &str, on: bool) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(STORY)),
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: on.into(),
            },
        },
        5,
    )
    .unwrap();
}

// Kho mẫu chỉ có nội dung giữ chỗ `{}`, Timeline thật không đọc được thứ tự đoạn từ đó.
// Lưu ba đoạn p1–p3 bằng Editor ở một kho khác rồi chép nguyên hàng nội dung sang.
fn real_content(sample: &Connection) -> String {
    let (vault, dir) = Dir::open();
    let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let request = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id: None,
    };
    let target = DocTarget {
        doc_id: lib_chapter_create(&vault, request, 1).unwrap().doc_id,
        context_id: lib_story_get(&vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id,
    };
    let editor = Editor::new(vault);
    let pane_id = "prop".to_string();
    let head = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: pane_id.clone(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    let paragraphs = ["p1", "p2", "p3"].map(|id| {
        json!({"type": "paragraph", "attrs": {"id": id},
               "content": [{"type": "text", "text": "Nước lên quá bến."}]})
    });
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            edit_token: editor.acquire_edit_rights(target, &pane_id).unwrap(),
            pane_id,
            expected_rev: head.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({"type": "doc", "content": paragraphs}),
        })
        .unwrap()
        .revision_id;
    dir.workspace()
        .query_row(
            "SELECT b.* FROM content_blobs b JOIN doc_revisions r USING (content_key)
             WHERE r.revision_id=?",
            [saved.as_bytes()],
            |row| {
                let row = (0..7)
                    .map(|i| row.get::<_, rusqlite::types::Value>(i))
                    .collect::<Result<Vec<_>, _>>()?;
                sample.execute(
                    "INSERT INTO content_blobs VALUES (?,?,?,?,?,?,?)",
                    rusqlite::params_from_iter(&row),
                )?;
                match &row[0] {
                    rusqlite::types::Value::Text(key) => Ok(key.clone()),
                    other => panic!("content key: {other:?}"),
                }
            },
        )
        .unwrap()
}

fn sample() -> (Vault, Dir) {
    let (vault, dir) = Dir::open();
    let conn = dir.workspace();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    let key = real_content(&conn);
    let placeholder = "'k1', 'session_end'";
    assert!(SAMPLE.contains(placeholder));
    conn.execute_batch(&SAMPLE.replace(placeholder, &format!("'{key}', 'session_end'")))
        .unwrap();
    // Bỏ khả năng N4 trong kho mẫu để kho ghi được (cùng cách với bộ thử Wiki).
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    drop(conn);
    for key in ["wiki.prof", "wiki.prop", "tl.lin"] {
        feature(&vault, key, true);
    }
    (vault, dir)
}

fn read<T>(vault: &Vault, run: impl FnOnce(&Transaction) -> T) -> T {
    vault.write(DbFile::Workspace, |tx| Ok(run(tx))).unwrap()
}

fn call<Q: DeserializeOwned, R: Serialize>(
    parameters: &Value,
    method: impl FnOnce(Q) -> Result<R, AppError>,
) -> Value {
    let request = serde_json::from_value(parameters.clone()).unwrap();
    serde_json::to_value(method(request).unwrap()).unwrap()
}

fn check_schema(method: &str, actual: &Value) {
    let mut root: Value = serde_json::from_str(SCHEMA).unwrap();
    let item = |name: &str| json!({"$ref": format!("#/$defs/{name}")});
    let shape = match method {
        "propositions_get" => item("PropositionsGetResult"),
        "propositions_query" => item("PropositionPage"),
        _ => json!({"type": "array", "items": item("AnswerAt")}),
    };
    root.as_object_mut()
        .unwrap()
        .extend(shape.as_object().unwrap().clone());
    jsonschema::validator_for(&root)
        .unwrap()
        .validate(actual)
        .unwrap_or_else(|e| panic!("{method}: {e}"));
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
        seen: vec![],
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
