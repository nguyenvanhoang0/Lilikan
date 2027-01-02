//! Nghiệm thu P-E36 qua IPC trên kho thật.
use super::wiki::{create, reopen_read_only, setup};
use super::{Harness, op};
use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};
use serde_json::{Value, json};
use uuid::Uuid;

mod progress;

const MENTOR: &str = "sư phụ của";

struct Desk {
    _root: tempfile::TempDir,
    app: Harness,
    story: Uuid,
    context: Value,
}

impl Desk {
    /// Truyện mới tinh có Wiki và Quan hệ, chưa gieo loại nào.
    fn new() -> Self {
        let (root, app, story) = setup(ModuleLevel::Basic);
        let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let desk = Self {
            _root: root,
            app,
            story,
            context,
        };
        desk.feature("wiki.rel", true);
        desk
    }
    fn seeded() -> Self {
        let desk = Self::new();
        desk.seed();
        desk
    }
    fn seed(&self) {
        self.ok("rel_type_seed", json!({"op_id":op(),"story_id":self.story}));
    }
    fn feature(&self, key: &str, enabled: bool) {
        let req = CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(self.story)),
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: enabled.into(),
            },
        };
        cfg_module_set(&self.app.state().session().unwrap().vault, req, 2).unwrap();
    }
    /// Gọi lệnh, tự thêm ngữ cảnh khi yêu cầu chưa có.
    fn try_call(&self, cmd: &str, mut req: Value) -> Result<Value, Value> {
        if !cmd.starts_with("rel_type") && req.get("context_id").is_none() {
            req["context_id"] = self.context.clone();
        }
        self.app.invoke(cmd, req)
    }
    fn ok(&self, cmd: &str, req: Value) -> Value {
        self.try_call(cmd, req)
            .unwrap_or_else(|error| panic!("{cmd} failed: {error}"))
    }
    fn code(&self, cmd: &str, req: Value) -> String {
        let error = self.try_call(cmd, req).unwrap_err();
        error["code"].as_str().unwrap().into()
    }
    fn person(&self, title: &str) -> String {
        self.profile(title, "character")
    }
    fn profile(&self, title: &str, kind: &str) -> String {
        let id = create(&self.app, self.story, title);
        self.app.call(
            "wiki_profile_types_set",
            json!({"op_id":op(),"profile_id":id,"type_codes":[kind]}),
        );
        id
    }
    fn types(&self, include_removed: bool) -> Vec<Value> {
        let req = json!({"story_id":self.story,"include_removed":include_removed});
        let list = self.ok("rel_type_list", req)["types"].take();
        serde_json::from_value(list).unwrap()
    }
    fn ty(&self, name: &str) -> Value {
        let types = self.types(true);
        let found = types.iter().find(|t| t["name"] == name);
        found.unwrap()["type_id"].clone()
    }
    fn link(&self, name: &str, source: &str, target: &str) -> Value {
        json!({"op_id":op(),"type_id":self.ty(name),"source_id":source,"target_id":target,
               "variant":null,"note":null,"important":null,"spans":[]})
    }
    fn add(&self, name: &str, source: &str, target: &str) -> String {
        let req = self.link(name, source, target);
        self.ok("rel_create", req.clone());
        req["op_id"].as_str().unwrap().into()
    }
    fn list(&self, profile: &str) -> Vec<Value> {
        let list = self.ok("rel_list", json!({"profile_ids":[profile]}));
        serde_json::from_value(list["groups"][0]["relations"].clone()).unwrap()
    }
    fn removed(&self, profile: &str) -> Vec<Value> {
        let list = self.ok("rel_removed_list", json!({"profile_id":profile}));
        serde_json::from_value(list["relations"].clone()).unwrap()
    }
    fn chapter(&self) -> Value {
        let req = json!({"op_id":op(),"story_id":self.story,"context_id":self.context,
                         "volume_id":null});
        self.app.call("lib_chapter_create", req)["chapter_id"].clone()
    }
}

fn details(note: Value) -> Value {
    json!({"variant":null,"note":note,"important":null})
}

// Nghiệm thu P-E36: Truyện mới tinh, gieo hai lần, thêm, đọc từ phía Hạnh, gỡ rồi lấy lại.
#[test]
fn a_new_story_gets_its_first_relation() {
    let d = Desk::new();
    assert_eq!(d.types(true), Vec::<Value>::new());
    d.seed();
    let types = d.types(false);
    d.seed();
    assert_eq!(d.types(false), types);
    let parent = types.iter().find(|t| t["code"] == "parent").unwrap();
    assert_eq!(parent["variants"], json!(["ruột", "nuôi"]));
    assert_eq!(parent["builtin"], true);

    let (luc, hanh) = (d.person("Lão Lục"), d.person("Hạnh"));
    let req = d.link(MENTOR, &luc, &hanh);
    let made = d.ok("rel_create", req.clone());
    assert_eq!(made["existing"], false);
    assert_eq!(d.ok("rel_create", req.clone()), made);
    let mut other = req.clone();
    other["note"] = json!("khác");
    assert_eq!(d.code("rel_create", other), "conflict.state");

    let seen = d.list(&hanh);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0]["label"], "đệ tử của");
    assert_eq!(seen[0]["direction"], "in");
    assert_eq!(
        seen[0]["other"],
        json!({"profile_id":luc,"title":"Lão Lục","archived":false})
    );
    assert_eq!(d.list(&luc)[0]["label"], MENTOR);

    let id = req["op_id"].clone();
    let preview = d.ok("rel_removal_preview", json!({"relation_id":id}));
    assert_eq!(preview["relation"]["inverse_name"], "đệ tử của");
    assert_eq!(preview["attitudes"], json!([]));
    let remove = json!({"op_id":op(),"relation_id":id,"attitude_ids":[]});
    d.ok("rel_remove", remove.clone());
    d.ok("rel_remove", remove);
    assert!(d.list(&hanh).is_empty());
    let removed = d.removed(&hanh);
    assert_eq!(removed[0]["relation"]["relation_id"], id);
    assert_eq!(removed[0]["type_removed"], false);
    assert_eq!(removed[0]["other_archived"], false);
    let restore = json!({"op_id":op(),"relation_id":id});
    let back = d.ok("rel_restore", restore.clone());
    assert_eq!(d.ok("rel_restore", restore), back);
    assert_eq!(d.list(&hanh), seen);
    assert!(d.removed(&hanh).is_empty());
}

// Nghiệm thu P-E36: gửi lại lượt sửa đã xong; hai màn cùng sửa thì lần sau `conflict.stale`.
#[test]
fn edits_compare_with_what_the_screen_saw() {
    let d = Desk::seeded();
    let (a, b) = (d.person("Hạnh"), d.person("Thu"));
    let id = d.add("kết nghĩa", &a, &b);
    let update = |note: Value, seen: Value| json!({"op_id":op(),"relation_id":id,"details":details(note),"seen":details(seen)});
    let first = update(json!("từ bé"), Value::Null);
    let done = d.ok("rel_update", first.clone());
    assert_eq!(done["written"]["relation"]["note"], "từ bé");
    // Gửi lại: kho đã bằng giá trị gửi lên nên thành công dù `seen` cũ.
    assert_eq!(d.ok("rel_update", first), done);
    let late = update(json!("mới quen"), Value::Null);
    assert_eq!(d.code("rel_update", late), "conflict.stale");
    d.ok("rel_update", update(json!("mới quen"), json!("từ bé")));

    let [one, two] = [d.chapter(), d.chapter()];
    let span = |start: &Value, end: Value| {
        json!({"span_id":op(),"before_story":false,"start":{"mode":"chapter","chapter_id":start},
               "end":end,"note":null})
    };
    let kept = span(&one, json!({"mode":"chapter","chapter_id":two}));
    let set = |spans: Value, seen: Value| json!({"op_id":op(),"relation_id":id,"spans":spans,"seen":seen});
    let first = set(json!([kept]), json!([]));
    let done = d.ok("rel_spans_set", first.clone());
    assert_eq!(d.ok("rel_spans_set", first), done);
    assert_eq!(d.list(&a)[0]["spans"], json!([kept]));
    let open = span(&two, json!({"mode":"ongoing"}));
    let late = set(json!([open]), json!([]));
    assert_eq!(d.code("rel_spans_set", late), "conflict.stale");
    let before = json!({"span_id":op(),"before_story":true,"start":{"mode":"unknown"},
                        "end":{"mode":"unknown"},"note":"hồi nhỏ"});
    d.ok("rel_spans_set", set(json!([before]), json!([kept])));
    assert_eq!(d.list(&a)[0]["spans"], json!([before]));
}

// Nghiệm thu P-E36: cặp không hướng đã có; hồ sơ Dùng chung; gỡ lại với tập thái độ khác.
#[test]
fn answers_tell_the_screen_what_really_happened() {
    let d = Desk::seeded();
    let (a, b) = (d.person("Hạnh"), d.person("Thu"));
    let id = d.add("kết nghĩa", &a, &b);
    let mut again = d.link("kết nghĩa", &b, &a);
    again["note"] = json!("ghi chú mới");
    let found = d.ok("rel_create", again);
    assert_eq!(found["existing"], true);
    assert_eq!(found["written"]["relation"]["relation_id"], json!(id));
    assert_eq!(found["written"]["relation"]["note"], Value::Null);

    let library = d.app.call("lib_shelf_list", json!({}));
    let shared = create(
        &d.app,
        serde_json::from_value(library["library_id"].clone()).unwrap(),
        "Người Dùng chung",
    );
    for (field, source, target) in [("source_id", &shared, &a), ("target_id", &a, &shared)] {
        let error = d
            .try_call("rel_create", d.link("bạn của", source, target))
            .unwrap_err();
        assert_eq!(error["code"], "input.invalid");
        assert_eq!(
            error["fields"],
            json!([{"field":field,"reason_key":"shared_profile"}])
        );
    }

    let likes = d.add("thích", &a, &b);
    let preview = d.ok("rel_removal_preview", json!({"relation_id":id}));
    assert_eq!(preview["attitudes"][0]["relation_id"], json!(likes));
    assert_eq!(preview["attitudes"][0]["type_name"], "thích");
    let mut remove = json!({"op_id":op(),"relation_id":id,"attitude_ids":[likes]});
    d.ok("rel_remove", remove.clone());
    d.ok("rel_remove", remove.clone());
    remove["attitude_ids"] = json!([]);
    assert_eq!(d.code("rel_remove", remove), "conflict.state");
    let removed = d.removed(&a);
    assert_eq!(removed.len(), 1, "chỉ gốc của lượt gỡ");
    assert_eq!(removed[0]["attitudes"], 1);
    d.app
        .call("wiki_profile_archive", json!({"op_id":op(),"profile_id":b}));
    assert_eq!(d.removed(&a)[0]["other_archived"], true);
    assert_eq!(d.removed(&b)[0]["other_archived"], false);
}

// Nghiệm thu P-E36: vòng đời loại, quan hệ đi theo loại đã bỏ, trùng lúc sau khi chuyển loại.
#[test]
fn relation_types_come_and_go() {
    let d = Desk::seeded();
    let [a, b, c] = ["Hạnh", "Thu", "Lục"].map(|t| d.person(t));
    let req = json!({"op_id":op(),"story_id":d.story,"family_no":5,"name":"hứa hôn",
        "inverse_name":null,"directed":false,"half_edge":false,"variants":["kín"],
        "from_types":["character"],"to_types":["character"],"important":true});
    let made = d.ok("rel_type_create", req.clone());
    assert_eq!(made["type_id"], req["op_id"]);
    assert_eq!(d.ok("rel_type_create", req.clone()), made);
    let mut other = req.clone();
    other["name"] = json!("đính ước");
    assert_eq!(d.code("rel_type_create", other), "conflict.state");
    let kind = req["op_id"].clone();

    d.add("vợ chồng", &a, &b);
    let promised = d.add("hứa hôn", &a, &c);
    let preview = d.ok("rel_type_removal_preview", json!({"type_id":kind}));
    assert_eq!(
        preview["members"][0]["relation"]["relation_id"],
        json!(promised)
    );
    let remove = json!({"op_id":op(),"type_id":kind,
        "convert":{"to_type_id":d.ty("vợ chồng"),"reversed":[],"kept":[]}});
    let done = d.ok("rel_type_remove", remove.clone());
    assert_eq!(done["overlapping"].as_array().unwrap().len(), 2);
    assert_eq!(d.ok("rel_type_remove", remove), done);
    assert!(d.list(&a).iter().all(|r| r["overlapping"] == true));
    let restore = json!({"op_id":op(),"type_id":kind});
    let back = d.ok("rel_type_restore", restore.clone());
    assert_eq!(back["skipped"], 0);
    assert_eq!(back["overlapping"], json!([]));
    assert_eq!(d.ok("rel_type_restore", restore), back);
    assert!(d.list(&a).iter().all(|r| r["overlapping"] == false));

    d.ok(
        "rel_type_remove",
        json!({"op_id":op(),"type_id":kind,"convert":null}),
    );
    assert!(d.removed(&a).is_empty(), "đi theo loại thì xem ở loại");
    let hidden = |all| d.types(all).iter().any(|t| t["type_id"] == kind);
    assert!(!hidden(false) && hidden(true));
}

// Nghiệm thu P-G83: 2, 10, 11 qua lệnh: gửi lý do kết thúc, đọc lại, đổi rồi trả về.
#[test]
fn the_end_reason_goes_through_the_commands() {
    let d = Desk::seeded();
    let (wife, husband) = (d.person("Lan"), d.person("Tám"));
    let span = json!({"span_id":op(),"before_story":true,"start":{"mode":"unknown"},
                      "end":{"mode":"unknown"},"note":null});
    let mut died = span.clone();
    died["end_reason"] = json!("death");
    let mut married = d.link("vợ chồng", &wife, &husband);
    married["spans"] = json!([died]);
    let made = d.ok("rel_create", married);
    let id = made["written"]["relation"]["relation_id"].clone();
    assert_eq!(d.list(&wife)[0]["spans"], json!([died]));
    let state = || {
        let at = json!({"profile_id":wife,"chapter_id":d.chapter()});
        let kin = d.ok("rel_kinship_get", at.clone())["kin"][0].clone();
        let edge = d.ok("rel_family_get", at)["edges"][0].clone();
        for mark in ["ended_by_death", "former"] {
            assert_eq!(kin[mark], edge[mark]);
        }
        (kin["former"].clone(), kin["ended_by_death"].clone())
    };
    assert_eq!(state(), (json!(false), json!(true)));

    let set = |spans: Value, seen: Value| json!({"op_id":op(),"relation_id":id,"spans":spans,"seen":seen});
    d.ok("rel_spans_set", set(json!([span]), json!([died])));
    assert_eq!(d.list(&wife)[0]["spans"], json!([span]), "vắng khi trống");
    assert_eq!(state(), (json!(true), json!(false)));
    let mut open = died.clone();
    open["before_story"] = json!(false);
    open["end"] = json!({"mode":"ongoing"});
    let mut unknown = died.clone();
    unknown["end_reason"] = json!("divorce");
    for wrong in [open, unknown] {
        let refused = set(json!([wrong]), json!([span]));
        assert_eq!(d.code("rel_spans_set", refused), "input.invalid");
    }
}

// Nghiệm thu P-E36: cây gia đình, xưng hô, nơi chốn trả kèm tên; hai vợ thì nhắc.
#[test]
fn read_models_carry_names() {
    let d = Desk::seeded();
    let [hanh, father, mother, other] = ["Hạnh", "Hải", "Mai", "Lan"].map(|t| d.person(t));
    let mut adopted = d.link("cha/mẹ của", &father, &hanh);
    adopted["variant"] = json!("nuôi");
    d.ok("rel_create", adopted);
    d.add("vợ chồng", &father, &mother);
    let second = d.ok("rel_create", d.link("vợ chồng", &father, &other));
    assert_eq!(
        second["written"]["overlapping"][0]["target"]["title"],
        "Mai"
    );
    let chapter = d.chapter();
    let at = json!({"profile_id":hanh,"chapter_id":chapter});
    let tree = d.ok("rel_family_get", at.clone());
    assert_eq!(tree["members"].as_array().unwrap().len(), 4);
    let edges = tree["edges"].as_array().unwrap();
    let parent = edges.iter().find(|e| e["kind"] == "parent").unwrap();
    assert_eq!(
        (
            &parent["source_id"],
            &parent["target_id"],
            &parent["adopted"]
        ),
        (&json!(father), &json!(hanh), &json!(true))
    );
    assert_eq!(edges.iter().filter(|e| e["kind"] == "spouse").count(), 2);
    assert_eq!(
        tree["missing_gender"],
        json!([{"profile_id":father,"title":"Hải","archived":false}])
    );
    assert_eq!(tree["missing_seniority"], json!([]));
    let kin = d.ok("rel_kinship_get", at);
    assert_eq!(kin["kin"][0]["profile"]["title"], "Hải");
    assert_eq!(kin["kin"][0]["role"], "parent");
    assert_eq!(kin["kin"][0]["terms"], json!(["father", "mother"]));

    let [city, inn] = ["Kinh thành", "Quán trọ"].map(|t| d.profile(t, "place"));
    d.add("nằm trong", &inn, &city);
    d.add("đang ở", &hanh, &inn);
    let tree = d.ok("rel_place_tree", json!({"chapter_id":chapter}));
    assert_eq!(tree["nodes"][1]["place"]["title"], "Quán trọ");
    assert_eq!(tree["nodes"][1]["parent_id"], json!(city));
    let here = json!({"place_id":city,"chapter_id":null});
    let here = d.ok("rel_occupants_list", here);
    assert_eq!(here["occupants"][0]["profile"]["title"], "Hạnh");
    assert_eq!(here["occupants"][0]["at_place"]["title"], "Quán trọ");
}

// Nghiệm thu P-E36: tắt Quan hệ vẫn đọc; tắt Wiki, kho chỉ đọc; trần 100 hồ sơ.
#[test]
fn switches_and_read_only_vaults() {
    let d = Desk::seeded();
    let (a, b) = (d.person("Hạnh"), d.person("Thu"));
    let id = d.add("kết nghĩa", &a, &b);
    let kind = d.ty("kết nghĩa");
    let writes = || {
        [
            ("rel_type_seed", json!({"op_id":op(),"story_id":d.story})),
            (
                "rel_type_create",
                json!({"op_id":op(),"story_id":d.story,"family_no":5,"name":"x",
                "inverse_name":null,"directed":true,"half_edge":false,"variants":[],
                "from_types":[],"to_types":[],"important":false}),
            ),
            (
                "rel_type_remove",
                json!({"op_id":op(),"type_id":kind,"convert":null}),
            ),
            ("rel_type_restore", json!({"op_id":op(),"type_id":kind})),
            ("rel_create", d.link("bạn của", &a, &b)),
            (
                "rel_update",
                json!({"op_id":op(),"relation_id":id,"details":details(json!("x")),
                "seen":details(Value::Null)}),
            ),
            (
                "rel_spans_set",
                json!({"op_id":op(),"relation_id":id,"spans":[],"seen":[]}),
            ),
            (
                "rel_remove",
                json!({"op_id":op(),"relation_id":id,"attitude_ids":[]}),
            ),
            ("rel_restore", json!({"op_id":op(),"relation_id":id})),
        ]
    };
    let reads = || {
        let person = json!({"profile_id":a,"chapter_id":null});
        [
            ("rel_removal_preview", json!({"relation_id":id})),
            ("rel_type_removal_preview", json!({"type_id":kind})),
            ("rel_list", json!({"profile_ids":[a, b]})),
            ("rel_removed_list", json!({"profile_id":a})),
            ("rel_family_get", person.clone()),
            ("rel_kinship_get", person),
            ("rel_place_tree", json!({"chapter_id":null})),
            (
                "rel_occupants_list",
                json!({"place_id":a,"chapter_id":null}),
            ),
        ]
    };
    let before = reads().map(|(cmd, req)| d.ok(cmd, req));
    d.feature("wiki.rel", false);
    for (cmd, req) in writes() {
        assert_eq!(d.code(cmd, req), "module.off", "{cmd}");
    }
    assert_eq!(reads().map(|(cmd, req)| d.ok(cmd, req)), before);
    assert!(!d.types(false).is_empty());
    d.feature("wiki.prof", false);
    for (cmd, req) in reads() {
        assert_eq!(d.code(cmd, req), "contract.provider_off", "{cmd}");
    }
    assert!(!d.types(false).is_empty());
    d.feature("wiki.prof", true);
    d.feature("wiki.rel", true);

    let many: Vec<_> = (0..101).map(|_| op()).collect();
    for ids in [json!([]), json!(many)] {
        assert_eq!(
            d.code("rel_list", json!({"profile_ids":ids})),
            "input.invalid"
        );
    }
    let stranger = op();
    let list = d.ok("rel_list", json!({"profile_ids":[stranger, a]}));
    assert_eq!(list["missing"], json!([stranger]));
    assert_eq!(list["groups"][0]["asked_id"], json!(a));

    reopen_read_only(&d.app);
    for (cmd, req) in writes() {
        assert_eq!(d.code(cmd, req), "vault.read_only", "{cmd}");
    }
    assert_eq!(reads().map(|(cmd, req)| d.ok(cmd, req)), before);
}

// Nghiệm thu P-E36: gộp hồ sơ có cạnh trùng; hỏi bằng ID cũ ra hồ sơ hiện hành.
#[test]
fn edges_folded_by_a_merge_are_not_removed_relations() {
    let d = Desk::seeded();
    let [old, kept, other] = ["Sáu lái đò", "Ông Sáu", "Hạnh"].map(|t| d.person(t));
    d.add("kết nghĩa", &old, &other);
    let stays = d.add("kết nghĩa", &kept, &other);
    let gone = d.add("kính trọng", &other, &old);
    d.ok(
        "rel_remove",
        json!({"op_id":op(),"relation_id":gone,"attitude_ids":[]}),
    );
    let mut pair = json!({"source_id":old,"destination_id":kept});
    pair["stamp"] = d.app.call("wiki_merge_preview", pair.clone())["stamp"].clone();
    pair["op_id"] = json!(op());
    d.app.call("wiki_profile_merge", pair);

    let ids = |rows: Vec<Value>| -> Vec<Value> {
        rows.iter()
            .map(|r| r["relation"]["relation_id"].clone())
            .collect()
    };
    for profile in [&old, &kept, &other] {
        assert_eq!(ids(d.removed(profile)), [json!(gone)], "{profile}");
    }
    let by_old = d.ok("rel_list", json!({"profile_ids":[old]}));
    let group = &by_old["groups"][0];
    assert_eq!(group["asked_id"], json!(old));
    assert_eq!(group["profile"]["title"], "Ông Sáu");
    assert_eq!(group["relations"][0]["relation_id"], json!(stays));
    // Thêm bằng ID cũ thì ghi vào hồ sơ hiện hành.
    let made = d.ok("rel_create", d.link(MENTOR, &old, &other));
    assert_eq!(
        made["written"]["relation"]["source"]["profile_id"],
        json!(kept)
    );
}

// Nghiệm thu P-G13 ca 1, 10 qua IPC: chuyển, dời Chương thì có việc, dời về thì đóng, hoàn tác.
#[test]
fn handing_over_then_moving_the_chapter_is_reported() {
    let d = Desk::seeded();
    let [hanh, sau] = ["Cha Hạnh", "Ông Sáu"].map(|t| d.person(t));
    let letter = d.profile("Lá thư", "item");
    // Chương trống chưa có tên được dùng lại ở lần tạo kế.
    let chapters: Vec<_> = (1..=5)
        .map(|number| {
            let chapter = d.chapter();
            let req = json!({"op_id":op(),"story_id":d.story,"chapter_id":chapter,
                             "title":format!("Chương {number}")});
            d.app.call("lib_chapter_update", req);
            chapter
        })
        .collect();
    let held = d.add("đang giữ", &hanh, &letter);
    d.add("yêu", &hanh, &sau);
    let give = json!({"op_id":op(),"type_id":d.ty("đang giữ"),"kept_profile_id":letter,
                      "new_profile_id":sau,"from_chapter_id":chapters[2]});
    let done = d.ok("rel_transfer", give.clone());
    assert_eq!(done["already_held"], false);
    assert_eq!(done["previous"]["relation_id"], json!(held));
    assert_eq!(
        done["previous"]["spans"][0]["end"]["chapter_id"],
        chapters[1]
    );
    assert_eq!(done["current"]["source"]["profile_id"], json!(sau));
    assert_eq!(
        done["current"]["spans"][0]["start"]["chapter_id"],
        chapters[2]
    );
    assert_eq!(d.ok("rel_transfer", give.clone()), done);

    // Khoảng hết ở Chương 4, rồi Chương 3 dời xuống cuối.
    let current = &done["current"];
    let mut spans = current["spans"].clone();
    spans[0]["end"] = json!({"mode":"chapter","chapter_id":chapters[3]});
    let set = json!({"op_id":op(),"relation_id":current["relation_id"],"spans":spans,
                     "seen":current["spans"]});
    d.ok("rel_spans_set", set);
    let shift = |before: Value| {
        d.app.call(
            "lib_chapter_move",
            json!({"op_id":op(),"story_id":d.story,"context_id":d.context,
                   "chapter_id":chapters[2],"volume_id":null,"before_chapter_id":before}),
        )
    };
    let jobs = || {
        let page = d.app.call(
            "lib_review_list",
            json!({"state":"open","limit":200,"item_kinds":["rel_shift_impact"]}),
        );
        page["items"].as_array().unwrap().clone()
    };
    shift(Value::Null);
    let open = jobs();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["payload"]["reason"], "empty_range");
    assert_eq!(open[0]["payload"]["relation_id"], current["relation_id"]);
    assert_eq!(open[0]["target_id"], json!(letter));
    shift(chapters[3].clone());
    assert_eq!(jobs(), Vec::<Value>::new());

    // Tác giả đã sửa khoảng của lượt chuyển thì không hoàn tác được nữa.
    let undo = |target: &Value| json!({"op_id":op(),"target_op_id":target});
    assert_eq!(
        d.code("rel_transfer_undo", undo(&give["op_id"])),
        "conflict.state"
    );
    let back = json!({"op_id":op(),"type_id":give["type_id"],"kept_profile_id":letter,
                      "new_profile_id":hanh,"from_chapter_id":chapters[3]});
    let before = d.list(&letter);
    d.ok("rel_transfer", back.clone());
    let undone = d.ok("rel_transfer_undo", undo(&back["op_id"]));
    assert_eq!(undone["relations"].as_array().unwrap().len(), 2);
    assert_eq!(d.list(&letter), before);

    let blocked = d.try_call("rel_transfer", {
        let mut again = give.clone();
        again["op_id"] = json!(op());
        again["new_profile_id"] = json!(hanh);
        again
    });
    let error = blocked.unwrap_err();
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(error["fields"][0]["reason_key"], "span_starts_here");
    reopen_read_only(&d.app);
    assert_eq!(d.code("rel_transfer", back), "vault.read_only");
    assert_eq!(
        d.code("rel_transfer_undo", undo(&give["op_id"])),
        "vault.read_only"
    );
}
