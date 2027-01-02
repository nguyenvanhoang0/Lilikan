//! P-M56 · Đọc cả dữ liệu mẫu và thay đổi chưa commit của bên gọi.
use super::{DbFile, Fixture, TestWorkspace, Transaction, Uuid, Wiki, params};
use crate::common::id::ContextId;
use crate::contracts::{fixture::FixtureProvider, rel::v1::*};
use crate::modules::m03_rel::RelationReader;
use serde_json::{Value, json};

const CTX: ContextId = ContextId(Uuid::from_u128(0x11));
const STORY: Uuid = Uuid::from_u128(0x10);
const EDGE: Uuid = Uuid::from_u128(0x25);
fn profile(n: u128) -> RelationsOfRequest {
    RelationsOfRequest {
        context_id: CTX,
        profile_id: Uuid::from_u128(n),
    }
}

fn batch(ids: Vec<Uuid>) -> RelationGetRequest {
    RelationGetRequest {
        context_id: CTX,
        ids,
    }
}

fn types() -> TypesListRequest {
    TypesListRequest { scope_id: STORY }
}

fn sample(check: impl FnOnce(&Transaction, RelationReader<'_, Wiki>)) {
    let dir = TestWorkspace::new();
    let vault = dir.open();
    let wiki = Wiki([0x21, 0x22, 0x23, 0x24, 0x25, 0x98].map(Uuid::from_u128));
    let mut conn = rusqlite::Connection::open(dir.database()).unwrap();
    conn.execute_batch(include_str!(
        "../../../../../../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
    ))
    .unwrap();
    let tx = conn.transaction().unwrap();
    for key in ["wiki.prof", "wiki.rel"] {
        tx.execute(
            "INSERT OR REPLACE INTO feature_overrides(target_id,target_kind,feature_key,enabled,updated_utc_ms)
             VALUES(?1,'story',?2,1,1)",
            params![STORY.as_bytes(),key]).unwrap();
    }
    check(&tx, RelationReader(&wiki));
    drop(tx);
    drop(vault);
}

fn checked(name: &str, value: impl serde::Serialize) -> Value {
    let data = json!(value);
    let schema: Value = serde_json::from_str(include_str!(
        "../../../../../../../docs/phat-trien/hop-dong/json/rel.v1.schema.json"
    ))
    .unwrap();
    let item = json!({"$ref":format!("#/$defs/{name}")});
    let mut root = if data.is_array() {
        json!({"type":"array","items":item})
    } else {
        item
    };
    root["$defs"] = schema["$defs"].clone();
    jsonschema::validator_for(&root)
        .unwrap()
        .validate(&data)
        .unwrap();
    data
}

#[test]
fn matches_published_cases() {
    // Nghiệm thu P-M56: cả hai bên cung cấp khớp từng ca và schema.
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../../docs/phat-trien/hop-dong/gia/rel.v1.json"
    ))
    .unwrap();
    sample(|tx, r| {
        let fake = FixtureProvider::new().unwrap();
        for case in fixture["ca"].as_array().unwrap() {
            for reader in [&r as &dyn RelationProvider<Transaction>, &fake] {
                let req = case["tham_so"].clone();
                let actual = match case["phuong_thuc"].as_str().unwrap() {
                    "relations_of" => checked(
                        "RelationItem",
                        reader
                            .relations_of(tx, serde_json::from_value(req).unwrap())
                            .unwrap(),
                    ),
                    "relation_get" => checked(
                        "RelationGetResult",
                        reader
                            .relation_get(tx, serde_json::from_value(req).unwrap())
                            .unwrap(),
                    ),
                    "types_list" => checked(
                        "RelationType",
                        reader
                            .types_list(tx, serde_json::from_value(req).unwrap())
                            .unwrap(),
                    ),
                    _ => unreachable!(),
                };
                assert_eq!(actual, case["ket_qua"]);
            }
        }
    });
}

#[test]
fn follows_redirect() {
    // Nghiệm thu P-M56: ID cũ trỏ tới đích có quan hệ thật.
    sample(|tx, r| {
        let incoming = r.relations_of(tx, profile(0x98)).unwrap();
        assert_eq!(incoming, r.relations_of(tx, profile(0x22)).unwrap());
        let data = checked("RelationItem", incoming);
        assert_eq!(data[0]["direction"], "in");
        assert_eq!(data[0]["other_id"], json!(Uuid::from_u128(0x21)));
    });
}

#[test]
fn preserves_order_and_validates_before_dedup() {
    // Nghiệm thu P-M56: lặp cả hai nhóm, kiểm cận trước khi gom.
    sample(|tx, r| {
        let a = Uuid::from_u128(0x99);
        let b = Uuid::nil();
        let second = Uuid::from_u128(0x90);
        super::create_object(tx, second, "rel_relation", Some(STORY), 2).unwrap();
        tx.execute(
            "INSERT INTO rel_relations(context_id,relation_id,type_id,source_id,source_kind,
                                       target_id,target_kind,created_utc_ms)
             SELECT context_id,?1,type_id,target_id,target_kind,source_id,source_kind,created_utc_ms
             FROM rel_relations WHERE relation_id=?2",
            params![second.as_bytes(), EDGE.as_bytes()],
        )
        .unwrap();
        let result = r
            .relation_get(tx, batch(vec![a, second, EDGE, b, EDGE, a, second, b]))
            .unwrap();
        assert_eq!(result.missing, [a, b]);
        assert_eq!(
            result
                .relations
                .iter()
                .map(|card| card.id)
                .collect::<Vec<_>>(),
            [second, EDGE]
        );
        assert!(result.relations[0].spans.is_empty());
        let items = r.relations_of(tx, profile(0x21)).unwrap();
        assert_eq!(
            items
                .iter()
                .map(|item| item.relation_id)
                .collect::<Vec<_>>(),
            [EDGE, second]
        );
        checked("RelationItem", items);
        checked("RelationGetResult", result);
        assert_eq!(
            r.relation_get(tx, batch(vec![EDGE; 500]))
                .unwrap()
                .relations
                .len(),
            1
        );
        for count in [0, 501] {
            for reader in [
                &r as &dyn RelationProvider<Transaction>,
                &FixtureProvider::new().unwrap(),
            ] {
                let e = reader
                    .relation_get(tx, batch(vec![EDGE; count]))
                    .unwrap_err();
                assert_eq!(e.code, "input.invalid");
                assert_eq!(e.fields.unwrap()[0].field, "ids");
            }
        }
    });
}

#[test]
fn inverse_and_symmetric() {
    // Nghiệm thu P-M56: đổi tên và hướng trong giao dịch chưa commit.
    sample(|tx, r| {
        tx.execute("UPDATE rel_types SET inverse_name='được kính trọng'", [])
            .unwrap();
        assert_eq!(
            r.relations_of(tx, profile(0x22)).unwrap()[0].label,
            "được kính trọng"
        );
        tx.execute(
            "UPDATE rel_types SET directed=0,half_edge=0,inverse_name=NULL",
            [],
        )
        .unwrap();
        for id in [0x21, 0x22] {
            assert_eq!(
                checked("RelationItem", r.relations_of(tx, profile(id)).unwrap())[0]["direction"],
                "both"
            );
        }
    });
}

fn archive_object(tx: &Transaction, id: Uuid) {
    tx.execute(
        "INSERT INTO archive_ops(op_id,op_kind,root_object_id,requested_utc_ms)
         VALUES(?1,'archive',?1,1)",
        [id.as_bytes()],
    )
    .unwrap();
    tx.execute(
        "UPDATE objects SET lifecycle='archived',archive_op_id=?1 WHERE object_id=?1",
        [id.as_bytes()],
    )
    .unwrap();
}

#[test]
fn archived_endpoint_and_edge() {
    // Nghiệm thu P-M56: hai cách đọc khác nhau khi lưu trữ.
    sample(|tx, r| {
        for (id, state) in [(0x22, "active"), (0x25, "archived")] {
            archive_object(tx, Uuid::from_u128(id));
            assert!(r.relations_of(tx, profile(0x21)).unwrap().is_empty());
            assert_eq!(
                checked(
                    "RelationGetResult",
                    r.relation_get(tx, batch(vec![EDGE])).unwrap()
                )["relations"][0]["lifecycle"],
                state
            );
        }
    });
}

// Nghiệm thu P-C33 dòng 14 (P-M56): ca trên lưu trữ cạnh khi một đầu đã ở Lưu trữ, nên không
// phân biệt được cạnh bị ẩn vì chính nó. Ở đây hai đầu còn dùng.
#[test]
fn hides_archived_edge_between_active_profiles() {
    sample(|tx, r| {
        archive_object(tx, EDGE);
        for id in [0x21, 0x22] {
            assert!(r.relations_of(tx, profile(id)).unwrap().is_empty());
        }
        let result = r.relation_get(tx, batch(vec![EDGE])).unwrap();
        assert_eq!(result.relations[0].lifecycle, Lifecycle::Archived);
    });
}

// Nghiệm thu P-C33 dòng 14 (P-M56): ID nhầm sang Truyện khác phải bị chặn trước khi đọc, kể cả
// khi bảng còn cạnh trỏ tới nó.
#[test]
fn profile_of_another_story_has_no_relations() {
    sample(|tx, r| {
        let story = Uuid::from_u128(0x9000);
        super::create_object(tx, story, "story", None, 1).unwrap();
        tx.execute(
            "INSERT INTO scopes(scope_id,scope_kind,created_utc_ms) VALUES(?1,'story',1)",
            [story.as_bytes()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO stories(story_id,title,created_utc_ms,updated_utc_ms)
             VALUES(?1,'Truyện khác',1,1)",
            [story.as_bytes()],
        )
        .unwrap();
        assert_eq!(r.relations_of(tx, profile(0x22)).unwrap().len(), 1);
        tx.execute(
            "UPDATE objects SET owner_scope_id=?1 WHERE object_id=?2",
            params![story.as_bytes(), Uuid::from_u128(0x22).as_bytes()],
        )
        .unwrap();
        assert!(r.relations_of(tx, profile(0x22)).unwrap().is_empty());
    });
}

#[test]
fn all_bounds() {
    // Nghiệm thu P-M56: thứ tự ghi khác thứ tự ID, phút có phần lẻ.
    sample(|tx, r| {
        tx.execute(
            "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,
                                    start_scene_id,end_mode,end_world_min)
             VALUES(?1,?2,?3,'scene',?4,'world',12.75)",
            params![
                Uuid::from_u128(2).as_bytes(),
                CTX.to_bytes(),
                EDGE.as_bytes(),
                Uuid::from_u128(0x26).as_bytes()
            ],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode)
             VALUES(?1,?2,?3,'unknown','ongoing')",
            params![
                Uuid::from_u128(1).as_bytes(),
                CTX.to_bytes(),
                EDGE.as_bytes()
            ],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode,before_story,
                                    end_reason)
             VALUES(?1,?2,?3,'unknown','unknown',1,'death')",
            params![
                Uuid::from_u128(3).as_bytes(),
                CTX.to_bytes(),
                EDGE.as_bytes()
            ],
        )
        .unwrap();
        let data = checked("RelationItem", r.relations_of(tx, profile(0x21)).unwrap());
        let spans = &data[0]["spans"];
        assert_eq!(spans[0]["start"]["mode"], "chapter");
        assert_eq!(spans[0]["end"]["mode"], "ongoing");
        assert_eq!(spans[1]["start"]["scene_id"], json!(Uuid::from_u128(0x26)));
        assert_eq!(spans[1]["start"]["mode"], "scene");
        assert_eq!(spans[1]["end"]["mode"], "world");
        assert_eq!(spans[1]["end"]["world_min"], 12.75);
        assert_eq!(spans[2]["start"]["mode"], "unknown");
        // Nghiệm thu P-G06: 5, vế hợp đồng: cờ tách khoảng chưa rõ khỏi «Trước truyện».
        assert_eq!(spans[2]["before_story"], false);
        assert_eq!(spans[3]["before_story"], true);
        assert_eq!(spans[3]["end"]["mode"], "unknown");
        // Nghiệm thu P-G83: 9, vế hợp đồng: lý do có khi được ghi, vắng khi trống.
        assert_eq!(spans[3]["end_reason"], "death");
        assert!(spans[2].get("end_reason").is_none());
        assert_eq!(
            spans,
            &checked(
                "RelationGetResult",
                r.relation_get(tx, batch(vec![EDGE])).unwrap()
            )["relations"][0]["spans"]
        );
    });
}

#[test]
fn inherits_unless_explicit() {
    // Nghiệm thu P-M56: 0 tường minh thắng giá trị mặc định.
    sample(|tx, r| {
        tx.execute("UPDATE rel_types SET important=1", []).unwrap();
        assert!(r.relations_of(tx, profile(0x21)).unwrap()[0].important);
        tx.execute("UPDATE rel_relations SET important=0", [])
            .unwrap();
        assert!(!r.relations_of(tx, profile(0x21)).unwrap()[0].important);
    });
}

#[test]
fn disabled_features() {
    // Nghiệm thu P-M56: tắt riêng từng công tắc.
    sample(|tx, r| {
        for key in ["wiki.rel", "wiki.prof"] {
            tx.execute(
                "UPDATE feature_overrides SET enabled=(feature_key<>?1)
             WHERE target_id=?2 AND feature_key IN ('wiki.prof','wiki.rel')",
                params![key, STORY.as_bytes()],
            )
            .unwrap();
            for error in [
                r.relations_of(tx, profile(0x21)).unwrap_err(),
                r.relation_get(tx, batch(vec![EDGE])).unwrap_err(),
                r.types_list(tx, types()).unwrap_err(),
            ] {
                assert_eq!(error.code, "contract.provider_off");
            }
        }
    });
}

#[test]
fn empty_story_and_unknown_context() {
    // Nghiệm thu P-M56: không gieo loại, phân biệt thiếu nhánh với thiếu hồ sơ.
    let f = Fixture::new();
    f.vault
        .write(DbFile::Workspace, |tx| {
            let r = RelationReader(&f.wiki);
            let before = tx.total_changes();
            assert!(
                r.types_list(tx, TypesListRequest { scope_id: f.scope })?
                    .is_empty()
            );
            assert_eq!(tx.total_changes(), before);
            assert_eq!(
                r.relations_of(tx, profile(0x21)).unwrap_err().code,
                "notfound.object"
            );
            assert_eq!(
                r.relation_get(tx, batch(vec![EDGE])).unwrap_err().code,
                "notfound.object"
            );
            assert!(
                r.relations_of(
                    tx,
                    RelationsOfRequest {
                        context_id: ContextId(f.context),
                        profile_id: Uuid::nil()
                    }
                )?
                .is_empty()
            );
            Ok(())
        })
        .unwrap();
}
