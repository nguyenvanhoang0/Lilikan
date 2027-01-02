//! Nghiệm thu P-B48 qua IPC trên kho thật: cảnh của Chương và tạo cảnh từ vùng đang chọn.
use super::*;

struct Chapter {
    fixture: Fixture,
    chapter_id: Value,
    doc_id: Value,
}

impl Chapter {
    fn new(level: ModuleLevel) -> Self {
        let fixture = Fixture::new(level);
        let made = fixture.app.call(
            "lib_chapter_create",
            json!({"op_id":op(),"story_id":fixture.story,"context_id":null,"volume_id":null}),
        );
        Self {
            chapter_id: made["chapter_id"].clone(),
            doc_id: made["doc_id"].clone(),
            fixture,
        }
    }

    // Mở Doc rồi lưu một bản mới; trả ID bản vừa lưu.
    fn save(&self, text: &str) -> Value {
        let doc = json!({"context_id":self.fixture.context,"doc_id":self.doc_id,
            "pane_id":PANE_ID,"is_main_pane":true,"workspace_key":WORKSPACE_KEY});
        let revision = self.fixture.app.call("ed_doc_open", doc)["revision_id"].clone();
        self.fixture.app.call(
            "ed_doc_save",
            json!({"op_id":op(),"context_id":self.fixture.context,"doc_id":self.doc_id,
                "pane_id":PANE_ID,"expected_rev":revision,"save_kind":"manual",
                "content":text_content(text)}),
        )["revision_id"]
            .clone()
    }

    fn scenes(&self) -> Value {
        self.fixture.app.call(
            "tl_chapter_scenes_get",
            json!({"context_id":self.fixture.context,"chapter_id":self.chapter_id}),
        )
    }

    // Vùng từ đầu đoạn `p-mo-dau` tới hết chữ «Sương» của đoạn `p-viet`.
    fn request_for(&self, revision: &Value) -> Value {
        json!({
            "op_id":op(), "context_id":self.fixture.context, "doc_id":self.doc_id,
            "revision_id":revision,
            "start":{"paragraph_id":"p-mo-dau","offset":0},
            "end":{"paragraph_id":"p-viet","offset":5},
            "timeline_name":"Bến Gió", "fields":{"title":"Trả kiếm","type_code":"action"}
        })
    }
}

// Tạo hai lần cùng op_id chỉ ra một cảnh, đọc lại đúng đoạn, lưu trữ thì hết.
#[test]
fn scene_from_text_is_read_back_and_archived() {
    let f = Chapter::new(ModuleLevel::Basic);
    let empty = f.scenes();
    assert_eq!(empty["enabled"], true);
    assert_eq!(empty["timeline"], Value::Null);
    assert_eq!(
        [&empty["scenes"], &empty["planned"]],
        [&json!([]), &json!([])]
    );

    let request = f.request_for(&f.save("Sương xuống."));
    for _ in 0..2 {
        assert_eq!(
            f.fixture
                .app
                .call("tl_scene_create_from_text", request.clone()),
            json!({"scene_id":request["op_id"]})
        );
    }
    let planned = f.fixture.scene("Dự kiến");
    let found = f.scenes();
    assert_eq!(found["timeline"]["name"], "Bến Gió");
    let scenes = found["scenes"].as_array().unwrap();
    assert_eq!(scenes.len(), 1, "{found}");
    assert_eq!(scenes[0]["scene_id"], request["op_id"]);
    assert_eq!(scenes[0]["title"], "Trả kiếm");
    assert_eq!(scenes[0]["type_code"], "action");
    assert_eq!(scenes[0]["parts"][0]["doc_id"], f.doc_id);
    assert_eq!(
        scenes[0]["parts"][0]["place"],
        json!({"first_paragraph":"p-mo-dau","last_paragraph":"p-viet"})
    );
    assert_eq!(found["planned"][0]["scene_id"], planned);
    assert!(
        found["scene_types"]
            .as_array()
            .unwrap()
            .iter()
            .any(|kind| kind["type_code"] == "action" && kind["builtin"] == true)
    );

    f.fixture
        .change("tl_scene_archive", json!({"scene_id":request["op_id"]}));
    assert_eq!(f.scenes()["scenes"], json!([]));
}

// Vùng tính trên bản cũ bị từ chối, không tạo cảnh nào.
#[test]
fn scene_from_text_refuses_a_stale_revision() {
    let f = Chapter::new(ModuleLevel::Basic);
    let old = f.save("Sương xuống.");
    f.save("Sương xuống thấp.");
    let error = f
        .fixture
        .app
        .invoke("tl_scene_create_from_text", f.request_for(&old))
        .unwrap_err();
    assert_eq!(error["code"], "conflict.stale", "{error}");
    assert_eq!(f.scenes()["scenes"], json!([]));
}

// Timeline tắt: vẫn đọc được cảnh đã có, không tạo được cảnh mới.
#[test]
fn turned_off_timeline_is_still_readable() {
    let f = Chapter::new(ModuleLevel::Basic);
    let revision = f.save("Sương xuống.");
    f.fixture
        .app
        .call("tl_scene_create_from_text", f.request_for(&revision));
    f.fixture.level(ModuleLevel::Off);
    let found = f.scenes();
    assert_eq!(found["enabled"], false);
    assert_eq!(found["scenes"].as_array().unwrap().len(), 1);
    let error = f
        .fixture
        .app
        .invoke("tl_scene_create_from_text", f.request_for(&revision))
        .unwrap_err();
    assert_eq!(error["code"], "module.off", "{error}");
    assert_eq!(error["detail"], "tl.lin", "{error}");
}

#[test]
fn chapter_scenes_report_a_missing_chapter() {
    let f = Chapter::new(ModuleLevel::Basic);
    let error = f
        .fixture
        .app
        .invoke(
            "tl_chapter_scenes_get",
            json!({"context_id":f.fixture.context,"chapter_id":op()}),
        )
        .unwrap_err();
    assert_eq!(error["code"], "notfound.object", "{error}");
}

// Lưu trữ Chương thì cảnh đi theo Chương, không rơi xuống nhóm dự kiến; khôi phục thì cảnh về đúng đoạn cũ
// (P-E33, đổi theo Bất biến 1 của P-F26).
#[test]
fn archiving_the_chapter_hides_its_scene_and_restoring_brings_the_place_back() {
    let f = Chapter::new(ModuleLevel::Basic);
    let request = f.request_for(&f.save("Sương xuống."));
    f.fixture
        .app
        .call("tl_scene_create_from_text", request.clone());
    let before = f.scenes();
    let timeline = &before["timeline"]["timeline_id"];
    let list = || {
        // Bảng Timeline chỉ trả cảnh chưa có bản văn.
        let view = view_of(&f.fixture.app, &f.fixture.context, timeline);
        assert_eq!(view["unallocated"], json!([]));
        f.fixture
            .app
            .call("tl_narrative_list", json!({"story_id":f.fixture.story}))
    };
    let shown = list();
    assert_eq!(
        shown["chapters"][0]["scenes"][0]["scene_id"],
        request["op_id"]
    );

    f.fixture.app.call(
        "vault_archive",
        json!({"op_id":op(),"object_id":f.chapter_id}),
    );
    let archived = list();
    assert_eq!(archived["chapters"], json!([]));
    assert_eq!(archived["planned"], json!([]));

    f.fixture.app.call(
        "vault_restore",
        json!({"op_id":op(),"object_id":f.chapter_id,"outside_volume":false}),
    );
    assert_eq!(f.scenes(), before);
    assert_eq!(list(), shown);
}

// Nghiệm thu P-E65 qua IPC: đọc bằng ID Truyện, tắt Timeline vẫn trả đủ.
#[test]
fn narrative_list_returns_chapters_scenes_and_plans() {
    let f = Chapter::new(ModuleLevel::Basic);
    let request = f.request_for(&f.save("Sương xuống."));
    f.fixture
        .app
        .call("tl_scene_create_from_text", request.clone());
    let planned = f.fixture.scene("Dự kiến");
    let list = || {
        f.fixture
            .app
            .call("tl_narrative_list", json!({"story_id":f.fixture.story}))
    };
    let mut expected = json!({
        "enabled":true,
        "chapters":[{
            "chapter_id":f.chapter_id, "kind_id":"main", "number":1, "title":"", "volume_id":null,
            "scenes":[{"scene_id":request["op_id"],"number":"1.1","title":"Trả kiếm","summary":null,
                "type_code":"action","arc_ids":[],"needs_reattach":false}],
            "continued":[],
        }],
        "planned":[{"scene_id":planned,"title":"Dự kiến","volume_id":null,"summary":null,
            "type_code":null,"arc_ids":[]}],
    });
    assert_eq!(list(), expected);
    f.fixture.level(ModuleLevel::Off);
    expected["enabled"] = json!(false);
    assert_eq!(list(), expected);
}
