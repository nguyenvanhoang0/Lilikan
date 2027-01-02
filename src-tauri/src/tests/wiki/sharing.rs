//! Nghiệm thu P-F16 qua IPC trên kho thật: dùng chung, thôi dùng và sao chép hồ sơ.
use super::*;

/// Kho có Wiki bật ở Thư viện và ở một Truyện chưa có Chương.
fn shared() -> (tempfile::TempDir, Harness, Uuid, Uuid) {
    let (root, a, story) = setup(ModuleLevel::Basic);
    let library = a.state().session().unwrap().library_id().unwrap();
    level(&a, ScopeTarget::Library(library), ModuleLevel::Basic);
    (root, a, library.0, story)
}

fn level(a: &Harness, target: ScopeTarget, level: ModuleLevel) {
    cfg_module_set(
        &a.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Module {
                module_code: "m02_wiki".into(),
                level: level.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
}

fn story(a: &Harness) -> Uuid {
    let made = a.call("lib_story_create", json!({"op_id":op()}));
    let id = serde_json::from_value(made["story_id"].clone()).unwrap();
    level(a, ScopeTarget::Story(StoryId(id)), ModuleLevel::Basic);
    id
}

fn request(id: &str, story: Uuid) -> Value {
    json!({"op_id":op(),"profile_id":id,"story_id":story})
}

fn listed(a: &Harness, scope: Uuid) -> Vec<Value> {
    a.call("wiki_profile_list", json!({"scope_id":scope}))["items"]
        .as_array()
        .unwrap()
        .clone()
}

fn found(a: &Harness, scope: Uuid, text: &str) -> usize {
    a.call("wiki_profile_find", json!({"scope_id":scope,"text":text}))["matches"]
        .as_array()
        .unwrap()
        .len()
}

fn refused(a: &Harness, command: &str, req: Value) -> Value {
    a.invoke(command, req).unwrap_err()
}

/// Đặt trường tham chiếu tự tạo `code` của hồ sơ trỏ tới `target`.
fn point(a: &Harness, scope: Uuid, id: &str, name: &str, target: &str) {
    let made = a.call(
        "wiki_definition_create",
        json!({"op_id":op(),"scope_id":scope,"name":name,"kind":"ref"}),
    );
    a.call(
        "wiki_section_add",
        json!({"op_id":op(),"profile_id":id,"section_code":"overview"}),
    );
    a.call(
        "wiki_attribute_set",
        json!({"op_id":op(),"profile_id":id,"section_code":"overview",
            "attribute_id":op(),"attribute_code":made["attribute_code"],"value":{"kind":"ref","targets":[target]}}),
    );
}

// Ca 1, 4, 6: Truyện chưa có Chương thấy và tìm được hồ sơ; gửi lại chỉ một quan hệ.
#[test]
fn a_story_without_chapters_lists_and_finds_the_shared_profile() {
    let (_root, a, library, s) = shared();
    let id = create(&a, library, "Ông Sáu");
    assert!(listed(&a, s).is_empty());
    assert_eq!(get(&a, &id)["used_in"], json!([]));
    let share = request(&id, s);
    for _ in 0..2 {
        assert_eq!(a.call("wiki_profile_share", share.clone()), json!({}));
    }
    let rows = listed(&a, s);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (&rows[0]["id"], &rows[0]["shared"]),
        (&json!(id), &json!(true))
    );
    assert_eq!(found(&a, s, "ong sau"), 1);
    let used_in = get(&a, &id)["used_in"].clone();
    assert_eq!(used_in.as_array().unwrap().len(), 1);
    assert_eq!(used_in[0]["id"], json!(s));
    assert_eq!(used_in[0]["use_count"], 0);

    let unshare = request(&id, s);
    for _ in 0..2 {
        assert_eq!(a.call("wiki_profile_unshare", unshare.clone()), json!({}));
    }
    assert!(listed(&a, s).is_empty());
    assert_eq!(found(&a, s, "ong sau"), 0);
    assert_eq!(listed(&a, library).len(), 1);
}

// Ca 2: số chỗ còn trỏ tới đọc được trước khi bấm; lõi từ chối thì quan hệ còn nguyên.
#[test]
fn refuses_to_stop_sharing_while_the_story_points_at_it() {
    let (_root, a, library, s) = shared();
    let id = create(&a, library, "Ông Sáu");
    a.call("wiki_profile_share", request(&id, s));
    let own = create(&a, s, "Hạnh");
    point(&a, s, &own, "Người quen", &id);
    assert_eq!(get(&a, &id)["used_in"][0]["use_count"], 1);
    let error = refused(&a, "wiki_profile_unshare", request(&id, s));
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(listed(&a, s).len(), 2);
}

// Ca 3, 6: bản mới có tên khác, nhãn, nguồn; phần bị bỏ có tên; gửi lại không tạo bản thứ hai.
#[test]
fn copies_to_another_story_and_names_what_was_left_out() {
    let (_root, a, _library, s) = shared();
    let other = story(&a);
    let friend = create(&a, s, "Bà Tư");
    let id = create(&a, s, "Ông Sáu");
    a.call(
        "wiki_alias_add",
        json!({"op_id":op(),"profile_id":id,"text":"Sáu Lé"}),
    );
    a.call(
        "wiki_profile_types_set",
        json!({"op_id":op(),"profile_id":id,"type_codes":["character"]}),
    );
    point(&a, s, &id, "Người quen", &friend);

    let req = request(&id, other);
    let copy = a.call("wiki_profile_copy", req.clone());
    assert_eq!(copy["profile_id"], req["op_id"]);
    assert_eq!(copy["replayed"], false);
    assert_eq!(copy["omitted_refs"], json!([{"id":friend,"title":"Bà Tư"}]));
    assert_eq!(copy["omitted_fields"], json!([]));
    let again = a.call("wiki_profile_copy", req);
    assert_eq!(
        (
            &again["profile_id"],
            &again["replayed"],
            &again["omitted_refs"]
        ),
        (&copy["profile_id"], &json!(true), &json!([]))
    );
    assert_eq!(listed(&a, other).len(), 1);

    let made = get(&a, copy["profile_id"].as_str().unwrap());
    assert_eq!(made["title"], "Ông Sáu");
    assert_eq!(made["aliases"][0]["text"], "Sáu Lé");
    assert_eq!(made["type_codes"], json!(["character"]));
    assert_eq!(made["copied_from"], json!({"id":id,"title":"Ông Sáu"}));
    assert_eq!(get(&a, &id)["copied_from"], Value::Null);
}

// Ca 5, 7: Wiki tắt ở Truyện đích, hồ sơ ở Lưu trữ, kho chỉ đọc.
#[test]
fn refuses_when_the_target_or_the_profile_is_unavailable() {
    let (_root, a, library, s) = shared();
    let id = create(&a, library, "Ông Sáu");
    let commands = ["wiki_profile_share", "wiki_profile_copy"];
    let all = |code: &str| {
        for command in commands {
            assert_eq!(refused(&a, command, request(&id, s))["code"], code);
        }
    };
    level(&a, ScopeTarget::Story(StoryId(s)), ModuleLevel::Off);
    all("module.off");
    level(&a, ScopeTarget::Story(StoryId(s)), ModuleLevel::Basic);
    a.call(
        "wiki_profile_archive",
        json!({"op_id":op(),"profile_id":id}),
    );
    all("conflict.state");
    a.call(
        "wiki_profile_restore",
        json!({"op_id":op(),"profile_id":id}),
    );
    reopen_read_only(&a);
    for command in commands {
        assert!(a.invoke(command, request(&id, s)).is_err());
    }
    assert!(listed(&a, s).is_empty());
}

// P-G82 ca 1, 2, 5, 9, 10: qua lệnh thật, bản riêng nhận chỗ nối rồi trả lại; gửi lại không đổi gì.
#[test]
fn a_story_takes_over_a_shared_profile_and_gives_it_back() {
    let (_root, a, library, s) = shared();
    let id = create(&a, library, "Ông Sáu");
    a.call("wiki_profile_share", request(&id, s));
    let own = create(&a, s, "Hạnh");
    point(&a, s, &own, "Cha", &id);
    let ask = json!({"profile_id":id,"story_id":s});
    let uses = json!({"text_links":0,"attribute_refs":1,"skill_nodes":0});
    assert_eq!(a.call("wiki_profile_take_over_preview", ask), uses);
    let refused_source = json!({"profile_id":own,"story_id":story(&a)});
    let error = refused(&a, "wiki_profile_take_over_preview", refused_source);
    assert_eq!(error["code"], "input.invalid");

    // Vắng `take_over` thì như trước phiếu này.
    let plain = a.call("wiki_profile_copy", request(&id, s));
    assert_eq!(plain["moved"], Value::Null);
    let undo = |copy: &Value| json!({"op_id":op(),"copy_op_id":copy});
    let error = refused(
        &a,
        "wiki_profile_take_over_undo",
        undo(&plain["profile_id"]),
    );
    assert_eq!(error["code"], "conflict.state");
    a.call(
        "wiki_profile_archive",
        json!({"op_id":op(),"profile_id":plain["profile_id"]}),
    );

    let mut req = request(&id, s);
    req["take_over"] = json!(true);
    let copy = a.call("wiki_profile_copy", req.clone());
    assert_eq!(copy["moved"], uses);
    let again = a.call("wiki_profile_copy", req);
    assert_eq!(
        (&again["profile_id"], &again["replayed"], &again["moved"]),
        (&copy["profile_id"], &json!(true), &Value::Null)
    );
    let shown = |expected: [&Value; 2]| {
        let rows = listed(&a, s);
        assert_eq!(rows.len(), 2);
        assert!(
            expected
                .iter()
                .all(|id| rows.iter().any(|row| &&row["id"] == id))
        );
    };
    shown([&json!(own), &copy["profile_id"]]);
    assert_eq!(get(&a, &id)["used_in"], json!([]));

    let back = undo(&copy["profile_id"]);
    for _ in 0..2 {
        assert_eq!(
            a.call("wiki_profile_take_over_undo", back.clone()),
            json!({})
        );
    }
    shown([&json!(own), &json!(id)]);
    assert_eq!(get(&a, &id)["used_in"][0]["use_count"], 1);
}

// P-G82 ca 9b qua lệnh thật: lắp đủ ba điểm nối, lỗi nêu đúng loại đang giữ.
#[test]
fn a_copy_holding_a_proposition_is_not_given_back() {
    let (_root, a, library, s) = shared();
    let [id, other] = [(library, "Ông Sáu"), (s, "Hạnh")].map(|(scope, title)| {
        let id = create(&a, scope, title);
        a.call(
            "wiki_profile_types_set",
            json!({"op_id":op(),"profile_id":id,"type_codes":["character"]}),
        );
        id
    });
    let mut req = request(&id, s);
    req["take_over"] = json!(true);
    let copy = a.call("wiki_profile_copy", req)["profile_id"].clone();
    merge::uses(&a, s, copy.as_str().unwrap(), &other);
    let error = refused(
        &a,
        "wiki_profile_take_over_undo",
        json!({"op_id":op(),"copy_op_id":copy}),
    );
    assert_eq!(error["code"], "conflict.state");
    let kinds: Vec<_> = error["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| field["field"].clone())
        .collect();
    assert_eq!(kinds, ["relations", "propositions", "facts"]);
}

fn feature(a: &Harness, story: Uuid, key: &str) {
    cfg_module_set(
        &a.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(story)),
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: true.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
}

fn tree(a: &Harness, story: Uuid) -> Value {
    feature(a, story, "wiki.stat");
    let req = json!({"op_id":op(),"story_id":story,"name":"Võ công"});
    a.call("rel_skill_tree_create", req)["tree_id"].clone()
}

fn skill(a: &Harness, tree: &Value, name: &str, sort: i64, profile: &Value) {
    a.call(
        "rel_skill_save",
        json!({"op_id":op(),"tree_id":tree,"node_id":op(),"seen":null,
               "fields":{"name":name,"profile_id":profile,"sort":sort}}),
    );
}

/// Hồ sơ mở ra từ từng kỹ năng, theo thứ tự trong cây.
fn opened(a: &Harness, tree: &Value) -> Vec<Value> {
    a.call("rel_skill_tree_get", json!({"tree_id":tree}))["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|skill| skill["profile"]["profile_id"].clone())
        .collect()
}

// Nghiệm thu P-K41 ca 1, 2, 3, 5, 6 qua lệnh thật: Truyện chỉ dùng bản chung ở cây kỹ năng.
#[test]
fn skills_open_the_copy_and_return_to_the_shared_profile() {
    let (_root, a, library, s) = shared();
    let id = json!(create(&a, library, "Kiếm pháp Bến Gió"));
    let (own_tree, elsewhere) = (tree(&a, s), tree(&a, story(&a)));
    skill(&a, &own_tree, "Kiếm pháp Bến Gió", 0, &id);
    skill(&a, &elsewhere, "Kiếm pháp Bến Gió", 0, &id);

    let ask = json!({"profile_id":id,"story_id":s});
    let uses = json!({"text_links":0,"attribute_refs":0,"skill_nodes":1});
    assert_eq!(a.call("wiki_profile_take_over_preview", ask), uses);
    let mut req = request(id.as_str().unwrap(), s);
    req["take_over"] = json!(true);
    let copy = a.call("wiki_profile_copy", req);
    assert_eq!(copy["moved"], uses);
    let own = &copy["profile_id"];
    assert_eq!(opened(&a, &own_tree), std::slice::from_ref(own));

    skill(&a, &own_tree, "Chiêu cuối", 1, own);
    let back = json!({"op_id":op(),"copy_op_id":own});
    a.call("wiki_profile_take_over_undo", back);
    assert_eq!(opened(&a, &own_tree), [id.clone(), id.clone()]);
    assert_eq!(opened(&a, &elsewhere), [id]);
    assert_eq!(get(&a, own.as_str().unwrap())["archived"], true);
}

// Nghiệm thu P-K41 ca 4 qua lệnh thật: thuật ngữ của bản riêng chặn Hoàn tác và được nêu tên.
#[test]
fn a_copy_with_a_translated_name_is_not_given_back() {
    let (_root, a, library, s) = shared();
    let id = create(&a, library, "Ông Sáu");
    a.call("wiki_profile_share", request(&id, s));
    let mut req = request(&id, s);
    req["take_over"] = json!(true);
    let copy = a.call("wiki_profile_copy", req)["profile_id"].clone();
    feature(&a, s, "lang.term");
    let term = a.call(
        "tr_term_save",
        json!({"op_id":op(),"story_id":s,"term_id":null,"source_lang":"vi","target_lang":"en",
               "source_text":"Ông Sáu","target_text":"Old Six","note":null,"profile_id":copy}),
    )["term_id"]
        .clone();
    let undo = json!({"op_id":op(),"copy_op_id":copy});
    let error = refused(&a, "wiki_profile_take_over_undo", undo.clone());
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(
        error["fields"],
        json!([{"field":"terms","reason_key":"in_use"}])
    );
    assert_eq!(get(&a, copy.as_str().unwrap())["archived"], false);

    let remove = json!({"op_id":op(),"story_id":s,"term_id":term});
    a.call("tr_term_remove", remove);
    a.call("wiki_profile_take_over_undo", undo);
}

// Nghiệm thu P-F77 ca 8q: cùng tệp mẫu với cầu mẫu (`sample-wiki-sharing.test.js`) cho ba lệnh Dùng chung.
#[test]
fn the_sample_bridge_steps_answer_the_same_here() {
    let (_root, a, library, s) = shared();
    let file = serde_json::from_str(include_str!(
        "../../../../app/tests/fixtures/p-f77/wiki-sharing-steps.json"
    ))
    .unwrap();
    let mut ids = std::collections::HashMap::from([
        ("@library".to_owned(), json!(library)),
        ("@story".to_owned(), json!(s)),
        ("@other".to_owned(), json!(story(&a))),
    ]);
    super::super::idea::draft_moves::play_steps(&a, &file, &mut ids);
}
