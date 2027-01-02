//! Nghiệm thu P-E41: mọi lệnh Mệnh đề qua IPC thật, kèm gửi lại, công tắc, kho chỉ đọc.
use super::*;

/// Truyện có năm Chương, hai cảnh, và một mệnh đề «Ai làm vỡ chậu cây?» tạo bằng lệnh.
struct Desk {
    c: Case,
    lan: Uuid,
    me: Uuid,
    pot: Uuid,
}

impl Desk {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("data"), Some(folder));
        app.open_vault();
        let c = Case::story_in(app, root);
        let person = |title: &str| {
            let made = c.app.call(
                "wiki_profile_create",
                json!({"op_id":op(),"scope_id":c.story,"title":title,"type_codes":[]}),
            );
            id(&made["profile_id"])
        };
        let (lan, me) = (person("Lan"), person("Mẹ"));
        let mut desk = Self {
            c,
            lan,
            me,
            pot: Uuid::nil(),
        };
        desk.pot = id(&desk.ok("prop_create", desk.full())["proposition_id"]);
        desk
    }
    /// Thêm ngữ cảnh vào yêu cầu.
    fn send(&self, cmd: &str, mut req: Value) -> Result<Value, Value> {
        req["context_id"] = json!(self.c.context);
        self.c.app.invoke(cmd, req)
    }
    fn ok(&self, cmd: &str, req: Value) -> Value {
        self.send(cmd, req)
            .unwrap_or_else(|error| panic!("{cmd} failed: {error}"))
    }
    /// Gửi hai lần cùng `op_id`, cả hai phải thành công và cho cùng kết quả.
    fn twice(&self, cmd: &str, mut req: Value) -> Value {
        req["op_id"] = json!(op());
        let first = self.ok(cmd, req.clone());
        assert_eq!(self.ok(cmd, req), first, "{cmd}");
        first
    }
    fn code(&self, cmd: &str, mut req: Value) -> String {
        if req["op_id"].is_null() {
            req["op_id"] = json!(op());
        }
        let error = self.send(cmd, req).unwrap_err();
        error["code"].as_str().unwrap().to_owned()
    }
    fn on(&self, cmd: &str, mut req: Value) -> Value {
        req["proposition_id"] = json!(self.pot);
        self.ok(cmd, req)
    }
    /// Lệnh ghi trên mệnh đề mẫu, gửi hai lần.
    fn set(&self, cmd: &str, mut req: Value) -> Value {
        req["proposition_id"] = json!(self.pot);
        self.twice(cmd, req)
    }
    fn at(&self, chapter: usize, scene: Option<usize>) -> Value {
        json!({"before_story":false,"chapter_id":self.c.chapters[chapter],
            "scene_id":scene.map(|i| self.c.scenes[i])})
    }
    fn full(&self) -> Value {
        json!({"op_id":op(),"question":"Ai làm vỡ chậu cây?","note":"Nhớ hỏi Mẹ",
            "start":self.at(0, None),
            "answers":[{"text":"Dũng","is_final":true},{"text":"Mèo","is_final":false},
                {"profile_id":self.lan,"is_final":false}],
            "participants":[{"profile_id":self.lan,"role":"witness"}],
            "first_turn":{"turn_id":op(),"kind":"witness","place":self.at(1, Some(0)),"from":[],
                "to":[{"subject":{"profile_id":self.lan},"reaction":null}],
                "answer":null,"implication":null,"quote":""}})
    }
    fn get(&self) -> Value {
        self.on("prop_get", json!({}))["proposition"].clone()
    }
    fn answer(&self, index: usize) -> Value {
        self.get()["answers"][index]["answer_id"].clone()
    }
    /// Lan nói với Mẹ đáp án «Mèo».
    fn lie(&self, place: Value) -> Value {
        json!({"kind":"say","place":place,"from":[{"profile_id":self.lan}],
            "to":[{"subject":{"profile_id":self.me},"reaction":"believe"}],
            "answer":{"answer_id":self.answer(1),"negated":false},"implication":null,
            "quote":"Con mèo đấy"})
    }
    fn say(&self, place: Value) -> Value {
        self.set("prop_turn_create", json!({"turn":self.lie(place)}))["turn_id"].clone()
    }
    fn turns(&self) -> Vec<Value> {
        let read = self.on("prop_turn_list", json!({}));
        read["turns"].as_array().unwrap().clone()
    }
    fn ids(&self) -> Vec<Value> {
        self.turns().iter().map(|t| t["turn_id"].clone()).collect()
    }
    fn turn(&self, id: &Value) -> Value {
        let mut turns = self.turns().into_iter();
        turns.find(|t| t["turn_id"] == *id).unwrap()
    }
    fn list(&self, extra: Value) -> Vec<Value> {
        let read = self.ok("prop_list", extra);
        read["propositions"].as_array().unwrap().clone()
    }
    fn closing(&self) -> Value {
        self.on("prop_closing_get", json!({}))["closing"].clone()
    }
    fn reviews(&self) -> Vec<Value> {
        let page = self.c.app.call(
            "lib_review_list",
            json!({"state":"open","limit":200,"item_kinds":["turn_orphaned"]}),
        );
        page["items"].as_array().unwrap().clone()
    }
}

#[test]
fn the_goal_runs_through_real_commands() {
    let d = Desk::new();
    let lie = d.say(d.at(2, Some(1)));
    let table = d.on("prop_table_get", json!({}));
    assert_eq!(
        table["people"],
        json!([{"profile_id":d.lan},{"profile_id":d.me},{"profile_id":null}])
    );
    let step = &table["steps"][1];
    assert_eq!(step["turn_id"], lie);
    assert_eq!(step["statements"][0]["kind"], "lie");
    assert_eq!(step["cells"][0]["verdict"], "known");
    assert_eq!(step["cells"][1]["verdict"], "wrong");
    let place = json!({"chapter_id":d.c.chapters[2],"scene_id":null});
    let suggest = json!({"place":place,"count_reader":false,"count_lucky":true});
    let suggested = d.on("prop_closing_suggest", suggest);
    assert_eq!(
        suggested["suggestion"],
        json!({"state":"open","lacking":[{"subject":{"profile_id":d.me},"grade":"wrong"}]})
    );
    assert_eq!(d.closing(), Value::Null);
    let options = json!({"count_reader":true,"count_lucky":true});
    let close = json!({"at":place,"kind":"left_open","options":options});
    let closed = d.set("prop_close", close);
    assert_eq!(closed["current"]["placed"]["kind"], "left_open");
    assert_eq!(d.closing()["record"], closed["current"]);
    assert_eq!(d.closing()["still_wrong"], json!([{"profile_id":d.me}]));
    assert_eq!(d.set("prop_reopen", json!({}))["current"], Value::Null);
    assert_eq!(d.closing(), Value::Null);
}

#[test]
fn a_full_set_is_created_whole_or_not_at_all() {
    let d = Desk::new();
    let p = d.get();
    let texts = p["answers"].as_array().unwrap().iter();
    let texts: Vec<_> = texts
        .map(|a| (a["text"].clone(), a["is_final"].clone()))
        .collect();
    assert_eq!(
        json!(texts),
        json!([["Dũng", true], ["Mèo", false], ["Lan", false]])
    );
    assert_eq!(p["note"], "Nhớ hỏi Mẹ");
    assert_eq!(
        p["participants"],
        json!([{"profile_id":d.lan,"role":"witness"}])
    );
    // Lượt đầu trỏ đáp án thứ hai bằng số thứ tự; gửi lại cho cùng ID.
    let mut said = d.full();
    said["question"] = json!("Ai nói dối?");
    said["first_turn"] = json!({"turn_id":op(),"kind":"say","place":d.at(1, Some(0)),
        "from":[{"profile_id":d.lan}],
        "to":[{"subject":{"profile_id":d.me},"reaction":"doubt"}],
        "answer":{"index":1,"negated":true},"implication":null,"quote":"Không phải mèo"});
    let made = d.ok("prop_create", said.clone());
    assert_eq!(d.ok("prop_create", said.clone()), made);
    let turns = d.ok("prop_turn_list", made.clone())["turns"].clone();
    assert_eq!(turns[0]["answer"]["text"], "Mèo");
    assert_eq!(
        (&turns[0]["answer_negated"], &turns[0]["quote"]),
        (&json!(true), &json!("Không phải mèo"))
    );
    said["note"] = json!("Khác");
    assert_eq!(d.code("prop_create", said.clone()), "conflict.state");
    // Trùng câu hỏi thì biết mệnh đề nào đang có.
    let error = d.send("prop_create", d.full()).unwrap_err();
    assert_eq!(
        (&error["code"], &error["detail"]),
        (&json!("conflict.state"), &json!(d.pot))
    );
    // Lượt đầu sai: không có mệnh đề nào.
    let before = d.list(json!({})).len();
    for (path, bad) in [
        ("/first_turn/from", json!([])),
        ("/first_turn/answer/index", json!(3)),
        ("/answers/2/text", json!("thừa")),
        ("/start/before_story", json!(true)),
    ] {
        let mut req = said.clone();
        req["op_id"] = json!(op());
        req["question"] = json!("Câu mới?");
        req["first_turn"]["turn_id"] = json!(op());
        match req.pointer_mut(path) {
            Some(slot) => *slot = bad,
            None => req["answers"][2]["text"] = bad,
        }
        assert_eq!(d.code("prop_create", req), "input.invalid", "{path}");
    }
    assert_eq!(d.list(json!({})).len(), before);
}

#[test]
fn proposition_fields_and_people_are_set_and_reset() {
    let d = Desk::new();
    d.set(
        "prop_question_set",
        json!({"question":"Chậu cây vỡ vì ai?"}),
    );
    d.set("prop_note_set", json!({"note":"Dòng một\nDòng hai"}));
    let added = d.set("prop_answer_add", json!({"text":"Gió"}))["answer_id"].clone();
    let named = d.set("prop_answer_add", json!({"profile_id":d.me}))["answer_id"].clone();
    let both = json!({"proposition_id":d.pot,"text":"Gió","profile_id":d.me});
    assert_eq!(d.code("prop_answer_add", both), "input.invalid");
    let none = json!({"proposition_id":d.pot});
    assert_eq!(d.code("prop_answer_add", none), "input.invalid");
    d.set(
        "prop_answer_revise",
        json!({"answer_id":added,"text":"Gió bấc"}),
    );
    // Đổi A sang B trong một lượt; có ID sai thì tập cũ giữ nguyên.
    d.set("prop_answer_final_set", json!({"answer_ids":[added]}));
    let bad = json!({"proposition_id":d.pot,"answer_ids":[named,op()]});
    assert_eq!(d.code("prop_answer_final_set", bad), "input.invalid");
    let p = d.get();
    let answers = p["answers"].as_array().unwrap();
    let finals: Vec<_> = answers.iter().filter(|a| a["is_final"] == true).collect();
    assert_eq!(finals.len(), 1);
    assert_eq!(
        (&finals[0]["text"], &finals[0]["version"]),
        (&json!("Gió bấc"), &json!(2))
    );
    assert_eq!(
        (&p["question"], &p["note"]),
        (&json!("Chậu cây vỡ vì ai?"), &json!("Dòng một\nDòng hai"))
    );
    d.set("prop_answer_remove", json!({"answer_id":named}));
    d.say(d.at(1, None));
    let used = json!({"proposition_id":d.pot,"answer_id":d.answer(1)});
    assert_eq!(d.code("prop_answer_remove", used), "conflict.state");
    let asker = json!({"participant":{"profile_id":d.me,"role":"asker"}});
    d.set("prop_participant_add", asker.clone());
    assert_eq!(d.get()["participants"].as_array().unwrap().len(), 2);
    d.set("prop_participant_remove", asker);
    assert_eq!(d.get()["participants"].as_array().unwrap().len(), 1);
}

#[test]
fn turns_change_and_come_back() {
    let d = Desk::new();
    let first = d.ids()[0].clone();
    let turn = d.say(d.at(2, Some(1)));
    let mut changed = d.lie(d.at(2, Some(1)));
    changed["quote"] = json!("Chắc là mèo");
    d.set("prop_turn_update", json!({"turn_id":turn,"turn":changed}));
    d.set(
        "prop_turn_hidden_set",
        json!({"turn_id":turn,"hidden":true}),
    );
    d.set(
        "prop_answer_revise",
        json!({"answer_id":d.answer(1),"text":"Mèo mun"}),
    );
    let before = d.turn(&turn);
    assert_eq!(
        (&before["quote"], &before["hidden"]),
        (&json!("Chắc là mèo"), &json!(true))
    );
    let remove = json!({"op_id":op(),"proposition_id":d.pot,"turn_id":turn});
    let removed = d.ok("prop_turn_remove", remove.clone())["turn"].clone();
    assert_eq!(removed, before);
    assert_eq!(d.ok("prop_turn_remove", remove)["turn"], Value::Null);
    assert_eq!(d.ids(), std::slice::from_ref(&first));
    d.set("prop_turn_restore", json!({"turn":removed}));
    assert_eq!(d.turn(&turn), before);
    // Hai việc nữa cùng cảnh, đổi thứ tự.
    let more: Vec<_> = (0..2).map(|_| d.say(d.at(2, Some(1)))).collect();
    let place = d.turn(&turn)["stored_place"].clone();
    let order = json!([more[1], turn, more[0]]);
    d.set(
        "prop_turn_order_set",
        json!({"place":place,"turn_ids":order}),
    );
    assert_eq!(json!(d.ids()[1..]), order);
    let short = json!({"proposition_id":d.pot,"place":place,"turn_ids":[turn]});
    assert_eq!(d.code("prop_turn_order_set", short), "conflict.state");
}

/// Chương 2 có hai cảnh liền nhau, mỗi cảnh ba việc theo thứ tự tạo.
fn two_scenes() -> (Desk, [Value; 2], Vec<Value>) {
    let d = Desk::new();
    let first = d.at(1, Some(0));
    let later = d.next_scene(3, 5);
    let mut ids = d.ids();
    for (place, count) in [(&first, 2), (&later, 3)] {
        for _ in 0..count {
            ids.push(d.say(place.clone()));
        }
    }
    assert_eq!(d.ids(), ids);
    (d, [first, later], ids)
}
impl Desk {
    /// Tạo thêm một cảnh ở Chương 2 trên đoạn `p-viet`, trả chỗ của cảnh đó.
    fn next_scene(&self, start: u64, end: u64) -> Value {
        let doc = self.c.doc(self.c.chapters[1]);
        let mut request = self.c.scene_request(&doc, &self.c.revision(&doc));
        request["start"] = json!({"paragraph_id":"p-viet","offset":start});
        request["end"] = json!({"paragraph_id":"p-viet","offset":end});
        let mut place = self.at(1, None);
        let made = self.c.app.call("tl_scene_create_from_text", request);
        place["scene_id"] = made["scene_id"].clone();
        place
    }
    /// Đặt lại số của mọi việc, để mỗi ca bắt đầu từ cùng một kho.
    fn reset_sorts(&self, sorts: &[(Uuid, i64)]) {
        self.c.write(|tx| {
            for (turn, sort) in sorts {
                tx.execute(
                    "UPDATE prop_turns SET sort=?2 WHERE turn_id=?1",
                    (turn.as_bytes(), sort),
                )?;
            }
            Ok(())
        });
    }
    /// Thứ tự khi Timeline bật là `expected`. Khi tắt, việc `turn` vẫn đứng giữa đúng những việc
    /// đó, dù các việc khác có thể đã chen nhau từ trước.
    fn assert_stands(&self, turn: &Value, expected: &[Value], what: &str) {
        let [on, off] = self.both_orders();
        assert_eq!(on, expected, "{what}");
        let before = |order: &[Value]| {
            let at = order.iter().position(|id| id == turn).unwrap();
            let mut ids: Vec<_> = order[..at].iter().map(Value::to_string).collect();
            ids.sort();
            ids
        };
        assert_eq!(before(&off), before(&on), "timeline off, {what}");
    }
    /// Dời lượt như màn gửi: đủ bộ trường, chỗ mới, có hoặc không có `sort`.
    fn move_request(&self, turn: &Value, place: &Value, sort: Option<&Value>) -> Value {
        let old = self.turn(turn);
        let mut content = self.lie(place.clone());
        if old["kind"] == "witness" {
            for key in ["kind", "from", "to", "quote"] {
                content[key] = old[key].clone();
            }
            content["answer"] = Value::Null;
        }
        if let Some(sort) = sort {
            content["sort"] = sort.clone();
        }
        json!({"op_id":op(),"turn_id":turn,"turn":content})
    }
    fn move_to(&self, turn: &Value, place: &Value, sort: Option<&Value>) {
        self.set("prop_turn_update", self.move_request(turn, place, sort));
    }
    /// Thứ tự khi Timeline bật, rồi khi tắt.
    fn both_orders(&self) -> [Vec<Value>; 2] {
        let on = self.ids();
        self.c.switch("tl.lin", false);
        let off = self.ids();
        self.c.switch("tl.lin", true);
        [on, off]
    }
}

// Quyết định TL 31/12, điểm 1.
#[test]
fn the_stored_place_reorders_while_the_timeline_is_off() {
    let (d, [_, later], ids) = two_scenes();
    d.c.switch("tl.lin", false);
    let turn = d.turn(&ids[3]);
    assert_eq!(turn["place"]["scene_id"], Value::Null);
    assert_eq!(turn["stored_place"], later);
    assert_eq!(turn["sort"], 4);
    let order = json!([ids[5], ids[3], ids[4]]);
    let request = json!({"place":turn["stored_place"],"turn_ids":order});
    d.set("prop_turn_order_set", request);
    assert_eq!(json!(d.ids()[3..]), order);
    assert_eq!(d.ids()[..3], ids[..3]);
}

// Quyết định TL 31/12, điểm 2: Hoàn tác một lần dời, ở mọi vị trí và cả hai chiều.
#[test]
fn undoing_a_move_returns_to_the_same_position() {
    let (d, [first, later], ids) = two_scenes();
    for (i, turn) in ids.iter().enumerate() {
        let (from, to) = if i < 3 {
            (&first, &later)
        } else {
            (&later, &first)
        };
        let sort = d.turn(turn)["sort"].clone();
        d.move_to(turn, to, None);
        let mut moved = ids.clone();
        moved.remove(i);
        moved.insert(if i < 3 { 5 } else { 3 }, turn.clone());
        assert_eq!(d.both_orders(), [moved.clone(), moved], "move {i}");
        d.move_to(turn, from, Some(&sort));
        assert_eq!(d.both_orders(), [ids.clone(), ids.clone()], "undo {i}");
    }
}

// Duyệt vòng 1 #1576: tác giả quay lại thêm việc vào cảnh trước nên số của các cảnh chen nhau từ
// trước lúc dời. Mọi việc, dời tới mọi chỗ khác, rồi Hoàn tác.
#[test]
fn undoing_a_move_survives_turns_added_later_to_earlier_scenes() {
    let d = Desk::new();
    let places = [
        d.at(1, Some(0)),
        d.next_scene(3, 5),
        d.next_scene(5, 7),
        d.at(2, Some(1)),
    ];
    let mut scenes = [d.ids(), vec![], vec![], vec![]];
    for (scene, count) in [(0, 1), (1, 2), (2, 2), (0, 2), (1, 1), (3, 1)] {
        for _ in 0..count {
            scenes[scene].push(d.say(places[scene].clone()));
        }
    }
    let ids = scenes.concat();
    assert_eq!(d.ids(), ids);
    let sort_of = |turn: &Value| d.turn(turn)["sort"].clone();
    let sorts: Vec<_> = ids
        .iter()
        .map(|turn| (id(turn), sort_of(turn).as_i64().unwrap()))
        .collect();
    for (from, turns) in scenes.iter().enumerate() {
        for (i, turn) in turns.iter().enumerate() {
            for to in (0..places.len()).filter(|to| *to != from) {
                d.reset_sorts(&sorts);
                let what = format!("scene {from}, turn {i}, to {to}");
                let sort = sort_of(turn);
                d.move_to(turn, &places[to], None);
                let mut moved = scenes.clone();
                moved[from].remove(i);
                moved[to].push(turn.clone());
                d.assert_stands(turn, &moved.concat(), &format!("move {what}"));
                let undo = d.move_request(turn, &places[from], Some(&sort));
                d.on("prop_turn_update", undo.clone());
                d.assert_stands(turn, &ids, &format!("undo {what}"));
                // Gửi lại thì lưu đúng `sort` cũ, thứ tự khi Timeline bật không đổi.
                d.on("prop_turn_update", undo);
                assert_eq!(d.ids(), ids, "resent undo {what}");
            }
        }
    }
}

// Quyết định TL 31/12, điểm 3.
#[test]
fn a_turn_moved_into_a_scene_stays_there_when_the_timeline_goes_off() {
    let (d, [first, _], ids) = two_scenes();
    // Hai việc: việc đầu chỉ trùng số với cảnh sau, việc thứ hai chắc chắn vượt qua.
    let guests = [(); 2].map(|()| d.say(d.at(2, Some(1))));
    let mut expected = ids;
    for (i, guest) in guests.into_iter().enumerate() {
        d.move_to(&guest, &first, None);
        expected.insert(3 + i, guest);
    }
    assert_eq!(d.both_orders(), [expected.clone(), expected]);
}

#[test]
fn undo_reopens_after_a_resent_close() {
    let d = Desk::new();
    let options = json!({"count_reader":true,"count_lucky":true});
    let at = json!({"chapter_id":d.c.chapters[1],"scene_id":d.c.scenes[0]});
    let request = json!({"at":at,"kind":"irrelevant","options":options});
    let previous = d.closing();
    let seen = d.set("prop_close", request)["current"].clone();
    let undo = json!({"previous":previous,"seen":seen});
    assert_eq!(d.set("prop_closing_restore", undo)["current"], Value::Null);
    assert_eq!(d.get()["closed"], false);
    // Giữ đóng sau khi đáp án cuối đổi, rồi Hoàn tác.
    let request = json!({"at":at,"kind":"left_open","options":options});
    let closed = d.set("prop_close", request)["current"].clone();
    d.set("prop_answer_final_set", json!({"answer_ids":[d.answer(1)]}));
    assert_eq!(d.closing()["reopen"], json!(["final_changed"]));
    let kept = d.set("prop_closing_keep", json!({}))["current"].clone();
    assert_eq!(d.closing()["reopen"], json!([]));
    let undo = json!({"previous":closed,"seen":kept});
    assert_eq!(d.set("prop_closing_restore", undo)["current"], closed);
    // Mở lại rồi Hoàn tác.
    d.set("prop_reopen", json!({}));
    let undo = json!({"previous":closed,"seen":null});
    assert_eq!(d.set("prop_closing_restore", undo)["current"], closed);
}

#[test]
fn the_list_carries_the_summary_and_the_reading_place() {
    let d = Desk::new();
    let lie = d.say(d.at(2, Some(1)));
    let row = &d.list(json!({}))[0];
    assert_eq!(row["speakers"], json!([{"profile_id":d.lan}]));
    assert_eq!(row["people"].as_array().unwrap().len(), 2);
    assert_eq!(row["turn_count"], 2);
    assert_eq!(
        row["chapter_ids"],
        json!([d.c.chapters[1], d.c.chapters[2]])
    );
    assert_eq!(row["latest_turn"]["turn_id"], lie);
    let standing = json!({"subject":{"profile_id":d.me},"standing":"wrong"});
    let early = json!({"chapter_id":null,"scene_id":d.c.scenes[0]});
    assert_eq!(d.list(json!({"standing":standing})).len(), 1);
    assert!(d.list(json!({"standing":standing,"at":early})).is_empty());
    assert!(d.list(json!({"closed":true})).is_empty());
    assert!(d.list(json!({"profile_id":d.me})).is_empty());
    assert_eq!(d.list(json!({"chapter_id":d.c.chapters[0]})).len(), 1);
}

#[test]
fn an_earlier_place_moves_the_start_and_comes_back_after_its_turn() {
    // Nghiệm thu P-F34 hàng 13, 13b: dời chỗ bắt đầu rồi ghi việc; Hoàn tác gỡ việc trước, rồi trả chỗ bắt đầu.
    let d = Desk::new();
    let mut late = d.full();
    late["question"] = json!("Ai giết ông Bảy?");
    late["start"] = d.at(3, None);
    late["first_turn"] = Value::Null;
    late["op_id"] = json!(op());
    let late = d.ok("prop_create", late)["proposition_id"].clone();
    let (early, start) = (d.at(1, None), d.at(3, None));
    let turn = json!({"kind":"witness","place":early,"from":[],
        "to":[{"subject":{"profile_id":d.lan},"reaction":null}],
        "answer":null,"implication":null,"quote":""});
    let add = json!({"op_id":op(),"proposition_id":late,"turn":turn});
    assert!(d.send("prop_turn_create", add.clone()).is_err());
    let there = json!({"proposition_id":late,"seen":start,"place":early});
    let back = json!({"proposition_id":late,"seen":early,"place":start});
    // Gửi lại không cần `op_id`.
    d.ok("prop_start_set", there.clone());
    d.ok("prop_start_set", there);
    let id = d.ok("prop_turn_create", add)["turn_id"].clone();
    assert_eq!(d.code("prop_start_set", back.clone()), "conflict.state");
    let gone = json!({"op_id":op(),"proposition_id":late,"turn_id":id});
    d.ok("prop_turn_remove", gone.clone());
    // Gỡ một lượt không còn, như khi không rõ lượt tạo đã vào kho chưa: vẫn thành công.
    d.ok("prop_turn_remove", gone);
    d.ok("prop_start_set", back);
    let now = d.ok("prop_get", json!({"proposition_id":late}));
    assert_eq!(now["proposition"]["start"], start);
}

#[test]
fn losing_a_scene_reaches_the_turns_and_the_named_review() {
    let d = Desk::new();
    let turn = d.say(d.at(2, Some(1)));
    let scene = json!({"op_id":op(),"scene_id":d.c.scenes[1]});
    d.ok("tl_scene_archive", scene.clone());
    assert_eq!(d.turn(&turn)["orphan_code"], "scene_deleted");
    let open = d.reviews();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["target_title"], "Ai làm vỡ chậu cây?", "{open:?}");
    d.twice(
        "prop_orphan_hidden_set",
        json!({"turn_id":turn,"hidden":true}),
    );
    assert!(d.reviews().is_empty());
    d.twice(
        "prop_orphan_hidden_set",
        json!({"turn_id":turn,"hidden":false}),
    );
    // Xóa lượt mất cảnh thì việc đóng, Hoàn tác thì việc về.
    let request = json!({"op_id":op(),"proposition_id":d.pot,"turn_id":turn});
    let removed = d.ok("prop_turn_remove", request)["turn"].clone();
    assert!(d.reviews().is_empty());
    d.set("prop_turn_restore", json!({"turn":removed}));
    assert_eq!(d.reviews().len(), 1);
    let mut back = scene;
    back["op_id"] = json!(op());
    d.ok("tl_scene_restore", back);
    assert_eq!(d.turn(&turn)["orphan_code"], "none");
    assert!(d.reviews().is_empty());
}

#[test]
fn an_archived_proposition_has_a_name_and_returns() {
    let d = Desk::new();
    d.set("prop_archive", json!({}));
    assert!(d.list(json!({})).is_empty());
    assert_eq!(d.get()["question"], "Ai làm vỡ chậu cây?");
    let page = d.c.app.call("vault_archive_list", json!({"limit":50}));
    let text = page.to_string();
    assert!(text.contains("Ai làm vỡ chậu cây?"), "{text}");
    d.set("prop_restore", json!({}));
    assert_eq!(d.list(json!({})).len(), 1);
}

/// Mọi lệnh ghi với yêu cầu đúng dạng.
fn writes(d: &Desk) -> Vec<(&'static str, Value)> {
    let turn = d.ids()[0].clone();
    let answer = d.answer(1);
    let who = json!({"profile_id":d.lan,"role":"asker"});
    let at = json!({"chapter_id":d.c.chapters[1],"scene_id":null});
    let options = json!({"count_reader":true,"count_lucky":true});
    let mut full = d.full();
    full["question"] = json!("Câu nữa?");
    vec![
        ("prop_create", full),
        ("prop_question_set", json!({"question":"Khác?"})),
        (
            "prop_start_set",
            json!({"seen":d.at(1, None),"place":d.at(2, None)}),
        ),
        ("prop_note_set", json!({"note":"x"})),
        ("prop_archive", json!({})),
        ("prop_restore", json!({})),
        ("prop_answer_add", json!({"text":"x"})),
        ("prop_answer_revise", json!({"answer_id":answer,"text":"x"})),
        ("prop_answer_final_set", json!({"answer_ids":[]})),
        ("prop_answer_remove", json!({"answer_id":answer})),
        ("prop_participant_add", json!({"participant":who})),
        ("prop_participant_remove", json!({"participant":who})),
        ("prop_turn_create", json!({"turn":d.lie(d.at(1, None))})),
        (
            "prop_turn_update",
            json!({"turn_id":turn,"turn":d.lie(d.at(1, None))}),
        ),
        ("prop_turn_remove", json!({"turn_id":turn})),
        ("prop_turn_restore", json!({"turn":d.turn(&turn)})),
        (
            "prop_turn_hidden_set",
            json!({"turn_id":turn,"hidden":true}),
        ),
        (
            "prop_orphan_hidden_set",
            json!({"turn_id":turn,"hidden":true}),
        ),
        (
            "prop_turn_order_set",
            json!({"place":d.turn(&turn)["stored_place"],"turn_ids":[turn]}),
        ),
        (
            "prop_close",
            json!({"at":at,"kind":"left_open","options":options}),
        ),
        ("prop_reopen", json!({})),
        ("prop_closing_keep", json!({})),
        ("prop_closing_restore", json!({"previous":null,"seen":null})),
    ]
}
fn refuse_writes(d: &Desk, writes: Vec<(&'static str, Value)>, code: &str) {
    for (cmd, mut req) in writes {
        req["proposition_id"] = json!(d.pot);
        assert_eq!(d.code(cmd, req), code, "{cmd}");
    }
}
/// Mọi lệnh đọc, để so trước và sau.
fn reads(d: &Desk) -> Vec<Value> {
    let place = json!({"chapter_id":d.c.chapters[2],"scene_id":null});
    let suggest = json!({"place":place,"count_reader":true,"count_lucky":true});
    let mut read: Vec<_> = [
        "prop_get",
        "prop_turn_list",
        "prop_table_get",
        "prop_closing_get",
    ]
    .map(|cmd| d.on(cmd, json!({})))
    .into();
    read.push(d.on("prop_closing_suggest", suggest));
    read.push(json!(d.list(json!({}))));
    read
}

#[test]
fn switched_off_features_stop_writes_and_keep_reads() {
    let d = Desk::new();
    let (writes, before) = (writes(&d), reads(&d));
    for feature in ["wiki.prop", "wiki.prof"] {
        d.c.switch(feature, false);
        refuse_writes(&d, writes.clone(), "module.off");
        assert_eq!(reads(&d), before, "{feature}");
        d.c.switch(feature, true);
    }
}

#[test]
fn chapter_turns_work_while_the_timeline_is_off() {
    let d = Desk::new();
    let scene = d.ids()[0].clone();
    d.c.switch("tl.lin", false);
    assert_eq!(d.turn(&scene)["place"]["scene_id"], Value::Null);
    let turn = d.say(d.at(1, None));
    assert_eq!(d.ids(), [scene.clone(), turn.clone()]);
    let refused = json!({"proposition_id":d.pot,"turn":d.lie(d.at(2, Some(1)))});
    assert_eq!(d.code("prop_turn_create", refused), "module.off");
    // Xóa lượt ở cảnh rồi Hoàn tác khi Timeline tắt: bật lại thì cảnh vẫn còn.
    let request = json!({"op_id":op(),"proposition_id":d.pot,"turn_id":scene});
    let removed = d.ok("prop_turn_remove", request)["turn"].clone();
    d.set("prop_turn_restore", json!({"turn":removed}));
    reads(&d);
    d.c.switch("tl.lin", true);
    assert_eq!(d.turn(&scene)["place"]["scene_id"], json!(d.c.scenes[0]));
}

#[test]
fn a_read_only_vault_reads_and_refuses_writes() {
    let d = Desk::new();
    d.say(d.at(2, Some(1)));
    let (writes, before) = (writes(&d), reads(&d));
    d.c.sql(
        "INSERT INTO vault_capabilities(capability_key, owner_part, format_version, need_to_write,
             first_app_version, added_utc_ms) VALUES('test.unknown', 'test', 1, 1, '9.0.0', 1)",
    );
    d.c.app.state().close_vault();
    d.c.app.open_vault();
    assert!(d.c.vault().is_read_only());
    assert_eq!(reads(&d), before);
    refuse_writes(&d, writes, "vault.read_only");
}

/// Bảng 100 người, 200 lượt đi trọn qua IPC.
#[test]
fn a_large_table_is_read_through_ipc() {
    let d = Desk::new();
    let context = d.c.context;
    let pot = d.pot;
    d.c.write(|tx| {
        let mut people = vec![];
        for _ in 0..100 {
            let id = Uuid::new_v4();
            tx.execute(
                "INSERT INTO objects(object_id, kind, owner_part, owner_scope_id, created_utc_ms,
                     updated_utc_ms)
                 SELECT ?1, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms
                 FROM objects WHERE object_id=?2",
                rusqlite::params![id.as_bytes(), d.lan.as_bytes()],
            )?;
            people.push(id);
        }
        for n in 0..199_usize {
            let turn = Uuid::new_v4();
            tx.execute(
                "INSERT INTO prop_turns(turn_id, context_id, proposition_id, turn_kind, chapter_id, sort)
                 VALUES(?1, ?2, ?3, 'evidence', ?4, ?5)",
                rusqlite::params![turn.as_bytes(), context.to_bytes(), pot.as_bytes(),
                    d.c.chapters[3].as_bytes(), n as i64 + 10],
            )?;
            tx.execute(
                "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, is_reader, role_code)
                 VALUES(?1, ?2, 'wiki_profile', 0, 'to')",
                rusqlite::params![turn.as_bytes(), people[n % 100].as_bytes()],
            )?;
        }
        Ok(())
    });
    let table = d.on("prop_table_get", json!({}));
    assert_eq!(table["steps"].as_array().unwrap().len(), 200);
    assert_eq!(table["people"].as_array().unwrap().len(), 102);
}

// Nghiệm thu P-E42: hộp cất Chương hỏi trước số lượt, rồi cất và ẩn trong một giao dịch.
#[test]
fn archiving_a_chapter_can_hide_its_turns() {
    let d = Desk::new();
    let chapter = d.c.chapters[2];
    let (shown, off) = (d.say(d.at(2, Some(1))), d.say(d.at(2, None)));
    d.set("prop_turn_hidden_set", json!({"turn_id":off,"hidden":true}));
    let count = |req: Value| d.ok("prop_chapter_turns_count", req);
    assert_eq!(
        count(json!({"chapter_id":chapter})),
        json!({"turn_count":2,"review_count":1})
    );
    assert_eq!(
        count(json!({"chapter_id":d.c.chapters[0]})),
        json!({"turn_count":0,"review_count":0})
    );
    for bad in [
        json!({}),
        json!({"chapter_id":chapter,"volume_id":d.c.volume}),
    ] {
        assert_eq!(d.code("prop_chapter_turns_count", bad), "input.invalid");
    }
    let hidden = |turn: &Value| {
        let turn = d.turn(turn);
        (turn["orphan_code"].clone(), turn["orphan_hidden"].clone())
    };
    for (choice, hides, reviews) in [
        (json!(true), true, 0),
        (json!(false), false, 1),
        // Trống thì theo thiết lập của Truyện, mặc định là không ẩn.
        (Value::Null, false, 1),
    ] {
        let mut request = d.c.archive(chapter);
        if !choice.is_null() {
            request["hide_turns"] = choice.clone();
        }
        d.c.twice("vault_archive", request);
        assert_eq!(
            hidden(&shown),
            (json!("chapter_archived"), json!(hides)),
            "{choice}"
        );
        assert_eq!(d.reviews().len(), reviews, "{choice}");
        // Một Hoàn tác trả cả Chương lẫn lượt.
        d.c.twice("vault_restore", d.c.restore(chapter));
        assert_eq!(hidden(&shown), (json!("none"), json!(false)), "{choice}");
        assert!(d.reviews().is_empty(), "{choice}");
    }
    // Công cụ tắt thì không hỏi.
    d.c.switch("wiki.prop", false);
    assert_eq!(
        count(json!({"chapter_id":chapter})),
        json!({"turn_count":0,"review_count":0})
    );
}

// Nghiệm thu P-E42: cất Quyển có 40 lượt, chọn ẩn, rồi khôi phục thì các lượt hiện lại.
#[test]
fn archiving_a_volume_can_hide_its_turns() {
    let d = Desk::new();
    for i in 0..40 {
        d.say(d.at(2 + i % 3, None));
    }
    assert_eq!(
        d.ok("prop_chapter_turns_count", json!({"volume_id":d.c.volume})),
        json!({"turn_count":40,"review_count":40})
    );
    let lost = || {
        let turns = d.turns();
        let count = |key: &str, value: Value| turns.iter().filter(|t| t[key] == value).count();
        (
            count("orphan_code", json!("chapter_archived")),
            count("orphan_hidden", json!(true)),
        )
    };
    let mut request = d.c.delete_volume("archive");
    request["hide_turns"] = json!(true);
    d.c.twice("lib_volume_delete", request);
    assert_eq!(lost(), (40, 40));
    assert!(d.reviews().is_empty());
    d.c.twice("vault_restore", d.c.restore(d.c.volume));
    assert_eq!(lost(), (0, 0));
    assert!(d.reviews().is_empty());
}

// Cùng tệp mẫu với cầu mẫu (`sample-propositions.test.js`), để màn chạy đúng trên cầu mẫu cũng đúng
// trên kho thật.
#[test]
fn the_sample_bridge_steps_answer_the_same_here() {
    run_steps(include_str!(
        "../../../../app/tests/fixtures/p-e42/proposition-steps.json"
    ));
}

// Nghiệm thu P-F34: các lệnh sửa mệnh đề đã tạo, và dời chỗ bắt đầu.
#[test]
fn the_sample_bridge_edit_steps_answer_the_same_here() {
    run_steps(include_str!(
        "../../../../app/tests/fixtures/p-f34/proposition-edit-steps.json"
    ));
}

fn run_steps(file: &str) {
    use crate::tests::idea::draft_moves::{assert_matches, real};
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
    let c = Case {
        story: StoryId(id(&story)),
        context: ContextId(id(&context)),
        volume: Uuid::nil(),
        chapters: vec![],
        scenes: vec![],
        app,
        root,
    };
    for feature in FEATURES {
        c.switch(feature, true);
    }
    let file: Value = serde_json::from_str(file).unwrap();
    let mut ids = std::collections::HashMap::from([
        ("@story".to_owned(), story),
        ("@context".to_owned(), context),
    ]);
    for (index, step) in file["steps"].as_array().unwrap().iter().enumerate() {
        let command = step["command"].as_str().unwrap();
        let place = format!("step {index}: {command}");
        let answer = c.app.invoke(command, real(&step["req"], &mut ids));
        let error = answer.as_ref().err().map(|error| &error["code"]);
        assert_eq!(error, step.get("error"), "{place}: {answer:?}");
        for (name, field) in step["save"].as_object().into_iter().flatten() {
            let saved = answer.as_ref().unwrap()[field.as_str().unwrap()].clone();
            ids.insert(name.clone(), saved);
        }
        if let Some(expected) = step.get("expect") {
            assert_matches(answer.as_ref().ok(), &real(expected, &mut ids), &place);
        }
    }
}
