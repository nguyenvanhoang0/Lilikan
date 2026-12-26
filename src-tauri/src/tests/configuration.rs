//! Nghiệm thu P-C26 qua IPC: cfg_scope_get (Thư viện, Truyện, Quyển, chỉ đọc, lỗi) và library_id trên Kệ.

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
