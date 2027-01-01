//! Nghiệm thu P-E63 qua IPC thật: Sự kiện và mốc gốc, gửi lại, Hoàn tác, công tắc, kho chỉ đọc.
use super::*;

impl Case {
    fn on_story(&self, more: Value) -> Value {
        let mut request = json!({"op_id":op(),"context_id":self.context});
        for (key, value) in more.as_object().unwrap() {
            request[key] = value.clone();
        }
        request
    }
    fn event(&self, title: &str) -> Value {
        self.app
            .call("cal_event_create", self.on_story(json!({"title":title})))["event_id"]
            .clone()
    }
    /// Gọi hai lần cùng `op_id`, hai lượt phải trả cùng kết quả.
    fn resent(&self, command: &str, request: Value) -> Value {
        let first = self.app.call(command, request.clone());
        assert_eq!(self.app.call(command, request), first, "{command}");
        first
    }
    fn list_in(&self, archived: bool) -> Value {
        let request = json!({"context_id":self.context,"archived":archived});
        self.app.call("cal_event_list", request)
    }
    fn events(&self) -> Value {
        self.list_in(false)
    }
    /// Một sự kiện trong danh sách đang dùng.
    fn seen(&self, event: &Value) -> Value {
        let list = self.events();
        ["timed", "untimed"]
            .iter()
            .flat_map(|part| list[part].as_array().unwrap())
            .find(|item| &item["event_id"] == event)
            .unwrap()
            .clone()
    }
    fn time_request(&self, event: &Value, time: Value) -> Value {
        self.on_story(json!({"event_id":event,"time":time}))
    }
    fn order_request(&self, left: &Value, order: Value, right: &Value) -> Value {
        self.on_story(json!({"left_event_id":left,"order":order,"right_event_id":right}))
    }
    fn conflict(&self, left: &Value, right: &Value) -> Value {
        self.app.call(
            "cal_event_conflict_get",
            json!({"context_id":self.context,"left_event_id":left,"right_event_id":right}),
        )["conflict"]
            .clone()
    }
    fn origins(&self) -> Value {
        self.app
            .call("cal_origin_get", json!({"story_id":self.story}))
    }
    /// Đặt lại đúng ba trường đã đọc.
    fn origin_request(&self, origins: &Value) -> Value {
        let mut request = origins.clone();
        request["op_id"] = json!(op());
        request["story_id"] = json!(self.story);
        request
    }
    /// Đóng hẳn app rồi mở lại trên cùng dữ liệu.
    fn restart(self) -> Self {
        let Self {
            app,
            story,
            context,
            volume,
            chapters,
            scenes,
            root,
        } = self;
        drop(app);
        let app = Harness::with_picker(&root.path().join("data"), None);
        assert_eq!(app.open_vault()["status"], "opened");
        Self {
            app,
            story,
            context,
            volume,
            chapters,
            scenes,
            root,
        }
    }
    /// Mọi lệnh ghi của Sự kiện và mốc gốc trên hai sự kiện đang dùng.
    fn writes(&self, event: &Value, other: &Value) -> Vec<(&'static str, Value)> {
        let scene = json!({"event_id":event,"scene_id":self.scenes[1]});
        vec![
            ("cal_event_create", self.on_story(json!({"title":"Mới"}))),
            (
                "cal_event_update",
                self.on_story(json!({"event_id":event,"title":"Đổi"})),
            ),
            (
                "cal_event_archive",
                self.on_story(json!({"event_id":event})),
            ),
            (
                "cal_event_restore",
                self.on_story(json!({"event_id":event})),
            ),
            (
                "cal_event_time_set",
                self.time_request(event, json!({"start":["w", 1]})),
            ),
            (
                "cal_event_order_set",
                self.order_request(event, json!("same"), other),
            ),
            ("cal_event_scene_link", self.on_story(scene.clone())),
            ("cal_event_scene_unlink", self.on_story(scene)),
            (
                "cal_origin_set",
                self.origin_request(&json!({"gap_threshold_min":5})),
            ),
        ]
    }
}

fn field(error: &Value) -> (&str, &str) {
    let field = &error["fields"][0];
    (
        field["field"].as_str().unwrap(),
        field["reason_key"].as_str().unwrap(),
    )
}

// Nghiệm thu P-E63: Mục tiêu. Lưu trữ, đóng app, mở lại rồi lấy lại đủ giờ, thứ tự, cảnh kể.
#[test]
fn an_archived_event_comes_back_whole_after_a_restart() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let leaving = c.event("Hạnh rời làng");
    let request = c.on_story(json!({"title":"  Đêm nước lớn ","summary":"Nước tràn đê"}));
    let flood = c.resent("cal_event_create", request.clone())["event_id"].clone();
    assert_eq!(flood, request["op_id"]);
    let mut other = request;
    other["title"] = json!("Đêm khác");
    assert_eq!(c.fail("cal_event_create", other)["code"], "conflict.state");

    let time = json!({"start":at(&calendar, 10),"end":["w", 15060.5]});
    assert_eq!(
        c.resent("cal_event_time_set", c.time_request(&flood, time)),
        // Chỉ nhập tới giờ thì lõi trả kèm độ dài một giờ (P-G84).
        json!({"start_world_min":15000.0,"end_world_min":15060.5,"start_length_min":60.0})
    );
    let scene = c.scenes[0];
    let link = c.on_story(json!({"event_id":flood,"scene_id":scene}));
    c.resent("cal_event_scene_link", link);
    c.resent(
        "cal_event_order_set",
        c.order_request(&flood, json!("after"), &leaving),
    );
    let before = c.seen(&flood);
    assert_eq!(
        before,
        json!({"event_id":flood,"title":"Đêm nước lớn","summary":"Nước tràn đê",
            "start_world_min":15000.0,"end_world_min":15060.5,"start_length_min":60.0,
            "told_in":[scene],
            "relations":[{"order":"after","event_id":leaving}],"before_story":null})
    );
    assert_eq!(c.events()["untimed"][0]["event_id"], leaving);

    c.resent("cal_event_archive", c.on_story(json!({"event_id":flood})));
    let c = c.restart();
    assert_eq!(c.events()["timed"], json!([]));
    let archived = c.list_in(true);
    assert_eq!(archived["untimed"], json!([]));
    assert_eq!(archived["timed"][0]["event_id"], flood);
    assert_eq!(archived["timed"][0]["relations"], json!([]));
    c.resent("cal_event_restore", c.on_story(json!({"event_id":flood})));
    assert_eq!(c.seen(&flood), before);
    assert_eq!(c.list_in(true)["timed"], json!([]));
}

// Nghiệm thu P-E63: đổi tên, giờ, thứ tự, cảnh kể rồi Hoàn tác bằng danh sách đọc trước khi ghi.
#[test]
fn event_edits_are_undone_from_the_list_read_before() {
    let c = written_story();
    let (early, late) = (c.event("Sớm"), c.event("Muộn"));
    let scene = json!({"event_id":early,"scene_id":c.scenes[0]});
    let time = json!({"start":["w", 0.1 + 0.2],"end":null});
    c.app
        .call("cal_event_time_set", c.time_request(&early, time));
    c.app.call(
        "cal_event_order_set",
        c.order_request(&early, json!("before"), &late),
    );
    let (before, late_before) = (c.seen(&early), c.seen(&late));

    c.resent(
        "cal_event_update",
        c.on_story(json!({"event_id":early,"title":"Tên mới","summary":"Thêm"})),
    );
    let moved = json!({"start":["w", 7],"end":["w", 9]});
    c.resent("cal_event_time_set", c.time_request(&early, moved));
    let timed = c.time_request(&late, json!({"start":["w", 3]}));
    c.resent("cal_event_time_set", timed);
    let same = c.order_request(&early, json!("same"), &late);
    c.resent("cal_event_order_set", same);
    c.resent("cal_event_scene_link", c.on_story(scene.clone()));
    let changed = c.seen(&early);
    assert_eq!(changed["title"], "Tên mới");
    assert_eq!(changed["end_world_min"], 9.0);
    assert_eq!(changed["relations"][0]["order"], "same");
    assert_eq!(changed["told_in"], json!([c.scenes[0]]));

    let title = json!({"event_id":early,"title":before["title"],"summary":before["summary"]});
    c.app.call("cal_event_update", c.on_story(title));
    let time = json!({"start":["w", before["start_world_min"]]});
    c.app
        .call("cal_event_time_set", c.time_request(&early, time));
    let cleared = c.resent("cal_event_time_set", c.time_request(&late, Value::Null));
    assert_eq!(cleared["start_world_min"], Value::Null);
    let order = before["relations"][0]["order"].clone();
    c.app
        .call("cal_event_order_set", c.order_request(&early, order, &late));
    c.resent("cal_event_scene_unlink", c.on_story(scene));
    assert_eq!((c.seen(&early), c.seen(&late)), (before, late_before));

    let unset = c.order_request(&late, Value::Null, &early);
    c.resent("cal_event_order_set", unset);
    assert_eq!(c.seen(&early)["relations"], json!([]));
}

// Nghiệm thu P-E63: cặp trái giờ kèm đường đi; «cùng lúc» đọc hai chiều, «trước» đọc một chiều.
#[test]
fn a_conflict_is_read_with_its_path() {
    let c = written_story();
    let [a, b, d] = ["A", "B", "D"].map(|title| c.event(title));
    for (event, minute) in [(&a, 30), (&d, 10)] {
        let time = json!({"start":["w", minute]});
        c.app
            .call("cal_event_time_set", c.time_request(event, time));
    }
    c.app.call(
        "cal_event_order_set",
        c.order_request(&a, json!("before"), &b),
    );
    let same = c.order_request(&b, json!("same"), &d);
    c.app.call("cal_event_order_set", same);
    let list = c.events();
    assert_eq!(
        list["conflicts"],
        json!([{"left_event_id":a,"right_event_id":d,"order":"before"}])
    );
    assert_eq!(list["total_conflicts"], 1);
    assert_eq!(
        c.conflict(&a, &d),
        json!({"order":"before","path":[a, b, d]})
    );
    assert_eq!(c.conflict(&d, &a), Value::Null);
    assert_eq!(c.conflict(&a, &b), Value::Null);

    let error = c.fail(
        "cal_event_order_set",
        c.order_request(&d, json!("before"), &a),
    );
    assert_eq!(field(&error), ("right_event_id", "cycle"));
    assert!(
        error["detail"]
            .as_str()
            .unwrap()
            .contains(b.as_str().unwrap())
    );

    c.app
        .call("cal_event_order_set", c.order_request(&a, Value::Null, &b));
    c.app.call(
        "cal_event_order_set",
        c.order_request(&a, json!("same"), &b),
    );
    assert_eq!(c.events()["conflicts"][0]["order"], "same");
    assert_eq!(c.conflict(&a, &d), json!({"order":"same","path":[a, b, d]}));
    assert_eq!(c.conflict(&d, &a), json!({"order":"same","path":[d, b, a]}));
    let time = json!({"start":["w", 10],"end":["w", 30]});
    c.app.call("cal_event_time_set", c.time_request(&d, time));
    assert_eq!(c.conflict(&a, &d), Value::Null);
    let missing = json!({"context_id":op(),"left_event_id":a,"right_event_id":d});
    let error = c.fail("cal_event_conflict_get", missing);
    assert_eq!(error["code"], "notfound.object");
}

// Nghiệm thu P-E63: mốc gốc và ngưỡng, Hoàn tác bằng đúng kết quả đọc trước, xét lại giờ cảnh.
#[test]
fn origins_are_undone_from_what_was_read() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let empty = json!({"world_start":null,"narrator":null,"gap_threshold_min":null});
    assert_eq!(c.origins(), empty);
    let event = c.event("Đêm nước lớn");
    let time = json!({"start":["w", 15000]});
    c.app
        .call("cal_event_time_set", c.time_request(&event, time));

    let first = json!({"world_start":["w", -0.5],"narrator":at(&calendar, 10),
        "gap_threshold_min":1440.5});
    c.resent("cal_origin_set", c.origin_request(&first));
    let saved = c.origins();
    assert_eq!(
        saved,
        json!({"world_start":["w", -0.5],"narrator":["w", 15000],"narrator_length_min":60.0,
            "gap_threshold_min":1440.5})
    );
    // Mốc truyện chỉ nhập tới giờ, sự kiện ở ngay phút đầu của giờ đó: chưa rõ (P-G84).
    assert_eq!(c.seen(&event)["before_story"], Value::Null);

    // Đổi lịch rồi Hoàn tác: mốc theo phút nên về đúng chỗ cũ, không quy đổi lại.
    c.hours_per_day(&calendar, 20.);
    let second = json!({"world_start":null,"narrator":["w", 15001],"gap_threshold_min":60});
    c.resent("cal_origin_set", c.origin_request(&second));
    assert_eq!(c.seen(&event)["before_story"], true);
    c.resent("cal_origin_set", c.origin_request(&saved));
    assert_eq!(c.origins(), saved);
    c.app.call("cal_origin_set", c.origin_request(&empty));
    assert_eq!(c.origins(), empty);

    // Ngưỡng đi qua cổng đọc Timeline thật: hai cảnh cách 720 phút.
    c.set_time(c.scenes[0], json!(["w", 0]));
    c.set_time(c.scenes[1], json!(["w", 720]));
    assert_eq!(c.open_in("m05_cal"), 0);
    let narrow = json!({"world_start":null,"narrator":null,"gap_threshold_min":60});
    c.app.call("cal_origin_set", c.origin_request(&narrow));
    assert_eq!(c.time(c.scenes[0])["end_reason"], "next_too_far");
    assert_eq!(c.open_in("m05_cal"), 1);
    c.app.call("cal_origin_set", c.origin_request(&empty));
    assert_eq!(c.open_in("m05_cal"), 0);
}

// Nghiệm thu P-G84: ca 1, 11 qua IPC. Chỉ biết năm thì nhớ là chỉ biết năm, Hoàn tác về đúng thế.
#[test]
fn an_event_known_only_by_year_stays_so_after_undo() {
    let c = written_story();
    let calendar = c.calendar("greg");
    let year = json!(["at", calendar, {"nam":812}]);
    let dyke = c.event("Vỡ đê");
    let set = c.time_request(&dyke, json!({"start":year,"end":year}));
    let saved = c.resent("cal_event_time_set", set);
    assert_eq!(saved["start_length_min"], 527_040.0);
    assert_eq!(saved["end_length_min"], 527_040.0);
    let origin = json!({"narrator":["at", calendar, {"nam":812,"thang":2,"ngay":9}]});
    c.app.call("cal_origin_set", c.origin_request(&origin));
    let (before, origins) = (c.seen(&dyke), c.origins());
    assert_eq!(before["before_story"], Value::Null);
    assert_eq!(origins["narrator_length_min"], 1440.0);

    let moved = json!({"start":["w", 0],"start_length_min":1440});
    c.resent("cal_event_time_set", c.time_request(&dyke, moved));
    c.app.call(
        "cal_origin_set",
        c.origin_request(&json!({"narrator":["w", 5000]})),
    );
    assert_eq!(c.seen(&dyke)["before_story"], true);
    let back = json!({"start":["w", before["start_world_min"]],
        "start_length_min":before["start_length_min"],
        "end":["w", before["end_world_min"]],"end_length_min":before["end_length_min"]});
    c.resent("cal_event_time_set", c.time_request(&dyke, back));
    c.app.call("cal_origin_set", c.origin_request(&origins));
    let c = c.restart();
    assert_eq!((c.seen(&dyke), c.origins()), (before, origins));

    let both = json!({"start":year,"start_length_min":1440});
    let error = c.fail("cal_event_time_set", c.time_request(&dyke, both));
    assert_eq!(field(&error), ("start_length_min", "invalid"));
}

// Nghiệm thu P-E63: số vượt 2^53 − 1 bị từ chối ở đúng trường, cả phút lẫn từng bậc của lịch.
#[test]
fn marks_beyond_javascript_integers_name_their_field() {
    let c = written_story();
    let calendar = c.calendar("ngay");
    let event = c.event("Đêm nước lớn");
    let far = |level: Value| json!(["at", calendar, {"ngay":level}]);
    let good = json!(["w", 0]);
    for bad in [
        json!(["w", 9_007_199_254_740_992_i64]),
        json!(["w", -9_007_199_254_740_992_i64]),
        json!(["w", 1e20]),
        far(json!(9_007_199_254_740_992_i64)),
        far(json!(-9_007_199_254_740_993_i64)),
        far(json!(1e20)),
    ] {
        for (name, time) in [
            ("start", json!({"start":bad})),
            ("end", json!({"start":good,"end":bad})),
        ] {
            let error = c.fail("cal_event_time_set", c.time_request(&event, time));
            assert_eq!(field(&error), (name, "out_of_range"), "{bad}");
        }
        for name in ["world_start", "narrator"] {
            let error = c.fail("cal_origin_set", c.origin_request(&json!({name:bad})));
            assert_eq!(field(&error), (name, "out_of_range"), "{bad}");
        }
    }
    for bad in [far(json!(1.5)), far(json!("1")), json!(["w"]), json!({})] {
        let time = c.time_request(&event, json!({"start":bad}));
        let error = c.fail("cal_event_time_set", time);
        assert_eq!(field(&error), ("start", "invalid"), "{bad}");
    }
    let last = json!({"start":["w", 9_007_199_254_740_991_i64]});
    c.app
        .call("cal_event_time_set", c.time_request(&event, last));
}

// Nghiệm thu P-E63: tắt `tl.cal` chỉ chặn mốc theo lịch, tắt `tl.world` chặn mọi lệnh ghi; ba lệnh
// đọc vẫn đọc được.
#[test]
fn event_switches_stop_writes_but_not_reads() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let (event, other) = (c.event("Đêm nước lớn"), c.event("Hạnh rời làng"));
    c.switch("tl.cal", false);
    let time = json!({"start":at(&calendar, 10)});
    let origin = json!({"narrator":at(&calendar, 10)});
    for (command, request) in [
        ("cal_event_time_set", c.time_request(&event, time)),
        ("cal_origin_set", c.origin_request(&origin)),
    ] {
        assert_eq!(c.fail(command, request)["code"], "module.off", "{command}");
    }
    let time = json!({"start":["w", 5]});
    c.app
        .call("cal_event_time_set", c.time_request(&event, time));
    let origin = json!({"narrator":["w", 6]});
    c.app.call("cal_origin_set", c.origin_request(&origin));
    c.app.call(
        "cal_event_order_set",
        c.order_request(&other, json!("before"), &event),
    );
    let time = json!({"start":["w", 8]});
    c.app
        .call("cal_event_time_set", c.time_request(&other, time));

    let state = (c.events(), c.conflict(&other, &event), c.origins());
    assert_eq!(state.1["order"], "before");
    c.switch("tl.world", false);
    for (command, request) in c.writes(&event, &other) {
        assert_eq!(c.fail(command, request)["code"], "module.off", "{command}");
    }
    assert_eq!((c.events(), c.conflict(&other, &event), c.origins()), state);
    c.list_in(true);
}

// Nghiệm thu P-E63: kho chỉ đọc vẫn đọc được, mọi lệnh ghi trả `vault.read_only`.
#[test]
fn a_read_only_vault_still_lists_events() {
    let c = written_story();
    let (event, other) = (c.event("Đêm nước lớn"), c.event("Hạnh rời làng"));
    let time = json!({"start":["w", 5]});
    c.app
        .call("cal_event_time_set", c.time_request(&event, time));
    let origin = json!({"narrator":["w", 6]});
    c.app.call("cal_origin_set", c.origin_request(&origin));
    let state = (c.events(), c.origins());
    c.sql(
        "INSERT INTO vault_capabilities
             (capability_key, owner_part, format_version, need_to_write, first_app_version,
              added_utc_ms)
         VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
    );
    let c = c.restart();
    assert!(c.vault().is_read_only());
    assert_eq!((c.events(), c.origins()), state);
    assert_eq!(c.conflict(&event, &other), Value::Null);
    c.list_in(true);
    for (command, request) in c.writes(&event, &other) {
        let error = c.fail(command, request);
        assert_eq!(error["code"], "vault.read_only", "{command}");
    }
}
