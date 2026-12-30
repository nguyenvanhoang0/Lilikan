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
