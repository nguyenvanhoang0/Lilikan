//! Nghiệm thu P-F38 qua IPC trên kho thật: «Viết từ ý này».
use super::{super::activity::local_day, draft_moves::run_steps, uses::Uses, *};

fn shelf(f: &Uses) -> Value {
    f.app.call(
        "lib_shelf_list",
        json!({"offset":0,"limit":null,"sort":"title_asc","title_filter":null}),
    )["library_context_id"]
        .clone()
}

fn drafts(f: &Uses, context: &Value) -> Vec<Value> {
    f.app.call(
        "lib_draft_list",
        json!({"context_id":context,"volume_id":null,"offset":0,"limit":null}),
    )["drafts"]
        .as_array()
        .unwrap()
        .clone()
}

// Ca 1, 4, 6: mỗi nơi nhận một bản thảo, gửi lại không thêm gì, nơi dùng ghi «Dự định dùng»; còn nguyên sau khi mở lại.
#[test]
fn writes_from_an_idea_in_the_library_and_in_a_story() {
    let f = Uses::new();
    let idea = create(&f.app, f.library, "Lá thư trong mái chèo");
    f.app.call(
        "idea_share",
        json!({"op_id":op(),"idea_id":idea,"story_id":f.story}),
    );
    let story = f.app.call("lib_story_get", json!({"story_id":f.story}))["context_id"].clone();
    let library = shelf(&f);
    let mut made = Vec::new();
    for (scope, context) in [(f.library, &library), (f.story, &story)] {
        let req = json!({"op_id":op(),"idea_id":idea,"scope_id":scope});
        let first = f.app.call("idea_draft_create", req.clone());
        assert_eq!(
            first,
            json!({"context_id":context,"doc_id":req["op_id"],"use_id":req["op_id"]})
        );
        assert_eq!(f.app.call("idea_draft_create", req), first);
        made.push(first);
    }

    let f = f.reopen();
    for context in [&library, &story] {
        let rows = drafts(&f, context);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["title"], "Lá thư trong mái chèo");
        assert_eq!(rows[0]["first_line"], "Mưa");
    }
    let uses = f.uses(&idea);
    assert_eq!(uses.len(), 2);
    for (item, draft) in uses.iter().zip(&made) {
        assert_eq!(item["use_code"], "planned");
        assert_eq!(item["open_doc_id"], draft["doc_id"]);
    }
    assert_eq!(get(&f.app, &idea)["use_summary"]["planned"], 2);
    assert_eq!(get(&f.app, &idea)["idea"]["body"], "Mưa");
}

// Ca 9: chữ đổ sẵn không vào sản lượng của Hành trình viết.
#[test]
fn prefilled_words_are_not_written_words() {
    let f = Uses::new();
    let idea = create(&f.app, f.library, "Lá thư");
    f.app.call(
        "idea_draft_create",
        json!({"op_id":op(),"idea_id":idea,"scope_id":f.library}),
    );
    let day = local_day(utc_now_ms().unwrap(), 420);
    let output = f.app.call(
        "jour_output_get",
        json!({"scope":"all","from":day,"to":day,"tz_offset_min":420}),
    );
    assert_eq!(output["total"]["words"], 0, "{output}");
}

// Ca 7: Ý tưởng tắt ở nơi nhận; ý ở Lưu trữ.
#[test]
fn refuses_when_the_tool_is_off_or_the_idea_is_archived() {
    let f = Uses::new();
    let idea = create(&f.app, f.story, "Lá thư");
    let req = json!({"idea_id":idea,"scope_id":f.story});
    f.story_module("m01_idea", ModuleLevel::Off);
    assert_eq!(f.fail("idea_draft_create", req.clone()), "module.off");
    f.story_module("m01_idea", ModuleLevel::Adv);
    f.app
        .call("idea_archive", json!({"op_id":op(),"idea_id":idea}));
    assert_eq!(f.fail("idea_draft_create", req), "conflict.state");
    assert!(f.uses(&idea).is_empty());
}

// Cùng tệp mẫu với cầu mẫu (`sample-idea-moves.test.js`).
#[test]
fn the_sample_bridge_writes_from_an_idea_the_same_way() {
    run_steps(include_str!(
        "../../../../app/tests/fixtures/p-f38/draft-steps.json"
    ));
}
