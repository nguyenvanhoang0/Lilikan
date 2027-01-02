//! P-G72 qua lệnh thật: máy cũ sao lưu cả kho rồi viết tiếp, máy mới phục hồi từ thư mục đã chép.

use std::{fs, path::Path, path::PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

use super::{
    Harness, PANE_ID, WORKSPACE_KEY, damaged_vault, finish, journey, op, text_content,
    vault_discovery,
};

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

    /// Bản thảo rời ở Thư viện.
    fn draft(&self, text: &str) -> Chapter {
        let shelf = self.app.call(
            "lib_shelf_list",
            json!({ "offset": 0, "limit": 1, "title_filter": null, "sort": null }),
        );
        let context = &shelf["library_context_id"];
        let created = self.app.call(
            "ed_doc_create",
            json!({ "op_id": op(), "context_id": context, "title": "",
                    "doc_kind": "prose", "language_tag": "" }),
        );
        let draft = Chapter {
            story_id: Value::Null,
            target: json!({ "context_id": context, "doc_id": created["doc_id"] }),
        };
        self.write(&draft, text);
        draft
    }

    fn back_up_story(&self, story_id: &Value) -> PathBuf {
        self.back_up(&json!({ "kind": "story", "id": story_id }))
    }

    fn back_up(&self, scope: &Value) -> PathBuf {
        let id = Uuid::new_v4();
        self.app.call(
            "vault_backup_now",
            json!({ "op_id": id, "destination": self.usb, "scope": scope }),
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

fn milestones(app: &Harness) -> Value {
    app.call("jour_milestone_list", json!({ "filter": "personal" }))["milestones"].clone()
}

// Cùng P-G65 (Quyết định TL 2/1): gói cả kho hôm qua có nhật ký, gói một Truyện tối nay. Máy mới có đủ chữ tối
// nay và nhật ký; nhật ký hỏng thì chữ vẫn đủ. Biên nhận giữ cả hai kết quả sau khi mở lại app.
#[test]
fn the_evening_and_the_journal_both_come_back() {
    for (damage, expected) in [(false, "restored"), (true, "damaged")] {
        let old = old_machine();
        journey::set_enabled(&old.app, true);
        let first = old.story("Mùa gió chướng");
        let one = old.chapter(&first, "Hôm qua.");
        old.app.call(
            "jour_milestone_create",
            json!({ "op_id": op(), "scope": "personal", "name": "Bản thảo đầu" }),
        );
        let written = milestones(&old.app);
        assert_eq!(written[0]["name"], "Bản thảo đầu");
        let (library, _) = back_up_library(&old, &old.usb);
        old.write(&one, "Tối nay.");
        old.back_up_story(&first);
        if damage {
            fs::write(library.join("journal.sqlite3"), b"broken").unwrap();
        }

        let (app, folder) = old.new_machine("new");
        let found = old.found(&app);
        assert_eq!(found[0]["later"]["stories"], 1, "{found:?}");
        let listed = if damage { "damaged" } else { "present" };
        assert_eq!(found[0]["journal"]["status"], listed, "{found:?}");
        let (id, receipt) = restore(&app, &found[0], &folder, true);
        assert_eq!(receipt["journal"], expected, "{receipt}");
        assert_eq!(receipt["later"]["merged"][0]["title"], "Mùa gió chướng");
        assert!(has_text(&app, &one, "Tối nay."));
        journey::set_enabled(&app, true);
        let kept = if damage { json!([]) } else { written };
        assert_eq!(milestones(&app), kept);

        drop(app);
        let app = Harness::with_picker(&old.root.path().join("new"), None);
        let status = app.call("vault_job_status", json!({ "job_id": id }));
        assert_eq!(status["receipt"]["journal"], expected, "{status}");
        assert_eq!(status["receipt"]["later"], receipt["later"]);
    }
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

// Ca 2: hai Truyện và một bản thảo rời cùng có bản mới hơn.
#[test]
fn two_stories_and_a_loose_draft_all_come_back() {
    let old = old_machine();
    let [one, two] = ["Mùa gió chướng", "Bến cũ"].map(|title| {
        let story = old.story(title);
        old.chapter(&story, "Buổi sáng.")
    });
    let draft = old.draft("Nháp buổi sáng.");
    vault_discovery::back_up(&old.app, &old.usb);
    for (written, text) in [
        (&one, "Tối một."),
        (&two, "Tối hai."),
        (&draft, "Nháp buổi tối."),
    ] {
        old.write(written, text);
    }
    old.back_up_story(&one.story_id);
    old.back_up(&json!({ "kind": "library_item", "id": draft.target["doc_id"] }));
    let last = old.back_up_story(&two.story_id);

    let (app, folder) = old.new_machine("new");
    let found = old.found(&app);
    let publication: Value =
        serde_json::from_slice(&fs::read(last.join("publication.json")).unwrap()).unwrap();
    assert_eq!(
        found[0]["later"],
        json!({ "stories": 2, "library_items": 1,
                "latest_utc_ms": publication["published_utc_ms"] })
    );
    let (_, receipt) = restore(&app, &found[0], &folder, true);
    assert_eq!(receipt["later"]["merged"].as_array().unwrap().len(), 3);
    assert_eq!(receipt["later"]["skipped"], json!([]));
    assert!(has_text(&app, &one, "Tối một."));
    assert!(has_text(&app, &two, "Tối hai."));
    assert!(has_text(&app, &draft, "Nháp buổi tối."));
}

/// Nhân một thế hệ thành `count` thế hệ của cùng phạm vi, chỉ khác số và ID.
fn repeat_generation(generation: &Path, count: u64) {
    let publication = fs::read(generation.join("publication.json")).unwrap();
    let publication: Value = serde_json::from_slice(&publication).unwrap();
    let first = publication["generation"]["number"].as_u64().unwrap();
    for number in first + 1..first + count {
        let id = Uuid::new_v4();
        let copy = generation.with_file_name(format!("{number}-{id}"));
        for (path, bytes) in files(generation) {
            let target = copy.join(path.strip_prefix(generation).unwrap());
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, bytes).unwrap();
        }
        let mut publication = publication.clone();
        publication["generation"] = json!({ "number": number, "id": id });
        fs::write(copy.join("publication.json"), publication.to_string()).unwrap();
    }
}

// Ca 7: gói của kho khác ở chung thư mục, và Truyện có 180 thế hệ đều cũ hơn gói cả kho.
#[test]
fn other_vaults_and_older_generations_change_nothing() {
    let old = old_machine();
    let first = old.story("Mùa gió chướng");
    let one = old.chapter(&first, "Một.");
    let generation = old.back_up_story(&first);
    repeat_generation(&generation, 180);
    vault_discovery::back_up(&old.app, &old.usb);

    let other = Writer {
        usb: old.usb.clone(),
        ..old_machine()
    };
    let foreign = other.story("Truyện kho khác");
    let foreign_chapter = other.chapter(&foreign, "Chữ kho khác.");
    for number in 0..20 {
        other.write(&foreign_chapter, &format!("Chữ kho khác {number}."));
    }
    other.back_up_story(&foreign);

    let (app, folder) = old.new_machine("new");
    let found = old.found(&app);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["later"], Value::Null);
    let (_, receipt) = restore(&app, &found[0], &folder, true);
    assert_eq!(receipt["later"], json!({ "merged": [], "skipped": [] }));
    assert_eq!(vault_discovery::story_count(&app), 1);
    assert!(has_text(&app, &one, "Một."));
}

// Ca 10: bản sao cạnh kho đang viết trên cùng máy theo cùng một luật; kho đang viết không đổi.
#[test]
fn a_copy_beside_the_open_vault_has_the_evening_too() {
    let old = old_machine();
    let first = old.story("Mùa gió chướng");
    let one = old.chapter(&first, "Buổi sáng.");
    vault_discovery::back_up(&old.app, &old.usb);
    old.write(&one, "Buổi tối.");
    old.back_up_story(&first);
    old.write(&one, "Sau lượt sao lưu.");
    let listed = old.app.call(
        "vault_backup_list",
        json!({ "destination": old.usb, "scope": { "kind": "library" } }),
    );
    let main = old.app.call("vault_last_get", json!({}))["last_opened"]["vault_folder"].clone();

    let folder = old.root.path().join("Kho bản sao");
    fs::create_dir(&folder).unwrap();
    let (_, receipt) = restore(&old.app, &listed["generations"][0], &folder, true);
    assert_eq!(receipt["later"]["merged"][0]["title"], "Mùa gió chướng");
    assert!(has_text(&old.app, &one, "Buổi tối."));
    let vaults = old.app.call("vault_registry_list", json!({}))["vaults"].clone();
    assert_eq!(vaults.as_array().unwrap().len(), 2);
    assert_eq!(vaults[0]["copy_of"]["source_folder"], main);

    vault_discovery::open(&old.app, &PathBuf::from(main.as_str().unwrap()), false);
    assert!(has_text(&old.app, &one, "Sau lượt sao lưu."));
}

// Ca 10 cùng P-G11: thay bản làm việc hỏng của chính kho đó cũng lấy phần viết sau, và gửi lại thì nói như cũ.
#[test]
fn a_damaged_vault_gets_the_evening_in_place() {
    let old = old_machine();
    let first = old.story("Mùa gió chướng");
    let one = old.chapter(&first, "Buổi sáng.");
    vault_discovery::back_up(&old.app, &old.usb);
    old.write(&one, "Buổi tối.");
    old.back_up_story(&first);
    let folder = old.app.call("vault_last_get", json!({}))["last_opened"]["vault_folder"].clone();
    let Writer { root, app, usb } = old;
    drop(app);
    let data = root.path().join("old");
    let [workspace]: [PathBuf; 1] = fs::read_dir(data.join("vaults"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    damaged_vault::wreck(&workspace);

    let app = Harness::with_picker(&data, None);
    let found = app.call(
        "vault_workspace_check",
        json!({ "vault_folder": folder, "backup_folder": usb }),
    );
    assert_eq!(found["state"], "damaged", "{found}");
    let generation = &found["backup"]["generations"][0];
    assert_eq!(generation["later"]["stories"], 1);
    let folder = PathBuf::from(folder.as_str().unwrap());
    let (id, receipt) = restore(&app, generation, &folder, true);
    assert_eq!(receipt["replaced"], true);
    assert_eq!(receipt["old_copy_kept"], true);
    assert_eq!(receipt["later"]["merged"][0]["title"], "Mùa gió chướng");
    assert_eq!(receipt["later"]["skipped"], json!([]));
    assert!(has_text(&app, &one, "Buổi tối."));

    drop(app);
    let app = Harness::with_picker(&data, None);
    let status = app.call("vault_job_status", json!({ "job_id": id }));
    assert_eq!(status["receipt"]["later"], receipt["later"]);
}

/// Đóng app, làm hỏng bản làm việc rồi thay bằng `generation`. Trả app đã mở lại kho đó.
fn replace_damaged(old: Writer, generation: &Path, include_later: bool, lost: bool) -> Writer {
    let folder = old.app.call("vault_last_get", json!({}))["last_opened"]["vault_folder"].clone();
    let Writer { root, app, usb } = old;
    drop(app);
    let data = root.path().join("old");
    let [workspace]: [PathBuf; 1] = fs::read_dir(data.join("vaults"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    if lost {
        damaged_vault::wreck(&workspace);
    } else {
        damaged_vault::wreck_table(&workspace, "content_blobs");
    }
    let app = Harness::with_picker(&data, None);
    let (_, receipt) = restore(
        &app,
        &json!({ "directory": generation }),
        Path::new(folder.as_str().unwrap()),
        include_later,
    );
    assert_eq!(receipt["replaced"], true);
    Writer { root, app, usb }
}

fn back_up_library(writer: &Writer, place: &PathBuf) -> (PathBuf, i64) {
    let made = vault_discovery::back_up(&writer.app, place);
    let directory = PathBuf::from(made["directory"].as_str().unwrap());
    (directory, made["commit_seq"].as_i64().unwrap())
}

// Ca 6b: thay kho hỏng bằng bản cũ hơn rồi viết tiếp. Gói chụp trước lúc thay không được coi là mới hơn.
#[test]
fn packages_from_before_a_replacement_are_never_taken_as_later() {
    for story_after in [true, false] {
        let old = old_machine();
        let [one, two] = ["Mùa gió chướng", "Bến cũ"].map(|title| {
            let story = old.story(title);
            old.chapter(&story, "Bản đầu.")
        });
        let (chosen, _) = back_up_library(&old, &old.usb);
        for chapter in [&one, &two] {
            for turn in 0..8 {
                old.write(chapter, &format!("Thay nhầm tên {turn}."));
            }
        }
        old.back_up_story(&one.story_id);
        old.back_up_story(&two.story_id);
        let (_, before) = back_up_library(&old, &old.usb);

        let old = replace_damaged(old, &chosen, false, true);
        assert!(has_text(&old.app, &two, "Bản đầu."));
        old.write(&one, "Viết tiếp.");
        let (_, after) = back_up_library(&old, &old.usb);
        assert!(after > before, "{after} {before}");
        if story_after {
            old.write(&one, "Buổi cuối.");
            old.back_up_story(&one.story_id);
        }

        let (app, folder) = old.new_machine("new");
        let found = old.found(&app);
        assert_eq!(found[0]["commit_seq"], json!(after));
        let newest = found.iter().map(|entry| entry["commit_seq"].as_i64()).max();
        assert_eq!(newest, Some(Some(after)));
        if story_after {
            assert_eq!(found[0]["later"]["stories"], 1, "{found:?}");
        } else {
            assert_eq!(found[0]["later"], Value::Null, "{found:?}");
        }
        let (_, receipt) = restore(&app, &found[0], &folder, true);
        let taken = receipt["later"]["merged"].as_array().unwrap().len();
        assert_eq!(taken, usize::from(story_after));
        assert_eq!(receipt["later"]["skipped"], json!([]));
        let last = if story_after {
            "Buổi cuối."
        } else {
            "Viết tiếp."
        };
        assert!(has_text(&app, &one, last));
        assert!(has_text(&app, &two, "Bản đầu."));
    }
}

/// Nơi duy nhất còn biết số mốc lớn nhất của kho lúc thay, ngoài nơi chứa bản được chọn.
#[derive(Clone, Copy, Debug)]
enum Knows {
    VaultFolder,
    SavedDestination,
    OldWorkspace,
}

// Ca 6b, từng nguồn biết số cũ một lượt.
#[test]
fn a_replaced_vault_counts_on_from_every_place_that_knew_it() {
    for knows in [
        Knows::VaultFolder,
        Knows::SavedDestination,
        Knows::OldWorkspace,
    ] {
        let old = old_machine();
        let last = old.app.call("vault_last_get", json!({}));
        let home = PathBuf::from(last["last_opened"]["vault_folder"].as_str().unwrap());
        let usb = old.usb.clone();
        let (chosen_place, other_place) = match knows {
            Knows::SavedDestination => (&home, &usb),
            _ => (&usb, &home),
        };
        let story = old.story("Mùa gió chướng");
        let one = old.chapter(&story, "Bản đầu.");
        let (chosen, first) = back_up_library(&old, chosen_place);
        for turn in 0..8 {
            old.write(&one, &format!("Thay nhầm tên {turn}."));
        }
        let only_workspace = matches!(knows, Knows::OldWorkspace);
        let before = if only_workspace {
            first + 8
        } else {
            back_up_library(&old, other_place).1
        };
        if matches!(knows, Knows::SavedDestination) {
            damaged_vault::set(&old.app, "backup.destination", &json!(usb));
        }
        if matches!(knows, Knows::VaultFolder) {
            // Thế hệ sau cùng hỏng thì không che thế hệ trước nó, cũng không chặn lượt thay.
            old.write(&one, "Trước lúc hỏng.");
            let (broken, _) = back_up_library(&old, other_place);
            fs::remove_file(broken.join("package/manifest.json")).unwrap();
        }
        let old = replace_damaged(old, &chosen, false, !only_workspace);
        let (_, after) = back_up_library(&old, &usb);
        assert!(after > before, "{knows:?}: {after} {before}");
    }
}

// Kề ca 6b: máy mới phục hồi bản cả kho mà không lấy phần viết sau thì kho vẫn mang mã cũ, nên cũng không được
// đếm lùi. Bản sao mang mã mới thì giữ số của gói.
#[test]
fn a_vault_keeping_its_id_on_a_new_machine_does_not_count_backwards() {
    let old = old_machine();
    let story = old.story("Mùa gió chướng");
    let one = old.chapter(&story, "Buổi sáng.");
    let (_, chosen) = back_up_library(&old, &old.usb);
    for turn in 0..8 {
        old.write(&one, &format!("Buổi tối {turn}."));
    }
    old.back_up_story(&story);

    let (app, folder) = old.new_machine("new");
    restore(&app, &old.found(&app)[0], &folder, false);
    let moved = Writer { app, ..old };
    moved.write(&one, "Viết tiếp ở máy mới.");
    let (_, after) = back_up_library(&moved, &moved.usb);
    assert!(after > chosen + 8, "{after} {chosen}");

    let (app, folder) = moved.new_machine("third");
    let found = moved.found(&app);
    assert_eq!(found[0]["later"], Value::Null, "{found:?}");
    restore(&app, &found[0], &folder, true);
    assert!(has_text(&app, &one, "Viết tiếp ở máy mới."));
}

// Cùng tệp mẫu với `app/src/lib/bridge/sample-later-writing.test.js`: cầu mẫu và lõi trả cùng hình dạng.
#[test]
fn the_sample_bridge_reports_later_writing_alike() {
    let expected: Value = serde_json::from_str(include_str!(
        "../../../docs/phat-trien/hop-dong/mau-kho/later_writing.json"
    ))
    .unwrap();
    let old = old_machine();
    let [one, two] = ["Mùa gió chướng", "Bến cũ"].map(|title| {
        let story = old.story(title);
        old.chapter(&story, "Buổi sáng.")
    });
    vault_discovery::back_up(&old.app, &old.usb);
    let evening = |chapter: &Chapter, text| {
        old.write(chapter, text);
        old.back_up_story(&chapter.story_id)
    };
    evening(&one, "Trưa một.");
    let newest = evening(&one, "Tối một.");
    let only = evening(&two, "Tối hai.");

    let seen = |name: &str, include_later| {
        let (app, folder) = old.new_machine(name);
        let found = old.found(&app);
        let mut outcome = restore(&app, &found[0], &folder, include_later).1["later"].take();
        for part in ["merged", "skipped"] {
            let parts = outcome[part].as_array_mut().unwrap();
            for part in parts.iter_mut() {
                let fields = part.as_object_mut().unwrap();
                if let Some(at) = fields.remove("created_utc_ms") {
                    assert!(at.is_i64());
                }
                fields["scope"] = fields["scope"]["kind"].clone();
            }
            // Thứ tự theo ID của Truyện, không phải điều màn cần.
            parts.sort_by_key(|part| std::cmp::Reverse(part["title"].to_string()));
        }
        (found[0]["later"].clone(), outcome)
    };
    let (mut later, taken) = seen("taken", true);
    assert!(
        later
            .as_object_mut()
            .unwrap()
            .remove("latest_utc_ms")
            .is_some()
    );
    assert_eq!(later, expected["later"]);
    assert_eq!(taken, expected["taken"]);
    assert_eq!(seen("left_out", false).1, expected["left_out"]);

    // Một Truyện còn gói liền trước, một Truyện không còn gói nào đọc được.
    fs::remove_dir_all(newest.join("package/records")).unwrap();
    fs::remove_file(only.join("package/manifest.json")).unwrap();
    assert_eq!(seen("damaged", true).1, expected["damaged"]);
}
