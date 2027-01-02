//! Ca IPC của việc xuất một Truyện thành tệp gói (P-A90).

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::storage::DbFile,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Harness, PANE_ID, WORKSPACE_KEY, finish, op, text_content};
use crate::{
    import_export::clean_interrupted_exports, state::AppState, vault::desktop::export_directory,
};

struct Written {
    app: Harness,
    story_id: Value,
    chapter: Value,
    context_id: Value,
}

fn open_doc(app: &Harness, context_id: &Value, doc_id: &Value) -> Value {
    app.call(
        "ed_doc_open",
        json!({"context_id": context_id, "doc_id": doc_id, "pane_id": PANE_ID,
               "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
    )
}

fn save_text(app: &Harness, context_id: &Value, doc_id: &Value, text: &str) {
    let doc = open_doc(app, context_id, doc_id);
    app.call(
        "ed_doc_save",
        json!({"op_id": op(), "context_id": context_id, "doc_id": doc_id, "pane_id": PANE_ID,
               "expected_rev": doc["revision_id"], "save_kind": "session_end",
               "content": text_content(text)}),
    );
}

fn open(root: &Path, name: &str, pick_save: crate::state::SavePicker) -> Harness {
    open_with(root, name, |state| state.with_save_picker(pick_save))
}

fn open_with(root: &Path, name: &str, pickers: impl FnOnce(AppState) -> AppState) -> Harness {
    let folder = root.join(name);
    fs::create_dir(&folder).unwrap();
    let app = Harness::start(pickers(AppState::new(
        root.join(format!("{name}-data")),
        Box::new(|| None),
        None,
    )));
    let opened = app.call(
        "vault_open",
        json!({"op_id": op(), "vault_folder": folder, "create_new": true}),
    );
    assert_eq!(opened["status"], "opened");
    app
}

fn write_story(root: &Path, pick_save: crate::state::SavePicker) -> Written {
    let app = open(root, "source", pick_save);
    let story = app.call("lib_story_create", json!({"op_id": op()}));
    let story_id = story["story_id"].clone();
    app.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE stories SET title = 'Mùa gió chướng'", [])?;
            Ok(())
        })
        .unwrap();
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null}),
    );
    let context_id = app.call("lib_story_get", json!({"story_id": story_id}))["context_id"].clone();
    save_text(&app, &context_id, &chapter["doc_id"], "Gió về qua bến.");
    app.call(
        "idea_create",
        json!({"scope_id": story_id, "op_id": op(), "title": "Con đò", "body": "Đò không người lái"}),
    );
    Written {
        app,
        story_id,
        chapter,
        context_id,
    }
}

fn export(app: &Harness, story_id: &Value, path: Option<&Path>) -> (Uuid, Value) {
    let job_id = Uuid::new_v4();
    let accepted = app.call(
        "vault_package_export",
        json!({"op_id": job_id, "story_id": story_id, "path": path}),
    );
    assert_eq!(accepted["job_id"], job_id.to_string(), "{accepted}");
    (job_id, finish(app, job_id))
}

// Nghiệm thu P-A90: ca 1, xuất rồi nhập ở máy khác qua lệnh nhập thật; nhập lần hai không có gì mới.
#[test]
fn an_exported_story_imports_on_another_machine() {
    let root = tempfile::tempdir().unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let path = root.path().join("Mùa gió chướng.lilikan");
    let (_, status) = export(&written.app, &written.story_id, Some(&path));
    assert_eq!(status["phase"], "done", "{status}");
    assert_eq!(
        status["receipt"],
        json!({"file_name": "Mùa gió chướng.lilikan", "size_bytes": fs::metadata(&path).unwrap().len()})
    );

    let other = open(root.path(), "target", Box::new(|_| None));
    let import = |expected_new: bool| {
        let job_id = Uuid::new_v4();
        let preview = other.call(
            "vault_import_preview",
            json!({"op_id": job_id, "package_path": path}),
        );
        assert_eq!(preview["status"], "ready", "{preview}");
        assert_eq!(preview["story_title"], "Mùa gió chướng");
        assert_eq!(preview["missing_endpoints"], json!([]));
        assert_eq!(
            preview["new_count"].as_u64().unwrap() > 0,
            expected_new,
            "{preview}"
        );
        other.call(
            "vault_import",
            json!({"op_id": job_id, "package_path": path, "decisions": {}, "allow_partial": false}),
        );
        let status = finish(&other, job_id);
        assert_eq!(status["phase"], "done", "{status}");
    };
    import(true);
    let content = |app: &Harness| {
        let content =
            open_doc(app, &written.context_id, &written.chapter["doc_id"])["content"].clone();
        assert!(content.to_string().contains("Gió về qua bến."), "{content}");
        content
    };
    assert_eq!(content(&other), content(&written.app));
    let ideas = other.call(
        "idea_list",
        json!({"scope_id": written.story_id, "archived": false, "limit": 10}),
    );
    assert!(ideas.to_string().contains("Con đò"), "{ideas}");
    import(false);
}

fn turn_on(app: &Harness, target: ScopeTarget, code: &str) {
    cfg_module_set(
        &app.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Module {
                module_code: code.into(),
                level: ModuleLevel::Basic.into(),
            },
        },
        1,
    )
    .unwrap();
}

// Nghiệm thu P-A90: ca 3, hồ sơ Dùng chung mà Truyện đang dùng, ảnh bìa, ý gắn vào cảnh và mục ở Lưu
// trữ đi đủ sang máy khác; hồ sơ Dùng chung không dùng ở Truyện thì không đi theo.
#[test]
fn shared_profiles_cover_scene_ideas_and_the_archive_travel_along() {
    let root = tempfile::tempdir().unwrap();
    let image = root.path().join("cau.png");
    fs::write(&image, super::image::PNG).unwrap();
    let app = open_with(root.path(), "source", |state| {
        state.with_image_picker(Box::new(move || Some(image.clone())))
    });
    let story_id = app.call("lib_story_create", json!({"op_id": op()}))["story_id"].clone();
    let story = StoryId(serde_json::from_value(story_id.clone()).unwrap());
    let library = app.state().session().unwrap().library_id().unwrap();
    turn_on(&app, ScopeTarget::Library(library), "m02_wiki");
    turn_on(&app, ScopeTarget::Story(story), "m02_wiki");
    turn_on(&app, ScopeTarget::Story(story), "m04_tl");
    let context_id = app.call("lib_story_get", json!({"story_id": story_id}))["context_id"].clone();

    let asset = app.call("lib_image_import", json!({"op_id": op()}))["image"]["asset_id"].clone();
    app.call(
        "lib_story_update",
        json!({"op_id": op(), "story_id": story_id, "cover": {"set": {"asset_id": asset}}}),
    );
    let used = super::wiki::create(&app, library.0, "Ông Sáu");
    app.call(
        "wiki_profile_share",
        json!({"op_id": op(), "profile_id": used, "story_id": story_id}),
    );
    let stranger = super::wiki::create(&app, library.0, "Người lạ");
    app.call("wiki_profile_get", json!({"profile_id": stranger}));
    let scene = app.call(
        "tl_scene_create",
        json!({"op_id": op(), "context_id": context_id, "timeline_name": "Timeline chính",
               "fields": {"title": "Trả kiếm"},
               "position": {"volume_id": null, "before_scene_id": null}}),
    )["scene_id"]
        .clone();
    let idea = app.call(
        "idea_create",
        json!({"scope_id": story_id, "op_id": op(), "title": "Con đò", "body": "Không người lái"}),
    )["idea_id"]
        .clone();
    app.call(
        "idea_use_attach",
        json!({"op_id": op(), "idea_id": idea, "target_id": scene}),
    );
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null}),
    );
    save_text(&app, &context_id, &chapter["doc_id"], "Chương đã cất.");
    app.call(
        "vault_archive",
        json!({"op_id": op(), "object_id": chapter["chapter_id"], "undo_of_op_id": null}),
    );

    let path = root.path().join("goi.lilikan");
    let (_, status) = export(&app, &story_id, Some(&path));
    assert_eq!(status["phase"], "done", "{status}");

    let other = open(root.path(), "target", Box::new(|_| None));
    let job_id = Uuid::new_v4();
    let preview = other.call(
        "vault_import_preview",
        json!({"op_id": job_id, "package_path": path}),
    );
    assert_eq!(preview["missing_endpoints"], json!([]), "{preview}");
    other.call(
        "vault_import",
        json!({"op_id": job_id, "package_path": path, "decisions": {}, "allow_partial": false}),
    );
    let status = finish(&other, job_id);
    assert_eq!(status["phase"], "done", "{status}");

    let story = other.call("lib_story_get", json!({"story_id": story_id}));
    assert_eq!(story["story"]["cover_asset_id"], asset);
    let read = |app: &Harness| {
        app.invoke_raw("lib_image_read", json!({"asset_id": asset}))
            .map(|body| match body {
                tauri::ipc::InvokeResponseBody::Raw(bytes) => bytes,
                tauri::ipc::InvokeResponseBody::Json(text) => text.into_bytes(),
            })
            .unwrap()
    };
    assert_eq!(read(&other), read(&app));
    let profiles = other.call("wiki_profile_list", json!({"scope_id": story_id}));
    let profiles = profiles["items"].as_array().unwrap();
    assert_eq!(profiles.len(), 1, "{profiles:?}");
    assert_eq!(profiles[0]["title"], "Ông Sáu");
    assert_eq!(profiles[0]["shared"], true);
    let missing = other.invoke("wiki_profile_get", json!({"profile_id": stranger}));
    assert_eq!(missing.unwrap_err()["code"], "notfound.object");
    let uses = other.call("idea_use_list", json!({"idea_id": idea}));
    assert_eq!(uses["uses"][0]["target_id"], scene, "{uses}");
    assert_eq!(uses["uses"][0]["target_title"], "Trả kiếm");
    let archived = |app: &Harness| {
        app.call(
            "vault_archive_list",
            json!({"scope_id": story_id, "item_kinds": ["chapter"], "after": null, "limit": 10}),
        )["items"]
            .clone()
    };
    assert_eq!(archived(&other).as_array().unwrap().len(), 1);
    assert_eq!(archived(&other)[0]["item_id"], archived(&app)[0]["item_id"]);
}

// Cầu mẫu của giao diện chạy cùng tệp mẫu ở `app/src/lib/bridge/sample-package.test.js`: hai bên cùng hình dạng
// trả về và mã lỗi. `$…` là giá trị chỉ biết lúc chạy.
#[test]
fn the_sample_bridge_answers_like_the_core() {
    let root = tempfile::tempdir().unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let path = root.path().join("goi.lilikan");
    let steps: Vec<Value> = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-a90/package-export.json"
    ))
    .unwrap();
    let mut known = std::collections::HashMap::from([
        ("$story".to_owned(), written.story_id.clone()),
        ("$path".to_owned(), json!(path)),
    ]);
    for step in steps {
        let mut req = step["req"].clone();
        for value in req.as_object_mut().unwrap().values_mut() {
            if let Some(name) = value.as_str().filter(|text| text.starts_with('$')) {
                *value = known
                    .entry(name.to_owned())
                    .or_insert_with(|| json!(op()))
                    .clone();
            }
        }
        let command = step["command"].as_str().unwrap();
        let mut answer = if command == "vault_job_status" {
            finish(
                &written.app,
                serde_json::from_value(req["job_id"].clone()).unwrap(),
            )
        } else {
            written
                .app
                .invoke(command, req)
                .unwrap_or_else(|error| json!({"code": error["code"]}))
        };
        let mut expected = step["answer"].clone();
        fill(&mut expected, &known, &answer);
        if let Some(error) = answer.get_mut("error").and_then(Value::as_object_mut) {
            error.remove("detail");
        }
        assert_eq!(answer, expected, "{step}");
    }
}

/// Thay `$tên` bằng giá trị đã biết; `$size` nhận cỡ thật nhưng phải là số dương.
fn fill(value: &mut Value, known: &std::collections::HashMap<String, Value>, answer: &Value) {
    match value {
        Value::Object(fields) => {
            for field in fields.values_mut() {
                fill(field, known, answer);
            }
        }
        Value::String(name) if name == "$size" => {
            let size = &answer["receipt"]["size_bytes"];
            assert!(size.as_u64().is_some_and(|size| size > 0), "{answer}");
            *value = size.clone();
        }
        Value::String(name) => {
            if let Some(found) = known.get(name.as_str()) {
                *value = found.clone();
            }
        }
        _ => {}
    }
}

// Nghiệm thu P-A90: ca 11 và 12, tên gợi ý của hộp lưu, gửi lại không mở hộp lần hai, và chỉ tệp
// đã có lúc hộp đóng mới được thay.
#[test]
fn the_save_dialog_decides_what_may_be_replaced() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("chọn.lilikan");
    let opened = Arc::new(AtomicUsize::new(0));
    let (picked, count) = (path.clone(), Arc::clone(&opened));
    let written = write_story(
        root.path(),
        Box::new(move |suggested| {
            let day = chrono::Local::now().format("%Y-%m-%d");
            assert_eq!(suggested, format!("Mùa gió chướng · {day}.lilikan"));
            count.fetch_add(1, Ordering::Relaxed);
            Some(picked.clone())
        }),
    );
    let request = json!({"op_id": op(), "story_id": written.story_id, "path": null});
    let accepted = written.app.call("vault_package_export", request.clone());
    let job_id: Uuid = serde_json::from_value(accepted["job_id"].clone()).unwrap();
    assert_eq!(accepted["path"], path.to_str().unwrap());
    assert_eq!(finish(&written.app, job_id)["phase"], "done");
    let first = fs::read(&path).unwrap();
    // MHT-06: gửi lại không hỏi lại, không ghi lại.
    assert_eq!(written.app.call("vault_package_export", request), accepted);
    assert_eq!(finish(&written.app, job_id)["phase"], "done");
    assert_eq!(opened.load(Ordering::Relaxed), 1);
    assert_eq!(fs::read(&path).unwrap(), first);

    // Hộp vừa hỏi thay tệp đang có.
    let (_, status) = export(&written.app, &written.story_id, None);
    assert_eq!(status["phase"], "done", "{status}");
    assert_ne!(fs::read(&path).unwrap(), first);

    // Đường dẫn gửi kèm mà chưa đồng ý thì không thay.
    let (_, status) = export(&written.app, &written.story_id, Some(&path));
    assert_eq!(status["error"]["code"], "conflict.state");
    assert_eq!(status["error"]["fields"][0]["reason_key"], "exists");
}

// Nghiệm thu P-A90: ca 10, 12b và 13, kho chỉ đọc xuất gói và Markdown, mở được nơi lưu từ bộ nhớ.
#[test]
fn a_read_only_vault_exports_and_opens_the_folder() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("USB");
    fs::create_dir(&output).unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let app = &written.app;
    app.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities
                    (capability_key, owner_part, format_version, need_to_write,
                     first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    app.state().close_vault();
    app.open_vault();
    assert!(app.state().session().unwrap().vault.is_read_only());

    let (package, status) = export(app, &written.story_id, Some(&output.join("a.lilikan")));
    assert_eq!(status["phase"], "done", "{status}");
    let markdown = Uuid::new_v4();
    app.call(
        "vault_export",
        json!({"op_id": markdown, "story_id": written.story_id, "context_id": null,
               "scope": "Story", "include_archived": false, "directory": output}),
    );
    let status = finish(app, markdown);
    assert_eq!(
        (status["phase"].as_str(), status["item_count"].as_i64()),
        (Some("done"), Some(1))
    );

    let folder = |job_id| export_directory(&app.state(), job_id).map_err(|error| error.code);
    assert_eq!(folder(package).unwrap(), output);
    assert_eq!(folder(markdown).unwrap(), output);
    fs::remove_dir_all(&output).unwrap();
    assert_eq!(folder(package).unwrap_err(), "vault.not_found");
}

// Nghiệm thu P-A90: ca 12b, chỉ lượt xuất đã xong mới có nơi lưu; Markdown còn nhớ sau khi mở lại app.
#[test]
fn only_a_finished_export_has_a_folder() {
    let root = tempfile::tempdir().unwrap();
    let output: PathBuf = root.path().join("markdown");
    fs::create_dir(&output).unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let app = &written.app;
    let folder = |job_id| export_directory(&app.state(), job_id).map_err(|error| error.code);
    assert_eq!(folder(Uuid::new_v4()).unwrap_err(), "notfound.object");

    let taken = output.join("a.lilikan");
    fs::write(&taken, "Tệp của tác giả").unwrap();
    let (failed, _) = export(app, &written.story_id, Some(&taken));
    assert_eq!(folder(failed).unwrap_err(), "conflict.state");

    let markdown = Uuid::new_v4();
    app.call(
        "vault_export",
        json!({"op_id": markdown, "story_id": written.story_id, "context_id": null,
               "scope": "Story", "include_archived": false, "directory": output}),
    );
    assert_eq!(finish(app, markdown)["phase"], "done");
    let vault = app.state().session().unwrap().vault.clone();
    assert_eq!(
        vault.markdown_export_directory(markdown).unwrap(),
        output.canonicalize().unwrap()
    );
    let backup = Uuid::new_v4();
    let queued = lilikan_core::foundation::n1_vault::jobs::JobRequest {
        job_id: backup,
        job_kind: "vault_backup_now",
        scope_id: None,
        format_code: None,
    };
    vault.enqueue_job(queued).unwrap();
    assert_eq!(folder(backup).unwrap_err(), "conflict.state");
}

fn back_up(app: &Harness, folder: &Path, scope: &Value) {
    let job_id = Uuid::new_v4();
    app.call(
        "vault_backup_now",
        json!({"op_id": job_id, "destination": folder, "scope": scope}),
    );
    let status = finish(app, job_id);
    assert_eq!(status["phase"], "done", "{status}");
}

// Xem trước thư mục tác giả vừa chọn ở «Chọn thư mục gói…».
fn preview_folder(app: &Harness, folder: &Path) -> Result<Value, Value> {
    app.invoke(
        "vault_import_preview",
        json!({"op_id": op(), "package_path": folder, "source": "folder"}),
    )
}

// Nghiệm thu P-A90: ca 14, chỉ vào nơi lưu thì tìm được gói một Truyện mới nhất bên trong.
#[test]
fn choosing_a_backup_folder_finds_the_story_inside() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("noi-luu");
    fs::create_dir(&folder).unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let app = &written.app;
    let nothing = json!({"status": "found", "packages": [], "other_library": false});
    assert_eq!(preview_folder(app, &folder).unwrap(), nothing);

    let scope = json!({"kind": "story", "id": written.story_id});
    back_up(app, &folder, &scope);
    save_text(
        app,
        &written.context_id,
        &written.chapter["doc_id"],
        "Gió đã đổi chiều.",
    );
    back_up(app, &folder, &scope);
    let ready = preview_folder(app, &folder).unwrap();
    assert_eq!(ready["status"], "ready", "{ready}");
    assert_eq!(ready["story_title"], "Mùa gió chướng");
    // Gói mới nhất: trùng hệt kho lúc này. Chỉ vào thẳng thế hệ đó cũng nhận ra.
    assert_eq!(ready["new_count"], 0, "{ready}");
    assert_eq!(ready["items"], json!([]), "{ready}");
    let package = PathBuf::from(ready["package_path"].as_str().unwrap());
    let generation = preview_folder(app, package.parent().unwrap()).unwrap();
    assert_eq!(generation["package_path"], ready["package_path"]);

    // Gói rời nằm một mình, đuôi viết hoa; tệp lạ và gói hỏng bên cạnh không cản.
    let alone = root.path().join("USB");
    fs::create_dir(&alone).unwrap();
    let file = alone.join("Mùa gió chướng.LILIKAN");
    export(app, &written.story_id, Some(&file));
    fs::write(alone.join("ghi chú.txt"), "x").unwrap();
    fs::write(alone.join("hỏng.lilikan"), "x").unwrap();
    let ready = preview_folder(app, &alone).unwrap();
    assert_eq!(ready["package_path"], file.to_str().unwrap());
    // Chỉ còn gói hỏng thì nói gói hỏng, không nói chưa thấy.
    fs::remove_file(&file).unwrap();
    assert_eq!(
        preview_folder(app, &alone).unwrap_err()["code"],
        "io.unreadable"
    );
}

// Nghiệm thu P-A90: ca 14 và 14b, nhiều gói thì trả danh sách; Toàn Thư viện của kho khác chỉ được nhắc.
#[test]
fn several_packages_come_back_as_a_list() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("noi-luu");
    fs::create_dir(&folder).unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let app = &written.app;
    let library = json!({"kind": "library"});
    back_up(app, &folder, &library);
    // Riêng gói cả Thư viện của kho này thì vẫn hỏi, không tự chọn.
    let found = preview_folder(app, &folder).unwrap();
    assert_eq!(found["status"], "found", "{found}");
    assert_eq!(found["packages"].as_array().unwrap().len(), 1);
    assert_eq!(found["packages"][0]["scope"], library);
    assert_eq!(found["other_library"], false);

    let second = app.call("lib_story_create", json!({"op_id": op()}));
    let second = json!({"kind": "story", "id": second["story_id"]});
    back_up(app, &folder, &second);
    back_up(
        app,
        &folder,
        &json!({"kind": "story", "id": written.story_id}),
    );
    let found = preview_folder(app, &folder).unwrap();
    let packages = found["packages"].as_array().unwrap();
    let names: Vec<_> = packages.iter().map(|row| &row["story_title"]).collect();
    assert_eq!(
        names,
        [&json!("Mùa gió chướng"), &Value::Null, &Value::Null]
    );
    assert_eq!(packages[1]["scope"], second);
    assert_eq!(packages[2]["scope"], library);
    let times: Vec<_> = packages
        .iter()
        .map(|row| row["published_utc_ms"].as_i64().unwrap())
        .collect();
    assert!(times.is_sorted_by(|left, right| left >= right), "{times:?}");
    // Dòng nào cũng gửi lại được cho lượt xem trước.
    for row in packages {
        let ready = app.call(
            "vault_import_preview",
            json!({"op_id": op(), "package_path": row["path"]}),
        );
        assert_eq!(ready["status"], "ready", "{ready}");
        assert_eq!(ready["scope"], row["scope"]);
    }

    let other = open(root.path(), "target", Box::new(|_| None));
    let found = preview_folder(&other, &folder).unwrap();
    assert_eq!(found["packages"].as_array().unwrap().len(), 2, "{found}");
    assert_eq!(found["other_library"], true);
}

// Nghiệm thu P-C50: hàng 1, tệp cùng tên xuất hiện sau khi hộp lưu đóng, trước lúc ghi, thì không bị thay.
#[test]
fn a_file_created_after_the_dialog_closed_is_kept() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("trống.lilikan");
    let picked = path.clone();
    let written = write_story(root.path(), Box::new(move |_| Some(picked.clone())));
    let session = written.app.state().session().unwrap();
    let request = json!({"op_id": op(), "story_id": written.story_id, "path": null});
    // Hộp đóng lúc chỗ còn trống; lời chọn được nhớ theo `op_id` nên lệnh dùng đúng lần chọn này.
    let op_id = serde_json::from_value(request["op_id"].clone()).unwrap();
    let target = written.app.state().pick_save(&session, op_id, "").unwrap();
    assert!(!target.unwrap().existed);
    drop(session);
    fs::write(&path, "Tệp của tác giả").unwrap();
    let accepted = written.app.call("vault_package_export", request);
    let job_id = serde_json::from_value(accepted["job_id"].clone()).unwrap();
    let status = finish(&written.app, job_id);
    assert_eq!(status["error"]["code"], "conflict.state", "{status}");
    assert_eq!(status["error"]["fields"][0]["reason_key"], "exists");
    assert_eq!(fs::read_to_string(&path).unwrap(), "Tệp của tác giả");
}

/// Các thế hệ dưới một thư mục sao lưu, cũ đứng trước.
fn generations(folder: &Path, kind: &str) -> Vec<PathBuf> {
    let inside = |folder: PathBuf| {
        let entries = fs::read_dir(folder).unwrap();
        entries
            .map(|entry| entry.unwrap().path())
            .find(|path| path.is_dir())
            .unwrap()
    };
    let scope = inside(inside(folder.join("backup")).join(kind));
    let mut found: Vec<_> = fs::read_dir(scope)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    found.sort_by_key(|path| {
        let name = path.file_name().unwrap().to_str().unwrap();
        name.split_once('-').unwrap().0.parse::<u64>().unwrap()
    });
    found
}

// Nghiệm thu P-C50: hàng 3, gói mới nhất hỏng bảng kê thì mở gói cũ hơn nhưng nói ra, cả khi xem trước thẳng và
// trong danh sách. Hàng 4: chỉ vào `backup` hay `backup/<kho>` cũng nhận ra, ở màn nhập và màn mở kho.
#[test]
fn a_damaged_newest_package_and_the_inner_folders_are_recognised() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("noi-luu");
    fs::create_dir(&folder).unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let app = &written.app;
    let scope = json!({"kind": "story", "id": written.story_id});
    back_up(app, &folder, &scope);
    save_text(
        app,
        &written.context_id,
        &written.chapter["doc_id"],
        "Gió đã đổi chiều.",
    );
    back_up(app, &folder, &scope);
    let stored = generations(&folder, "story");
    assert_eq!(stored.len(), 2);
    let vault_folder = stored[0].ancestors().nth(3).unwrap();
    let levels = [&folder, &folder.join("backup"), vault_folder];
    for level in levels {
        let ready = preview_folder(app, level).unwrap();
        assert_eq!(ready["status"], "ready", "{level:?}: {ready}");
        assert_eq!(ready["newer_unreadable"], false);
        assert!(Path::new(ready["package_path"].as_str().unwrap()).starts_with(&stored[1]));
    }

    let manifest = stored[1].join("package").join("manifest.json");
    assert!(manifest.is_file());
    fs::write(&manifest, "{").unwrap();
    for level in levels {
        let ready = preview_folder(app, level).unwrap();
        assert_eq!(ready["newer_unreadable"], true, "{level:?}: {ready}");
        assert!(Path::new(ready["package_path"].as_str().unwrap()).starts_with(&stored[0]));
    }

    back_up(app, &folder, &json!({"kind": "library"}));
    for level in levels {
        let found = preview_folder(app, level).unwrap();
        let rows = found["packages"].as_array().unwrap();
        let newer: Vec<_> = rows
            .iter()
            .map(|row| (&row["scope"]["kind"], &row["newer_unreadable"]))
            .collect();
        assert_eq!(
            newer,
            [
                (&json!("library"), &json!(false)),
                (&json!("story"), &json!(true))
            ],
            "{level:?}"
        );
        let opened = app.call(
            "vault_open",
            json!({"op_id": op(), "vault_folder": level, "create_new": false}),
        );
        assert_eq!(opened["status"], "unknown", "{level:?}: {opened}");
        assert_eq!(opened["backup"]["kind"], "library", "{level:?}: {opened}");
    }
}

// Nghiệm thu P-C50: hàng 10, app tắt giữa lượt xuất thì lần mở sau dọn đúng tệp tạm đó, không đụng tệp khác.
#[test]
fn the_next_start_cleans_an_interrupted_export() {
    let root = tempfile::tempdir().unwrap();
    let usb = root.path().join("USB");
    fs::create_dir(&usb).unwrap();
    let written = write_story(root.path(), Box::new(|_| None));
    let data = root.path().join("source-data");
    let notes = || fs::read_dir(data.join("package-exports")).map_or(0, |found| found.count());
    let clean = || clean_interrupted_exports(&data)();

    // Chỗ của tệp tạm bị chiếm nên lượt xuất dừng mà chưa dọn được, như lúc app tắt ngang.
    let job_id = Uuid::new_v4();
    let temporary = usb.join(format!(".{}.tmp", job_id.simple()));
    fs::create_dir(&temporary).unwrap();
    written.app.call(
        "vault_package_export",
        json!({"op_id": job_id, "story_id": written.story_id, "path": usb.join("a.lilikan")}),
    );
    assert_eq!(finish(&written.app, job_id)["phase"], "failed");
    assert_eq!(notes(), 1);
    fs::remove_dir(&temporary).unwrap();
    fs::write(&temporary, "gói dở").unwrap();
    let kept = usb.join(".ghi-chú.tmp");
    fs::write(&kept, "của tác giả").unwrap();

    // USB đang rút ra: giữ lời nhắn cho lần mở sau.
    let away = root.path().join("away");
    fs::rename(&usb, &away).unwrap();
    clean();
    assert_eq!(notes(), 1);
    fs::rename(&away, &usb).unwrap();
    clean();
    assert!(!temporary.exists() && kept.exists());
    assert_eq!(notes(), 0);

    // Lời nhắn hỏng không được xóa tệp của tác giả.
    fs::write(
        data.join("package-exports")
            .join(Uuid::new_v4().to_string()),
        kept.to_str().unwrap(),
    )
    .unwrap();
    clean();
    assert!(kept.exists());
    assert_eq!(notes(), 0);

    // Lượt xong hay bị từ chối không để lại lời nhắn.
    let (_, status) = export(
        &written.app,
        &written.story_id,
        Some(&usb.join("a.lilikan")),
    );
    assert_eq!(status["phase"], "done", "{status}");
    export(
        &written.app,
        &written.story_id,
        Some(&usb.join("a.lilikan")),
    );
    assert_eq!(notes(), 0);
}
