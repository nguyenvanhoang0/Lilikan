//! Nghiệm thu P-B43 qua IPC trên kho thật.
use super::*;
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};
use std::collections::HashMap;

mod chapter_scenes;

struct Fixture {
    // Hủy Harness và đóng kho trước khi TempDir xóa dữ liệu.
    app: Harness,
    root: tempfile::TempDir,
    vault_id: Value,
    story: Value,
    context: Value,
}

impl Fixture {
    fn new(level: ModuleLevel) -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("source");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("data"), Some(folder));
        let vault_id = app.open_vault()["vault_id"].clone();
        let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
        let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let fixture = Self {
            root,
            app,
            vault_id,
            story,
            context,
        };
        fixture.level(level);
        fixture
    }

    fn level(&self, level: ModuleLevel) {
        let story: StoryId = serde_json::from_value(self.story.clone()).unwrap();
        cfg_module_set(
            &self.app._app.state::<AppState>().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Module {
                    module_code: "m04_tl".into(),
                    level: level.into(),
                },
            },
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }

    // Thêm op_id mới và ngữ cảnh của Truyện vào yêu cầu.
    fn request(&self, mut req: Value) -> Value {
        if req.get("op_id").is_none() {
            req["op_id"] = json!(op());
        }
        req["context_id"] = self.context.clone();
        req
    }

    fn change(&self, cmd: &str, req: Value) -> Value {
        self.app.call(cmd, self.request(req))
    }

    fn fail(&self, cmd: &str, req: Value) -> Value {
        self.app.invoke(cmd, self.request(req)).unwrap_err()
    }

    fn timelines(&self) -> Value {
        self.app
            .call("tl_timeline_list", json!({"context_id":self.context}))["timelines"]
            .clone()
    }

    fn view(&self) -> Value {
        view_of(
            &self.app,
            &self.context,
            &self.timelines()[0]["timeline_id"],
        )
    }

    fn scene(&self, title: &str) -> Value {
        self.change("tl_scene_create", create_request(&op(), title))["scene_id"].clone()
    }

    fn archive_op_count(&self) -> i64 {
        let path = self
            .root
            .path()
            .join("data/vaults")
            .join(self.vault_id.as_str().unwrap())
            .join("workspace.sqlite3");
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap()
            .query_row("SELECT count(*) FROM archive_ops", [], |row| row.get(0))
            .unwrap()
    }
}

fn view_of(app: &Harness, context: &Value, timeline: &Value) -> Value {
    app.call(
        "tl_view_get",
        json!({"context_id":context,"timeline_id":timeline}),
    )
}

// Tauri trả lỗi giải mã dạng chuỗi trước khi vào lệnh.
fn assert_missing_field(error: &Value, field: &str) {
    let expected = format!("missing field `{field}`");
    assert!(
        error.as_str().is_some_and(|text| text.contains(&expected)),
        "{error}"
    );
}

fn create_request(id: &str, title: &str) -> Value {
    json!({
        "op_id":id, "timeline_name":"Timeline chính", "fields":{"title":title},
        "position":{"volume_id":null,"before_scene_id":null}
    })
}

// Nghiệm thu P-B43: trọn ca ở Mục tiêu, từ Truyện chưa có Timeline.
#[test]
fn planned_scene_and_arc_lifecycle() {
    let f = Fixture::new(ModuleLevel::Basic);
    assert_eq!(f.timelines(), json!([]));

    let id = op();
    for _ in 0..2 {
        assert_eq!(
            f.change("tl_scene_create", create_request(&id, "Trả kiếm")),
            json!({"scene_id":id})
        );
    }
    let timelines = f.timelines();
    assert_eq!(timelines.as_array().unwrap().len(), 1);
    let timeline = timelines[0]["timeline_id"].clone();
    assert_eq!(
        timelines[0],
        json!({"context_id":f.context,"timeline_id":timeline,"kind":"story","name":"Timeline chính"})
    );
    let view = f.view();
    assert_eq!(view["timeline"], timelines[0]);
    // So trọn mục cảnh: không có khóa thứ tự nội bộ.
    assert_eq!(
        view["unallocated"],
        json!([{"scene_id":id,"title":"Trả kiếm","summary":null,"type_code":null,"arc_ids":[]}])
    );

    let volume = f.app.call(
        "lib_volume_create",
        json!({"op_id":op(),"story_id":f.story,"title":"Quyển 1"}),
    )["volume_id"]
        .clone();
    let chapter = f.app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":f.story,"context_id":null,"volume_id":volume}),
    )["chapter_id"]
        .clone();
    let position = json!({"volume_id":volume,"before_scene_id":null});
    assert_eq!(
        f.change("tl_scene_move", json!({"scene_id":id,"position":position})),
        json!({})
    );
    let scene_type = view["scene_types"][0]["type_code"].clone();
    assert!(scene_type.is_string(), "{view}");
    assert_eq!(
        f.change(
            "tl_scene_update",
            json!({"scene_id":id,"title":"Trả kiếm","summary":"Ở bến","type_code":scene_type}),
        ),
        json!({})
    );

    let arc = op();
    assert_eq!(
        f.change(
            "tl_arc_create",
            json!({"op_id":arc,"title":"Trả kiếm","color":null})
        ),
        json!({"arc_id":arc})
    );
    f.change(
        "tl_arc_update",
        json!({"arc_id":arc,"title":"Trả gươm","color":"#336699"}),
    );
    for target in [json!({"scene":id}), json!({"chapter":chapter})] {
        assert_eq!(
            f.change("tl_arc_member_add", json!({"arc_id":arc,"target":target})),
            json!({})
        );
    }
    let view = f.view();
    assert_eq!(view["unallocated"], json!([]));
    assert_eq!(
        view["volumes"][0]["planned_scenes"],
        json!([{"scene_id":id,"title":"Trả kiếm","summary":"Ở bến","type_code":scene_type,"arc_ids":[arc]}])
    );
    assert_eq!(view["volumes"][0]["volume_id"], volume);
    assert_eq!(view["chapters"][0]["chapter_id"], chapter);
    assert_eq!(view["chapters"][0]["volume_id"], volume);
    assert_eq!(view["chapters"][0]["arc_ids"], json!([arc]));
    assert_eq!(
        view["arcs"],
        json!([{"arc_id":arc,"title":"Trả gươm","color":"#336699"}])
    );

    f.change("tl_scene_archive", json!({"scene_id":id}));
    assert_eq!(f.view()["volumes"][0]["planned_scenes"], json!([]));
    f.change("tl_scene_restore", json!({"scene_id":id}));
    assert_eq!(f.view(), view);

    // Gỡ hai lần cho cùng kết quả.
    for _ in 0..2 {
        assert_eq!(
            f.change(
                "tl_arc_member_remove",
                json!({"arc_id":arc,"target":{"scene":id}})
            ),
            json!({})
        );
    }
    assert_eq!(
        f.view()["volumes"][0]["planned_scenes"][0]["arc_ids"],
        json!([])
    );
}

// Nghiệm thu P-B43: null xóa loại và tóm tắt, thiếu trường thì cảnh không đổi.
#[test]
fn scene_update_replaces_all_three_fields() {
    let f = Fixture::new(ModuleLevel::Basic);
    let id = f.scene("Trả kiếm");
    let scene_type = f.view()["scene_types"][0]["type_code"].clone();
    let full = json!({"scene_id":id,"title":"Trả kiếm","summary":"Ở bến","type_code":scene_type});
    f.change("tl_scene_update", full.clone());
    let before = f.view();
    for field in ["summary", "type_code"] {
        let mut req = full.clone();
        req["title"] = json!("Khác");
        req.as_object_mut().unwrap().remove(field);
        let error = f.fail("tl_scene_update", req);
        assert_missing_field(&error, field);
        assert_eq!(f.view(), before);
    }
    let mut unknown = full.clone();
    unknown["type_code"] = json!("missing");
    let error = f.fail("tl_scene_update", unknown);
    assert_eq!(error["code"], "input.invalid", "{error}");
    assert_eq!(f.view(), before);

    f.change(
        "tl_scene_update",
        json!({"scene_id":id,"title":"Trả kiếm","summary":null,"type_code":null}),
    );
    let scene = &f.view()["unallocated"][0];
    assert_eq!(scene["type_code"], Value::Null);
    assert_eq!(scene["summary"], Value::Null);
}

// Nghiệm thu P-B43: màu và nơi đến phải có mặt, thiếu thì không ghi đè ngầm.
#[test]
fn nullable_replacement_fields_must_be_present() {
    let f = Fixture::new(ModuleLevel::Basic);
    let id = f.scene("Trả kiếm");
    let arc = f.change("tl_arc_create", json!({"title":"Arc","color":"#336699"}))["arc_id"].clone();
    let before = f.view();
    let error = f.fail("tl_arc_update", json!({"arc_id":arc,"title":"Khác"}));
    assert_missing_field(&error, "color");
    let error = f.fail(
        "tl_scene_move",
        json!({"scene_id":id,"position":{"before_scene_id":null}}),
    );
    assert_missing_field(&error, "volume_id");
    assert_eq!(f.view(), before);
}

// Nghiệm thu P-B43: thiếu Timeline thì cần tên; có timeline_id thì bỏ qua tên.
#[test]
fn scene_create_needs_a_timeline_or_a_name() {
    let f = Fixture::new(ModuleLevel::Basic);
    for name in [Value::Null, json!(""), json!(" \t\n")] {
        let mut req = create_request(&op(), "Trả kiếm");
        req["timeline_name"] = name;
        let error = f.fail("tl_scene_create", req);
        assert_eq!(error["code"], "input.invalid", "{error}");
        assert_eq!(error["fields"][0]["field"], "timeline_name", "{error}");
    }
    let mut absent = create_request(&op(), "Trả kiếm");
    absent.as_object_mut().unwrap().remove("timeline_name");
    let error = f.fail("tl_scene_create", absent);
    assert_eq!(error["fields"][0]["field"], "timeline_name", "{error}");
    assert_eq!(f.timelines(), json!([]));

    let first = f.scene("Hai");
    let mut req = create_request(&op(), "Một");
    req["timeline_id"] = f.timelines()[0]["timeline_id"].clone();
    req["timeline_name"] = json!(" ");
    req["position"]["before_scene_id"] = first.clone();
    let second = f.change("tl_scene_create", req)["scene_id"].clone();
    let view = f.view();
    let order: Vec<_> = view["unallocated"]
        .as_array()
        .unwrap()
        .iter()
        .map(|scene| scene["scene_id"].clone())
        .collect();
    assert_eq!(order, [second, first]);
    assert_eq!(f.timelines()[0]["name"], "Timeline chính");
}

// Nghiệm thu P-B43: khôi phục bằng op_id mới, gửi lại không ghi thêm lượt.
#[test]
fn restore_retry_writes_one_operation() {
    let f = Fixture::new(ModuleLevel::Basic);
    let id = f.scene("Trả kiếm");
    let before = f.view();
    let archive = op();
    f.change("tl_scene_archive", json!({"op_id":archive,"scene_id":id}));
    let error = f.fail("tl_scene_restore", json!({"op_id":archive,"scene_id":id}));
    assert_eq!(error["code"], "conflict.state", "{error}");

    let count = f.archive_op_count();
    let restore = op();
    for _ in 0..2 {
        assert_eq!(
            f.change("tl_scene_restore", json!({"op_id":restore,"scene_id":id})),
            json!({})
        );
        assert_eq!(f.view(), before);
        assert_eq!(f.archive_op_count(), count + 1);
    }
}

// Nghiệm thu P-B43: hai lệnh đọc vẫn chạy khi Timeline tắt.
#[test]
fn reads_work_while_timeline_is_off() {
    let f = Fixture::new(ModuleLevel::Basic);
    f.scene("Trả kiếm");
    let (timelines, view) = (f.timelines(), f.view());
    f.level(ModuleLevel::Off);
    assert_eq!(f.timelines(), timelines);
    assert_eq!(f.view(), view);
}

// Nghiệm thu P-B43: mỗi lệnh giữ nguyên mã lỗi của lõi.
macro_rules! error_cases {
    ($($cmd:ident => $code:literal),+ $(,)?) => {$(
        #[test]
        fn $cmd() {
            check_error(stringify!($cmd), $code);
        }
    )+};
}
error_cases!(
    tl_view_get => "notfound.object",
    tl_timeline_list => "notfound.object",
    tl_scene_create => "module.off",
    tl_scene_update => "notfound.object",
    tl_scene_move => "notfound.object",
    tl_scenes_move => "notfound.object",
    tl_scene_archive => "notfound.object",
    tl_scene_restore => "notfound.object",
    tl_arc_create => "module.off",
    tl_arc_update => "notfound.object",
    tl_arc_member_add => "notfound.object",
    tl_arc_member_remove => "notfound.object",
    tl_arc_save => "module.off",
    tl_arc_archive => "notfound.object",
    tl_arc_restore => "notfound.object",
);

fn check_error(cmd: &str, code: &str) {
    let level = if code == "module.off" {
        ModuleLevel::Off
    } else {
        ModuleLevel::Basic
    };
    let f = Fixture::new(level);
    let mut req = json!({
        "op_id":op(), "context_id":f.context, "scene_id":op(), "arc_id":op(),
        "title":"Trả kiếm", "summary":null, "type_code":null, "color":null,
        "target":{"scene":op()}, "timeline_name":"Timeline chính",
        "fields":{"title":"Trả kiếm"}, "position":{"volume_id":null,"before_scene_id":null},
        "add":[], "remove":[],
        "moves":[{"scene_id":op(),"position":{"volume_id":null,"before_scene_id":null}}]
    });
    match cmd {
        "tl_view_get" => req["timeline_id"] = json!(op()),
        "tl_timeline_list" => req["context_id"] = json!(op()),
        _ => {}
    }
    let error = f.app.invoke(cmd, req).unwrap_err();
    assert_eq!(error["code"], code, "{cmd} {error}");
    if code == "module.off" {
        assert_eq!(error["detail"], "tl.lin", "{cmd} {error}");
    }
}

// Nghiệm thu P-B43: chụp và nạp bằng registry chung, đọc lại qua IPC.
#[test]
fn backup_keeps_scenes_and_arcs() {
    let f = Fixture::new(ModuleLevel::Basic);
    let id = f.scene("Trả kiếm");
    let chapter = f.app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":f.story,"context_id":null,"volume_id":null}),
    )["chapter_id"]
        .clone();
    let arc = f.change(
        "tl_arc_create",
        json!({"title":"Trả kiếm","color":"#336699"}),
    )["arc_id"]
        .clone();
    for target in [json!({"scene":id}), json!({"chapter":chapter})] {
        f.change("tl_arc_member_add", json!({"arc_id":arc,"target":target}));
    }
    let before = f.view();
    assert_eq!(before["unallocated"][0]["arc_ids"], json!([arc]));
    assert_eq!(before["chapters"][0]["arc_ids"], json!([arc]));

    let destination = f.root.path().join("backup");
    let restored = f.root.path().join("restored");
    for path in [&destination, &restored] {
        std::fs::create_dir(path).unwrap();
    }
    let job = Uuid::new_v4();
    f.app.call(
        "vault_backup_now",
        json!({
            "op_id":job, "destination":destination, "scope":{"kind":"story","id":f.story},
            "policy_version":1, "config_version":1
        }),
    );
    let done = finish(&f.app, job);
    assert_eq!(done["phase"], "done", "{done}");
    let package = Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package");
    let target = Harness::with_picker(&f.root.path().join("target"), Some(restored.clone()));
    let job = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({"op_id":job,"package_directory":package,"vault_folder":restored}),
    );
    let result = finish(&target, job);
    assert_eq!(result["phase"], "done", "{result}");
    target.open_vault();
    let timeline = &before["timeline"]["timeline_id"];
    assert_eq!(view_of(&target, &f.context, timeline), before);
}

// Nghiệm thu P-E01: gửi lại, tranh tạo, số cảnh và lỗi ghi.
#[test]
fn timeline_shelf() {
    let f = Fixture::new(ModuleLevel::Basic);
    let id = op();
    let req = json!({"op_id":id,"name":"Gió"});
    let created = f.change("tl_timeline_create", req.clone());
    assert_eq!(created["timeline"]["timeline_id"], json!(id));
    assert_eq!(f.change("tl_timeline_create", req), created);
    assert_eq!(
        f.change("tl_timeline_create", json!({"name":"Khác"})),
        created
    );
    let scene = f.scene("Một");
    f.scene("Hai");
    let list = || f.app.call("tl_timeline_all_list", json!({}));
    assert_eq!(list()["timelines"][0]["scene_count"], 2);
    f.change("tl_scene_archive", json!({"scene_id":scene}));
    let data = list();
    assert_eq!(data["timelines"][0]["scene_count"], 1);
    assert_eq!(data["stories"][0]["story_id"], f.story);
    f.level(ModuleLevel::Off);
    assert_eq!(
        f.fail("tl_timeline_create", json!({"name":"Tắt"}))["code"],
        "module.off"
    );
    assert_eq!(list()["timelines"][0]["name"], "Gió");
}

// Nghiệm thu P-C44 phần 1, ca 5: ba cảnh cuối qua IPC, Timeline tắt vẫn đọc được; ngữ cảnh của nơi khác thì từ chối.
#[test]
fn last_scenes() {
    let f = Fixture::new(ModuleLevel::Basic);
    for title in ["Một", "Hai", "Ba", "Bốn"] {
        f.scene(title);
    }
    f.level(ModuleLevel::Off);
    let req = |story: Value, limit| json!({"context_id":f.context,"story_id":story,"limit":limit});
    let found = f.app.call("tl_last_scenes", req(json!(f.story), 3));
    let scenes = found["scenes"].as_array().unwrap();
    let titles: Vec<_> = scenes.iter().map(|scene| &scene["title"]).collect();
    assert_eq!(titles, ["Hai", "Ba", "Bốn"]);
    assert!(scenes.iter().all(|scene| scene["number"].is_null()));
    for (story, limit, code) in [
        (json!(f.story), 0, "input.invalid"),
        (json!(op()), 3, "notfound.object"),
    ] {
        let error = f.app.invoke("tl_last_scenes", req(story, limit));
        assert_eq!(error.unwrap_err()["code"], code);
    }
}

// P-F27 Phần 2: đổi tên, gửi lại, tên trống, Timeline lạ, tính năng tắt.
#[test]
fn timeline_rename() {
    let f = Fixture::new(ModuleLevel::Basic);
    let id = op();
    f.change("tl_timeline_create", json!({"op_id":id,"name":"Bờ xa"}));
    let name = || f.app.call("tl_timeline_all_list", json!({}))["timelines"][0]["name"].clone();
    let req = json!({"op_id":op(),"timeline_id":id,"name":"Bờ gần"});
    f.change("tl_timeline_rename", req.clone());
    f.change("tl_timeline_rename", req);
    assert_eq!(name(), "Bờ gần");
    let refused = |timeline: &Value, name: &str| {
        f.fail(
            "tl_timeline_rename",
            json!({"timeline_id":timeline,"name":name}),
        )["code"]
            .clone()
    };
    assert_eq!(refused(&json!(id), " \t "), "input.invalid");
    assert_eq!(refused(&json!(op()), "Khác"), "notfound.object");
    f.level(ModuleLevel::Off);
    assert_eq!(refused(&json!(id), "Tắt"), "module.off");
    assert_eq!(name(), "Bờ gần");
}

// Chuỗi lệnh ghi dùng chung với cầu mẫu của app (`sample-timelines.test.js`): hai bên trả cùng kết quả, cùng mã lỗi.
#[test]
fn timeline_writes_match_the_sample_bridge() {
    fn real(value: &Value, ids: &mut HashMap<String, Value>) -> Value {
        match value {
            Value::String(text) if text.starts_with('@') => ids
                .entry(text.clone())
                .or_insert_with(|| json!(op()))
                .clone(),
            Value::Array(items) => items.iter().map(|item| real(item, ids)).collect(),
            Value::Object(fields) => fields
                .iter()
                .map(|(key, item)| (key.clone(), real(item, ids)))
                .collect(),
            other => other.clone(),
        }
    }
    let cases: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../docs/phat-trien/hop-dong/mau-timeline/tl_write_cases.json"
    )))
    .unwrap();
    let f = Fixture::new(ModuleLevel::Basic);
    let mut ids = HashMap::from([("@context".to_owned(), f.context.clone())]);
    for (index, step) in cases["steps"].as_array().unwrap().iter().enumerate() {
        let command = step["command"].as_str().unwrap();
        let req = f.request(real(&step["req"], &mut ids));
        let answer = match f.app.invoke(command, req) {
            Ok(result) => json!({"result":result}),
            Err(error) => json!({"error":error["code"]}),
        };
        let expected = match step.get("error") {
            Some(code) => json!({"error":code}),
            None => json!({"result":real(&step["result"], &mut ids)}),
        };
        assert_eq!(answer, expected, "step {index}: {command}");
    }
    let mut view = view_of(&f.app, &f.context, &ids["@line"]);
    let types = view.as_object_mut().unwrap().remove("scene_types").unwrap();
    assert!(!types.as_array().unwrap().is_empty());
    assert_eq!(view, real(&cases["view"], &mut ids));
}

// Nghiệm thu P-E01: lỗi đọc qua adapter khi chưa có kho.
#[test]
fn timeline_shelf_without_session() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(root.path(), None);
    assert_eq!(
        app.invoke("tl_timeline_all_list", json!({})).unwrap_err()["code"],
        "conflict.state"
    );
}

// Nghiệm thu P-E19: tạo, sửa, xóa và Hoàn tác Arc qua IPC; lỗi giữ nguyên mã lõi.
#[test]
fn arc_save_archive_and_restore() {
    let f = Fixture::new(ModuleLevel::Basic);
    let scene = f.scene("Trả lại lá thư");
    let target = json!({"scene":scene});
    let arc = op();
    let create = json!({"op_id":arc,"arc_id":null,"title":"Chờ con nước lớn","color":"#336699","add":[target],"remove":[]});
    for _ in 0..2 {
        assert_eq!(
            f.change("tl_arc_save", create.clone()),
            json!({"arc_id":arc,"added":[target],"removed":[]})
        );
    }
    let mut other = create.clone();
    other["title"] = json!("Khác");
    assert_eq!(f.fail("tl_arc_save", other)["code"], "conflict.state");
    for field in ["arc_id", "color"] {
        let mut req = create.clone();
        req.as_object_mut().unwrap().remove(field);
        assert_missing_field(&f.fail("tl_arc_save", req), field);
    }
    let created = f.view();
    f.change("tl_arc_archive", json!({"arc_id":arc}));
    assert_eq!(f.view()["arcs"], json!([]));
    let restore = json!({"arc_id":arc});
    assert_eq!(f.change("tl_arc_restore", restore.clone()), json!({}));
    assert_eq!(f.view(), created);
    assert_eq!(f.fail("tl_arc_restore", restore)["code"], "conflict.state");

    assert_eq!(
        f.change(
            "tl_arc_save",
            json!({"arc_id":arc,"title":"Nước lớn","color":null,"add":[],"remove":[target]})
        ),
        json!({"arc_id":arc,"added":[],"removed":[target]})
    );
    assert_eq!(
        f.view()["arcs"],
        json!([{"arc_id":arc,"title":"Nước lớn","color":null}])
    );
}
