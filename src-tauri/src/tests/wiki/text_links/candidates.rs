//! Nghiệm thu P-K05 qua IPC: duyệt cả lượt, hoàn tác bằng đúng điều lượt đó đã trả.
use super::super::merge::{enable, uses};
use super::*;

const TEXT: &str = "Đò về bến. Hạnh gặp ông Sáu, ngày mai Hạnh lại đi.";

struct Turn {
    case: Chapter,
    rev: Value,
}

impl Turn {
    fn new() -> Self {
        let case = Chapter::new();
        let rev = case.save(&[TEXT]);
        Self { case, rev }
    }

    fn found(&self) -> Value {
        self.case.app.call(
            "wiki_candidate_list",
            self.case.on_doc(json!({"revision_id":self.rev})),
        )
    }

    fn decide(&self, items: Value, restore: Value) -> Value {
        self.case.app.call(
            "wiki_candidate_decide",
            self.case
                .on_doc(json!({"op_id":op(),"expected_rev":self.rev,
                "items":items,"restore":restore})),
        )
    }

    fn next(&self) -> Value {
        self.case.app.call(
            "wiki_review_next",
            json!({"context_id":self.case.doc["context_id"],
                "chapter_id":self.case.chapter_id,"profile_id":null}),
        )["chapter"]
            .clone()
    }

    /// Tạo «Hạnh» ở một chỗ, trả kết quả và yêu cầu hoàn tác tương ứng.
    fn create(&self) -> (Value, Value, Value) {
        let done = self.decide(
            json!([{"kind":"create","title":"Hạnh","type_codes":["character"],
                "places":[span(1, TEXT, "Hạnh")]}]),
            Value::Null,
        );
        let place = &done["items"][0]["places"][0];
        assert_eq!(place["previous"], Value::Null);
        let clear = json!([{"kind":"clear","place":at_anchor(&place["anchor_id"])}]);
        let restore = json!({"later":done["later_before"],"reviewed":done["reviewed_before"],
            "created":[done["items"][0]["created"]]});
        (done, clear, restore)
    }
}

#[test]
fn a_chapter_is_reviewed_and_undone_in_one_turn() {
    let turn = Turn::new();
    let sau = create(&turn.case.app, turn.case.story, "Ông Sáu");
    create(&turn.case.app, turn.case.story, "Mai");
    let found = turn.found();
    assert_eq!(found["review"], json!({"kind":"not_reviewed"}));
    assert_eq!(
        found["profiles"],
        json!([{"profile_id":sau,"title":"Ông Sáu","places":[
            {"certainty":"exact","span":span(1, TEXT, "ông Sáu")}]}])
    );
    assert_eq!(
        found["lowercase"][0]["places"],
        json!([{"certainty":"ambiguous","reason":"lowercase","span":span(1, TEXT, "mai")}])
    );
    assert_eq!(turn.next()["chapter_id"], turn.case.chapter_id);

    turn.decide(json!([{"kind":"later","profile_id":sau}]), Value::Null);
    assert_eq!(turn.found()["later"][0]["profile_id"], json!(sau));
    let before = turn.found();
    assert_eq!(before["review"]["kind"], "reviewed");
    assert_eq!(turn.next(), Value::Null);

    let (_, clear, restore) = turn.create();
    assert_eq!(restore["later"], json!([sau]));
    assert_eq!(restore["reviewed"], before["reviewed"]);
    let undone = turn.decide(clear, restore);
    assert_eq!(undone["kept"], json!([]));
    assert_eq!(turn.found(), before);
}

#[test]
fn undo_keeps_a_new_profile_that_other_parts_already_use() {
    // Quan hệ, mệnh đề và dữ kiện chỉ thấy được qua điểm nối của từng mô-đun.
    let turn = Turn::new();
    let other = create(&turn.case.app, turn.case.story, "Dũng");
    turn.case.app.call(
        "wiki_profile_types_set",
        json!({"op_id":op(),"profile_id":other,"type_codes":["character"]}),
    );
    let (done, clear, restore) = turn.create();
    let created = done["items"][0]["created"].as_str().unwrap();
    uses(&turn.case.app, turn.case.story, created, &other);
    assert_eq!(turn.decide(clear, restore)["kept"], json!([created]));
    assert_eq!(turn.found()["profiles"][0]["title"], "Hạnh");
}

// Nghiệm thu P-E62: chỉ có một lần giữ bậc, hay một hàng đã học, cũng là hồ sơ đã được dùng.
#[test]
fn undo_keeps_a_new_profile_that_holds_a_rank_or_a_skill() {
    for skill in [false, true] {
        let turn = Turn::new();
        let (app, story) = (&turn.case.app, turn.case.story);
        enable(app, story, &["wiki.stat"]);
        let (done, clear, restore) = turn.create();
        let created = &done["items"][0]["created"];
        let context = &turn.case.doc["context_id"];
        if skill {
            let tree = json!({"op_id":op(),"story_id":story,"name":"Kiếm thuật"});
            let tree = app.call("rel_skill_tree_create", tree)["tree_id"].clone();
            let node = op();
            app.call(
                "rel_skill_save",
                json!({"op_id":op(),"tree_id":tree,"node_id":node,"seen":null,
                       "fields":{"name":"Kiếm khí","profile_id":null,"sort":0}}),
            );
            app.call(
                "rel_skill_record_add",
                json!({"op_id":op(),"context_id":context,"tree_id":tree,"node_id":node,
                       "learner_id":created,"from":{"mode":"unknown"},"lost":false}),
            );
        } else {
            let system = json!({"op_id":op(),"story_id":story,"name":"Cảnh giới",
                                "applies_to":"character"});
            let system = app.call("rel_rank_system_create", system)["system_id"].clone();
            app.call(
                "rel_rank_holding_add",
                json!({"op_id":op(),"context_id":context,"system_id":system,"holder_id":created,
                       "rank_id":null,"from":{"mode":"unknown"}}),
            );
        }
        assert_eq!(turn.decide(clear, restore)["kept"], json!([created]));
    }
}
