//! Nghiệm thu P-B44 qua bộ gọi IPC và kho thật.
use super::{Harness, journal::start, op};
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::OpId,
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};
use serde_json::json;

// Nghiệm thu P-B44: mọi lệnh đi qua cổng phiên kho, giữ nguyên lỗi khi chưa mở.
#[test]
fn journey_ipc_closed() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(root.path(), None);
    let id = op();
    let mut failures = Vec::new();
    for (cmd, req) in [
        (
            "jour_session_list",
            json!({"from_day":"2026-12-16","through_day":"2026-12-17","filter":"all"}),
        ),
        ("jour_note_list", json!({"session_id":id})),
        (
            "jour_note_add",
            json!({"op_id":op(),"session_id":id,"body":"coffee"}),
        ),
        (
            "jour_note_edit",
            json!({"op_id":op(),"session_id":id,"note_no":1,"body":"tea"}),
        ),
        (
            "jour_note_delete",
            json!({"op_id":op(),"session_id":id,"note_no":1}),
        ),
        ("jour_milestone_list", json!({"filter":"all"})),
        (
            "jour_milestone_create",
            json!({"op_id":op(),"scope":"personal","name":"book"}),
        ),
        (
            "jour_milestone_rename",
            json!({"op_id":op(),"milestone_id":id,"name":"book"}),
        ),
        (
            "jour_milestone_reached_set",
            json!({"op_id":op(),"milestone_id":id,"reached_day":null}),
        ),
        (
            "jour_milestone_hidden_set",
            json!({"op_id":op(),"milestone_id":id,"hidden":true}),
        ),
        ("jour_pin_list", json!({})),
        ("jour_pin_add", json!({"op_id":op(),"milestone_id":id})),
        ("jour_pin_remove", json!({"op_id":op(),"milestone_id":id})),
        ("jour_pin_sort", json!({"op_id":op(),"milestone_ids":[id]})),
    ] {
        let error = app.invoke(cmd, req).unwrap_err();
        if error["code"] != "conflict.state" {
            failures.push((cmd, error));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

// Nghiệm thu P-B44: phiên N6 thật qua IPC, kể cả lúc tắt Hành trình.
#[test]
fn journey_ipc_flow() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let session = app.state().session().unwrap();
    let configure = |change| {
        cfg_module_set(
            &session.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Library(session.library_id().unwrap()),
                change,
            },
            utc_now_ms().unwrap(),
        )
        .unwrap()
    };
    configure(ModuleChange::Module {
        module_code: "m08_journey".into(),
        level: ModuleLevel::Basic.into(),
    });
    let toggle = |enabled: bool| {
        configure(ModuleChange::Feature {
            feature_key: "jour.goal".into(),
            enabled: enabled.into(),
        })
    };
    toggle(true);
    let story = app.create_story(1);
    app.type_twice_in_one_save(&story.docs[0]);
    session.journal.as_ref().unwrap().close();
    let list =
        json!({"from_day":"1970-01-01","through_day":"9999-12-31","filter":{"story":story.id}});
    let sessions = app.call("jour_session_list", list.clone());
    let sid = &sessions["sessions"][0]["session_id"];
    assert!(sid.is_string(), "{sessions}");
    let notes = json!({"session_id":sid});
    let add = json!({"op_id":op(),"session_id":sid,"body":"coffee"});
    let number = app.call("jour_note_add", add.clone());
    assert_eq!(number, app.call("jour_note_add", add.clone()));
    assert_eq!(number["note_no"], 1);
    let edit = json!({"op_id":op(),"session_id":sid,"note_no":1,"body":"tea"});
    let delete = json!({"op_id":op(),"session_id":sid,"note_no":1});
    app.call("jour_note_edit", edit.clone());
    assert_eq!(
        app.call("jour_note_list", notes.clone())["notes"][0]["body"],
        "tea"
    );
    app.call("jour_note_delete", delete.clone());
    assert_eq!(
        app.call("jour_note_list", notes.clone())["notes"],
        json!([])
    );
    assert_eq!(
        app.invoke("jour_note_edit", edit.clone()).unwrap_err()["code"],
        "notfound.object"
    );
    let a = op();
    let b = op();
    let create = json!({"op_id":a,"scope":{"story":story.id},"name":"book"});
    for _ in 0..2 {
        assert_eq!(
            app.call("jour_milestone_create", create.clone())["milestone_id"],
            a
        );
    }
    app.call(
        "jour_milestone_create",
        json!({"op_id":b,"scope":"personal","name":"other"}),
    );
    let rename = json!({"op_id":op(),"milestone_id":a,"name":"first"});
    let reached = json!({"op_id":op(),"milestone_id":a,"reached_day":"2026-12-16"});
    let hide = json!({"op_id":op(),"milestone_id":a,"hidden":true});
    app.call("jour_milestone_rename", rename.clone());
    app.call("jour_milestone_reached_set", reached.clone());
    let mut invalid = reached.clone();
    invalid["reached_day"] = json!("2026-02-30");
    assert_eq!(
        app.invoke("jour_milestone_reached_set", invalid)
            .unwrap_err()["code"],
        "input.invalid"
    );
    let pin = json!({"op_id":op(),"milestone_id":a});
    app.call("jour_pin_add", pin.clone());
    app.call("jour_pin_add", json!({"op_id":op(),"milestone_id":b}));
    let sort = json!({"op_id":op(),"milestone_ids":[b,a]});
    app.call("jour_pin_sort", sort.clone());
    let pins = || app.call("jour_pin_list", json!({}))["pins"].clone();
    let sorted = pins();
    assert_eq!(sorted[0]["milestone"]["milestone_id"], b);
    assert_eq!(sorted[1]["sort"], 1);
    for ids in [
        json!([a]),
        json!([a, a]),
        json!([a, b, op()]),
        json!([a, op()]),
    ] {
        assert_eq!(
            app.invoke("jour_pin_sort", json!({"op_id":op(),"milestone_ids":ids}))
                .unwrap_err()["code"],
            "conflict.state"
        );
        assert_eq!(pins(), sorted);
    }
    app.call("jour_milestone_hidden_set", hide.clone());
    let filter = json!({"filter":{"story":story.id}});
    let milestones = app.call("jour_milestone_list", filter.clone());
    let items = milestones["milestones"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["hidden"], true);
    assert_eq!(items[0]["name"], "first");
    assert_eq!(items[0]["reached_day"], "2026-12-16");
    assert_eq!(
        app.call("jour_milestone_list", json!({"filter":"personal"}))["milestones"][0]["milestone_id"],
        b
    );
    assert_eq!(pins().as_array().unwrap().len(), 1);
    let remove = json!({"op_id":op(),"milestone_id":b});
    app.call("jour_pin_remove", remove.clone());
    toggle(false);
    for (cmd, req) in [
        ("jour_note_add", add),
        ("jour_note_edit", edit),
        ("jour_note_delete", delete),
        ("jour_milestone_create", create),
        ("jour_milestone_rename", rename),
        ("jour_milestone_reached_set", reached),
        ("jour_milestone_hidden_set", hide),
        ("jour_pin_add", pin),
        ("jour_pin_remove", remove),
        ("jour_pin_sort", sort),
    ] {
        let e = app.invoke(cmd, req).unwrap_err();
        assert_eq!(e["code"], "conflict.state", "{cmd}");
        assert_eq!(e["detail"], "jour.goal", "{cmd}");
    }
    assert_eq!(app.call("jour_session_list", list), sessions);
    assert_eq!(app.call("jour_note_list", notes)["notes"], json!([]));
    assert_eq!(app.call("jour_milestone_list", filter), milestones);
    assert_eq!(pins(), json!([]));
}
