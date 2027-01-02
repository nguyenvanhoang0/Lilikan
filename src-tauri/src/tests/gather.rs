//! Gom Chương, hoàn tác lượt gom và nhãn Chương qua IPC (P-E11).
use super::*;
use lilikan_core::{
    common::id::{ContextId, OpId, StoryId, VolumeId},
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
    modules::{
        m01_idea::{CreateIdea, create_idea, idea_volume, place_idea_in_volume},
        m04_tl::{SceneFields, ScenePosition, create_scene, create_timeline, read_timeline},
    },
};

struct Shelf {
    app: Harness,
    story: Value,
    context: Value,
    chapters: Vec<Value>,
}

impl Shelf {
    /// Truyện có ba Chương có tên, đều ngoài Quyển.
    fn new(root: &Path) -> Self {
        let folder = root.join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.join("data"), Some(folder));
        app.open_vault();
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let context = app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
        let chapters = ["Mưa", "Gió", "Nắng"].map(|title| {
            let id = app.call(
                "lib_chapter_create",
                json!({ "op_id": op(), "story_id": story, "context_id": null, "volume_id": null }),
            )["chapter_id"]
                .clone();
            app.call(
                "lib_chapter_update",
                json!({ "op_id": op(), "story_id": story, "chapter_id": id, "title": title }),
            );
            id
        });
        Self {
            app,
            story,
            context,
            chapters: chapters.into(),
        }
    }

    fn list(&self) -> Value {
        self.app.call(
            "lib_chapter_list",
            json!({ "story_id": self.story, "context_id": null, "scope": "story", "volume_id": null }),
        )
    }

    fn volumes(&self) -> Vec<Value> {
        let story = self
            .app
            .call("lib_story_get", json!({ "story_id": self.story }));
        story["volumes"].as_array().unwrap().clone()
    }

    fn gather(&self, stamp: &Value) -> Value {
        let moves: Vec<_> = self
            .chapters
            .iter()
            .map(|id| json!({ "chapter_id": id, "before_chapter_id": null }))
            .collect();
        json!({
            "op_id": op(), "story_id": self.story, "context_id": self.context,
            "stamp": stamp, "volume": { "kind": "new" }, "moves": moves,
        })
    }

    fn undo(&self, gathered: &Value) -> Result<Value, Value> {
        self.app.invoke(
            "lib_chapters_move_undo",
            json!({ "op_id": op(), "move_op_id": gathered["op_id"] }),
        )
    }
}

fn typed<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

// Nghiệm thu P-E11: gom ba Chương vào Quyển mới, gửi lại không tạo Quyển thứ hai, hoàn tác về như cũ.
#[test]
fn gathers_and_undoes_through_ipc() {
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::new(root.path());
    let before = shelf.list();
    let req = shelf.gather(&before["stamp"]);
    let res = shelf.app.call("lib_chapters_move", req.clone());
    assert_eq!(res["volume_created"], true);
    assert_eq!(shelf.app.call("lib_chapters_move", req.clone()), res);
    assert_eq!(shelf.volumes().len(), 1);
    for (index, chapter) in shelf.list()["chapters"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(chapter["volume_id"], res["volume_id"]);
        assert_eq!(chapter["chapter_no"], index + 1);
    }
    assert_eq!(shelf.undo(&req).unwrap(), json!({}));
    assert_eq!(shelf.list(), before);
    assert!(shelf.volumes().is_empty());
}

/// Dựng Truyện của một ca trong tệp mẫu qua lệnh, trả mã Quyển và mã Chương theo thứ tự trong ca.
fn lay_out(shelf: &Shelf, case: &Value) -> (Vec<Value>, Vec<Value>) {
    let (app, story) = (&shelf.app, &shelf.story);
    let volumes: Vec<_> = (0..case["volumes"].as_u64().unwrap())
        .map(|index| {
            let id = app.call(
                "lib_volume_create",
                json!({ "op_id": op(), "story_id": story }),
            )["volume_id"]
                .clone();
            app.call(
                "lib_volume_update",
                json!({ "op_id": op(), "story_id": story, "volume_id": id,
                    "title": format!("Quyển {index}") }),
            );
            id
        })
        .collect();
    let places = case["places"].as_array().unwrap();
    let mut chapters = shelf.chapters.clone();
    for index in chapters.len()..places.len() {
        let id = app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story, "context_id": null, "volume_id": null }),
        )["chapter_id"]
            .clone();
        app.call(
            "lib_chapter_update",
            json!({ "op_id": op(), "story_id": story, "chapter_id": id,
                "title": format!("Chương {index}") }),
        );
        chapters.push(id);
    }
    for (index, place) in places.iter().enumerate() {
        if let Some(volume) = place.as_u64() {
            app.call(
                "lib_chapter_move",
                json!({ "op_id": op(), "story_id": story, "context_id": null,
                    "chapter_id": chapters[index], "volume_id": volumes[volume as usize],
                    "before_chapter_id": chapters.get(index + 1) }),
            );
        }
    }
    if let Some(index) = case["archived"].as_u64() {
        app.call(
            "vault_archive",
            json!({ "op_id": op(), "object_id": chapters[index as usize], "undo_of_op_id": null }),
        );
    }
    (volumes, chapters)
}

// Nghiệm thu P-G80 qua IPC. Cùng tệp mẫu với cầu mẫu (`sample-volume-moves.test.js`), để màn chạy
// đúng trên cầu mẫu cũng đúng trên kho thật.
#[test]
fn volume_moves_answer_like_the_sample_bridge() {
    let file: Value = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-g80/volume-moves.json"
    ))
    .unwrap();
    for case in file["cases"].as_array().unwrap() {
        let name = &case["name"];
        let root = tempfile::tempdir().unwrap();
        let shelf = Shelf::new(root.path());
        let (volumes, chapters) = lay_out(&shelf, case);
        let indexes = |items: &Value, key: &str, ids: &[Value]| -> Vec<Value> {
            items
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|item| ids.iter().position(|id| *id == item[key]))
                .map(|index| json!(index))
                .collect()
        };
        let before = (shelf.list(), shelf.volumes());
        let target = case["before"].as_u64();
        let mut req = json!({
            "op_id": op(), "story_id": shelf.story, "context_id": shelf.context,
            "stamp": before.0["stamp"], "volume_id": volumes[case["volume"].as_u64().unwrap() as usize],
            "before_volume_id": target.map(|index| &volumes[index as usize]),
        });
        let answer = shelf.app.invoke("lib_volume_chapters_move", req.clone());
        if let Some(code) = case.get("error") {
            let error = answer.unwrap_err();
            assert_eq!(error["code"], *code, "{name}");
            let field = error["fields"][0].get("field").cloned().unwrap_or_default();
            assert_eq!(field, case["field"], "{name}");
            assert_eq!((shelf.list(), shelf.volumes()), before, "{name}");
            continue;
        }
        let res = answer.unwrap();
        let keys: Vec<_> = res.as_object().unwrap().keys().cloned().collect();
        assert_eq!(json!(keys), file["answer_keys"], "{name}");
        assert_eq!(
            json!(indexes(&res["volumes"], "volume_id", &volumes)),
            case["volume_order"],
            "{name}"
        );
        assert_eq!(
            json!(indexes(&res["chapters"], "chapter_id", &chapters)),
            case["order"],
            "{name}"
        );
        let list = shelf.list();
        assert_eq!(
            (&res["chapters"], &res["stamp"]),
            (&list["chapters"], &list["stamp"])
        );
        assert_eq!(res["volumes"], json!(shelf.volumes()));
        assert_eq!(
            shelf.app.call("lib_volume_chapters_move", req.clone()),
            res,
            "{name}"
        );
        assert_eq!(shelf.undo(&req).unwrap(), json!({}), "{name}");
        assert_eq!((shelf.list(), shelf.volumes()), before, "{name}");
        assert_eq!(shelf.undo(&req).unwrap_err()["code"], "conflict.state");

        if let Some(index) = case["archived"].as_u64() {
            // Ca 9, 9b: lấy lại giữa lượt dời và Hoàn tác.
            req["op_id"] = json!(op());
            shelf.app.call("lib_volume_chapters_move", req.clone());
            shelf.app.call(
                "vault_restore",
                json!({ "op_id": op(), "object_id": chapters[index as usize],
                    "outside_volume": false }),
            );
            let told = || json!(indexes(&shelf.list()["chapters"], "chapter_id", &chapters));
            assert_eq!(told(), case["restored_order"], "{name}");
            assert_eq!(shelf.undo(&req).unwrap(), json!({}), "{name}");
            assert_eq!(told(), json!((0..chapters.len()).collect::<Vec<_>>()));
        }

        req["op_id"] = json!(op());
        req["stamp"] = json!("stale");
        let error = shelf
            .app
            .invoke("lib_volume_chapters_move", req)
            .unwrap_err();
        assert_eq!(error["code"], "conflict.stale", "{name}");
    }
}

// Nghiệm thu P-E11: mỗi lệnh trả nguyên mã lỗi của lõi.
#[test]
fn commands_pass_core_errors_through() {
    let root = tempfile::tempdir().unwrap();
    let shelf = Shelf::new(root.path());
    let stale = shelf.gather(&json!("stale"));
    let nobody = Uuid::new_v4();
    let before = shelf.list();
    for (command, req, code) in [
        ("lib_chapters_move", stale, "conflict.stale"),
        (
            "lib_chapters_move_undo",
            json!({ "op_id": op(), "move_op_id": nobody }),
            "conflict.state",
        ),
        (
            "lib_chapter_stages_get",
            json!({ "story_id": nobody, "context_id": null }),
            "notfound.object",
        ),
        (
            "lib_progress_undo",
            json!({ "progress_id": nobody }),
            "notfound.object",
        ),
    ] {
        let error = shelf.app.invoke(command, req).unwrap_err();
        assert_eq!(error["code"], code, "{command}: {error}");
    }
    assert_eq!(shelf.list(), before);
    assert!(shelf.volumes().is_empty());
}

// Nghiệm thu P-E11: Quyển mới đã có ý tưởng hoặc cảnh dự kiến thì hoàn tác giữ Quyển lại.
#[test]
fn undo_keeps_a_new_volume_that_modules_use() {
    for scene in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let shelf = Shelf::new(root.path());
        let req = shelf.gather(&shelf.list()["stamp"]);
        let gathered = shelf.app.call("lib_chapters_move", req.clone());
        let volume_id: VolumeId = typed(&gathered["volume_id"]);
        let story_id: StoryId = typed(&shelf.story);
        let context_id: ContextId = typed(&shelf.context);
        let vault = shelf
            .app
            .webview
            .state::<AppState>()
            .session()
            .unwrap()
            .vault
            .clone();
        let enable = |change| {
            let req = CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story_id),
                change,
            };
            cfg_module_set(&vault, req, 1).unwrap();
        };
        let (mut idea, mut timeline) = (None, None);
        if scene {
            enable(ModuleChange::Module {
                module_code: "m04_tl".into(),
                level: ModuleLevel::Basic.into(),
            });
            let line = create_timeline(&vault, context_id, OpId::new(), "Tuyến kể")
                .unwrap()
                .key;
            create_scene(
                &vault,
                line,
                OpId::new(),
                SceneFields {
                    title: "Mở đầu",
                    summary: None,
                    type_code: None,
                },
                ScenePosition {
                    volume_id: Some(volume_id),
                    before_scene_id: None,
                },
                2,
            )
            .unwrap();
            timeline = Some(line);
        } else {
            enable(ModuleChange::Feature {
                feature_key: "idea.quick".into(),
                enabled: true.into(),
            });
            let created = create_idea(
                &vault,
                CreateIdea {
                    op_id: OpId::new(),
                    scope_id: story_id.0,
                    title: None,
                    body: "Ý đặt theo Quyển.",
                },
                2,
            )
            .unwrap();
            place_idea_in_volume(&vault, OpId::new(), created, context_id, volume_id, 3).unwrap();
            idea = Some(created);
        }

        shelf.undo(&req).unwrap();
        assert_eq!(shelf.volumes().len(), 1, "scene: {scene}");
        assert_eq!(shelf.volumes()[0]["volume_id"], gathered["volume_id"]);
        let list = shelf.list();
        assert!(
            list["chapters"]
                .as_array()
                .unwrap()
                .iter()
                .all(|chapter| chapter["volume_id"].is_null())
        );
        if let Some(idea) = idea {
            assert_eq!(
                idea_volume(&vault, idea, context_id).unwrap(),
                Some(volume_id)
            );
        }
        if let Some(line) = timeline {
            let read = read_timeline(&vault, line).unwrap();
            assert_eq!(read.volumes[0].planned_scenes.len(), 1);
        }

        // Nghiệm thu P-A96 phần 2 ca 6: Quyển chưa đặt tên, không Chương mà còn mục của mô-đun thì
        // «Quyển mới» và lượt gom vào Quyển mới đều tạo Quyển khác.
        let again = shelf.gather(&list["stamp"]);
        let second = shelf.app.call("lib_chapters_move", again.clone());
        assert_eq!(second["volume_created"], true, "scene: {scene}");
        shelf.undo(&again).unwrap();
        let made = shelf.app.call(
            "lib_volume_create",
            json!({ "op_id": op(), "story_id": shelf.story }),
        );
        assert_eq!(made["reused"], false, "scene: {scene}");
        let moved = shelf.app.call(
            "lib_volume_move",
            json!({
                "op_id": op(), "story_id": shelf.story,
                "volume_id": made["volume_id"], "before_volume_id": gathered["volume_id"],
            }),
        );
        assert_eq!(moved["volumes"], json!(shelf.volumes()));
        assert_eq!(moved["volumes"][0]["volume_id"], made["volume_id"]);
        assert_eq!(moved["volumes"][1]["volume_id"], gathered["volume_id"]);
    }
}

// Nghiệm thu P-E11: Xong nháp ở bản cũ, chọn lại ở bản mới, hoàn tác về đúng hàng cũ, kể cả sau khi mở lại kho.
#[test]
fn stages_read_and_undo_through_ipc() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, q, old, mut new) = super::b88::setup(root.path());
    let read = |app: &Harness| {
        app.call(
            "lib_chapter_stages_get",
            json!({ "story_id": story, "context_id": null }),
        )
    };
    app.call("lib_progress_confirm", old.clone());
    let before = read(&app);
    let row = &before["chapters"][0];
    assert_eq!(before["kinds"][0]["numbering"], "main_seq");
    assert_eq!(row["latest_revision_id"], new["revision_id"]);
    assert_eq!(row["stages"][0]["revision_id"], old["revision_id"]);
    assert!(row["stages"][0]["revision_saved_utc_ms"].is_i64());
    assert_eq!(app.call("lib_progress_get", q)["stages"], row["stages"]);

    new["stage_code"] = json!("draft_done");
    app.call("lib_progress_confirm", new.clone());
    assert_ne!(read(&app), before);
    drop(app);
    let app = Harness::with_picker(&root.path().join("data"), Some(root.path().join("vault")));
    app.open_vault();
    let undo = json!({ "progress_id": new["op_id"] });
    assert_eq!(app.call("lib_progress_undo", undo.clone()), json!({}));
    assert_eq!(read(&app), before);
    let again = app.invoke("lib_progress_undo", undo).unwrap_err();
    assert_eq!(again["code"], "conflict.state");
}

// Nghiệm thu P-G61: ba lệnh của lượt đặt nhãn nhiều Chương qua IPC, còn hoàn tác được sau khi mở lại kho.
#[test]
fn a_batch_of_stages_goes_through_ipc() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, q, _, edited) = super::b88::setup(root.path());
    let blank = app.call(
        "lib_chapter_create",
        json!({ "op_id": op(), "story_id": story, "context_id": null, "volume_id": null }),
    )["chapter_id"]
        .clone();
    let read = |app: &Harness| {
        app.call(
            "lib_chapter_stages_get",
            json!({ "story_id": story, "context_id": null }),
        )
    };
    let before = read(&app);
    let batch = op();
    let written = q["chapter_id"].clone();
    let mut req = json!({
        "op_id": batch, "context_id": q["context_id"],
        "chapter_ids": [written, blank], "stage_code": "edited",
    });
    let seen = app.call("lib_progress_confirm_many_preview", req.clone());
    assert_eq!(seen["blocked"][0]["chapter_id"], blank);
    assert_eq!(seen["blocked"][0]["reason"], "empty");
    let refused = app
        .invoke("lib_progress_confirm_many", req.clone())
        .unwrap_err();
    assert_eq!(refused["code"], "conflict.state");
    assert_eq!(
        refused["fields"],
        json!([{ "field": blank, "reason_key": "empty" }])
    );
    assert_eq!(read(&app), before);

    req["chapter_ids"] = json!([written]);
    for _ in 0..2 {
        assert_eq!(
            app.call("lib_progress_confirm_many", req.clone()),
            json!({ "batch_id": batch })
        );
    }
    let stage = read(&app)["chapters"][0]["stages"][0].clone();
    assert_eq!(stage["revision_id"], edited["revision_id"]);
    drop(app);
    let app = Harness::with_picker(&root.path().join("data"), Some(root.path().join("vault")));
    app.open_vault();
    let undo = json!({ "target_op_id": batch });
    for _ in 0..2 {
        assert_eq!(
            app.call("lib_progress_confirm_many_undo", undo.clone()),
            json!({})
        );
    }
    assert_eq!(read(&app), before);
}
