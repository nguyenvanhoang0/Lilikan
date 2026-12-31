//! Nghiệm thu P-F17 qua IPC: gắn, lọc, gộp và gửi lại trên kho thật.
use super::*;

fn set(app: &Harness, id: &str, name: &str, linked: bool) {
    let req = json!({"op_id":op(),"profile_id":id,"name":name,"linked":linked});
    assert_eq!(app.call("wiki_profile_tag_set", req), json!({}));
}

fn row_tags(app: &Harness, id: &str) -> Value {
    let list = app.call("wiki_profile_list", json!({}));
    let rows = list["items"].as_array().unwrap();
    rows.iter().find(|row| row["id"] == id).unwrap()["tags"].clone()
}

fn used(app: &Harness, scope: Uuid) -> Value {
    app.call("wiki_tag_list", json!({"scope_id":scope}))["tags"].clone()
}

#[test]
fn a_tag_is_offered_to_the_next_profile_after_reopening() {
    // Ca 1.
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let [sau, hai] = ["Ông Sáu", "Hai Đò"].map(|title| create(&a, s, title));
    assert_eq!(used(&a, s), json!([]));
    set(&a, &sau, "Bến Gió", true);
    a.state().close_vault();
    a.open_vault();
    assert_eq!(used(&a, s), json!(["Bến Gió"]));
    set(&a, &hai, "Bến Gió", true);
    for id in [&sau, &hai] {
        assert_eq!(
            get(&a, id)["tags"],
            json!([{"name":"Bến Gió","merged":false}])
        );
        assert_eq!(row_tags(&a, id), json!(["Bến Gió"]));
    }
    set(&a, &hai, "Bến Gió", false);
    assert_eq!(row_tags(&a, &hai), json!([]));
}

#[test]
fn merging_and_undoing_moves_no_tag() {
    // Ca 7.
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let [kept, source] = ["Ông Sáu", "Sáu lái đò"].map(|title| create(&a, s, title));
    set(&a, &kept, "Bến Gió", true);
    set(&a, &source, "Lái đò", true);
    let stamp = a.call(
        "wiki_merge_preview",
        json!({"source_id":source,"destination_id":kept}),
    )["stamp"]
        .clone();
    let merged = a.call(
        "wiki_profile_merge",
        json!({"op_id":op(),"source_id":source,"destination_id":kept,"stamp":stamp}),
    );
    assert_eq!(
        get(&a, &kept)["tags"],
        json!([{"name":"Bến Gió","merged":false},{"name":"Lái đò","merged":true}])
    );
    assert_eq!(row_tags(&a, &kept), json!(["Bến Gió", "Lái đò"]));
    assert_eq!(used(&a, s), json!(["Bến Gió", "Lái đò"]));
    a.call(
        "wiki_merge_undo",
        json!({"op_id":op(),"merge_id":merged["merge_id"]}),
    );
    assert_eq!(row_tags(&a, &kept), json!(["Bến Gió"]));
    assert_eq!(row_tags(&a, &source), json!(["Lái đò"]));
}

#[test]
fn a_resent_request_is_applied_once() {
    // Ca 11.
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Ông Sáu");
    let count = |sql: &str| -> i64 {
        a.state()
            .session()
            .unwrap()
            .vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(sql, [], |r| r.get(0))?)
            })
            .unwrap()
    };
    let events = "SELECT count(*) FROM core_events WHERE event_kind='wiki.profile_changed'";
    let before = count(events);
    let mut req = json!({"op_id":op(),"profile_id":id,"name":"Bến Gió","linked":true});
    for _ in 0..2 {
        assert_eq!(a.call("wiki_profile_tag_set", req.clone()), json!({}));
    }
    set(&a, &id, "bến gió", true);
    assert_eq!(count("SELECT count(*) FROM wiki_tags"), 1);
    assert_eq!(count("SELECT count(*) FROM wiki_tag_links"), 1);
    assert_eq!(count(events), before + 1);
    req["name"] = json!("Chợ Nổi");
    assert_eq!(
        a.invoke("wiki_profile_tag_set", req).unwrap_err()["code"],
        "conflict.state"
    );
}

#[test]
fn shared_cases_match_the_real_vault() {
    // Cầu mẫu của giao diện chạy cùng tệp ca ở `app/src/lib/bridge/sample-wiki.test.js`.
    let file: Value = serde_json::from_str(include_str!(
        "../../../../docs/phat-trien/hop-dong/mau-tag-wiki/wiki_tag_cases.json"
    ))
    .unwrap();
    let (_root, a, _) = setup(ModuleLevel::Basic);
    let cases = file["cases"].as_array().unwrap();
    assert!(cases.len() >= 10);
    for case in cases {
        run_shared_case(&a, case);
    }
}

fn run_shared_case(a: &Harness, case: &Value) {
    let name = &case["name"];
    let [story, other] = [(); 2].map(|()| {
        let created = a.call("lib_story_create", json!({"op_id":op()}));
        let id: Uuid = serde_json::from_value(created["story_id"].clone()).unwrap();
        turn_wiki_on(a, id, ModuleLevel::Basic);
        id
    });
    let mut ids: std::collections::BTreeMap<&str, String> = [
        ("sau", create(a, story, "Ông Sáu")),
        ("hai", create(a, story, "Hai Đò")),
        ("khach", create(a, other, "Khách lạ")),
        ("missing", Uuid::new_v4().to_string()),
    ]
    .into();
    for step in case["steps"].as_array().unwrap() {
        let result = if let Some(target) = step["archive"].as_str() {
            a.invoke(
                "wiki_profile_archive",
                json!({"op_id":op(),"profile_id":ids[target]}),
            )
        } else if let Some(source) = step["copy"].as_str() {
            let req = json!({"op_id":op(),"profile_id":ids[source],"story_id":other});
            let copied = a.call("wiki_profile_copy", req);
            let id = copied["profile_id"].as_str().unwrap().to_owned();
            ids.insert(step["as"].as_str().unwrap(), id);
            continue;
        } else {
            let target = step["profile"].as_str().unwrap();
            let req = json!({"op_id":op(),"profile_id":ids[target],"name":step["name"],
                "linked":step["linked"]});
            a.invoke("wiki_profile_tag_set", req)
        };
        match step["error"].as_str() {
            Some(code) => assert_eq!(result.unwrap_err()["code"], code, "{name}: {step}"),
            None => assert_eq!(result.unwrap(), json!({}), "{name}: {step}"),
        }
    }
    let expected = &case["expect"];
    let list = a.call("wiki_profile_list", json!({}));
    let rows = list["items"].as_array().unwrap();
    for (profile, tags) in expected["tags"].as_object().unwrap() {
        let id = &ids[profile.as_str()];
        let shown: Vec<_> = tags
            .as_array()
            .unwrap()
            .iter()
            .map(|tag| json!({"name":tag,"merged":false}))
            .collect();
        let read = get(a, id);
        assert_eq!(read["tags"], json!(shown), "{name}: {profile}");
        // Hồ sơ Lưu trữ không có hàng ở danh sách.
        let row = rows.iter().find(|row| row["id"] == *id);
        assert_eq!(row.is_none(), read["archived"] == true, "{name}: {profile}");
        if let Some(row) = row {
            assert_eq!(row["tags"], *tags, "{name}: {profile}");
        }
    }
    for (scope, id) in [("story", story), ("other", other)] {
        assert_eq!(used(a, id), expected["used"][scope], "{name}: {scope}");
    }
}
