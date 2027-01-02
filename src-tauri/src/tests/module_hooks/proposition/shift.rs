//! Nghiệm thu P-E51 qua IPC: dời điểm bắt đầu về «Nền», và việc nhãn đổi sau khi dời Chương, cảnh.
use super::*;

const BEFORE: fn() -> Value = || json!({"before_story":true,"chapter_id":null,"scene_id":null});

impl Desk {
    /// Các việc nhãn đổi ở một trạng thái.
    fn shifts(&self, state: &str) -> Vec<Value> {
        let page = self.c.app.call(
            "lib_review_list",
            json!({"state":state,"limit":200,"item_kinds":["prop_shift_impact"]}),
        );
        page["items"].as_array().unwrap().clone()
    }
    fn resolve(&self, item: &Value, state: &str) {
        self.c.app.call(
            "lib_review_resolve",
            json!({"op_id":op(),"item_id":item["item_id"],
                "expected_state":item["state"],"state":state}),
        );
    }
    fn kind_of(&self, turn: &Value) -> Value {
        let table = self.on("prop_table_get", json!({}));
        let mut steps = table["steps"].as_array().unwrap().iter();
        let step = steps.find(|step| step["turn_id"] == *turn).unwrap();
        step["statements"][0]["kind"].clone()
    }
}

// Phần 2, ca 1 ở Mục tiêu: Lan thấy ở Chương 2, nói dối ở Chương 3. Dời Chương 3 lên trước rồi Hoàn tác.
#[test]
fn moving_a_chapter_opens_one_named_item_and_undo_closes_it() {
    let d = Desk::new();
    let lie = d.say(d.at(2, Some(1)));
    assert_eq!(d.kind_of(&lie), "lie");
    let (story, context) = (d.c.story, d.c.context);
    let listed = d.c.app.call(
        "lib_chapter_list",
        json!({"story_id":story,"scope":"story","context_id":context,"volume_id":null}),
    );
    let move_op = op();
    d.c.app.call(
        "lib_chapters_move",
        json!({"op_id":move_op,"story_id":story,"context_id":context,"stamp":listed["stamp"],
            "volume":{"kind":"none"},
            "moves":[{"chapter_id":d.c.chapters[2],"before_chapter_id":d.c.chapters[1]}]}),
    );
    assert_eq!(d.kind_of(&lie), "guess_wrong");
    let open = d.shifts("open");
    assert_eq!(open.len(), 1);
    let item = &open[0];
    assert_eq!(item["target_kind"], "prop_proposition");
    assert_eq!(item["target_id"], json!(d.pot));
    assert_eq!(item["target_title"], "Ai làm vỡ chậu cây?");
    let listed = item["payload"]["propositions"].as_array().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["turn_id"], lie);
    // Chỗ của việc là Chương có cột đổi nhãn.
    assert_eq!(item["chapter_id"], json!(d.c.chapters[2]));
    assert_eq!(item["chapter_number"], 2);
    assert!(d.reviews().is_empty());

    d.c.app.call(
        "lib_chapters_move_undo",
        json!({"op_id":op(),"move_op_id":move_op}),
    );
    assert_eq!(d.kind_of(&lie), "lie");
    assert!(d.shifts("open").is_empty());
    assert_eq!(d.shifts("done")[0]["item_id"], item["item_id"]);
}

// Phần 2, ca 2: hai cảnh cùng đoạn của một Chương thì đứng theo thứ tự cảnh; đảo bằng lệnh thật.
#[test]
fn swapping_two_scenes_through_the_command_reports_too() {
    let d = Desk::new();
    let doc = d.c.doc(d.c.chapters[1]);
    let second = d.c.scene_at(&doc, &d.c.revision(&doc));
    let (chapter, first) = (d.c.chapters[1], d.c.scenes[0]);
    let lie = d.say(json!({"before_story":false,"chapter_id":chapter,"scene_id":second}));
    assert_eq!(d.kind_of(&lie), "lie");
    let place = |before: Option<Uuid>| {
        let position = json!({"volume_id":null,"before_scene_id":before});
        json!({"op_id":op(),"context_id":d.c.context,"scene_id":second,"position":position})
    };
    d.c.app.call("tl_scene_move", place(Some(first)));
    assert_eq!(d.kind_of(&lie), "guess_wrong");
    let open = d.shifts("open");
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["payload"]["propositions"][0]["turn_id"], lie);
    assert_eq!(open[0]["record_label"], "Cảnh");

    // Bỏ qua: N2 chép nhãn hiện tại thành nhãn lúc bỏ qua, màn nhận lại đúng bản đã lưu.
    d.resolve(&open[0], "dismissed");
    let kept = d.shifts("dismissed");
    let shifted = &kept[0]["payload"]["propositions"][0];
    assert_eq!(shifted["dismissed"], shifted["now"]);
    d.c.app.call("tl_scene_move", place(None));
    assert_eq!(d.kind_of(&lie), "lie");
    assert!(d.shifts("dismissed").is_empty());
    assert_eq!(d.shifts("done").len(), 1);
}

// Phần 1: Ông Sáu (ở đây là Mẹ) đã biết từ trước truyện dù Chương 1 chưa có lượt nào.
#[test]
fn the_start_moves_before_the_story_so_a_turn_can_stand_there() {
    let d = Desk::new();
    let known = json!({"kind":"witness","place":BEFORE(),"from":[],
        "to":[{"subject":{"profile_id":d.me},"reaction":null}],
        "answer":null,"implication":null,"quote":""});
    let refused = json!({"proposition_id":d.pot,"turn":known});
    assert_eq!(d.code("prop_turn_create", refused), "input.invalid");
    let moved = json!({"seen":d.at(0, None),"place":BEFORE()});
    d.on("prop_start_set", moved.clone());
    // Gửi lại với chỗ cũ vẫn thành công vì đã ở đúng đích.
    d.on("prop_start_set", moved);
    let turn = d.set("prop_turn_create", json!({"turn":known}))["turn_id"].clone();
    assert_eq!(d.get()["start"], BEFORE());
    assert_eq!(d.ids()[0], turn);
    let table = d.on("prop_table_get", json!({}));
    assert_eq!(table["steps"][0]["turn_id"], turn);
    assert_eq!(table["steps"][0]["cells"][1]["verdict"], "known");

    let back = json!({"proposition_id":d.pot,"seen":BEFORE(),"place":d.at(0, None)});
    assert_eq!(d.code("prop_start_set", back.clone()), "conflict.state");
    d.on("prop_turn_remove", json!({"op_id":op(),"turn_id":turn}));
    d.ok("prop_start_set", back);
    assert_eq!(d.get()["start"], d.at(0, None));
    let empty = json!({"before_story":false,"chapter_id":null,"scene_id":null});
    let bad = json!({"proposition_id":d.pot,"seen":empty,"place":BEFORE()});
    assert_eq!(d.code("prop_start_set", bad), "input.invalid");
}
