//! P-G72 qua lệnh thật: máy cũ sao lưu cả kho rồi viết tiếp, máy mới phục hồi từ thư mục đã chép.

use std::{fs, path::Path, path::PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

use super::{Harness, PANE_ID, WORKSPACE_KEY, finish, op, text_content, vault_discovery};

struct Writer {
    root: TempDir,
    app: Harness,
    /// Nơi sao lưu, tách khỏi thư mục kho để lượt tự động không chen vào.
    usb: PathBuf,
}

struct Chapter {
    story_id: Value,
    target: Value,
}

fn old_machine() -> Writer {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Kho cũ");
    let usb = root.path().join("USB");
    fs::create_dir(&folder).unwrap();
    fs::create_dir(&usb).unwrap();
    let app = Harness::with_picker(&root.path().join("old"), Some(folder));
    app.open_vault();
    Writer { root, app, usb }
}

impl Writer {
    fn story(&self, title: &str) -> Value {
        let id = self.app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        self.app.call(
            "lib_story_update",
            json!({ "op_id": op(), "story_id": id, "title": title }),
        );
        id
    }

    fn chapter(&self, story_id: &Value, text: &str) -> Chapter {
        let story = self
            .app
            .call("lib_story_get", json!({ "story_id": story_id }));
        let created = self.app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null }),
        );
        let chapter = Chapter {
            story_id: story_id.clone(),
            target: json!({ "context_id": story["context_id"], "doc_id": created["doc_id"] }),
        };
        self.write(&chapter, text);
        chapter
    }

    fn write(&self, chapter: &Chapter, text: &str) {
        let doc = open_doc(&self.app, chapter);
        self.app.call(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": chapter.target["context_id"],
                    "doc_id": chapter.target["doc_id"], "pane_id": PANE_ID,
                    "expected_rev": doc["revision_id"], "save_kind": "session_end",
                    "content": text_content(text) }),
        );
    }

    fn back_up_story(&self, story_id: &Value) -> PathBuf {
        let id = Uuid::new_v4();
        self.app.call(
            "vault_backup_now",
            json!({ "op_id": id, "destination": self.usb,
                    "scope": { "kind": "story", "id": story_id } }),
        );
        let done = finish(&self.app, id);
        assert_eq!(done["phase"], "done", "{done}");
        done["receipt"]["directory"].as_str().unwrap().into()
    }

    fn new_machine(&self, name: &str) -> (Harness, PathBuf) {
        let folder = self.root.path().join(format!("{name}-kho"));
        fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&self.root.path().join(name), None);
        (app, folder)
    }

    fn found(&self, app: &Harness) -> Vec<Value> {
        let found = vault_discovery::open(app, &self.usb, false);
        found["backup"]["generations"].as_array().unwrap().clone()
    }
}

fn open_doc(app: &Harness, chapter: &Chapter) -> Value {
    app.call(
        "ed_doc_open",
        json!({ "context_id": chapter.target["context_id"], "doc_id": chapter.target["doc_id"],
                "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY }),
    )
}

fn restore(app: &Harness, generation: &Value, folder: &Path, include_later: bool) -> (Uuid, Value) {
    let id = Uuid::new_v4();
    app.call(
        "vault_backup_restore",
        json!({ "op_id": id, "package_directory": generation["directory"],
                "vault_folder": folder, "include_later": include_later }),
    );
    let done = finish(app, id);
    assert_eq!(done["phase"], "done", "{done}");
    vault_discovery::open(app, &folder.to_path_buf(), false);
    (id, done["receipt"].clone())
}

fn has_text(app: &Harness, chapter: &Chapter, text: &str) -> bool {
    open_doc(app, chapter)["content"].to_string().contains(text)
}

/// Mọi tệp của nơi sao lưu, để chứng minh lượt phục hồi không đổi nguồn.
fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                found.push((path.clone(), fs::read(path).unwrap()));
            }
        }
    }
    found.sort();
    found
}

// Ca 1, 3 và 6; Bất biến 1, 3.
#[test]
fn the_last_writing_session_comes_back_on_a_new_machine() {
    let old = old_machine();
    let first = old.story("Mùa gió chướng");
    let one = old.chapter(&first, "Buổi sáng.");
    vault_discovery::back_up(&old.app, &old.usb);
    old.write(&one, "Buổi tối.");
    let two = old.chapter(&first, "Chương thêm buổi tối.");
    let second = old.story("Truyện mới tạo");
    let three = old.chapter(&second, "Truyện viết trong đêm.");
    old.back_up_story(&first);
    old.back_up_story(&second);
    let before = files(&old.usb);

    let (app, folder) = old.new_machine("new");
    let found = old.found(&app);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["later"]["stories"], 2);
    assert_eq!(found[0]["later"]["library_items"], 0);
    assert!(
        found[0]["later"]["latest_utc_ms"].as_i64() >= found[0]["published_utc_ms"].as_i64(),
        "{found:?}"
    );
    let (_, receipt) = restore(&app, &found[0], &folder, true);
    assert_eq!(receipt["later"]["merged"].as_array().unwrap().len(), 2);
    assert_eq!(receipt["later"]["skipped"], json!([]));
    assert!(has_text(&app, &one, "Buổi tối."));
    assert!(has_text(&app, &two, "Chương thêm buổi tối."));
    assert!(has_text(&app, &three, "Truyện viết trong đêm."));

    // Tác giả bỏ chọn: đúng bản cả kho, không có gì của buổi tối.
    let (app, folder) = old.new_machine("earlier");
    let (_, receipt) = restore(&app, &old.found(&app)[0], &folder, false);
    assert_eq!(receipt["later"], json!({ "merged": [], "skipped": [] }));
    assert!(has_text(&app, &one, "Buổi sáng."));
    assert_eq!(vault_discovery::story_count(&app), 1);
    assert_eq!(files(&old.usb), before);
}

// Ca 5, 5b; kết quả còn nguyên khi hỏi lại sau khi mở lại app (ca 8).
#[test]
fn damaged_story_backups_are_named_and_the_rest_comes_back() {
    let old = old_machine();
    let first = old.story("Mùa gió chướng");
    let one = old.chapter(&first, "Sáng một.");
    let second = old.story("Bến cũ");
    let two = old.chapter(&second, "Sáng hai.");
    vault_discovery::back_up(&old.app, &old.usb);
    old.write(&one, "Trưa một.");
    old.back_up_story(&one.story_id);
    old.write(&one, "Tối một.");
    let newest = old.back_up_story(&one.story_id);
    old.write(&two, "Tối hai.");
    let only = old.back_up_story(&two.story_id);
    // Một gói mất nội dung, một gói mất cả kê khai.
    fs::remove_dir_all(newest.join("package/records")).unwrap();
    fs::remove_file(only.join("package/manifest.json")).unwrap();

    let (app, folder) = old.new_machine("new");
    let found = old.found(&app);
    let (id, receipt) = restore(&app, &found[0], &folder, true);
    let later = &receipt["later"];
    assert_eq!(later["merged"][0]["title"], "Mùa gió chướng", "{later}");
    assert_eq!(later["merged"][0]["fell_back"], true);
    assert_eq!(later["skipped"][0]["title"], "Bến cũ");
    assert_eq!(later["skipped"][0]["error_code"], "io.unreadable");
    assert!(has_text(&app, &one, "Trưa một."));
    assert!(has_text(&app, &two, "Sáng hai."));

    drop(app);
    let app = Harness::with_picker(&old.root.path().join("new"), None);
    let status = app.call("vault_job_status", json!({ "job_id": id }));
    assert_eq!(&status["receipt"]["later"], later);
}

// Ca 4, 6, 7: mỗi bản cả kho có phần viết sau riêng; giờ của gói không quyết định gì.
#[test]
fn each_library_backup_counts_only_what_follows_it() {
    let old = old_machine();
    let first = old.story("Mùa gió chướng");
    let one = old.chapter(&first, "Một.");
    vault_discovery::back_up(&old.app, &old.usb);
    old.write(&one, "Hai.");
    let story = old.back_up_story(&first);
    old.write(&one, "Ba.");
    vault_discovery::back_up(&old.app, &old.usb);
    let path = story.join("publication.json");
    let mut publication: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    publication["published_utc_ms"] = json!(4_102_444_800_000_i64);
    fs::write(&path, publication.to_string()).unwrap();

    let (app, folder) = old.new_machine("new");
    let found = old.found(&app);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0]["later"], Value::Null);
    assert_eq!(found[1]["later"]["stories"], 1);
    let (_, receipt) = restore(&app, &found[0], &folder, true);
    assert_eq!(receipt["later"], json!({ "merged": [], "skipped": [] }));
    assert!(has_text(&app, &one, "Ba."));

    // Kho đang mở đọc danh sách qua lệnh khác, phải ra cùng con số.
    let listed = old.app.call(
        "vault_backup_list",
        json!({ "destination": old.usb, "scope": { "kind": "library" } }),
    );
    let mut listed = listed["generations"].as_array().unwrap().clone();
    listed.sort_by_key(|generation| generation["commit_seq"].as_i64());
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["later"]["stories"], 1);
    assert_eq!(listed[1]["later"], Value::Null);
}
