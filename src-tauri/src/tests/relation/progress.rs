//! Nghiệm thu P-E62 qua IPC trên kho thật: cấp bậc và cây kỹ năng.
use super::*;

const SYSTEM: &str = "Cảnh giới tu luyện";

/// Truyện bảy Chương, có Hạnh.
struct Path {
    desk: Desk,
    chapters: Vec<Value>,
    hanh: String,
}

fn rank(name: &str) -> Value {
    json!({"rank_id":op(),"name":name})
}
fn at(chapter: &Value) -> Value {
    json!({"mode":"chapter","chapter_id":chapter})
}
fn skill(name: &str, sort: i64) -> Value {
    json!({"name":name,"profile_id":null,"sort":sort})
}
/// Lý do đọc được bằng máy trong `detail`.
fn reason(error: &Value) -> Value {
    serde_json::from_str(error["detail"].as_str().unwrap()).unwrap()
}

impl Path {
    fn new() -> Self {
        let desk = Desk::new();
        desk.feature("wiki.stat", true);
        // Thêm Chương khi Chương cuối còn trống là mở lại nó, nên đặt tên từng Chương.
        let chapters = (1..=7).map(|number| {
            let chapter = desk.chapter();
            desk.app.call(
                "lib_chapter_update",
                json!({"op_id":op(),"story_id":desk.story,"chapter_id":chapter,
                       "title":format!("Chương {number}")}),
            );
            chapter
        });
        let chapters = chapters.collect();
        let hanh = desk.person("Hạnh");
        Self {
            desk,
            chapters,
            hanh,
        }
    }
    fn story(&self, cmd: &str) -> Value {
        self.desk.ok(cmd, json!({"story_id":self.desk.story}))
    }
    fn fail(&self, cmd: &str, req: Value) -> Value {
        self.desk.try_call(cmd, req).unwrap_err()
    }
    fn system(&self) -> Value {
        let req = json!({"op_id":op(),"story_id":self.desk.story,"name":SYSTEM,
                         "applies_to":"character"});
        self.desk.ok("rel_rank_system_create", req)["system_id"].clone()
    }
    fn levels(&self, system: &Value, ranks: &[Value], seen: &[Value]) -> Value {
        json!({"op_id":op(),"system_id":system,"ranks":ranks,"seen":seen})
    }
    /// Hệ ba bậc.
    fn ranked(&self) -> (Value, [Value; 3]) {
        let system = self.system();
        let ranks = ["Luyện Khí", "Trúc Cơ", "Kim Đan"].map(rank);
        self.desk
            .ok("rel_rank_levels_set", self.levels(&system, &ranks, &[]));
        (system, ranks)
    }
    fn hold(&self, system: &Value, who: &str, rank: &Value, chapter: usize) -> Value {
        json!({"op_id":op(),"system_id":system,"holder_id":who,"rank_id":rank["rank_id"],
               "from":at(&self.chapters[chapter - 1])})
    }
    fn holdings(&self, who: &str) -> Vec<Value> {
        let req = json!({"holder_id":who});
        let history = self.desk.ok("rel_rank_history_get", req)["holdings"].take();
        serde_json::from_value(history).unwrap()
    }
    fn rank_at(&self, system: &Value, who: &str, chapter: usize) -> Value {
        let unit = at(&self.chapters[chapter - 1]);
        let req = json!({"system_id":system,"holder_id":who,"unit":unit});
        self.desk.ok("rel_rank_at_get", req)["rank_id"].clone()
    }
    fn tree(&self) -> Value {
        let req = json!({"op_id":op(),"story_id":self.desk.story,"name":"Kiếm thuật"});
        self.desk.ok("rel_skill_tree_create", req)["tree_id"].clone()
    }
    fn skill(&self, tree: &Value, name: &str, sort: i64) -> String {
        let node = op();
        let req = json!({"op_id":op(),"tree_id":tree,"node_id":node,"fields":skill(name, sort),
                         "seen":null});
        self.desk.ok("rel_skill_save", req);
        node.to_string()
    }
    fn needs(&self, tree: &Value, node: &str, ids: &[&str], seen: Value) -> Value {
        json!({"op_id":op(),"tree_id":tree,"node_id":node,
               "condition":{"mode":"all","node_ids":ids},"seen":seen})
    }
    fn record(&self, tree: &Value, node: &str, chapter: usize, lost: bool) -> Value {
        json!({"op_id":op(),"tree_id":tree,"node_id":node,"learner_id":self.hanh,
               "from":at(&self.chapters[chapter - 1]),"lost":lost})
    }
    fn skills_at(&self, tree: &Value, chapter: usize) -> Value {
        let unit = at(&self.chapters[chapter - 1]);
        let req = json!({"tree_id":tree,"learner_id":self.hanh,"unit":unit});
        self.desk.ok("rel_skill_at_get", req)
    }
}

// Mục tiêu P-E62, phần cấp bậc.
#[test]
fn hanh_keeps_a_rank_from_chapter_five() {
    let p = Path::new();
    let d = &p.desk;
    let create = json!({"op_id":op(),"story_id":d.story,"name":SYSTEM,"applies_to":"character"});
    let made = d.ok("rel_rank_system_create", create.clone());
    assert_eq!(d.ok("rel_rank_system_create", create.clone()), made);
    let mut other = create;
    other["name"] = json!("Khác");
    assert_eq!(d.code("rel_rank_system_create", other), "conflict.state");

    let system = &made["system_id"];
    let ranks = ["Luyện Khí", "Trúc Cơ", "Kim Đan"].map(rank);
    let saved = d.ok("rel_rank_levels_set", p.levels(system, &ranks, &[]));
    assert_eq!(saved["ranks"], json!(ranks));

    let hold = p.hold(system, &p.hanh, &ranks[1], 5);
    let held = d.ok("rel_rank_holding_add", hold.clone());
    assert_eq!(held["holding_id"], hold["op_id"]);
    assert_eq!(d.ok("rel_rank_holding_add", hold.clone()), held);
    let mut other = hold.clone();
    other["rank_id"] = ranks[2]["rank_id"].clone();
    assert_eq!(d.code("rel_rank_holding_add", other), "conflict.state");

    assert_eq!(p.rank_at(system, &p.hanh, 4), Value::Null);
    let unit = at(&p.chapters[6]);
    let req = json!({"system_id":system,"holder_id":p.hanh,"unit":unit});
    let hanh = json!({"profile_id":p.hanh,"title":"Hạnh","archived":false});
    assert_eq!(
        d.ok("rel_rank_at_get", req),
        json!({"holder":hanh,"holding_id":held["holding_id"],"rank_id":ranks[1]["rank_id"],
               "uncertain":false})
    );
    let all = d.ok(
        "rel_rank_holders_get",
        json!({"system_id":system,"unit":unit}),
    );
    let group = |i: usize, holders: Value| json!({"rank_id":ranks[i]["rank_id"],"holders":holders});
    assert_eq!(
        all["groups"],
        json!([
            group(0, json!([])),
            group(1, json!([hanh])),
            group(2, json!([]))
        ])
    );

    // «Chỉ trong Chương này» ở Chương 6, rồi bỏ.
    let mut only = p.hold(system, &p.hanh, &ranks[2], 6);
    only["only_here"] = json!(true);
    let only = d.ok("rel_rank_holding_add", only);
    assert_eq!(
        p.holdings(&p.hanh)[1],
        json!({"holding_id":only["holding_id"],"system_id":system,
               "rank_id":ranks[2]["rank_id"],"from":at(&p.chapters[5]),"only_here":true,
               "placed":true})
    );
    assert_eq!(p.rank_at(system, &p.hanh, 6), ranks[2]["rank_id"]);
    assert_eq!(p.rank_at(system, &p.hanh, 7), ranks[1]["rank_id"]);
    let remove = json!({"op_id":op(),"holding_id":only["holding_id"]});
    for _ in 0..2 {
        d.ok("rel_rank_holding_remove", remove.clone());
    }
    assert_eq!(p.holdings(&p.hanh).len(), 1);
}

// Nghiệm thu P-E62: hai màn cùng thêm một bậc; bỏ bậc còn người từng giữ nói rõ ai, từ đâu.
#[test]
fn rank_levels_compare_with_what_the_screen_saw() {
    let p = Path::new();
    let d = &p.desk;
    let (system, ranks) = p.ranked();
    let with = |extra: &Value| [&ranks[..], std::slice::from_ref(extra)].concat();
    let (first, second) = (with(&rank("Nguyên Anh")), with(&rank("Hóa Thần")));
    let req = p.levels(&system, &first, &ranks);
    d.ok("rel_rank_levels_set", req.clone());
    let late = p.levels(&system, &second, &ranks);
    assert_eq!(d.code("rel_rank_levels_set", late), "conflict.stale");
    // Gửi lại với `seen` đã cũ vẫn thành công vì kho đã đúng giá trị.
    d.ok("rel_rank_levels_set", req);
    let systems = p.story("rel_rank_system_list")["systems"].take();
    assert_eq!(
        systems,
        json!([{"system_id":system,"name":SYSTEM,"applies_to":"character","archived":false,
                "ranks":first}])
    );

    let thu = d.person("Thu");
    for (who, chapter) in [(&p.hanh, 5), (&p.hanh, 3), (&thu, 4)] {
        d.ok(
            "rel_rank_holding_add",
            p.hold(&system, who, &ranks[1], chapter),
        );
    }
    d.ok(
        "wiki_profile_archive",
        json!({"op_id":op(),"profile_id":thu}),
    );
    let without = [&first[..1], &first[2..]].concat();
    let error = p.fail("rel_rank_levels_set", p.levels(&system, &without, &first));
    assert_eq!(error["code"], "conflict.state");
    let holder = |id: &str, title: &str, archived: bool, chapter: usize| {
        let chapter = &p.chapters[chapter - 1];
        json!({"context_id":d.context,"from":at(chapter),"chapter_id":chapter,"only_here":false,
               "lost":false,"profile":{"profile_id":id,"title":title,"archived":archived}})
    };
    assert_eq!(
        reason(&error),
        json!({"ranks":[{"rank_id":ranks[1]["rank_id"],"name":"Trúc Cơ",
            "holders":[holder(&p.hanh, "Hạnh", false, 3), holder(&thu, "Thu", true, 4)]}]})
    );
}

// Nghiệm thu P-E62: sửa đúng một lần giữ; tên, Lưu trữ của hệ và của cây áp lại được.
#[test]
fn edits_touch_one_row_and_can_be_sent_again() {
    let p = Path::new();
    let d = &p.desk;
    let (system, ranks) = p.ranked();
    let (a, b) = (
        p.hold(&system, &p.hanh, &ranks[0], 1),
        p.hold(&system, &p.hanh, &ranks[1], 5),
    );
    d.ok("rel_rank_holding_add", a.clone());
    d.ok("rel_rank_holding_add", b.clone());
    let value = |rank: usize, chapter: usize| {
        json!({"rank_id":ranks[rank]["rank_id"],"from":at(&p.chapters[chapter - 1]),
               "only_here":false})
    };
    let update = |value: Value, seen: Value| json!({"op_id":op(),"holding_id":b["op_id"],"value":value,"seen":seen});
    let first = update(value(1, 4), value(1, 5));
    d.ok("rel_rank_holding_update", first.clone());
    d.ok("rel_rank_holding_update", first);
    let late = update(value(2, 5), value(1, 5));
    assert_eq!(d.code("rel_rank_holding_update", late), "conflict.stale");
    let rows = p.holdings(&p.hanh);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["holding_id"], a["op_id"]);
    assert_eq!(rows[1]["from"], at(&p.chapters[3]));
    // Trùng mốc với lần giữ kia.
    let clash = update(value(1, 1), value(1, 4));
    assert_eq!(d.code("rel_rank_holding_update", clash), "conflict.state");

    let tree = p.tree();
    for (kind, key, id, list) in [
        ("rel_rank_system", "system_id", &system, "systems"),
        ("rel_skill_tree", "tree_id", &tree, "trees"),
    ] {
        let listed = || p.story(&format!("{kind}_list"))[list][0].clone();
        let named = json!({"op_id":op(),key:id,"name":"Tên mới"});
        d.ok(&format!("{kind}_rename"), named);
        assert_eq!(listed()["name"], "Tên mới");
        let blank = json!({"op_id":op(),key:id,"name":" "});
        assert_eq!(d.code(&format!("{kind}_rename"), blank), "input.invalid");
        for (step, archived) in [("archive", true), ("restore", false)] {
            for _ in 0..2 {
                d.ok(&format!("{kind}_{step}"), json!({"op_id":op(),key:id}));
                assert_eq!(listed()["archived"], archived);
            }
        }
    }
}

// Mục tiêu P-E62, phần kỹ năng: học, mất, học lại; tra Chương 7 thấy kỹ năng còn thiếu.
#[test]
fn hanh_learns_loses_and_learns_again() {
    let p = Path::new();
    let d = &p.desk;
    let tree = p.tree();
    let base = p.skill(&tree, "Kiếm căn bản", 0);
    let qi = p.skill(&tree, "Kiếm khí", 1);
    d.ok(
        "rel_skill_prereqs_set",
        p.needs(&tree, &qi, &[&base], Value::Null),
    );
    assert_eq!(
        p.story("rel_skill_tree_list")["trees"],
        json!([{"tree_id":tree,"name":"Kiếm thuật","skill_count":2,"archived":false}])
    );
    let missing = json!({"mode":"all","node_ids":[base]});
    let read = d.ok("rel_skill_tree_get", json!({"tree_id":tree}));
    assert_eq!(
        read["skills"][1],
        json!({"node_id":qi,"name":"Kiếm khí","profile":null,"sort":1,"level":1,
               "prerequisites":missing})
    );

    let early = p.fail("rel_skill_record_add", p.record(&tree, &qi, 1, true));
    assert_eq!(early["fields"][0]["reason_key"], "not_learned");
    let steps = [(2, false), (4, true), (6, false)].map(|(c, lost)| p.record(&tree, &qi, c, lost));
    for step in &steps {
        let made = d.ok("rel_skill_record_add", step.clone());
        assert_eq!(d.ok("rel_skill_record_add", step.clone()), made);
        let expected = if step["lost"] == true {
            &Value::Null
        } else {
            &missing
        };
        assert_eq!(&made["missing"], expected);
    }
    let states = [1, 3, 5, 7].map(|c| p.skills_at(&tree, c)["skills"][1]["state"].clone());
    assert_eq!(
        json!(states),
        json!(["not_learned", "learned", "lost", "learned"])
    );
    let now = p.skills_at(&tree, 7);
    assert_eq!(now["learner"]["title"], "Hạnh");
    assert_eq!(
        now["skills"][1],
        json!({"node_id":qi,"state":"learned","learn_id":steps[2]["op_id"],"missing":missing})
    );

    // «Chưa biết» chỉ trong Chương 7, không đòi đang có kỹ năng căn bản.
    let mut unknown = p.record(&tree, &base, 7, true);
    unknown["only_here"] = json!(true);
    d.ok("rel_skill_record_add", unknown.clone());
    let history = || {
        let req = json!({"tree_id":tree,"learner_id":p.hanh});
        let records = d.ok("rel_skill_history_get", req)["records"].take();
        serde_json::from_value::<Vec<Value>>(records).unwrap()
    };
    let row = |req: &Value, only_here: bool| {
        json!({"learn_id":req["op_id"],"node_id":req["node_id"],"lost":req["lost"],
               "from":req["from"],"only_here":only_here,"placed":true})
    };
    let [learn, lose, again] = &steps;
    assert_eq!(
        history(),
        [
            row(learn, false),
            row(lose, false),
            row(again, false),
            row(&unknown, true)
        ]
    );
    let remove = json!({"op_id":op(),"learn_id":again["op_id"]});
    for _ in 0..2 {
        d.ok("rel_skill_record_remove", remove.clone());
    }
    assert_eq!(history().len(), 3);
}

// Nghiệm thu P-G89 ca 10: cây kỹ năng tổng hỏi ai đang biết từng kỹ năng, theo tên bỏ dấu.
#[test]
fn a_whole_tree_tells_who_knows_each_skill() {
    let p = Path::new();
    let d = &p.desk;
    let tree = p.tree();
    let sword = p.skill(&tree, "Cầm kiếm", 0);
    let qi = p.skill(&tree, "Kiếm khí", 1);
    let [an, gone] = ["Ẩn", "Tổ sư"].map(|name| d.person(name));
    for (who, node, chapter, lost) in [
        (&p.hanh, &sword, 2, false),
        (&an, &sword, 4, false),
        (&gone, &sword, 1, false),
        (&p.hanh, &sword, 6, true),
    ] {
        let mut record = p.record(&tree, node, chapter, lost);
        record["learner_id"] = json!(who);
        d.ok("rel_skill_record_add", record);
    }
    d.ok(
        "wiki_profile_archive",
        json!({"op_id":op(),"profile_id":gone}),
    );
    let person = |id: &str, title: &str| json!({"profile_id":id,"title":title,"archived":false});
    let (hanh, an) = (person(&p.hanh, "Hạnh"), person(&an, "Ẩn"));
    for (chapter, expected) in [
        (1, json!([])),
        (3, json!([hanh])),
        (5, json!([an, hanh])),
        (7, json!([an])),
    ] {
        let unit = at(&p.chapters[chapter - 1]);
        let all = d.ok(
            "rel_skill_learners_get",
            json!({"tree_id":tree,"unit":unit}),
        );
        assert_eq!(
            all,
            json!({"skills":[{"node_id":sword,"learners":expected},{"node_id":qi,"learners":[]}],
                   "uncertain":false}),
            "{chapter}"
        );
    }
}

// Nghiệm thu P-E62: lưu kỹ năng, điều kiện so với bản đang thấy; từ chối kèm lý do đủ để hiện.
#[test]
fn skill_changes_say_why_they_are_refused() {
    let p = Path::new();
    let d = &p.desk;
    let tree = p.tree();
    let [a, b, c] = ["A", "B", "C"].map(|name| p.skill(&tree, name, 0));
    let save = |fields: Value, seen: Value| json!({"op_id":op(),"tree_id":tree,"node_id":a,"fields":fields,"seen":seen});
    d.ok("rel_skill_save", save(skill("A", 0), Value::Null));
    let taken = save(skill("Khác", 0), Value::Null);
    assert_eq!(d.code("rel_skill_save", taken), "conflict.state");
    let edit = save(skill("A mới", 0), skill("A", 0));
    d.ok("rel_skill_save", edit.clone());
    d.ok("rel_skill_save", edit);
    let late = save(skill("A khác", 0), skill("A", 0));
    assert_eq!(d.code("rel_skill_save", late), "conflict.stale");

    let set = |node: &str, ids: &[&str], seen: Value| {
        d.try_call("rel_skill_prereqs_set", p.needs(&tree, node, ids, seen))
    };
    set(&b, &[&a, &c], Value::Null).unwrap();
    set(&b, &[&c, &a], Value::Null).unwrap();
    assert_eq!(
        set(&b, &[&c], Value::Null).unwrap_err()["code"],
        "conflict.stale"
    );
    set(&b, &[&a], json!({"mode":"all","node_ids":[c, a]})).unwrap();
    set(&c, &[&b], Value::Null).unwrap();
    let cycle = set(&a, &[&c], Value::Null).unwrap_err();
    assert_eq!(
        cycle["fields"],
        json!([{"field":"ids","reason_key":"cycle"}])
    );
    let name = |id: &str, name: &str| json!({"node_id":id,"name":name});
    assert_eq!(
        reason(&cycle)["path"],
        json!([
            name(&a, "A mới"),
            name(&c, "C"),
            name(&b, "B"),
            name(&a, "A mới")
        ])
    );

    d.ok("rel_skill_record_add", p.record(&tree, &b, 3, false));
    let remove = |node: &str| json!({"op_id":op(),"tree_id":tree,"node_id":node});
    let used = p.fail("rel_skill_remove", remove(&b));
    assert_eq!(used["code"], "conflict.state");
    assert_eq!(
        reason(&used),
        json!({"learners":[{"context_id":d.context,"from":at(&p.chapters[2]),
                "chapter_id":p.chapters[2],"only_here":false,"lost":false,
                "profile":{"profile_id":p.hanh,"title":"Hạnh","archived":false}}],
               "dependents":[name(&c, "C")]})
    );
    for _ in 0..2 {
        d.ok("rel_skill_remove", remove(&c));
    }
    let lost = json!({"op_id":op(),"tree_id":op(),"node_id":b});
    assert_eq!(d.code("rel_skill_remove", lost), "notfound.object");
}

// Nghiệm thu P-E62: hồ sơ Dùng chung không giữ bậc, không học được, và màn biết vì sao.
#[test]
fn shared_profiles_are_named_as_the_reason() {
    let p = Path::new();
    let d = &p.desk;
    let library = d.app.call("lib_shelf_list", json!({}))["library_id"].clone();
    let shared = create(&d.app, serde_json::from_value(library).unwrap(), "Cổ Thánh");
    let (system, ranks) = p.ranked();
    let tree = p.tree();
    let node = p.skill(&tree, "Kiếm khí", 0);
    let mut learn = p.record(&tree, &node, 1, false);
    learn["learner_id"] = json!(shared);
    let hold = p.hold(&system, &shared, &ranks[0], 1);
    for (cmd, field, req) in [
        ("rel_rank_holding_add", "holder_id", hold),
        ("rel_skill_record_add", "learner_id", learn),
    ] {
        let error = p.fail(cmd, req);
        assert_eq!(error["code"], "input.invalid", "{cmd}");
        assert_eq!(
            error["fields"],
            json!([{"field":field,"reason_key":"shared_profile"}])
        );
    }
}

// Nghiệm thu P-E62: tắt wiki.stat vẫn đọc; tắt Wiki; kho chỉ đọc.
#[test]
fn progress_follows_switches_and_read_only_vaults() {
    let p = Path::new();
    let d = &p.desk;
    let (system, ranks) = p.ranked();
    let hold = p.hold(&system, &p.hanh, &ranks[0], 1);
    d.ok("rel_rank_holding_add", hold.clone());
    let tree = p.tree();
    let node = p.skill(&tree, "Kiếm khí", 0);
    let learn = p.record(&tree, &node, 1, false);
    d.ok("rel_skill_record_add", learn.clone());

    let writes = || {
        let on = |key: &str, id: &Value| json!({"op_id":op(),key:id});
        let named = |key: &str, id: &Value| json!({"op_id":op(),key:id,"name":"x"});
        let value = json!({"rank_id":null,"from":{"mode":"unknown"},"only_here":false});
        [
            (
                "rel_rank_system_create",
                json!({"op_id":op(),"story_id":d.story,"name":"x","applies_to":"character"}),
            ),
            ("rel_rank_system_rename", named("system_id", &system)),
            ("rel_rank_system_archive", on("system_id", &system)),
            ("rel_rank_system_restore", on("system_id", &system)),
            ("rel_rank_levels_set", p.levels(&system, &[], &ranks)),
            (
                "rel_rank_holding_add",
                p.hold(&system, &p.hanh, &ranks[1], 2),
            ),
            (
                "rel_rank_holding_update",
                json!({"op_id":op(),"holding_id":hold["op_id"],"value":value,"seen":value}),
            ),
            ("rel_rank_holding_remove", on("holding_id", &hold["op_id"])),
            (
                "rel_skill_tree_create",
                json!({"op_id":op(),"story_id":d.story,"name":"x"}),
            ),
            ("rel_skill_tree_rename", named("tree_id", &tree)),
            ("rel_skill_tree_archive", on("tree_id", &tree)),
            ("rel_skill_tree_restore", on("tree_id", &tree)),
            (
                "rel_skill_save",
                json!({"op_id":op(),"tree_id":tree,"node_id":op(),"fields":skill("x", 1),
                       "seen":null}),
            ),
            (
                "rel_skill_remove",
                json!({"op_id":op(),"tree_id":tree,"node_id":node}),
            ),
            (
                "rel_skill_prereqs_set",
                p.needs(&tree, &node, &[], Value::Null),
            ),
            ("rel_skill_record_add", p.record(&tree, &node, 2, true)),
            ("rel_skill_record_remove", on("learn_id", &learn["op_id"])),
        ]
    };
    let lists = || ["rel_rank_system_list", "rel_skill_tree_list"].map(|cmd| p.story(cmd));
    let reads = || {
        let unit = at(&p.chapters[6]);
        [
            ("rel_rank_history_get", json!({"holder_id":p.hanh})),
            (
                "rel_rank_at_get",
                json!({"system_id":system,"holder_id":p.hanh,"unit":unit}),
            ),
            (
                "rel_rank_holders_get",
                json!({"system_id":system,"unit":unit}),
            ),
            ("rel_skill_tree_get", json!({"tree_id":tree})),
            (
                "rel_skill_at_get",
                json!({"tree_id":tree,"learner_id":p.hanh,"unit":unit}),
            ),
            (
                "rel_skill_learners_get",
                json!({"tree_id":tree,"unit":unit}),
            ),
            (
                "rel_skill_history_get",
                json!({"tree_id":tree,"learner_id":p.hanh}),
            ),
        ]
    };
    let before = reads().map(|(cmd, req)| d.ok(cmd, req));
    let listed = lists();
    d.feature("wiki.stat", false);
    for (cmd, req) in writes() {
        let error = p.fail(cmd, req);
        assert_eq!(error["code"], "module.off", "{cmd}");
        assert_eq!(error["detail"], "wiki.stat", "{cmd}");
    }
    assert_eq!(reads().map(|(cmd, req)| d.ok(cmd, req)), before);
    d.feature("wiki.prof", false);
    for (cmd, req) in reads() {
        assert_eq!(d.code(cmd, req), "contract.provider_off", "{cmd}");
    }
    assert_eq!(lists(), listed);
    d.feature("wiki.prof", true);
    d.feature("wiki.stat", true);

    reopen_read_only(&d.app);
    for (cmd, req) in writes() {
        assert_eq!(d.code(cmd, req), "vault.read_only", "{cmd}");
    }
    assert_eq!(reads().map(|(cmd, req)| d.ok(cmd, req)), before);
    assert_eq!(lists(), listed);
}
