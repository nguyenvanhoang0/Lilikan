//! Nghiệm thu P-F21 qua IPC: ca 1, 5, 9, cùng neo của Timeline trong Chương bị đổi chữ.
use super::*;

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
        json!({"paragraph_id":"p-2","start":4,"end":11,"length":10})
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

// Ca 9: kho chỉ đọc và lỗi ghi trả đúng mã, không đổi gì.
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
