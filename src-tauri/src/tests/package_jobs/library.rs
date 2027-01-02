//! Gói cả Thư viện do «Sao lưu ngay» tạo ra, xem trước và nhập qua IPC (P-E28).

use serde_json::Value;

use super::*;
use crate::tests::{op, text_content};

const PANE: &str = "import-library";

fn type_text(app: &Harness, doc: &Value, text: &str) {
    let opened = app.call(
        "ed_doc_open",
        json!({"context_id": doc["context_id"], "doc_id": doc["doc_id"], "pane_id": PANE,
            "is_main_pane": true, "workspace_key": "import-library"}),
    );
    app.call(
        "ed_doc_save",
        json!({"op_id": op(), "context_id": doc["context_id"], "doc_id": doc["doc_id"],
            "pane_id": PANE, "expected_rev": opened["revision_id"], "save_kind": "manual",
            "content": text_content(text)}),
    );
}

fn library_package(app: &Harness, destination: &std::path::Path) -> Value {
    let job = Uuid::new_v4();
    app.call(
        "vault_backup_now",
        json!({"op_id": job, "destination": destination, "scope": {"kind": "library"},
            "policy_version": 1, "config_version": 1}),
    );
    let status = finish(app, job);
    assert_eq!(status["phase"], "done", "{status}");
    let list = app.call(
        "vault_backup_list",
        json!({"destination": destination, "scope": {"kind": "library"}}),
    );
    let directory = std::path::Path::new(list["generations"][0]["directory"].as_str().unwrap());
    json!(directory.join("package"))
}

fn import(app: &Harness, package: &Value, decisions: Value) -> Value {
    let job = Uuid::new_v4();
    app.call(
        "vault_import",
        json!({"op_id": job, "package_path": package, "decisions": decisions,
            "allow_partial": false}),
    );
    finish(app, job)
}

#[test]
fn a_library_package_reports_later_edits_and_only_enters_its_own_vault() {
    // Duyệt vòng 1 #1571: màn đọc đúng các khóa này để gom theo Chương (`import-source.ts`).
    let root = tempfile::tempdir().unwrap();
    let [folder, other_folder, destination] = ["vault", "other", "backup"].map(|name| {
        let path = root.path().join(name);
        std::fs::create_dir(&path).unwrap();
        path
    });
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story = app.call("lib_story_create", json!({"op_id": op()}))["story_id"].clone();
    let context = app.call("lib_story_get", json!({"story_id": story}))["context_id"].clone();
    let rename = |chapter: &Value, title: &str| {
        app.call(
            "lib_chapter_update",
            json!({"op_id": op(), "story_id": story, "chapter_id": chapter["chapter_id"],
                "title": title}),
        );
    };
    // Chương còn trống thì lượt tạo sau dùng lại, nên viết vào từng Chương. Có tên sẵn trong gói, vì gói
    // chưa có tên thì tên đặt sau ở kho không tính là khác (P-G28).
    let [before, edited, renamed] = [(); 3].map(|()| {
        let mut chapter = app.call(
            "lib_chapter_create",
            json!({"op_id": op(), "story_id": story, "context_id": context, "volume_id": null}),
        );
        chapter["context_id"] = context.clone();
        type_text(&app, &chapter, "Chữ đầu");
        rename(&chapter, "Tên đầu");
        chapter
    });
    let package = library_package(&app, &destination);
    let preview = |app: &Harness| {
        app.call(
            "vault_import_preview",
            json!({"op_id": op(), "package_path": package}),
        )
    };

    type_text(&app, &before, "Sửa trước khi xem");
    let own = preview(&app);
    assert_eq!(own["other_library"], false);
    assert_eq!(own["items"].as_array().unwrap().len(), 1);
    type_text(&app, &edited, "Sửa sau khi xem");
    for chapter in [&edited, &renamed] {
        rename(chapter, "Nước lên");
    }
    let kept = before["chapter_id"].as_str().unwrap();
    let status = import(&app, &package, json!({ kept: "keep_local" }));
    assert_eq!(status["phase"], "done", "{status}");
    let left: std::collections::BTreeSet<String> = status["receipt"]["unresolved_items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            let key = item["item_key"].as_str().unwrap();
            // ID phiên bản không cần cho việc gom.
            key.split(",\"version_id\"").next().unwrap().to_owned()
        })
        .collect();
    let [edited_id, renamed_id, context_id, doc_id] = [
        &edited["chapter_id"],
        &renamed["chapter_id"],
        &context,
        &edited["doc_id"],
    ];
    let expected = [
        format!("chapter:{{\"chapter_id\":{edited_id}}}"),
        format!("chapter:{{\"chapter_id\":{renamed_id}}}"),
        format!("doc_head:{{\"context_id\":{context_id},\"doc_id\":{doc_id}}}"),
        format!("doc_version_tip:{{\"context_id\":{context_id},\"doc_id\":{doc_id}"),
    ];
    assert_eq!(left, expected.into());
    // Nghiệm thu P-G46: ca 7, hai Chương là hai mục, dù Chương sửa chữ để lại ba bản ghi.
    let named: Vec<_> = status["receipt"]["leftover_items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| (&item["id"], &item["title"], &item["reason"]))
        .collect();
    let (title, reason) = (json!("Nước lên"), json!("conflict.state"));
    let mut expected = [edited_id, renamed_id].map(|id| (id, &title, &reason));
    if named.first().map(|item| item.0) == Some(renamed_id) {
        expected.reverse();
    }
    assert_eq!(named, expected);

    let other = Harness::with_picker(&root.path().join("other-data"), Some(other_folder));
    other.open_vault();
    assert_eq!(preview(&other)["other_library"], true);
    let refused = import(&other, &package, json!({}));
    assert_eq!(refused["phase"], "failed");
    assert_eq!(refused["error"]["code"], "conflict.state");
}

// Nghiệm thu P-G46: ca 7b. Cùng tệp mẫu mà bộ thử của màn nhập đọc, để hai bên không lệch dạng.
#[test]
fn an_archived_chapter_is_still_named_after_the_import() {
    let root = tempfile::tempdir().unwrap();
    let [folder, destination] = ["vault", "backup"].map(|name| {
        let path = root.path().join(name);
        std::fs::create_dir(&path).unwrap();
        path
    });
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story = app.call("lib_story_create", json!({"op_id": op()}))["story_id"].clone();
    app.call(
        "lib_story_update",
        json!({"op_id": op(), "story_id": story, "title": "Mùa gió chướng"}),
    );
    let context = app.call("lib_story_get", json!({"story_id": story}))["context_id"].clone();
    let rename = |chapter: &Value, title: &str| {
        app.call(
            "lib_chapter_update",
            json!({"op_id": op(), "story_id": story, "chapter_id": chapter["chapter_id"],
                "title": title}),
        );
    };
    let chapters = [(); 3].map(|()| {
        let mut chapter = app.call(
            "lib_chapter_create",
            json!({"op_id": op(), "story_id": story, "context_id": context, "volume_id": null}),
        );
        chapter["context_id"] = context.clone();
        type_text(&app, &chapter, "Chữ đầu");
        rename(&chapter, "Tên đầu");
        chapter
    });
    let listed = app.call(
        "lib_chapter_list",
        json!({"story_id": story, "context_id": null, "scope": "story", "volume_id": null}),
    );
    let second = listed["chapters"][1]["chapter_id"].clone();
    let chapter = chapters
        .iter()
        .find(|chapter| chapter["chapter_id"] == second)
        .unwrap();
    let package = library_package(&app, &destination);
    app.call(
        "vault_import_preview",
        json!({"op_id": op(), "package_path": package}),
    );
    type_text(&app, chapter, "Sửa sau khi xem");
    rename(chapter, "Nước lên");
    app.call("vault_archive", json!({"op_id": op(), "object_id": second}));

    let status = import(&app, &package, json!({}));
    assert_eq!(status["phase"], "done", "{status}");
    let sample: Value = serde_json::from_str(include_str!(
        "../../../../app/tests/fixtures/p-g46/import-leftovers.json"
    ))
    .unwrap();
    let mut left = status["receipt"]["leftover_items"].clone();
    assert_eq!(left[0]["id"], second);
    left[0]["id"] = sample["leftover_items"][0]["id"].clone();
    assert_eq!(left, sample["leftover_items"]);
}
