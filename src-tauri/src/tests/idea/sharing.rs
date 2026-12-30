//! Nghiệm thu P-F12 qua IPC trên kho thật: dùng chung, sao chép và gắn nháp rời cho ý Thư viện.
use super::{uses::Uses, *};
use lilikan_core::common::id::LibraryId;

fn listed(f: &Uses, scope: Uuid) -> Vec<Value> {
    f.app.call(
        "idea_list",
        json!({"scope_id":scope,"archived":false,"limit":24}),
    )["items"]
        .as_array()
        .unwrap()
        .clone()
}

// Ca 1, 2, 7: Truyện chưa có Chương; gửi lại cùng `op_id`; thôi dùng giữ ý.
#[test]
fn a_story_without_chapters_uses_the_same_idea() {
    let f = Uses::new();
    let idea = create(&f.app, f.library, "Chìa khóa");
    assert_eq!(get(&f.app, &idea)["copied_from"], Value::Null);
    let share = json!({"op_id":op(),"idea_id":idea,"story_id":f.story});
    for _ in 0..2 {
        assert_eq!(f.app.call("idea_share", share.clone()), json!({}));
    }
    let rows = listed(&f, f.story);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (&rows[0]["id"], &rows[0]["source"]),
        (&idea, &json!("shared"))
    );
    let used_in = get(&f.app, &idea)["used_in"].clone();
    assert_eq!(used_in.as_array().unwrap().len(), 1);
    assert_eq!(used_in[0]["id"], json!(f.story));

    let f = f.reopen();
    assert_eq!(listed(&f, f.story).len(), 1);
    let unshare = json!({"op_id":op(),"idea_id":idea,"story_id":f.story});
    for _ in 0..2 {
        assert_eq!(f.app.call("idea_unshare", unshare.clone()), json!({}));
    }
    assert!(listed(&f, f.story).is_empty());
    assert_eq!(listed(&f, f.library).len(), 1);
}

// Ca 3, 7: bản mới có thẻ và nguồn; sửa bản sao không đổi bản gốc.
#[test]
fn a_copy_keeps_tags_and_source_and_changes_alone() {
    let f = Uses::new();
    let idea = create(&f.app, f.library, "Chìa khóa");
    let tag = f.app.call(
        "idea_tag_create",
        json!({"op_id":op(),"scope_id":f.library,"name":"Manh mối"}),
    );
    f.app.call(
        "idea_tag_link",
        json!({"op_id":op(),"idea_id":idea,"tag_id":tag["tag"]["id"],"linked":true}),
    );
    let req = json!({"op_id":op(),"idea_id":idea,"scope_id":f.story});
    let copy = f.app.call("idea_copy", req.clone());
    assert_eq!(copy["idea_id"], req["op_id"]);
    assert_eq!(f.app.call("idea_copy", req), copy);
    assert_eq!(listed(&f, f.story).len(), 1);

    let saved = get(&f.app, &copy["idea_id"]);
    assert_eq!(saved["tags"][0]["name"], "Manh mối");
    assert_eq!(saved["copied_from"], json!({"id":idea,"title":"Chìa khóa"}));
    f.app.call(
        "idea_update",
        json!({"op_id":op(),"idea_id":copy["idea_id"],"title":"Bản riêng","body":"Nắng",
            "expected_rev":saved["idea"]["revision_id"],"expected_title":"Chìa khóa"}),
    );
    let source = get(&f.app, &idea)["idea"].clone();
    assert_eq!(
        (&source["title"], &source["body"]),
        (&json!("Chìa khóa"), &json!("Mưa"))
    );
}

// Ca 5, 6: hai nháp rời là hai nơi dùng, không thuộc Truyện nào.
#[test]
fn two_loose_drafts_are_two_uses() {
    let f = Uses::new();
    let idea = create(&f.app, f.library, "Chìa khóa");
    let context = f.app.call(
        "lib_shelf_list",
        json!({"offset":0,"limit":null,"sort":"title_asc","title_filter":null}),
    )["library_context_id"]
        .clone();
    for code in ["used", "planned"] {
        let doc = f.app.call(
            "ed_doc_create",
            json!({"op_id":op(),"context_id":context,"volume_id":null,"title":code,
                "doc_kind":"prose","language_tag":"vi"}),
        );
        let made = f.attach(&idea, &doc["doc_id"]);
        f.app.call(
            "idea_use_set",
            json!({"op_id":op(),"use_id":made["use_id"],"use_code":code}),
        );
    }
    let mut uses: Vec<_> = f
        .uses(&idea)
        .iter()
        .map(|item| (item["use_code"].clone(), item["target_title"].clone()))
        .collect();
    uses.sort_by_key(|(code, _)| code.to_string());
    assert_eq!(
        uses,
        [
            (json!("planned"), json!("planned")),
            (json!("used"), json!("used"))
        ]
    );
    assert_eq!(get(&f.app, &idea)["used_in"], json!([]));
}

// Ca 4, 8: Ý tưởng tắt ở Truyện đích; ý ở Lưu trữ.
#[test]
fn refuses_when_the_tool_is_off_or_the_idea_is_archived() {
    let f = Uses::new();
    let idea = create(&f.app, f.library, "Chìa khóa");
    let share = json!({"idea_id":idea,"story_id":f.story});
    f.story_module("m01_idea", ModuleLevel::Off);
    assert_eq!(f.fail("idea_share", share.clone()), "module.off");
    assert_eq!(
        f.fail("idea_copy", json!({"idea_id":idea,"scope_id":f.story})),
        "module.off"
    );
    f.story_module("m01_idea", ModuleLevel::Adv);
    f.app
        .call("idea_archive", json!({"op_id":op(),"idea_id":idea}));
    assert_eq!(f.fail("idea_share", share), "conflict.state");
    f.module(
        ScopeTarget::Library(LibraryId(f.library)),
        "m01_idea",
        ModuleLevel::Off,
    );
    assert_eq!(get(&f.app, &idea)["used_in"], json!([]));
}
