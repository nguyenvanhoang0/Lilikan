//! Nghiệm thu P-C26 qua IPC: cfg_scope_get (Thư viện, Truyện, Quyển, chỉ đọc, lỗi) và library_id trên Kệ.
//! Cuối tệp: nghiệm thu P-E04, `cfg_tools_get` và `cfg_tools_change`.

use lilikan_core::{
    common::id::{LibraryId, OpId, StoryId},
    foundation::{
        n1_vault::storage::DbFile,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, Selection, cfg_module_set,
        },
    },
};
use serde_json::json;
use uuid::Uuid;

use super::{Harness, op};

fn start(root: &std::path::Path, name: &str) -> Harness {
    let folder = root.join(name);
    std::fs::create_dir_all(&folder).unwrap();
    Harness::with_picker(&root.join(format!("{name}-data")), Some(folder))
}

#[test]
fn cfg_scope_get_reads_library_story_volume_and_preserves_errors() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    app.open_vault();

    // Lượt mở kho tạo phạm vi Thư viện: lib_shelf_list trả library_id và library_context_id cùng có mặt.
    let initial_shelf = app.call("lib_shelf_list", json!({}));
    assert_eq!(
        initial_shelf["library_context_id"].is_null(),
        initial_shelf["library_id"].is_null()
    );
    assert!(initial_shelf["library_id"].is_string());

    // Tạo hai Truyện và một Quyển.
    let story_a: Uuid = serde_json::from_value(
        app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone(),
    )
    .unwrap();
    // Đặt tên để lượt tạo thứ hai không mở lại Truyện A đang trống.
    app.call(
        "lib_story_update",
        json!({ "op_id": op(), "story_id": story_a, "title": "Mùa gió chướng" }),
    );
    let story_b: Uuid = serde_json::from_value(
        app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone(),
    )
    .unwrap();
    assert_ne!(story_a, story_b);
    let volume_a: Uuid = serde_json::from_value(
        app.call(
            "lib_volume_create",
            json!({ "op_id": op(), "story_id": story_a }),
        )["volume_id"]
            .clone(),
    )
    .unwrap();

    // lib_shelf_list trả library_id khớp bảng scopes.
    let shelf = app.call("lib_shelf_list", json!({}));
    let library_id: Uuid = serde_json::from_value(shelf["library_id"].clone()).unwrap();
    let vault = app.state().session().unwrap().vault.clone();
    let db_library: [u8; 16] = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(library_id.into_bytes(), db_library);
    assert!(shelf["library_context_id"].is_string());

    // Tắt Ý tưởng ở Truyện A; Truyện B giữ bật mặc định.
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(story_a)),
            change: ModuleChange::Module {
                module_code: "m01_idea".into(),
                level: Selection::Explicit(ModuleLevel::Off),
            },
        },
        10,
    )
    .unwrap();

    let lib_cfg = app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": "library", "id": library_id } }),
    );
    assert_eq!(lib_cfg["features"]["idea.quick"]["value"], json!(true));
    assert!(lib_cfg["modules"]["m01_idea"]["source"].is_object());

    let story_a_cfg = app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": "story", "id": story_a } }),
    );
    assert_eq!(story_a_cfg["features"]["idea.quick"]["value"], json!(false));
    assert_eq!(story_a_cfg["modules"]["m01_idea"]["value"], json!("off"));
    assert_eq!(
        story_a_cfg["modules"]["m01_idea"]["source"],
        json!({ "kind": "scope", "target": { "kind": "story", "id": story_a } })
    );

    let story_b_cfg = app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": "story", "id": story_b } }),
    );
    assert_eq!(story_b_cfg["features"]["idea.quick"]["value"], json!(true));

    let volume_a_cfg = app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": "volume", "id": volume_a } }),
    );
    assert_eq!(
        volume_a_cfg["features"]["idea.quick"]["value"],
        json!(false)
    );

    // Đích không tồn tại trả nguyên mã notfound.* của lõi.
    let missing_story = app
        .invoke(
            "cfg_scope_get",
            json!({ "target": { "kind": "story", "id": Uuid::new_v4() } }),
        )
        .unwrap_err();
    assert_eq!(missing_story["code"], "notfound.object");

    let missing_volume = app
        .invoke(
            "cfg_scope_get",
            json!({ "target": { "kind": "volume", "id": Uuid::new_v4() } }),
        )
        .unwrap_err();
    assert_eq!(missing_volume["code"], "notfound.object");

    let missing_library = app
        .invoke(
            "cfg_scope_get",
            json!({ "target": { "kind": "library", "id": LibraryId::new() } }),
        )
        .unwrap_err();
    assert_eq!(missing_library["code"], "notfound.object");

    // Mở lại ở chế độ chỉ đọc: cfg_scope_get vẫn đọc được cho Thư viện, Truyện và Quyển.
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "INSERT INTO vault_capabilities
                 (capability_key, owner_part, format_version, need_to_write, first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
            )?;
            Ok(())
        })
        .unwrap();
    drop(vault);
    app.state().close_vault();
    assert_eq!(app.open_vault()["status"], "opened");
    assert!(app.state().session().unwrap().vault.is_read_only());

    let ro_story_a = app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": "story", "id": story_a } }),
    );
    assert_eq!(ro_story_a["features"]["idea.quick"]["value"], json!(false));
    let ro_library = app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": "library", "id": library_id } }),
    );
    assert_eq!(ro_library["features"]["idea.quick"]["value"], json!(true));
    let ro_volume = app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": "volume", "id": volume_a } }),
    );
    assert_eq!(ro_volume["features"]["idea.quick"]["value"], json!(false));
}

/// Kho có một Truyện, một Quyển; trả đích của từng nơi theo dạng dây.
fn tools_vault(root: &std::path::Path) -> (Harness, serde_json::Value, serde_json::Value) {
    let app = start(root, "vault");
    app.open_vault();
    let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    let volume = app.call(
        "lib_volume_create",
        json!({ "op_id": op(), "story_id": story }),
    )["volume_id"]
        .clone();
    (
        app,
        json!({ "kind": "story", "id": story }),
        json!({ "kind": "volume", "id": volume }),
    )
}

fn wiki_off() -> serde_json::Value {
    json!({ "kind": "switch", "module": "m02_wiki", "on": false })
}

/// Nghiệm thu P-E04: đọc công cụ ở ba phạm vi; Thư viện không cần ID; đích không có trả nguyên mã lõi.
#[test]
fn cfg_tools_get_reads_three_scopes_and_keeps_the_core_code() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, volume) = tools_vault(root.path());
    for target in [json!({ "kind": "library" }), story, volume] {
        let read = app.call("cfg_tools_get", json!({ "target": target }));
        assert_eq!(read["kit"], json!(null));
        assert_eq!(read["own_modules"], json!([]));
        assert_eq!(read["stamp"].as_str().unwrap().len(), 64);
        let features = &read["configuration"]["features"];
        assert_eq!(features["wiki.prof"]["value"], json!(true));
        assert_eq!(features["wiki.prop"]["value"], json!(false));
    }
    let missing = json!({ "target": { "kind": "story", "id": Uuid::new_v4() } });
    let error = app.invoke("cfg_tools_get", missing).unwrap_err();
    assert_eq!(error["code"], "notfound.object");
}

/// Nghiệm thu P-E04: xem trước không ghi, áp rồi hoàn tác; gửi lại cùng `op_id` không tạo lượt thứ hai.
#[test]
fn cfg_tools_change_previews_applies_and_undoes() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, volume) = tools_vault(root.path());
    let read = |target: &serde_json::Value| app.call("cfg_tools_get", json!({ "target": target }));
    let start = read(&story);

    let seen = app.call(
        "cfg_tools_change",
        json!({ "op_id": op(), "target": story, "stamp": null,
                "action": { "kind": "preview", "edit": wiki_off() } }),
    );
    assert_eq!(seen["before"]["modules"]["m03_rel"], "basic");
    assert_eq!(seen["after"]["modules"]["m03_rel"], "off");
    assert_eq!(seen["volumes"], json!([]));
    assert_eq!(read(&story), start);

    let apply = json!({ "op_id": op(), "target": story, "stamp": seen["stamp"],
                        "action": { "kind": "apply", "edit": wiki_off() } });
    let done = app.call("cfg_tools_change", apply.clone());
    assert_eq!(done["after"], seen["after"]);
    let applied = read(&story);
    assert_eq!(applied["own_modules"], json!(["m02_wiki"]));
    assert_eq!(applied["stamp"], done["stamp"]);
    assert_eq!(
        read(&volume)["configuration"]["features"]["wiki.prof"]["value"],
        json!(false)
    );
    assert_eq!(app.call("cfg_tools_change", apply.clone()), done);
    assert_eq!(read(&story), applied);

    let undo = json!({ "op_id": op(), "target": story, "stamp": null,
                       "action": { "kind": "undo", "op_id": apply["op_id"] } });
    app.call("cfg_tools_change", undo.clone());
    assert_eq!(read(&story), start);
    // Hoàn tác mất kết quả rồi bấm lại: vẫn báo xong, không báo «đã đổi tiếp».
    app.call("cfg_tools_change", undo);
    assert_eq!(read(&story), start);
}

/// Nghiệm thu P-E04: dấu cũ, lượt đã đổi tiếp, lượt không có và thao tác sai trả nguyên mã lõi, không ghi.
#[test]
fn cfg_tools_change_keeps_every_core_code() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, _) = tools_vault(root.path());
    let send = |stamp: &serde_json::Value, action: serde_json::Value| {
        let op_id = op();
        let req = json!({ "op_id": op_id, "target": story, "stamp": stamp, "action": action });
        (json!(op_id), app.invoke("cfg_tools_change", req))
    };
    let code = |sent: (
        serde_json::Value,
        Result<serde_json::Value, serde_json::Value>,
    )| { sent.1.unwrap_err()["code"].clone() };
    let none = json!(null);
    let old = app.call("cfg_tools_get", json!({ "target": story }))["stamp"].clone();
    let (first, done) = send(&old, json!({ "kind": "apply", "edit": wiki_off() }));
    let stamp = done.unwrap()["stamp"].clone();

    assert_eq!(
        code(send(&old, json!({ "kind": "apply", "edit": wiki_off() }))),
        "conflict.stale"
    );
    let wiki_on = json!({ "kind": "switch", "module": "m02_wiki", "on": true });
    send(&stamp, json!({ "kind": "apply", "edit": wiki_on }))
        .1
        .unwrap();
    assert_eq!(
        code(send(&none, json!({ "kind": "undo", "op_id": first }))),
        "conflict.state"
    );
    assert_eq!(
        code(send(&none, json!({ "kind": "undo", "op_id": op() }))),
        "notfound.object"
    );
    let unknown = json!({ "kind": "reset", "module": "m99" });
    assert_eq!(
        code(send(&none, json!({ "kind": "preview", "edit": unknown }))),
        "input.invalid"
    );
}

/// Áp một thao tác công cụ với dấu vừa đọc.
fn apply_tools(
    app: &Harness,
    target: &serde_json::Value,
    edit: serde_json::Value,
) -> serde_json::Value {
    let stamp = app.call("cfg_tools_get", json!({ "target": target }))["stamp"].clone();
    app.call(
        "cfg_tools_change",
        json!({ "op_id": op(), "target": target, "stamp": stamp,
                "action": { "kind": "apply", "edit": edit } }),
    )
}

/// Nghiệm thu P-E04 (P-C25 câu 1), đổi theo P-F62 hàng 9: dòng Quan hệ mà Quyển ghim từ bản trước vẫn nằm trong kho
/// nhưng không dùng; Truyện về Viết tự do thì Quyển theo Truyện, và lượt ghi mới ở Quyển bị từ chối.
#[test]
fn cfg_tools_change_ignores_the_stored_relations_of_a_volume() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, volume) = tools_vault(root.path());
    let id: Uuid = serde_json::from_value(volume["id"].clone()).unwrap();
    let vault = app.state().session().unwrap().vault.clone();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO module_preferences
                     (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
                 VALUES (?1, 'volume', 'm03_rel', 'basic', 1, 1)",
                [id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let free = json!({ "kind": "kit", "base": "free", "packs": [] });
    let done = apply_tools(&app, &story, free);
    assert_eq!(done["volumes"], json!([]));
    let read = app.call("cfg_tools_get", json!({ "target": volume }));
    assert_eq!(read["own_modules"], json!([]));
    assert_eq!(
        read["configuration"]["features"]["wiki.rel"]["value"],
        json!(false)
    );
    for module in ["m03_rel", "m05_cal", "m06_prop", "m07_moc", "m08_journey"] {
        let edit = json!({ "kind": "switch", "module": module, "on": true });
        let error = app
            .invoke(
                "cfg_tools_change",
                json!({ "op_id": op(), "target": volume, "stamp": read["stamp"],
                        "action": { "kind": "apply", "edit": edit } }),
            )
            .unwrap_err();
        assert_eq!(error["code"], "input.invalid", "{module}");
    }
    let kept: i64 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT count(*) FROM module_preferences WHERE target_kind = 'volume'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(kept, 1);
}

/// Nghiệm thu P-F62 hàng 4: áp gói trên Viết tự do rồi tạo được lịch; «Trinh thám» thì tạo được cả quan hệ.
#[test]
fn f62_each_pack_opens_the_calendar_and_relations_it_turns_on() {
    for pack in ["tien", "mys", "fanf", "pov"] {
        let root = tempfile::tempdir().unwrap();
        let (app, story, _) = tools_vault(root.path());
        let id = &story["id"];
        let kit = json!({ "kind": "kit", "base": "free", "packs": [pack] });
        apply_tools(&app, &story, kit);
        app.call(
            "cal_create",
            json!({ "op_id": op(), "story_id": id, "template_code": "greg", "name": "Lịch", "anchor": 0 }),
        );
        if pack != "mys" {
            continue;
        }
        app.call("rel_type_seed", json!({ "op_id": op(), "story_id": id }));
        let person = |title: &str| {
            app.call(
                "wiki_profile_create",
                json!({ "op_id": op(), "scope_id": id, "title": title, "type_codes": ["character"] }),
            )["profile_id"]
                .clone()
        };
        let (source, target) = (person("Lão Lục"), person("Hạnh"));
        let types = app.call(
            "rel_type_list",
            json!({ "story_id": id, "include_removed": false }),
        );
        let context = app.call("lib_story_get", json!({ "story_id": id }))["context_id"].clone();
        let kind = types["types"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["name"] == "bạn của")
            .unwrap()["type_id"]
            .clone();
        app.call(
            "rel_create",
            json!({ "op_id": op(), "context_id": context, "type_id": kind, "source_id": source,
                    "target_id": target, "variant": null, "note": null, "important": null, "spans": [] }),
        );
    }
}

/// Nghiệm thu P-F62 hàng 5: Truyện tắt Timeline, riêng Quyển 2 bật. Ghi cảnh được ở Quyển 2; ở Quyển 1 và thêm Arc thì
/// lõi từ chối, nên màn để mờ. Hồi quy, xanh trên mã cũ: phần đỏ của hàng này nằm ở giao diện.
#[test]
fn f62_scenes_follow_the_volume_and_arcs_follow_the_story() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, first) = tools_vault(root.path());
    let id = &story["id"];
    let context = app.call("lib_story_get", json!({ "story_id": id }))["context_id"].clone();
    let scene = |volume: &serde_json::Value| {
        json!({ "op_id": op(), "context_id": context, "timeline_name": "Mùa gió chướng",
                "fields": { "title": "Trả kiếm" },
                "position": { "volume_id": volume, "before_scene_id": null } })
    };
    // Quyển 1 có cảnh: Quyển còn trống thì lượt tạo Quyển sau dùng lại nó.
    app.call("tl_scene_create", scene(&first["id"]));
    let second = app.call(
        "lib_volume_create",
        json!({ "op_id": op(), "story_id": id }),
    )["volume_id"]
        .clone();
    assert_ne!(second, first["id"]);
    let timeline = |on: bool| json!({ "kind": "switch", "module": "m04_tl", "on": on });
    apply_tools(&app, &story, timeline(false));
    apply_tools(
        &app,
        &json!({ "kind": "volume", "id": second }),
        timeline(true),
    );
    app.call("tl_scene_create", scene(&second));
    let refused = app
        .invoke("tl_scene_create", scene(&first["id"]))
        .unwrap_err();
    assert_eq!(refused["code"], "module.off");
    let refused = app
        .invoke(
            "tl_arc_create",
            json!({ "op_id": op(), "context_id": context, "title": "Arc", "color": null }),
        )
        .unwrap_err();
    assert_eq!(refused["code"], "module.off");
}

#[test]
fn f28_incident_theme_follows_the_open_vault_without_waiting() {
    // Nghiệm thu P-F28 hàng 7: chưa mở kho hoặc phiên đang bị giữ thì rỗng, không chờ khóa.
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    assert_eq!(app.state().chosen_theme(), None);
    app.open_vault();
    app.call(
        "cfg_local_set",
        json!({ "op_id": op(), "key": "ui.theme", "target": null, "value": "giay_am" }),
    );
    assert_eq!(app.state().chosen_theme().as_deref(), Some("giay_am"));
    let busy = app
        .state()
        .hold_session(|| app.state().chosen_theme())
        .unwrap();
    assert_eq!(busy, None);
}

#[test]
fn f28_report_directory_is_created_on_demand() {
    // Nghiệm thu P-F28 hàng 4: chưa có phần chẩn đoán nào thì vẫn có thư mục để mở, không rơi về gốc.
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    app.open_vault();
    let data = root.path().join("vault-data");
    let _ = std::fs::remove_dir(data.join("diagnostics"));
    let directory = app.state().report_directory().unwrap();
    assert_eq!(directory, data.join("diagnostics"));
    assert!(directory.is_dir());
    assert_eq!(std::fs::read_dir(directory).unwrap().count(), 0);
    assert!(data.join("vaults").is_dir());
}
