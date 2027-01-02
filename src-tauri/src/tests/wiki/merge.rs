//! Nghiệm thu P-G32 qua IPC: đủ ba điểm nối, đóng app mở lại rồi hoàn tác.
use super::*;
use lilikan_core::{
    common::id::ContextId,
    foundation::n1_vault::storage::{DbFile, Vault},
    modules::{
        m02_wiki::WikiReadProvider,
        m03_rel::{Relation, create_relation, seed_types},
        m04_tl::TimelineReadProvider,
        m06_prop::{CreateProposition, NarrativePlace, create_proposition},
        m07_facts::{Bound, Facts},
    },
};

fn count(vault: &Vault, sql: &str, id: &str) -> u32 {
    let id = Uuid::parse_str(id).unwrap();
    vault
        .read(DbFile::Workspace, |c| {
            Ok(c.query_row(sql, [id.as_bytes()], |r| r.get(0))?)
        })
        .unwrap()
}

pub(super) fn enable(a: &Harness, story: Uuid, features: &[&str]) {
    let vault = &a.state().session().unwrap().vault;
    for &feature in features {
        cfg_module_set(
            vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(StoryId(story)),
                change: ModuleChange::Feature {
                    feature_key: feature.into(),
                    enabled: true.into(),
                },
            },
            2,
        )
        .unwrap();
    }
}

/// Một quan hệ, một mệnh đề và một dữ kiện của `source`, ghi bằng ca dùng của từng mô-đun.
pub(super) fn uses(a: &Harness, story: Uuid, source: &str, other: &str) {
    let [source, other] = [source, other].map(|id| Uuid::parse_str(id).unwrap());
    let vault = &a.state().session().unwrap().vault;
    enable(a, story, &["wiki.rel", "wiki.prop", "wiki.time", "tl.lin"]);
    seed_types(vault, story, 2).unwrap();
    let detail = a.call("lib_story_get", json!({"story_id":story}));
    let context: Uuid = serde_json::from_value(detail["context_id"].clone()).unwrap();
    let chapter = a.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":story,"context_id":context,"volume_id":null}),
    );
    let chapter = serde_json::from_value(chapter["chapter_id"].clone()).unwrap();
    let type_id = vault
        .read(DbFile::Workspace, |c| {
            Ok(Uuid::from_bytes(c.query_row(
                "SELECT type_id FROM rel_types WHERE name='kính trọng'",
                [],
                |r| r.get(0),
            )?))
        })
        .unwrap();
    let relation = Relation {
        id: Uuid::new_v4(),
        context,
        type_id,
        source,
        target: other,
        note: None,
        variant: None,
        important: None,
        spans: vec![],
    };
    create_relation(vault, &WikiReadProvider, &relation, 3).unwrap();
    let context_id = ContextId(context);
    create_proposition(
        vault,
        &WikiReadProvider,
        &TimelineReadProvider,
        &CreateProposition {
            op_id: OpId::new(),
            context_id,
            question: "Ai lấy ấn?".into(),
            note: String::new(),
            answers: vec!["Không ai cả".into()],
            participants: vec![(source, "asker".into())],
            start: NarrativePlace::Chapter(chapter),
        },
        3,
    )
    .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            Facts {
                tx,
                timeline: &TimelineReadProvider,
                wiki: &WikiReadProvider,
                context_id,
                profile_id: source,
                attribute_code: "job",
            }
            .record_from(OpId::new(), r#""lái đò""#, Bound::Chapter(chapter), 4)
        })
        .unwrap();
}

#[test]
fn preview_merge_and_undo_across_reopening() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let [source, kept, other] = ["Sáu lái đò", "Ông Sáu", "Hạnh"].map(|t| create(&a, s, t));
    for id in [&source, &kept, &other] {
        a.call(
            "wiki_profile_types_set",
            json!({"op_id":op(),"profile_id":id,"type_codes":["character"]}),
        );
    }
    uses(&a, s, &source, &other);
    let pair = json!({"source_id":source,"destination_id":kept});
    let preview = || a.call("wiki_merge_preview", pair.clone());
    let merge = |id: &str, stamp: &Value| {
        let mut req = pair.clone();
        req["op_id"] = json!(id);
        req["stamp"] = stamp.clone();
        a.invoke("wiki_profile_merge", req)
    };
    let list = || a.call("wiki_merge_list", json!({"profile_id":kept}))["items"].clone();

    let old = preview();
    a.call(
        "wiki_alias_add",
        json!({"op_id":op(),"profile_id":kept,"text":"Ông lái"}),
    );
    let id = op();
    assert_eq!(
        merge(&id, &old["stamp"]).unwrap_err()["code"],
        "conflict.stale"
    );
    assert_eq!(list(), json!([]));

    // Nghiệm thu P-F77 ca 12: quan hệ ở Lưu trữ được đếm riêng.
    assert_eq!(preview()["counts"]["archived_relations"], 0);
    let context = a.call("lib_story_get", json!({"story_id":s}))["context_id"].clone();
    let archive = |command: &str| {
        let sql = "SELECT lower(hex(relation_id)) FROM rel_relations WHERE source_id=?1";
        let id: String = (a.state().session().unwrap().vault)
            .read(DbFile::Workspace, |c| {
                let source = Uuid::parse_str(&source).unwrap();
                Ok(c.query_row(sql, [source.as_bytes()], |r| r.get(0))?)
            })
            .unwrap();
        let mut req =
            json!({"op_id":op(),"context_id":context,"relation_id":Uuid::parse_str(&id).unwrap()});
        if command == "rel_remove" {
            req["attitude_ids"] = json!([]);
        }
        a.call(command, req);
        let counts = preview()["counts"].clone();
        (
            counts["active_relations"].clone(),
            counts["archived_relations"].clone(),
        )
    };
    assert_eq!(archive("rel_remove"), (json!(0), json!(1)));
    assert_eq!(archive("rel_restore"), (json!(1), json!(0)));

    let seen = preview();
    let counts = &seen["counts"];
    for key in ["active_relations", "propositions", "facts"] {
        assert_eq!(counts[key], 1, "{key}");
    }
    assert_eq!(seen["block_reason"], Value::Null);
    assert_eq!(
        (&seen["unrelated"], &seen["no_shared_word"]),
        (&json!(true), &json!(false))
    );
    let done = merge(&id, &seen["stamp"]).unwrap();
    assert_eq!(done["merge_id"], json!(id));
    assert_eq!(&done["counts"], counts);
    assert_eq!(merge(&id, &seen["stamp"]).unwrap(), done);

    a.state().close_vault();
    a.open_vault();
    let left = "SELECT (SELECT count(*) FROM rel_relations WHERE source_id=?1)
        + (SELECT count(*) FROM prop_participants WHERE subject_id=?1)
        + (SELECT count(*) FROM moc_fact_states WHERE profile_id=?1)";
    let rows = |id: &str| count(&a.state().session().unwrap().vault, left, id);
    assert_eq!((rows(&source), rows(&kept)), (0, 3));
    let items = list();
    assert_eq!(items.as_array().unwrap().len(), 1);
    assert_eq!(items[0]["source_id"], json!(source));
    assert_eq!(items[0]["source_title"], "Sáu lái đò");
    assert_eq!(items[0]["can_undo"], true);
    let undo = json!({"op_id":op(),"merge_id":id});
    for _ in 0..2 {
        assert_eq!(a.call("wiki_merge_undo", undo.clone()), json!({}));
    }
    assert_eq!((rows(&source), rows(&kept)), (3, 0));
    assert_eq!(list(), json!([]));
    assert_eq!(preview()["stamp"], seen["stamp"]);
}
