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

/// Nghiệm thu P-E04 (P-C25 câu 1): Quyển ghim Quan hệ, Truyện về Viết tự do thì vẫn áp được và dòng Quyển nêu Wiki còn thiếu.
#[test]
fn cfg_tools_change_names_the_missing_root_of_a_volume() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, volume) = tools_vault(root.path());
    let apply = |target: &serde_json::Value, edit: serde_json::Value| {
        let stamp = app.call("cfg_tools_get", json!({ "target": target }))["stamp"].clone();
        app.call(
            "cfg_tools_change",
            json!({ "op_id": op(), "target": target, "stamp": stamp,
                    "action": { "kind": "apply", "edit": edit } }),
        )
    };
    for on in [false, true] {
        apply(
            &volume,
            json!({ "kind": "switch", "module": "m03_rel", "on": on }),
        );
    }
    let done = apply(
        &story,
        json!({ "kind": "kit", "base": "free", "packs": [] }),
    );
    let after = &done["volumes"][0]["after"];
    assert_eq!(done["volumes"][0]["volume_id"], volume["id"]);
    assert_eq!(after["modules"]["m03_rel"], "basic");
    assert_eq!(
        after["missing_dependencies"]["m03_rel"],
        json!(["m02_wiki"])
    );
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
