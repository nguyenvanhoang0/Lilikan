//! Nghiệm thu P-E39 qua IPC thật: lịch, giờ của cảnh, Hoàn tác và việc thiếu giờ.
use super::*;

mod events;

/// Truyện có hai cảnh đã viết, chưa có lịch và giờ nào.
fn written_story() -> Case {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    Case::story_in(app, root)
}

impl Case {
    fn create_request(&self, code: &str) -> Value {
        json!({"op_id":op(),"story_id":self.story,"template_code":code,"name":"Lịch làng","anchor":0})
    }
    fn calendar(&self, code: &str) -> Value {
        self.app.call("cal_create", self.create_request(code))["calendar_id"].clone()
    }
    fn calendars(&self) -> Value {
        self.app.call("cal_list", json!({"story_id":self.story}))["calendars"].clone()
    }
    fn get(&self, calendar: &Value) -> Value {
        self.app.call("cal_get", json!({"calendar_id":calendar}))
    }
    fn update(&self, calendar: &Value, change: Value) {
        let request = json!({"op_id":op(),"calendar_id":calendar,"change":change});
        self.app.call("cal_update", request.clone());
        self.app.call("cal_update", request);
    }
    fn hours_per_day(&self, calendar: &Value, n: f64) {
        self.update(calendar, json!({"kind":"set_even","level_id":"ngay","n":n}));
    }
    fn on_scene_with(&self, scene: Uuid, more: Value) -> Value {
        let mut request = self.on_scene(scene);
        for (key, value) in more.as_object().unwrap() {
            request[key] = value.clone();
        }
        request
    }
    fn set_time(&self, scene: Uuid, start: Value) -> Value {
        let request = self.on_scene_with(scene, json!({"start":start}));
        self.app.call("cal_scene_time_set", request)["saved"].clone()
    }
    fn time(&self, scene: Uuid) -> Value {
        self.app.call(
            "cal_scene_time_list",
            json!({"context_id":self.context,"scene_ids":[scene]}),
        )["times"][0]
            .clone()
    }
    fn undo_request(&self, scene: Uuid, previous: &Value, seen: &Value) -> Value {
        self.on_scene_with(scene, json!({"previous":previous,"seen":seen}))
    }
    fn convert(&self, calendar: &Value, items: Value) -> Value {
        self.app
            .call("cal_convert", json!({"calendar_id":calendar,"items":items}))["results"]
            .clone()
    }
    fn remove(&self, calendar: &Value) -> Value {
        let preview = self
            .app
            .call("cal_removal_preview", json!({"calendar_id":calendar}));
        json!({"op_id":op(),"calendar_id":calendar,"seen":preview["seen"]})
    }
    fn fail(&self, command: &str, request: Value) -> Value {
        self.app.invoke(command, request).unwrap_err()
    }
}

fn at(calendar: &Value, hour: i64) -> Value {
    json!(["at", calendar, {"nam":1,"thang":1,"ngay":11,"gio":hour}])
}

// Nghiệm thu P-E39: Mục tiêu, và Hoàn tác giờ của cảnh sau khi lịch đã sửa.
#[test]
fn scene_times_return_to_the_same_minute_after_the_calendar_changed() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let (ten, late) = (c.scenes[0], c.scenes[1]);
    assert_eq!(c.time(ten)["saved"], Value::Null);
    let first = c.set_time(ten, at(&calendar, 10));
    let second = c.set_time(late, at(&calendar, 22));
    assert_eq!(first["start_world_min"], 15000.0);
    assert_eq!(second["start_world_min"], 15720.0);
    assert_eq!(c.time(ten)["end_world_min"], 15720.0);
    assert_eq!(c.time(ten)["end_reason"], "inferred");

    c.hours_per_day(&calendar, 20.);
    let before = c.time(ten)["saved"].clone();
    assert_eq!(before, first);
    let after = c.set_time(ten, json!(["w", 99.5]));
    let undo = c.undo_request(ten, &before, &after);
    assert_eq!(
        c.app.call("cal_scene_time_restore", undo.clone())["saved"],
        before
    );
    // Gửi lại lượt Hoàn tác đã xong: hiện trạng bằng `previous` xét trước `seen`.
    c.app.call("cal_scene_time_restore", undo);
    assert_eq!(c.time(ten)["saved"], before);

    let clear = c.on_scene(late);
    c.app.call("cal_scene_time_clear", clear.clone());
    c.app.call("cal_scene_time_clear", clear);
    assert_eq!(c.time(late)["saved"], Value::Null);
    // Đặt lại mốc cũ theo lịch hiện tại thì ngày chỉ còn 20 giờ, nên phải có lệnh Hoàn tác riêng.
    let retyped = c.on_scene_with(late, json!({"start":at(&calendar, 22)}));
    let error = c.fail("cal_scene_time_set", retyped);
    assert_eq!(error["fields"][0]["reason_key"], "out_of_range");
    let undo = c.undo_request(late, &second, &Value::Null);
    assert_eq!(c.app.call("cal_scene_time_restore", undo)["saved"], second);

    // Hoàn tác lượt gắn đầu tiên là xóa giờ.
    let undo = c.undo_request(late, &Value::Null, &second);
    c.app.call("cal_scene_time_restore", undo);
    assert_eq!(c.time(late)["saved"], Value::Null);
}

// Nghiệm thu P-E39: `seen` cũ bị từ chối, lịch ở Lưu trữ vẫn ghi được với liên kết ẩn.
#[test]
fn scene_time_undo_respects_newer_edits_and_archived_calendars() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let scene = c.scenes[0];
    let old = c.set_time(scene, at(&calendar, 10));
    let seen = c.set_time(scene, json!(["w", 5]));
    let newer = c.set_time(scene, json!(["w", 6]));
    let stale = c.fail("cal_scene_time_restore", c.undo_request(scene, &old, &seen));
    assert_eq!(stale["code"], "conflict.stale");
    assert_eq!(c.time(scene)["saved"], newer);

    c.app.call("cal_remove", c.remove(&calendar));
    let undo = c.undo_request(scene, &old, &newer);
    let hidden = c.app.call("cal_scene_time_restore", undo.clone())["saved"].clone();
    assert_eq!(hidden["calendar_link_hidden"], true);
    assert_eq!(hidden["start_world_min"], 15000.0);
    // Bản gửi lại còn ghi liên kết hiện nhưng vẫn là cùng một hàng.
    c.app.call("cal_scene_time_restore", undo);
    let restore = json!({"op_id":op(),"calendar_id":calendar});
    c.app.call("cal_restore", restore.clone());
    c.app.call("cal_restore", restore);
    assert_eq!(c.time(scene)["saved"], old);

    // Bỏ lịch giữa thao tác và Hoàn tác không phải là tác giả đổi giờ.
    let moved = c.set_time(scene, at(&calendar, 12));
    c.app.call("cal_remove", c.remove(&calendar));
    let undone = c.app.call(
        "cal_scene_time_restore",
        c.undo_request(scene, &old, &moved),
    );
    assert_eq!(undone["saved"]["start_world_min"], 15000.0);

    let mut foreign = old.clone();
    foreign["shown_calendar_id"] = json!(op());
    let current = c.time(scene)["saved"].clone();
    let error = c.fail(
        "cal_scene_time_restore",
        c.undo_request(scene, &foreign, &current),
    );
    assert_eq!(error["code"], "notfound.object");
}

// Nghiệm thu P-E39: dựng lại, hoàn tác, gửi lại từng lượt, giữ tên mới, giữ số vừa sửa.
#[test]
fn rebuilding_can_be_undone_exactly() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    c.hours_per_day(&calendar, 20.);
    c.update(
        &calendar,
        json!({"kind":"rename_level","level_id":"ngay","name":"  phiên "}),
    );
    let before = c.get(&calendar);
    let day = &before["parts"]["levels"][2];
    assert_eq!(
        (&day["name"], &day["spec"]["n"]),
        (&json!("phiên"), &json!(20.0))
    );

    let rebuild = json!({"op_id":op(),"calendar_id":calendar,"template_code":"greg"});
    c.app.call("cal_rebuild", rebuild.clone());
    c.app.call("cal_rebuild", rebuild.clone());
    assert_eq!(c.get(&calendar)["parts"]["template_code"], "greg");
    // Đổi tên và dời neo sau khi dựng không chặn Hoàn tác, giá trị hiện tại được giữ.
    c.update(&calendar, json!({"kind":"rename","name":"Lịch mới"}));
    c.update(&calendar, json!({"kind":"set_anchor","anchor":0.1 + 0.2}));
    let undo = json!({"op_id":op(),"calendar_id":calendar,"built_template_code":"greg",
        "previous":before["parts"]});
    c.app.call("cal_rebuild_undo", undo.clone());
    c.app.call("cal_rebuild_undo", undo.clone());
    let after = c.get(&calendar);
    assert_eq!(after["parts"], before["parts"]);
    assert_eq!(after["name"], "Lịch mới");
    assert_eq!(after["anchor"], 0.1 + 0.2);

    c.app.call("cal_rebuild", rebuild);
    let mut broken = undo.clone();
    broken["previous"]["namings"][0]["level_id"] = json!("khong-co");
    assert_eq!(c.fail("cal_rebuild_undo", broken)["code"], "input.invalid");
    let mut twin = undo.clone();
    let level = twin["previous"]["levels"][0].clone();
    twin["previous"]["levels"]
        .as_array_mut()
        .unwrap()
        .push(level);
    assert_eq!(c.fail("cal_rebuild_undo", twin)["code"], "input.invalid");
    let mut twin = undo.clone();
    let naming = twin["previous"]["namings"][0].clone();
    twin["previous"]["namings"]
        .as_array_mut()
        .unwrap()
        .push(naming);
    assert_eq!(c.fail("cal_rebuild_undo", twin)["code"], "input.invalid");
    c.hours_per_day(&calendar, 25.);
    let edited = c.get(&calendar);
    assert_eq!(c.fail("cal_rebuild_undo", undo)["code"], "conflict.state");
    assert_eq!(c.get(&calendar), edited);
}

// Nghiệm thu P-E39: gửi lại lượt tạo, một lịch đang dùng, hai lịch sau khi nhập gói.
#[test]
fn creating_is_idempotent_and_keeps_one_calendar_in_use() {
    let c = written_story();
    let mut request = c.create_request("amduong");
    request["name"] = json!("  Lịch làng ");
    request["anchor"] = json!(60.2);
    let created = c.app.call("cal_create", request.clone());
    assert_eq!(created["calendar_id"], request["op_id"]);
    assert_eq!(c.app.call("cal_create", request.clone()), created);
    let listed = c.calendars();
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["name"], "Lịch làng");
    assert_eq!(
        (&listed[0]["template_code"], &listed[0]["active"]),
        (&json!("amduong"), &json!(true))
    );

    let mut other = request.clone();
    other["anchor"] = json!(60.3);
    let error = c.fail("cal_create", other);
    assert_eq!(
        (&error["code"], &error["detail"]),
        (&json!("conflict.state"), &Value::Null)
    );
    let error = c.fail("cal_create", c.create_request("greg"));
    assert_eq!(
        (&error["code"], &error["detail"]),
        (&json!("conflict.state"), &request["op_id"])
    );
    for (command, blank) in [
        (
            "cal_create",
            json!({"op_id":op(),"story_id":c.story,"template_code":"greg","name":" ","anchor":0}),
        ),
        (
            "cal_update",
            json!({"op_id":op(),"calendar_id":request["op_id"],"change":{"kind":"rename","name":" "}}),
        ),
        (
            "cal_update",
            json!({"op_id":op(),"calendar_id":request["op_id"],
            "change":{"kind":"rename_level","level_id":"ngay","name":""}}),
        ),
    ] {
        let error = c.fail(command, blank);
        let field = &error["fields"][0];
        assert_eq!(
            (&field["field"], &field["reason_key"]),
            (&json!("name"), &json!("required"))
        );
    }

    // Nhập gói có thể để lại hai lịch đang dùng.
    let remove = c.remove(&request["op_id"]);
    c.app.call("cal_remove", remove.clone());
    c.app.call("cal_remove", remove);
    assert_eq!(c.calendars()[0]["active"], false);
    let second = c.calendar("greg");
    let occupied = json!({"op_id":op(),"calendar_id":request["op_id"]});
    let error = c.fail("cal_restore", occupied);
    assert_eq!(
        (&error["code"], &error["detail"]),
        (&json!("conflict.state"), &second)
    );
    c.sql("UPDATE objects SET lifecycle='active',archive_op_id=NULL WHERE kind='cal_calendar'");
    let listed = c.calendars();
    assert_eq!(
        (&listed[0]["active"], &listed[1]["active"]),
        (&json!(true), &json!(true))
    );
    let error = c.fail("cal_create", c.create_request("ngay"));
    assert_eq!(
        (&error["code"], &error["detail"]),
        (&json!("conflict.state"), &request["op_id"])
    );
}

// Nghiệm thu P-E39: số lẻ qua JSON, năm vượt 2^53, một mốc sai trong 500.
#[test]
fn conversion_reports_each_mark_on_its_own() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    for n in [29.530589, 0.000001, 12.368267, 27.321662] {
        c.update(
            &calendar,
            json!({"kind":"set_even","level_id":"thang","n":n}),
        );
        assert_eq!(c.get(&calendar)["parts"]["levels"][3]["spec"]["n"], n);
    }
    for anchor in [
        0.1 + 0.2,
        -123_456.789_012_345_67,
        1.0 / 3.0,
        9_876_543_210.123_457,
    ] {
        c.update(&calendar, json!({"kind":"set_anchor","anchor":anchor}));
        assert_eq!(c.get(&calendar)["anchor"], anchor);
    }
    c.app.call(
        "cal_rebuild",
        json!({"op_id":op(),"calendar_id":calendar,"template_code":"amduong"}),
    );
    c.update(&calendar, json!({"kind":"set_anchor","anchor":0.5}));
    let saved = c.set_time(c.scenes[0], json!(["w", 1.0 / 3.0]));
    assert_eq!(saved["start_world_min"], 1.0 / 3.0);
    assert_eq!(saved["start_mark"], json!(["w", 1.0 / 3.0]));

    let mut items: Vec<_> = (1..=500)
        .map(|day| json!({"kind":"from_world","world_min":f64::from(day) * 1440.0 + 0.5}))
        .collect();
    items[7] = json!({"kind":"to_world","position":{"nam":9_007_199_254_740_993_i64}});
    let results = c.convert(&calendar, json!(items));
    let results = results.as_array().unwrap();
    assert_eq!(results.len(), 500);
    assert_eq!(
        results.iter().filter(|r| r["kind"] == "position").count(),
        499
    );
    assert_eq!(
        results[7],
        json!({"kind":"error","field":"position","reason_key":"out_of_range"})
    );
    assert_eq!(results[9]["position"]["ngay"], 11);
    assert!(
        results[9]["label"]
            .as_str()
            .unwrap()
            .contains("tháng Giêng")
    );

    let reasons = c.convert(
        &calendar,
        json!([
            {"kind":"to_world","position":{"nam":1,"thang":1,"ngay":11,"gio":10}},
            {"kind":"to_world","position":{"nam":1e20}},
            {"kind":"to_world","position":{"nam":1.5}},
            {"kind":"to_world","position":{}},
            {"kind":"from_world","world_min":null},
            {"kind":"from_world","world_min":1e300},
        ]),
    );
    assert_eq!(
        reasons[0],
        json!({"kind":"world","world_min":15000.5,"length_min":60.0})
    );
    let reasons: Vec<_> = (1..6).map(|i| &reasons[i]["reason_key"]).collect();
    assert_eq!(
        reasons,
        [
            "out_of_range",
            "invalid",
            "invalid",
            "invalid",
            "out_of_range"
        ]
    );
    // P-G10: mỗi mốc tự chọn bậc nhỏ nhất, dạng và việc bỏ năm.
    let labels = c.convert(
        &calendar,
        json!([
            {"kind":"from_world","world_min":14400.5,"length_min":1440,"style":"short"},
            {"kind":"from_world","world_min":15000.5,"min_level":"gio","style":"short",
             "omit_same_year":true},
            {"kind":"from_world","world_min":15000.5,"min_level":"nam"},
            {"kind":"from_world","world_min":0,"min_level":"nam","length_min":1440},
        ]),
    );
    let text: Vec<_> = (0..3).map(|i| &labels[i]["label"]).collect();
    assert_eq!(
        text,
        [
            "11 tháng Giêng năm 1",
            "11 tháng Giêng · 10 giờ",
            "năm 1 (Giáp Tý)"
        ]
    );
    assert_eq!(
        labels[3],
        json!({"kind":"error","field":"length_min","reason_key":"invalid"})
    );
    items.push(json!({"kind":"from_world","world_min":0}));
    let error = c.fail("cal_convert", json!({"calendar_id":calendar,"items":items}));
    assert_eq!(error["fields"][0]["reason_key"], "out_of_range");
}

// Nghiệm thu P-E39: các thay đổi Cơ bản, mẫu và xem trước qua IPC.
#[test]
fn templates_edits_and_previews_reach_the_core() {
    let c = written_story();
    let templates = c.app.call("cal_template_list", json!({}))["templates"].clone();
    let codes: Vec<_> = templates
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["template_code"])
        .collect();
    assert_eq!(codes, ["amduong", "chuky", "greg", "ngay"]);
    let calendar = c.calendar("greg");
    assert_eq!(c.get(&calendar)["parts"], templates[2]);
    let lengths = json!([30, "*", 31]);
    c.update(
        &calendar,
        json!({"kind":"set_table","level_id":"thang","lengths":lengths,"remainder":1}),
    );
    c.update(
        &calendar,
        json!({"kind":"set_leap","level_id":"nam","leap":"four"}),
    );
    let parts = c.get(&calendar)["parts"].clone();
    assert_eq!(parts["levels"][4]["spec"]["lengths"], lengths);
    assert_eq!(parts["levels"][5]["spec"]["leap"], json!([[4, 0, 1]]));

    c.set_time(c.scenes[1], json!(["w", 300]));
    let preview = |start: f64| {
        c.app.call(
            "cal_scene_time_preview",
            json!({"context_id":c.context,"scene_id":c.scenes[0],"start_world_min":start}),
        )
    };
    assert_eq!(
        preview(100.),
        json!({"end_world_min":300.0,"end_length_min":null,"next_scene_id":c.scenes[1],
               "end_reason":"inferred"})
    );
    assert_eq!(preview(400.)["end_reason"], "next_earlier");
}

// Nghiệm thu P-G07: ghi «ngày 11» không giờ, xem trước, đọc trục và Hoàn tác qua lệnh thật.
#[test]
fn a_date_without_an_hour_keeps_its_precision() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let (first, second) = (c.scenes[0], c.scenes[1]);
    c.set_time(first, at(&calendar, 10));
    let date = json!(["at", calendar, {"nam":1,"thang":1,"ngay":11}]);
    let whole = c.set_time(second, date);
    assert_eq!(whole["start_length_min"], 1440.0);
    assert_eq!(c.time(first)["end_reason"], "next_unclear");
    assert_eq!(c.time(second)["axis_world_min"], 15000.0);
    let preview = |length: Value| {
        c.app.call(
            "cal_scene_time_preview",
            json!({"context_id":c.context,"scene_id":first,"start_world_min":14400,
                   "start_length_min":length}),
        )["end_reason"]
            .clone()
    };
    assert_eq!(preview(json!(1440)), "next_unclear");
    c.set_time(second, json!(["w", 14400]));
    assert_eq!(preview(Value::Null), "inferred");
    let exact = c.time(second)["saved"].clone();
    assert_eq!(exact["start_length_min"], Value::Null);
    let undo = c.undo_request(second, &whole, &exact);
    assert_eq!(c.app.call("cal_scene_time_restore", undo)["saved"], whole);
    let day = json!({"start":["w",14400],"start_length_min":1440});
    let sent = c
        .app
        .call("cal_scene_time_set", c.on_scene_with(second, day));
    assert_eq!(sent["saved"]["start_length_min"], 1440.0);
    let day_only = json!({"start":["at", calendar, {"ngay":11}]});
    let error = c.fail("cal_scene_time_set", c.on_scene_with(second, day_only));
    assert_eq!(error["fields"][0]["field"], "start");
}

// Nghiệm thu P-E39: tính năng tắt theo hai công tắc `tl.world`, `tl.cal`.
#[test]
fn switches_stop_writes_but_not_the_list() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let scene = c.scenes[0];
    let old = c.set_time(scene, at(&calendar, 10));
    let parts = c.get(&calendar)["parts"].clone();
    let remove = c.remove(&calendar);
    c.switch("tl.cal", false);
    for (command, request) in [
        ("cal_get", json!({"calendar_id":calendar})),
        (
            "cal_convert",
            json!({"calendar_id":calendar,"items":[{"kind":"from_world","world_min":0}]}),
        ),
        ("cal_create", c.create_request("greg")),
        (
            "cal_update",
            json!({"op_id":op(),"calendar_id":calendar,"change":{"kind":"rename","name":"B"}}),
        ),
        (
            "cal_rebuild",
            json!({"op_id":op(),"calendar_id":calendar,"template_code":"greg"}),
        ),
        (
            "cal_rebuild_undo",
            json!({"op_id":op(),"calendar_id":calendar,
            "built_template_code":"greg","previous":parts}),
        ),
        ("cal_remove", remove),
        ("cal_restore", json!({"op_id":op(),"calendar_id":calendar})),
    ] {
        assert_eq!(c.fail(command, request)["code"], "module.off", "{command}");
    }
    assert_eq!(c.calendars()[0]["active"], true);
    c.app
        .call("cal_removal_preview", json!({"calendar_id":calendar}));

    // Còn `tl.world` thì gắn theo phút được, và Hoàn tác về mốc theo lịch cũng được.
    let seen = c.set_time(scene, json!(["w", 7]));
    c.app
        .call("cal_scene_time_restore", c.undo_request(scene, &old, &seen));
    assert_eq!(c.time(scene)["saved"], old);
    c.switch("tl.world", false);
    for (command, request) in [
        (
            "cal_scene_time_set",
            c.on_scene_with(scene, json!({"start":["w", 8]})),
        ),
        ("cal_scene_time_clear", c.on_scene(scene)),
        ("cal_scene_time_restore", c.undo_request(scene, &seen, &old)),
        (
            "cal_scene_time_preview",
            json!({"context_id":c.context,"scene_id":scene,"start_world_min":0}),
        ),
    ] {
        assert_eq!(c.fail(command, request)["code"], "module.off", "{command}");
    }
    assert_eq!(c.time(scene)["saved"], old);
}

// Nghiệm thu P-E39: dời, Lưu trữ Chương qua IPC đổi việc thiếu giờ ở Cần xử lý.
#[test]
fn moving_and_archiving_chapters_update_missing_times() {
    let c = written_story();
    let missing = || {
        let page = c
            .app
            .call("lib_review_list", json!({"state":"open","limit":24}));
        let mut targets: Vec<_> = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["item_kind"] == "scene_missing_time")
            .map(|item| id(&item["target_id"]))
            .collect();
        targets.sort();
        targets
    };
    let mut both = c.scenes.clone();
    both.sort();
    assert_eq!(missing(), Vec::<Uuid>::new());
    c.set_time(c.scenes[0], json!(["w", 0]));
    assert_eq!(missing(), both);
    let chapter = c.chapters[2];
    c.app.call("vault_archive", c.archive(chapter));
    assert_eq!(missing(), Vec::<Uuid>::new());
    c.app.call("vault_restore", c.restore(chapter));
    assert_eq!(missing(), both);
    // Cảnh chưa có giờ lên trước cảnh đầu tiên có giờ thì không bị nhắc.
    c.app.call(
        "lib_chapter_move",
        c.move_chapter(chapter, None, Some(c.chapters[0])),
    );
    assert_eq!(missing(), Vec::<Uuid>::new());
}

// Nghiệm thu P-E39: mọi lệnh đọc chạy ở kho chỉ đọc, mọi lệnh ghi trả `vault.read_only`.
#[test]
fn read_only_vault_still_answers_every_query() {
    let c = written_story();
    let calendar = c.calendar("amduong");
    let scene = c.scenes[0];
    let old = c.set_time(scene, at(&calendar, 10));
    let parts = c.get(&calendar)["parts"].clone();
    let remove = c.remove(&calendar);
    c.sql(
        "INSERT INTO vault_capabilities
             (capability_key, owner_part, format_version, need_to_write, first_app_version,
              added_utc_ms)
         VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
    );
    c.app.state().close_vault();
    c.app.open_vault();
    assert!(c.vault().is_read_only());
    assert_eq!(c.calendars()[0]["calendar_id"], calendar);
    assert_eq!(c.get(&calendar)["parts"], parts);
    c.app.call("cal_template_list", json!({}));
    c.app
        .call("cal_removal_preview", json!({"calendar_id":calendar}));
    c.convert(&calendar, json!([{"kind":"from_world","world_min":0}]));
    assert_eq!(c.time(scene)["saved"], old);
    c.app.call(
        "cal_scene_time_preview",
        json!({"context_id":c.context,"scene_id":scene,"start_world_min":0}),
    );
    for (command, request) in [
        ("cal_create", c.create_request("greg")),
        (
            "cal_update",
            json!({"op_id":op(),"calendar_id":calendar,"change":{"kind":"rename","name":"B"}}),
        ),
        (
            "cal_rebuild",
            json!({"op_id":op(),"calendar_id":calendar,"template_code":"greg"}),
        ),
        (
            "cal_rebuild_undo",
            json!({"op_id":op(),"calendar_id":calendar,
            "built_template_code":"greg","previous":parts}),
        ),
        ("cal_remove", remove),
        ("cal_restore", json!({"op_id":op(),"calendar_id":calendar})),
        (
            "cal_scene_time_set",
            c.on_scene_with(scene, json!({"start":["w", 8]})),
        ),
        ("cal_scene_time_clear", c.on_scene(scene)),
        (
            "cal_scene_time_restore",
            c.undo_request(scene, &Value::Null, &old),
        ),
    ] {
        assert_eq!(
            c.fail(command, request)["code"],
            "vault.read_only",
            "{command}"
        );
    }
}
