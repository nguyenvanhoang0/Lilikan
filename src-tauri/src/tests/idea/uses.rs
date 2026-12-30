//! Nghiệm thu P-E06 qua IPC trên kho thật: nơi dùng của ý, đổi tên và bỏ thẻ.
use super::*;
use lilikan_core::{common::id::LibraryId, foundation::n1_vault::storage::DbFile};

pub(super) struct Uses {
    // Hủy Harness và đóng kho trước khi TempDir xóa dữ liệu.
    pub(super) app: Harness,
    root: tempfile::TempDir,
    pub(super) library: Uuid,
    pub(super) story: Uuid,
    context: Value,
}

impl Uses {
    pub(super) fn new() -> Self {
        let (root, app, story) = setup(ModuleLevel::Adv);
        let shelf = app.call(
            "lib_shelf_list",
            json!({"offset":0,"limit":null,"sort":"title_asc","title_filter":null}),
        );
        let library = serde_json::from_value(shelf["library_id"].clone()).unwrap();
        let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let fixture = Self {
            root,
            app,
            library,
            story,
            context,
        };
        fixture.module(
            ScopeTarget::Library(LibraryId(library)),
            "m01_idea",
            ModuleLevel::Adv,
        );
        fixture
    }

    // Đóng rồi mở lại cùng kho.
    pub(super) fn reopen(mut self) -> Self {
        drop(self.app);
        self.app = Harness::with_picker(
            &self.root.path().join("data"),
            Some(self.root.path().join("source")),
        );
        self.app.open_vault();
        self
    }

    pub(super) fn module(&self, target: ScopeTarget, code: &str, level: ModuleLevel) {
        cfg_module_set(
            &self.app.state().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target,
                change: ModuleChange::Module {
                    module_code: code.into(),
                    level: level.into(),
                },
            },
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }

    pub(super) fn story_module(&self, code: &str, level: ModuleLevel) {
        self.module(ScopeTarget::Story(StoryId(self.story)), code, level);
    }

    fn chapter(&self, title: &str) -> Value {
        let chapter = self.app.call(
            "lib_chapter_create",
            json!({"op_id":op(),"story_id":self.story,"context_id":null,"volume_id":null}),
        );
        self.app.call(
            "lib_chapter_update",
            json!({"op_id":op(),"story_id":self.story,
                "chapter_id":chapter["chapter_id"],"title":title}),
        );
        chapter
    }

    pub(super) fn attach(&self, idea: &Value, target: &Value) -> Value {
        self.app.call(
            "idea_use_attach",
            json!({"op_id":op(),"idea_id":idea,"target_id":target}),
        )
    }

    pub(super) fn uses(&self, idea: &Value) -> Vec<Value> {
        self.app.call("idea_use_list", json!({"idea_id":idea}))["uses"]
            .as_array()
            .unwrap()
            .clone()
    }

    pub(super) fn fail(&self, cmd: &str, mut req: Value) -> Value {
        req["op_id"] = json!(op());
        self.app.invoke(cmd, req).unwrap_err()["code"].clone()
    }
}

// Nghiệm thu P-E06: trọn ca ở Mục tiêu, đóng và mở lại kho giữa chừng.
#[test]
fn attaches_sets_detaches_and_restores_a_chapter_use() {
    let f = Uses::new();
    let idea = create(&f.app, f.story, "Lá thư trong mái chèo");
    f.chapter("Mở đầu");
    let chapter = f.chapter("Bến đợi");
    let req = json!({"op_id":op(),"idea_id":idea,"target_id":chapter["chapter_id"]});
    // Gửi lại cùng `op_id` vẫn là lượt vừa tạo, không phải đích đã gắn sẵn.
    let made = f.app.call("idea_use_attach", req.clone());
    assert_eq!(made, json!({"use_id":req["op_id"],"created":true}));
    assert_eq!(f.app.call("idea_use_attach", req), made);
    assert_eq!(
        f.attach(&idea, &chapter["chapter_id"]),
        json!({"use_id":made["use_id"],"created":false})
    );

    let uses = f.uses(&idea);
    assert_eq!(uses.len(), 1);
    let first = &uses[0];
    for (field, expected) in [
        ("use_id", &made["use_id"]),
        ("target_id", &chapter["chapter_id"]),
        ("target_kind", &json!("chapter")),
        ("use_code", &json!("reference")),
        ("target_state", &json!("available")),
        ("target_title", &json!("Bến đợi")),
        ("chapter_no", &json!(2)),
        ("story_id", &json!(f.story)),
        ("context_id", &f.context),
        ("open_doc_id", &chapter["doc_id"]),
    ] {
        assert_eq!(&first[field], expected, "{field}");
    }
    assert!(first["created_utc_ms"].as_i64().unwrap() > 0);

    let use_id = &made["use_id"];
    assert_eq!(
        f.app.call(
            "idea_use_set",
            json!({"op_id":op(),"use_id":use_id,"use_code":"used"})
        ),
        json!({})
    );
    let f = f.reopen();
    assert_eq!(f.uses(&idea)[0]["use_code"], "used");
    let req = json!({"op_id":op(),"use_id":use_id});
    assert_eq!(f.app.call("idea_use_detach", req.clone()), json!({}));
    assert!(f.uses(&idea).is_empty());
    assert_eq!(f.app.call("idea_use_restore", req), json!({}));
    assert_eq!(f.uses(&idea)[0]["use_id"], *use_id);
    assert_eq!(f.uses(&idea)[0]["use_code"], "used");
}

// Nghiệm thu P-E06: gỡ, gắn lại, rồi Hoàn tác lượt gỡ cũ.
#[test]
fn restore_reports_a_replaced_use() {
    let f = Uses::new();
    let idea = create(&f.app, f.story, "Mưa");
    let chapter = f.chapter("Một")["chapter_id"].clone();
    let old = f.attach(&idea, &chapter)["use_id"].clone();
    f.app
        .call("idea_use_detach", json!({"op_id":op(),"use_id":old}));
    let new = f.attach(&idea, &chapter);
    assert_eq!(new["created"], true);
    assert_eq!(
        f.fail("idea_use_restore", json!({"use_id":old})),
        "conflict.state"
    );
    assert_eq!(f.uses(&idea).len(), 1);
}

// Nghiệm thu P-E06: ý Thư viện gắn vào hai Truyện, gồm bản thảo; đích ở Lưu trữ.
#[test]
fn lists_library_idea_uses_across_stories() {
    let f = Uses::new();
    let idea = create(&f.app, f.library, "Chung");
    let chapter = f.chapter("Một")["chapter_id"].clone();
    let other = f.app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    f.app.call(
        "lib_story_update",
        json!({"op_id":op(),"story_id":other,"title":"Mùa nước nổi"}),
    );
    let context = f.app.call("lib_story_get", json!({"story_id":other}))["context_id"].clone();
    let draft = f.app.call(
        "ed_doc_create",
        json!({"op_id":op(),"context_id":context,"volume_id":null,"title":"Nháp chợ nổi",
            "doc_kind":"prose","language_tag":"vi"}),
    )["doc_id"]
        .clone();
    f.attach(&idea, &chapter);
    f.attach(&idea, &draft);
    let uses = f.uses(&idea);
    assert_eq!(uses.len(), 2);
    let item = uses.iter().find(|item| item["target_id"] == draft).unwrap();
    assert_eq!(item["target_kind"], "doc");
    assert_eq!(item["target_title"], "Nháp chợ nổi");
    assert_eq!(item["story_title"], "Mùa nước nổi");
    assert_eq!(item["story_id"], other);
    assert_eq!(item["context_id"], context);
    assert_eq!(item["open_doc_id"], draft);
    assert_eq!(item["chapter_no"], Value::Null);

    f.app.call(
        "vault_archive",
        json!({"op_id":op(),"object_id":chapter,"undo_of_op_id":null}),
    );
    let uses = f.uses(&idea);
    let item = uses
        .iter()
        .find(|item| item["target_id"] == chapter)
        .unwrap();
    assert_eq!(item["target_state"], "archived");
    assert_eq!(item["target_title"], "Một");
    assert_eq!(item["open_doc_id"], Value::Null);
    let detach = json!({"op_id":op(),"use_id":item["use_id"]});
    f.app.call("idea_use_detach", detach);
    assert_eq!(f.uses(&idea).len(), 1);
}

// Nghiệm thu P-E06: tên cảnh qua timeline.v1; Timeline tắt thì tên trống, lượt vẫn có.
#[test]
fn keeps_scene_use_when_timeline_is_off() {
    let f = Uses::new();
    f.story_module("m04_tl", ModuleLevel::Basic);
    let scene = f.app.call(
        "tl_scene_create",
        json!({"op_id":op(),"context_id":f.context,"timeline_name":"Timeline chính",
            "fields":{"title":"Trả kiếm"},"position":{"volume_id":null,"before_scene_id":null}}),
    )["scene_id"]
        .clone();
    let idea = create(&f.app, f.story, "Kiếm");
    f.attach(&idea, &scene);
    let seen = f.uses(&idea).remove(0);
    assert_eq!(seen["target_kind"], "tl_scene");
    assert_eq!(seen["target_title"], "Trả kiếm");
    assert_eq!(seen["open_doc_id"], Value::Null);
    f.story_module("m04_tl", ModuleLevel::Off);
    let mut expected = seen;
    expected["target_title"] = Value::Null;
    assert_eq!(f.uses(&idea), [expected]);
}

// Nghiệm thu P-E06: đổi tên thẻ chuẩn hóa khoảng trắng, hoa thường, giữ dấu; bỏ thẻ khỏi mọi ý.
#[test]
fn renames_and_removes_a_tag_everywhere() {
    let f = Uses::new();
    let (s, a) = (f.story, &f.app);
    let tag = |name: &str| {
        a.call(
            "idea_tag_create",
            json!({"scope_id":s,"op_id":op(),"name":name}),
        )["tag"]["id"]
            .clone()
    };
    let (letter, _) = (tag("Lá thư"), tag("la"));
    let ideas = [create(a, s, "Một"), create(a, s, "Hai")];
    for idea in &ideas {
        a.call(
            "idea_tag_link",
            json!({"op_id":op(),"idea_id":idea,"tag_id":letter,"linked":true}),
        );
    }
    a.call("idea_archive", json!({"op_id":op(),"idea_id":ideas[1]}));
    let rename = |name: &str| json!({"scope_id":s,"tag_id":letter,"name":name});
    assert_eq!(f.fail("idea_tag_rename", rename("  LA ")), "conflict.state");
    assert_eq!(f.fail("idea_tag_rename", rename(" ")), "input.invalid");
    for name in ["lá", "Thư Hạnh"] {
        let mut req = rename(name);
        req["op_id"] = json!(op());
        assert_eq!(
            a.call("idea_tag_rename", req),
            json!({"tag":{"id":letter,"name":name}})
        );
    }
    for idea in &ideas {
        assert_eq!(
            get(a, idea)["tags"],
            json!([{"id":letter,"name":"Thư Hạnh"}])
        );
    }
    let req = json!({"op_id":op(),"scope_id":s,"tag_id":letter});
    for _ in 0..2 {
        assert_eq!(a.call("idea_tag_remove", req.clone()), json!({}));
    }
    for idea in &ideas {
        assert_eq!(get(a, idea)["tags"], json!([]));
    }
}

// Nghiệm thu P-E06: mã lỗi của lõi đi nguyên qua từng lệnh.
#[test]
fn passes_core_errors_through() {
    let f = Uses::new();
    let idea = create(&f.app, f.story, "Mưa");
    let chapter = f.chapter("Một")["chapter_id"].clone();
    assert_eq!(
        f.fail("idea_use_list", json!({"idea_id":op()})),
        "notfound.object"
    );
    assert_eq!(
        f.fail("idea_use_attach", json!({"idea_id":idea,"target_id":op()})),
        "input.invalid"
    );
    for cmd in ["idea_use_set", "idea_use_detach", "idea_use_restore"] {
        assert_eq!(
            f.fail(cmd, json!({"use_id":op(),"use_code":"used"})),
            "notfound.object",
            "{cmd}"
        );
    }
    assert_eq!(
        f.fail(
            "idea_tag_rename",
            json!({"scope_id":f.story,"tag_id":op(),"name":"Gió"})
        ),
        "notfound.object"
    );
    let use_id = f.attach(&idea, &chapter)["use_id"].clone();
    assert_eq!(
        f.fail("idea_use_set", json!({"use_id":use_id,"use_code":"?"})),
        "input.invalid"
    );
    f.story_module("m01_idea", ModuleLevel::Off);
    for (cmd, req) in [
        (
            "idea_use_attach",
            json!({"idea_id":idea,"target_id":chapter}),
        ),
        ("idea_use_set", json!({"use_id":use_id,"use_code":"used"})),
        ("idea_use_detach", json!({"use_id":use_id})),
        ("idea_tag_remove", json!({"scope_id":f.story,"tag_id":op()})),
    ] {
        assert_eq!(f.fail(cmd, req), "module.off", "{cmd}");
    }
    // Tính năng tắt thì nơi dùng vẫn đọc được.
    assert_eq!(f.uses(&idea).len(), 1);
}

// Nghiệm thu P-E06: tag Thư viện còn ở ý của một Truyện tắt Ý tưởng thì đổi tên và bỏ đều bị từ chối, tag còn nguyên.
#[test]
fn keeps_a_library_tag_linked_to_a_story_with_ideas_off() {
    let f = Uses::new();
    let tag = f.app.call(
        "idea_tag_create",
        json!({"op_id":op(),"scope_id":f.library,"name":"Lá thư"}),
    )["tag"]["id"]
        .clone();
    let idea = create(&f.app, f.story, "Mưa");
    let id = |value: &Value| serde_json::from_value::<Uuid>(value.clone()).unwrap();
    // `idea_tag_link` chỉ gắn tag cùng phạm vi, nên dựng thẳng liên kết khác phạm vi.
    f.app
        .state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO idea_tag_links (idea_id, tag_id) VALUES (?1, ?2)",
                [id(&idea).as_bytes(), id(&tag).as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    f.story_module("m01_idea", ModuleLevel::Off);
    let req = json!({"scope_id":f.library,"tag_id":tag,"name":"Thư Hạnh"});
    for cmd in ["idea_tag_rename", "idea_tag_remove"] {
        assert_eq!(f.fail(cmd, req.clone()), "module.off", "{cmd}");
    }
    assert_eq!(
        f.app.call("idea_tag_list", json!({"scope_id":f.library}))["tags"],
        json!([{"id":tag,"name":"Lá thư"}])
    );
}
