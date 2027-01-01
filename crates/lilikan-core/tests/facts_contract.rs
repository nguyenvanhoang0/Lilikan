//! Nghiệm thu P-M59 qua API công khai: `moc.v1` trên kho mẫu với Timeline và Wiki thật.
#![cfg(test)]

#[path = "common/contract_sample.rs"]
mod contract_sample;
#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::id::*,
    contracts::facts::v1::*,
    foundation::{
        n1_vault::{archive::ArchiveOperation, storage::Vault},
        n2_library::*,
    },
    modules::{
        m02_wiki::{
            WikiReadProvider,
            definition::{NewDefinition, ValueKind, create_definition, set_definition_many},
            lifecycle::merge_profiles_with_hooks,
            profile::archive_profile,
        },
        m04_tl::TimelineReadProvider,
        m07_facts::{self as facts, Facts, FactsMerge, FactsReader},
    },
};
use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use contract_sample::{Dir, STORY, call, check_shape, feature, item, read};

const CASES: &str = include_str!("../../../docs/phat-trien/hop-dong/gia/moc.v1.json");
const SCHEMA: &str = include_str!("../../../docs/phat-trien/hop-dong/json/moc.v1.schema.json");
const CONTEXT: ContextId = ContextId(Uuid::from_u128(0x11));
const CHAPTER: ChapterId = ChapterId(Uuid::from_u128(0x13));
const HANH: Uuid = Uuid::from_u128(0x21);
const OTHER: Uuid = Uuid::from_u128(0x22);

const READER: FactsReader<'static, TimelineReadProvider, WikiReadProvider> = FactsReader {
    timeline: &TimelineReadProvider,
    wiki: &WikiReadProvider,
};

fn sample() -> (Vault, Dir) {
    contract_sample::sample(&["wiki.prof", "tl.lin", "wiki.time"])
}

fn check_schema(method: &str, actual: &Value) {
    let shape = match method {
        "state_at" => item("StateAt"),
        "fact_history" => json!({"type": "array", "items": item("FactItem")}),
        _ => item("StatesQueryResult"),
    };
    check_shape(SCHEMA, &shape, method, actual);
}

fn everything(mode: QueryMode) -> StatesQueryRequest {
    StatesQueryRequest {
        context_id: CONTEXT,
        attribute_code: "dang_o".into(),
        value: None,
        from_chapter_id: Some(CHAPTER),
        from_scene_id: None,
        to_chapter_id: Some(CHAPTER),
        to_scene_id: None,
        mode,
    }
}

fn history_of(profile_id: Uuid) -> FactHistoryRequest {
    FactHistoryRequest {
        context_id: CONTEXT,
        profile_id,
        attribute_code: None,
    }
}

// Nghiệm thu P-M59: mọi ca của bản giả trên kho mẫu, kết quả trùng và đạt schema.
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
                "state_at" => call(parameters, |q| READER.state_at(tx, q)),
                "fact_history" => call(parameters, |q| READER.fact_history(tx, q)),
                "states_query" => call(parameters, |q| READER.states_query(tx, q)),
                _ => panic!("unknown method: {method}"),
            };
            check_schema(method, &actual);
            assert_eq!(actual, case["ket_qua"], "{method} {parameters}");
        }
    });
}

// Nghiệm thu P-M59: gộp thật để lại dữ kiện trùng hệt ở hồ sơ cũ (P-M57), không thành kết quả thứ hai.
#[test]
fn a_merged_profile_never_shows_up_again() {
    let (vault, _dir) = sample();
    read(&vault, |tx| {
        Facts {
            tx,
            timeline: &TimelineReadProvider,
            wiki: &WikiReadProvider,
            context_id: CONTEXT,
            profile_id: OTHER,
            attribute_code: "dang_o",
        }
        .record_from(
            OpId::new(),
            "\"Bến Gió\"",
            facts::Bound::Chapter(CHAPTER),
            6,
        )
        .unwrap()
        .fact_id
    });
    let found = |vault: &Vault| {
        read(vault, |tx| {
            READER.states_query(tx, everything(QueryMode::Sometime))
        })
        .unwrap()
    };
    assert_eq!(found(&vault).hits.len(), 2);
    merge_profiles_with_hooks(
        &vault,
        OpId::new(),
        OTHER,
        HANH,
        7,
        &[&FactsMerge(&TimelineReadProvider)],
    )
    .unwrap();
    let left: i64 = read(&vault, |tx| {
        tx.query_row(
            "SELECT count(*) FROM moc_fact_states WHERE profile_id=?",
            params![OTHER.as_bytes()],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(left, 1, "merge must leave the duplicate on the old profile");
    let after = found(&vault);
    assert!(after.unresolved.is_empty());
    assert_eq!(after.hits.len(), 1);
    assert_eq!(after.hits[0].profile_id, HANH);
}

// Nghiệm thu P-M59: hồ sơ Lưu trữ thật không có trong states_query, vẫn đọc được lịch sử.
#[test]
fn an_archived_profile_keeps_only_its_history() {
    let (vault, _dir) = sample();
    archive_profile(
        &vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: HANH,
            reason: None,
            now: 7,
        },
    )
    .unwrap();
    read(&vault, |tx| {
        let found = READER
            .states_query(tx, everything(QueryMode::Sometime))
            .unwrap();
        assert_eq!((found.hits.len(), found.unresolved.len()), (0, 0));
        assert_eq!(READER.fact_history(tx, history_of(HANH)).unwrap().len(), 1);
    });
}

// Nghiệm thu P-M59: tắt từng tính năng ở Truyện thì cả ba hàm trả contract.provider_off.
#[test]
fn turning_either_feature_off_turns_the_contract_off() {
    for key in ["wiki.time", "tl.lin"] {
        let (vault, _dir) = sample();
        feature(&vault, key, false);
        read(&vault, |tx| {
            let state = READER.state_at(
                tx,
                StateAtRequest {
                    context_id: CONTEXT,
                    profile_id: HANH,
                    attribute_code: "dang_o".into(),
                    chapter_id: Some(CHAPTER),
                    scene_id: None,
                    phase: Phase::During,
                },
            );
            for error in [
                state.err(),
                READER.fact_history(tx, history_of(HANH)).err(),
                READER
                    .states_query(tx, everything(QueryMode::Changed))
                    .err(),
            ] {
                assert_eq!(error.unwrap().code, "contract.provider_off", "{key}");
            }
        });
    }
}

// Nghiệm thu P-G14: 1, 4, 4c trên Wiki và Timeline thật; kết quả của trường nhiều điều đạt schema.
#[test]
fn several_things_match_the_published_schema() {
    let (vault, _dir) = sample();
    let definition = NewDefinition {
        code: "health",
        name: "Sức khỏe",
        kind: ValueKind::Text,
        unit: None,
        time_varying: false,
        sort: 9,
    };
    create_definition(&vault, STORY, &definition, &[], 5).unwrap();
    set_definition_many(&vault, STORY, "health", true).unwrap();
    read(&vault, |tx| {
        let facts = Facts {
            tx,
            timeline: &TimelineReadProvider,
            wiki: &WikiReadProvider,
            context_id: CONTEXT,
            profile_id: HANH,
            attribute_code: "health",
        };
        let chapter = facts::Bound::Chapter(CHAPTER);
        let arm = facts
            .record_from(OpId::new(), r#""gãy tay""#, chapter, 6)
            .unwrap();
        let fever = facts
            .record_here(OpId::new(), r#""sốt""#, CHAPTER, 6)
            .unwrap();
        let unsure = facts
            .record_span(
                OpId::new(),
                r#""mất ngủ""#,
                facts::Bound::Unknown,
                facts::Bound::Ongoing,
                6,
            )
            .unwrap();
        let request = json!({"context_id": CONTEXT, "profile_id": HANH, "attribute_code": "health",
            "chapter_id": CHAPTER, "scene_id": null, "phase": "during"});
        let actual = call(&request, |q| READER.state_at(tx, q));
        check_schema("state_at", &actual);
        let items = actual["items"].as_array().unwrap();
        let mut sure: Vec<_> = items[..2].iter().map(|i| i["value"].clone()).collect();
        sure.sort_by_key(Value::to_string);
        assert_eq!(sure, [json!("gãy tay"), json!("sốt")]);
        assert_eq!(items[2]["value"], "mất ngủ");
        assert_eq!(items[2]["reason"], "uncertain_boundary");
        assert_eq!(items[2]["fact_ids"], json!([unsure.fact_id]));
        assert_eq!(actual["status"], "value");
        assert_eq!(arm.rows.len() + fever.rows.len(), 2);
    });
}

// Nghiệm thu P-G71: 12, 15b. Hai dấu mới trên Wiki và Timeline thật đạt schema, và vắng khi không có gì.
#[test]
fn new_marks_match_the_published_schema() {
    let (vault, _dir) = sample();
    let request = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id: StoryId(STORY),
        context_id: Some(CONTEXT),
        volume_id: None,
    };
    let next = lib_chapter_create(&vault, request, 5).unwrap().chapter_id;
    let ask = |chapter: ChapterId| {
        let request = json!({"context_id": CONTEXT, "profile_id": HANH, "attribute_code": "health",
            "chapter_id": chapter, "scene_id": null, "phase": "during"});
        let actual = read(&vault, |tx| call(&request, |q| READER.state_at(tx, q)));
        check_schema("state_at", &actual);
        actual
    };
    let write = |run: &dyn Fn(&Facts)| {
        read(&vault, |tx| {
            run(&Facts {
                tx,
                timeline: &TimelineReadProvider,
                wiki: &WikiReadProvider,
                context_id: CONTEXT,
                profile_id: HANH,
                attribute_code: "health",
            });
        });
    };
    write(&|facts| {
        let from = |value, chapter| {
            facts
                .record_from(OpId::new(), value, facts::Bound::Chapter(chapter), 6)
                .unwrap()
                .fact_id
        };
        from(r#""gãy tay""#, CHAPTER);
        let healed = from(r#""lành""#, next);
        facts.remove_fact(healed, 7).unwrap();
    });
    assert_eq!(ask(next)["empty_after_remove"], json!(true));
    assert_eq!(ask(CHAPTER).as_object().unwrap().len(), 4);

    write(&|facts| {
        let chapter = facts::Bound::Chapter(CHAPTER);
        facts
            .update_fact(
                facts.state_at(chapter, Phase::During).unwrap().fact_ids[0],
                &facts::FactSnapshot {
                    value: r#""gãy tay""#.into(),
                    start: chapter,
                    end: facts::Bound::Chapter(next),
                },
                r#""gãy tay""#,
                chapter,
                facts::Bound::Ongoing,
                8,
            )
            .unwrap();
    });
    let archived = LifecycleReq {
        op_id: OpId::new(),
        story_id: StoryId(STORY),
        context_id: Some(CONTEXT),
        id: CHAPTER,
    };
    archive_chapter(&vault, archived, 9, &[]).unwrap();
    let actual = ask(next);
    assert_eq!(actual["value"], "gãy tay");
    assert_eq!(actual["uncertain_fact_ids"], actual["fact_ids"]);
}
