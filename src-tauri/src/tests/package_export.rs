//! Ca IPC của việc xuất một Truyện thành tệp gói (P-A90).

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use lilikan_core::foundation::n1_vault::storage::DbFile;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Harness, PANE_ID, WORKSPACE_KEY, finish, op, text_content};
use crate::{state::AppState, vault::desktop::export_directory};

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
    let folder = root.join(name);
    fs::create_dir(&folder).unwrap();
    let app = Harness::start(
        AppState::new(root.join(format!("{name}-data")), Box::new(|| None), None)
            .with_save_picker(pick_save),
    );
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
