//! P-K22: gộp có lựa chọn qua IPC thật. Cầu mẫu phải ra cùng kết quả ở
//! `app/src/lib/bridge/sample-wiki-merge-fields.test.js`, từ cùng tệp mẫu.
use super::*;

fn steps() -> Value {
    serde_json::from_str(include_str!(
        "../../../../app/tests/fixtures/p-k22/merge-fields.json"
    ))
    .unwrap()
}

/// «Tên trường: giá trị» của hồ sơ, xếp theo tên.
fn fields(a: &Harness, id: &str) -> Value {
    let page = get(a, id);
    let mut rows: Vec<_> = page["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|section| section["fields"].as_array().unwrap())
        .filter(|field| !field["value"].is_null())
        .map(|field| {
            let text = field["value"]["text"].as_str().unwrap();
            format!("{}: {text}", field["name"].as_str().unwrap())
        })
        .collect();
    rows.sort();
    json!(rows)
}

#[test]
fn a_merge_follows_the_choices_the_author_made() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let steps = steps();
    let mut codes = std::collections::BTreeMap::new();
    let [from, to] = ["source", "destination"].map(|side| {
        let given = &steps[side];
        let id = create(&a, s, given["title"].as_str().unwrap());
        a.call(
            "wiki_section_add",
            json!({"op_id": op(), "profile_id": id, "section_code": "overview"}),
        );
        for field in given["fields"].as_array().unwrap() {
            let code = codes
                .entry(field["code"].as_str().unwrap().to_owned())
                .or_insert_with(|| {
                    let request = json!({"op_id": op(), "scope_id": s, "name": field["name"],
                                         "kind": "text", "options": []});
                    a.call("wiki_definition_create", request)["attribute_code"].clone()
                })
                .clone();
            a.call(
                "wiki_attribute_set",
                json!({"op_id": op(), "profile_id": id, "attribute_id": op(),
                       "section_code": "overview", "attribute_code": code,
                       "value": {"kind": "text", "text": field["text"]}}),
            );
        }
        if given["summary"].is_string() {
            a.call(
                "wiki_profile_summary_set",
                json!({"op_id": op(), "profile_id": id, "summary": given["summary"],
                       "expected": null}),
            );
        }
        id
    });
    let pair = json!({"source_id": from, "destination_id": to});
    let seen = a.call("wiki_merge_preview", pair.clone());
    let names = |key: &str| -> Value {
        let rows = seen[key].as_array().unwrap().iter();
        rows.map(|row| row["name"].clone()).collect()
    };
    let expected = &steps["preview"];
    assert_eq!(names("added"), expected["added"]);
    assert_eq!(names("conflicts"), expected["conflicts"]);
    assert_eq!(seen["fields_left"], expected["fields_left"]);
    assert_eq!(seen["conflicts"][0]["can_keep_both"], true);

    let merge = |choices: Value| {
        let mut request = pair.clone();
        request["op_id"] = json!(op());
        request["stamp"] = a.call("wiki_merge_preview", pair.clone())["stamp"].clone();
        request["choices"] = choices;
        a.invoke("wiki_profile_merge", request)
    };
    let field = &seen["conflicts"][0]["field"];
    let refused = merge(json!([])).unwrap_err();
    assert_eq!(refused["code"], steps["without_choices"]);
    let extra = merge(json!([{"field": field, "pick": "source"},
                             {"field": {"kind": "summary"}, "pick": "source"}]));
    assert_eq!(extra.unwrap_err()["code"], steps["extra_choice"]);
    for step in steps["merges"].as_array().unwrap() {
        let done = merge(json!([{"field": field, "pick": step["pick"]}])).unwrap();
        assert_eq!(get(&a, &to)["summary"], step["summary"]);
        assert_eq!(fields(&a, &to), step["fields"]);
        a.call(
            "wiki_merge_undo",
            json!({"op_id": op(), "merge_id": done["merge_id"]}),
        );
        assert_eq!(get(&a, &to)["summary"], steps["undone"]["summary"]);
        assert_eq!(fields(&a, &to), steps["undone"]["fields"]);
    }

    let done = merge(json!([{"field": field, "pick": "source"}])).unwrap();
    let page = get(&a, &to);
    let job = page["sections"][0]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "Nghề")
        .unwrap()
        .clone();
    a.call(
        "wiki_attribute_set",
        json!({"op_id": op(), "profile_id": to, "attribute_id": job["attribute_id"],
               "section_code": "overview", "attribute_code": job["code"],
               "value": {"kind": "text", "text": "Chèo đò"}}),
    );
    let undo = json!({"op_id": op(), "merge_id": done["merge_id"]});
    let refused = a.invoke("wiki_merge_undo", undo).unwrap_err();
    assert_eq!(refused["code"], steps["undo_after_edit"]);
}
