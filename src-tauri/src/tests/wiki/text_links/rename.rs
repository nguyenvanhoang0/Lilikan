//! Nghiệm thu P-F21 qua IPC: ca 1, 5, 9, cùng neo của Timeline trong Chương bị đổi chữ.
use super::*;
use lilikan_core::foundation::{
    n1_vault::storage::DbFile,
    n3_editor::{
        DocTarget,
        anchor::{self, AnchorRange, Attachment, Boundary},
    },
};

impl Chapter {
    /// Xác nhận mọi chỗ ghi «Ông Sáu» ở đầu các đoạn đã cho.
    fn confirm_names(&self, rev: &Value, body: &[&str], profile: &str) {
        for (index, text) in body.iter().enumerate() {
            if text.contains("Ông Sáu") {
                let place = at_span(&span(index + 1, text, "Ông Sáu"));
                self.decide(rev, place, confirm(profile)).unwrap();
            }
        }
    }

    fn opened(&self) -> Value {
        self.app.call(
            "ed_doc_open",
            self.on_doc(json!({"pane_id":"side","is_main_pane":false,"workspace_key":null})),
        )
    }

    fn texts(&self) -> Vec<String> {
        self.opened()["content"]["content"]
            .as_array()
            .unwrap()
            .iter()
            .map(|node| node["content"][0]["text"].as_str().unwrap().to_owned())
            .collect()
    }

    fn linked(&self) -> Vec<Value> {
        self.list()["links"].as_array().unwrap().clone()
    }
}

/// Mọi chỗ của lần xem trước, ở dạng yêu cầu thay.
fn all_places(preview: &Value) -> Value {
    preview["docs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|found| {
            let ids: Vec<_> = found["places"]
                .as_array()
                .unwrap()
                .iter()
                .map(|place| place["anchor_id"].clone())
                .collect();
            json!({"context_id":found["doc"]["context_id"],"doc_id":found["doc"]["doc_id"],
                "expected_rev":found["revision_id"],"anchor_ids":ids})
        })
        .collect()
}

const BODY: [&str; 3] = [RAIN, BOAT, "Bến vắng, Ông Sáu ngồi."];

// Ca 1, 5, 9: bài vừa lưu rồi thay, gửi lại cùng mã, hoàn tác; lượt gõ tiếp theo bản mới không rơi neo nào.
#[test]
fn a_rename_replaces_saved_text_once_and_undo_returns_it() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&BODY);
    c.confirm_names(&rev, &BODY, &sau);
    let links = c.linked();
    let preview = c
        .app
        .call("wiki_profile_rename_preview", json!({"profile_id":sau}));
    assert_eq!(preview["replaced_name"], "Ông Sáu");
    assert_eq!(preview["docs"][0]["doc"]["chapter_no"], 1);
    assert_eq!(preview["docs"][0]["places"][0]["casing"], "upper");
    assert_eq!(preview["docs"][0]["places"][1]["before"], "Bến vắng, ");

    let req = json!({"op_id":op(),"profile_id":sau,"title":"Ông Tám Đò",
        "places":all_places(&preview)});
    let done = c.app.call("wiki_profile_rename", req.clone());
    assert_eq!(done["replaced"], 2);
    assert_eq!(done["docs"][0]["previous_revision_id"], rev);
    assert_eq!(
        done["docs"][0]["edits"][0],
        json!({"paragraph_id":"p-2","start":4,"end":11,"text":"Ông Tám Đò"})
    );
    let after = [
        RAIN,
        "Rồi Ông Tám Đò chống đò.",
        "Bến vắng, Ông Tám Đò ngồi.",
    ];
    assert_eq!(c.texts(), after);
    assert_eq!(c.opened()["revision_id"], done["docs"][0]["revision_id"]);
    // Ca 9: mất phản hồi, gửi lại.
    assert_eq!(c.app.call("wiki_profile_rename", req.clone()), done);
    assert_eq!(c.opened()["revision_id"], done["docs"][0]["revision_id"]);

    // Khung còn giữ mốc cũ thì không đè được chữ vừa thay.
    let refused = c.app.invoke(
        "ed_doc_save",
        c.on_doc(json!({"op_id":op(),"pane_id":PANE_ID,"save_kind":"auto",
            "expected_rev":rev,"content":content(&BODY)})),
    );
    assert_eq!(refused.unwrap_err()["code"], "conflict.stale");

    // Ca 5: viết tiếp trên bản vừa thay, rồi hoàn tác; chữ vừa gõ còn nguyên.
    c.save(&[after[0], after[1], "Bến vắng, Ông Tám Đò ngồi. Trăng lên."]);
    let undo = json!({"op_id":op(),"target_op_id":req["op_id"]});
    let undone = c.app.call("wiki_profile_rename_undo", undo.clone());
    assert_eq!(
        (&undone["restored"], &undone["kept"]),
        (&json!(2), &json!(0))
    );
    assert_eq!(c.app.call("wiki_profile_rename_undo", undo), undone);
    assert_eq!(
        c.texts(),
        [RAIN, BOAT, "Bến vắng, Ông Sáu ngồi. Trăng lên."]
    );
    for (link, before) in c.linked().iter().zip(&links) {
        for field in ["anchor_id", "link_id", "span", "decision"] {
            assert_eq!(link[field], before[field], "{field}");
        }
    }
}

// Hợp đồng: neo cảnh của Timeline đi theo chữ, kể cả cảnh mở đầu hay kết thúc đúng bằng tên vừa thay.
#[test]
fn scenes_keep_their_passage_when_a_name_inside_changes() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let body = ["Ông Sáu chống đò.", "Bến vắng, nhớ Ông Sáu"];
    let rev = c.save(&body);
    c.confirm_names(&rev, &body, &sau);
    let scene = c.app.call(
        "tl_scene_create",
        json!({"op_id":op(),"context_id":c.doc["context_id"],"timeline_name":"Timeline chính",
            "fields":{"title":"Bến đò"},"position":{"volume_id":null,"before_scene_id":null}}),
    );
    let scene: Uuid = serde_json::from_value(scene["scene_id"].clone()).unwrap();
    let vault = c.app.state().session().unwrap().vault.clone();
    let target: DocTarget = serde_json::from_value(c.doc.clone()).unwrap();
    let at = |paragraph: &str, offset| Boundary {
        paragraph_id: paragraph.into(),
        offset,
    };
    let whole = AnchorRange {
        revision_id: serde_json::from_value(rev).unwrap(),
        start: at("p-1", 0),
        end: at("p-2", body[1].chars().count() as i64),
    };
    let anchor_id = vault
        .write(DbFile::Workspace, |tx| {
            let id = anchor::create(tx, target, "scene_prose", "m04_tl", &whole, 1)?;
            tx.execute(
                "INSERT INTO tl_scene_parts
                    (context_id, scene_id, scene_part_id, part_order, prose_anchor_id, prose_binding_no)
                 VALUES (?1, ?2, ?3, 1, ?4, 1)",
                rusqlite::params![
                    target.context_id.to_bytes(),
                    scene.as_bytes(),
                    Uuid::new_v4().as_bytes(),
                    id.as_bytes()
                ],
            )?;
            Ok(id)
        })
        .unwrap();
    let passage = || {
        let now = vault
            .read(DbFile::Workspace, |conn| {
                anchor::read_current(conn, anchor_id)
            })
            .unwrap()
            .unwrap();
        assert_ne!(now.attachment, Attachment::Lost);
        (now.range.start, now.range.end, now.boundary_excerpt)
    };
    let before = passage();
    let preview = c
        .app
        .call("wiki_profile_rename_preview", json!({"profile_id":sau}));
    let req = json!({"op_id":op(),"profile_id":sau,"title":"Ông Tám Đò",
        "places":all_places(&preview)});
    c.app.call("wiki_profile_rename", req.clone());
    assert_eq!(
        passage(),
        (
            at("p-1", 0),
            at("p-2", 24),
            Some("Ông Tám Đò chống đò.\nBến vắng, nhớ Ông Tám Đò".into())
        )
    );
    c.app.call(
        "wiki_profile_rename_undo",
        json!({"op_id":op(),"target_op_id":req["op_id"]}),
    );
    assert_eq!(passage(), before);
}

// Ca 9: kho chỉ đọc từ chối mà vẫn xem trước được.
#[test]
fn a_read_only_vault_refuses_the_rename_but_shows_the_places() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&BODY);
    c.confirm_names(&rev, &BODY, &sau);
    reopen_read_only(&c.app);
    let preview = c
        .app
        .call("wiki_profile_rename_preview", json!({"profile_id":sau}));
    let req = json!({"op_id":op(),"profile_id":sau,"title":"Ông Tám",
        "places":all_places(&preview)});
    for (command, req) in [
        ("wiki_profile_rename", req),
        (
            "wiki_profile_rename_undo",
            json!({"op_id":op(),"target_op_id":op()}),
        ),
    ] {
        let refused = c.app.invoke(command, req).unwrap_err();
        assert_eq!(refused["code"], "vault.read_only", "{command}");
    }
}

// Ca 3c: chưa chọn chỗ nào thì chỉ tên đổi, chỗ còn sót xem lại được theo tên cũ.
#[test]
fn a_rename_without_places_only_changes_the_name() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&BODY);
    c.confirm_names(&rev, &BODY, &sau);
    let done = c.app.call(
        "wiki_profile_rename",
        json!({"op_id":op(),"profile_id":sau,"title":"Ông Tám"}),
    );
    assert_eq!(done, json!({"replaced":0,"docs":[],"main_behind":[]}));
    assert_eq!(c.texts(), BODY);
    let left = c.app.call(
        "wiki_profile_rename_preview",
        json!({"profile_id":sau,"replaced_name":"Ông Sáu"}),
    );
    assert_eq!(left["docs"][0]["places"].as_array().unwrap().len(), 2);
    let missing = c.app.invoke(
        "wiki_profile_rename_undo",
        json!({"op_id":op(),"target_op_id":op()}),
    );
    assert_eq!(missing.unwrap_err()["code"], "notfound.object");
}

/// Khớp kết quả với mẫu: «$x» gắn giá trị lần đầu gặp, lần sau phải trùng.
fn matches(expected: &Value, actual: &Value, known: &mut serde_json::Map<String, Value>) {
    match (expected, actual) {
        (Value::String(name), _) if name.starts_with('$') => {
            let seen = known.entry(name.clone()).or_insert_with(|| actual.clone());
            assert_eq!(seen, actual, "{name}");
        }
        (Value::Object(expected), Value::Object(actual)) => {
            let keys = |fields: &serde_json::Map<String, Value>| {
                let mut keys: Vec<_> = fields.keys().cloned().collect();
                keys.sort();
                keys
            };
            assert_eq!(keys(expected), keys(actual));
            for (key, value) in expected {
                matches(value, &actual[key], known);
            }
        }
        (Value::Array(expected), Value::Array(actual)) => {
            assert_eq!(expected.len(), actual.len(), "{expected:?} / {actual:?}");
            for (expected, actual) in expected.iter().zip(actual) {
                matches(expected, actual, known);
            }
        }
        _ => assert_eq!(expected, actual),
    }
}

/// Thay «$x» ở yêu cầu bằng giá trị đã biết; tên chưa gặp là một mã mới.
fn filled(req: &Value, known: &mut serde_json::Map<String, Value>) -> Value {
    match req {
        Value::String(name) if name.starts_with('$') => known
            .entry(name.clone())
            .or_insert_with(|| json!(op()))
            .clone(),
        Value::Object(fields) => fields
            .iter()
            .map(|(key, value)| (key.clone(), filled(value, known)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        Value::Array(items) => items.iter().map(|item| filled(item, known)).collect(),
        other => other.clone(),
    }
}

// Cùng chuỗi lệnh với cầu mẫu (`app/src/lib/bridge/sample-wiki-rename.test.js`).
#[test]
fn the_sample_steps_match_the_core() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../../../../app/tests/fixtures/p-f21/rename-steps.json"
    ))
    .unwrap();
    let words = |body: &Value| -> Vec<String> { serde_json::from_value(body.clone()).unwrap() };
    let c = Chapter::new();
    let profile = create(&c.app, c.story, sample["title"].as_str().unwrap());
    let body = words(&sample["body"]);
    let rev = c.save(&body.iter().map(String::as_str).collect::<Vec<_>>());
    let mut known = serde_json::Map::from_iter([("$profile".to_owned(), json!(profile))]);
    for place in sample["places"].as_array().unwrap() {
        let at = |offset: &str| json!({"paragraph_id":format!("p-{}", place["paragraph"]),"offset":place[offset]});
        let span = at_span(&json!({"start":at("start"),"end":at("end")}));
        let made = c.decide(&rev, span, confirm(&profile)).unwrap();
        let name = format!("${}", place["anchor"].as_str().unwrap());
        known.insert(name, made["anchor_id"].clone());
    }
    for step in sample["steps"].as_array().unwrap() {
        let req = filled(&step["req"], &mut known);
        let sent = c.app.invoke(step["command"].as_str().unwrap(), req);
        match step.get("code") {
            Some(code) => assert_eq!(&sent.unwrap_err()["code"], code),
            None => matches(&step["res"], &sent.unwrap(), &mut known),
        }
        if let Some(body) = step.get("body") {
            assert_eq!(c.texts(), words(body));
        }
    }
}
