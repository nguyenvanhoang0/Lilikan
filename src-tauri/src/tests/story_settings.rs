//! Nghiệm thu P-G69 qua IPC trên kho thật: kiểu ngoặc kép và số của Chương đầu tiên theo Truyện.
use std::collections::HashMap;

use super::{
    journal::start,
    wiki::{create as create_profile, reopen_read_only, setup},
    *,
};
use lilikan_core::foundation::n6_framework::configuration::ModuleLevel;

const QUOTE: &str = "ed.quote_style";
const FIRST: &str = "lib.first_chapter_no";

fn set(app: &Harness, kind: &str, id: &Value, key: &str, value: &Value) -> Result<Value, Value> {
    app.invoke(
        "cfg_scope_set",
        json!({ "op_id": op(), "target": { "kind": kind, "id": id }, "key": key, "value": value }),
    )
}

/// Giá trị kèm tên lớp đã cho giá trị đó.
fn entry(setting: &Value) -> Value {
    json!([setting["value"], setting["source"]["kind"]])
}

fn named_chapter(app: &Harness, story: &Value) -> Value {
    let created = app.call(
        "lib_chapter_create",
        json!({ "op_id": op(), "story_id": story, "context_id": null, "volume_id": null }),
    );
    app.call(
        "lib_chapter_update",
        json!({ "op_id": op(), "story_id": story, "chapter_id": created["chapter_id"],
                "title": "Nước lớn" }),
    );
    created
}

fn chapter_list(app: &Harness, story: &Value) -> Value {
    app.call(
        "lib_chapter_list",
        json!({ "story_id": story, "context_id": null, "scope": "story", "volume_id": null }),
    )
}

// Cầu mẫu của giao diện chạy cùng chuỗi lệnh ở `sample-story-settings.test.js`.
#[test]
fn story_settings_match_the_shared_sample() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let steps: Vec<Value> = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-g69/story-settings.json"
    ))
    .unwrap();
    let mut stories: HashMap<String, Value> = HashMap::new();
    for step in steps {
        let story = step["story"].as_str().map(|name| stories[name].clone());
        match step["do"].as_str().unwrap() {
            "machine" => {
                app.call(
                    "cfg_local_set",
                    json!({ "op_id": op(), "key": QUOTE, "target": null, "value": step["value"] }),
                );
            }
            "story" => {
                let id = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
                stories.insert(step["name"].as_str().unwrap().to_owned(), id);
            }
            "read" => {
                let target = json!({ "target": { "kind": "story", "id": story } });
                let read = app.call("cfg_scope_get", target)["settings"].clone();
                let got = json!({ "quote": entry(&read[QUOTE]), "first": entry(&read[FIRST]) });
                assert_eq!(got, step["result"], "{step}");
            }
            "set" => {
                let kind = step["target"].as_str().unwrap_or("story");
                let key = step["key"].as_str().unwrap();
                match set(&app, kind, &story.unwrap(), key, &step["value"]) {
                    Ok(set) => assert_eq!(entry(&set), step["result"], "{step}"),
                    Err(error) => {
                        let got = json!([error["code"], error["fields"][0]["field"]]);
                        assert_eq!(got, step["error"], "{step}");
                    }
                }
            }
            "chapter" => {
                let created = named_chapter(&app, &story.unwrap());
                assert_eq!(created["chapter_no"], step["result"], "{step}");
            }
            "numbers" => {
                let list = chapter_list(&app, &story.unwrap());
                let chapters = list["chapters"].as_array().unwrap();
                let numbers: Vec<_> = chapters.iter().map(|c| c["chapter_no"].clone()).collect();
                assert_eq!(json!(numbers), step["result"], "{step}");
                assert_eq!(list["first_chapter_no"], step["first"], "{step}");
            }
            other => panic!("Unknown step {other}"),
        }
    }
}

// Ca 8: kho chỉ đọc từ chối theo luật sẵn có, giá trị đang đặt vẫn đọc được.
#[test]
fn a_read_only_vault_refuses_the_settings() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    named_chapter(&app, &story);
    set(&app, "story", &story, FIRST, &json!(41)).unwrap();
    reopen_read_only(&app);
    for (key, value) in [(QUOTE, json!("straight")), (FIRST, json!(1))] {
        let error = set(&app, "story", &story, key, &value).unwrap_err();
        assert_eq!(error["code"], "vault.read_only");
    }
    assert_eq!(
        chapter_list(&app, &story)["chapters"][0]["chapter_no"],
        json!(41)
    );
}

// Hợp đồng: mọi lệnh trả số Chương nói cùng một số trên cùng một Truyện.
#[test]
fn every_command_shows_the_same_chapter_number() {
    let (_root, app, scope) = setup(ModuleLevel::Basic);
    let story = json!(scope);
    let context = app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
    named_chapter(&app, &story);
    set(&app, "story", &story, FIRST, &json!(41)).unwrap();
    let chapter = named_chapter(&app, &story);
    assert_eq!(chapter["chapter_no"], json!(42));
    assert_eq!(
        chapter_list(&app, &story)["chapters"][1]["chapter_no"],
        json!(42)
    );

    let doc = json!({ "context_id": context, "doc_id": chapter["doc_id"], "pane_id": "main" });
    let on_doc = |mut req: Value| {
        for (key, value) in doc.as_object().unwrap() {
            req[key] = value.clone();
        }
        req
    };
    let opened = app.call(
        "ed_doc_open",
        on_doc(json!({ "is_main_pane": true, "workspace_key": "main" })),
    );
    let content = json!({ "type": "doc", "content": [{ "type": "paragraph", "attrs": { "id": "p-1" },
        "content": [{ "type": "text", "text": "Gió lại về bến." }] }] });
    let saved = app.call(
        "ed_doc_save",
        on_doc(
            json!({ "op_id": op(), "expected_rev": opened["revision_id"],
                       "save_kind": "session_end", "content": content }),
        ),
    );
    let shelf = app.call(
        "lib_shelf_list",
        json!({ "offset": 0, "limit": 5, "title_filter": null, "sort": null }),
    );
    assert_eq!(
        shelf["stories"][0]["last_edited"]["chapter"]["chapter_no"],
        json!(42)
    );

    let progress = app.call("pub_story_progress_get", json!({ "context_id": context }));
    assert_eq!(progress["chapters"][1]["chapter_no"], json!(42));
    let narrative = app.call("tl_narrative_list", json!({ "story_id": story }));
    assert_eq!(narrative["chapters"][1]["number"], json!(42));

    let idea = app.call(
        "idea_create",
        json!({ "op_id": op(), "scope_id": scope, "title": "Lá thư", "body": "Mưa" }),
    )["idea_id"]
        .clone();
    app.call(
        "idea_use_attach",
        json!({ "op_id": op(), "idea_id": idea, "target_id": chapter["chapter_id"] }),
    );
    let uses = app.call("idea_use_list", json!({ "idea_id": idea }));
    assert_eq!(uses["uses"][0]["chapter_no"], json!(42));

    let profile = create_profile(&app, scope, "Ông Sáu");
    app.call(
        "wiki_citation_add",
        json!({ "op_id": op(), "target": { "kind": "profile", "profile_id": profile },
                "place": { "kind": "span", "doc": { "context_id": context, "doc_id": chapter["doc_id"] },
                           "span": { "start": { "paragraph_id": "p-1", "offset": 0 },
                                     "end": { "paragraph_id": "p-1", "offset": 3 } },
                           "expected_rev": saved["revision_id"] } }),
    );
    let sources = app.call("wiki_citation_list", json!({ "profile_id": profile }));
    assert_eq!(sources["texts"][0]["chapter"]["number"], json!(42));

    // P-C50, hàng 12: tên tệp xuất ra mang đúng số đó.
    let folder = tempfile::tempdir().unwrap();
    let job = uuid::Uuid::new_v4();
    app.call(
        "vault_export",
        json!({ "op_id": job, "story_id": story, "context_id": context, "scope": "Story",
                "include_archived": false, "directory": folder.path() }),
    );
    assert_eq!(super::finish(&app, job)["phase"], "done");
    let mut names: Vec<_> = std::fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".md"))
        .collect();
    names.sort();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(
        names[0].starts_with("041-") && names[1].starts_with("042-"),
        "{names:?}"
    );

    app.call(
        "vault_archive",
        json!({ "op_id": op(), "object_id": chapter["chapter_id"] }),
    );
    let archived = app.call("vault_archive_list", json!({ "limit": 1 }));
    assert_eq!(archived["items"][0]["number"], json!(42));
}
