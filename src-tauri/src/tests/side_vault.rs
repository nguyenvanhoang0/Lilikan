//! P-G43 qua IPC thật: phục hồi thành kho thứ hai trên cùng máy, danh sách kho, kho chính.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

use super::{
    Harness, PANE_ID, finish, op,
    package_jobs::WAIT,
    text_content,
    vault_discovery::{back_up, open, restore, story_count},
};

/// Một máy: vùng dữ liệu, kho gốc có một Truyện hai Chương, và gói Toàn Thư viện nằm ở thư mục riêng.
struct Desk {
    root: TempDir,
    main: PathBuf,
    package: Value,
    story: Value,
    chapter: Value,
    vault_id: Value,
}

fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    files
}

impl Desk {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        // macOS và Windows có thể trả thư mục tạm qua liên kết: so đường dẫn sau khi phân giải.
        let base = root.path().canonicalize().unwrap();
        let main = base.join("Kho đang viết");
        let snapshots = base.join("Sao lưu");
        fs::create_dir(&main).unwrap();
        fs::create_dir(&snapshots).unwrap();
        let app = Harness::with_picker(&base.join("data"), Some(main.clone()));
        let vault_id = app.open_vault()["vault_id"].clone();
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let create = || {
            app.call(
                "lib_chapter_create",
                json!({ "op_id": op(), "story_id": story, "context_id": null, "volume_id": null }),
            )
        };
        let chapter = create()["chapter_id"].clone();
        let package = back_up(&app, &snapshots)["directory"].clone();
        // Sau bản sao lưu, Chương đó rời khỏi kho đang viết.
        app.call(
            "vault_archive",
            json!({ "op_id": op(), "object_id": chapter }),
        );
        Self {
            root,
            main,
            package,
            story,
            chapter,
            vault_id,
        }
    }

    fn base(&self) -> PathBuf {
        self.root.path().canonicalize().unwrap()
    }

    fn data(&self) -> PathBuf {
        self.base().join("data")
    }

    fn app(&self) -> Harness {
        Harness::with_picker(&self.data(), None)
    }

    fn restore(&self, app: &Harness, name: &str) -> Value {
        restore(app, Uuid::new_v4(), &self.package, &self.base().join(name))
    }

    fn registry(&self) -> Value {
        serde_json::from_slice(&fs::read(self.data().join("vaults.json")).unwrap()).unwrap()
    }
}

/// Đổi tên thư mục vừa dùng xong. Việc nền báo xong rồi mới đóng tệp, mà Windows từ chối đổi tên thư mục còn
/// tệp đang mở, nên chờ có hạn.
fn rename_when_released(from: &Path, to: &Path) {
    let deadline = Instant::now() + WAIT;
    while let Err(error) = fs::rename(from, to) {
        assert!(Instant::now() < deadline, "{error}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn chapter_ids(app: &Harness, story: &Value) -> Vec<Value> {
    app.call(
        "lib_chapter_list",
        json!({ "story_id": story, "context_id": null, "scope": "story", "volume_id": null }),
    )["chapters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["chapter_id"].clone())
        .collect()
}

fn reason(status: &Value) -> (&str, &str) {
    let error = &status["error"];
    (
        error["code"].as_str().unwrap_or_default(),
        error["fields"][0]["reason_key"]
            .as_str()
            .unwrap_or_default(),
    )
}

fn vaults(app: &Harness) -> Vec<Value> {
    app.call("vault_registry_list", json!({}))["vaults"]
        .as_array()
        .unwrap()
        .clone()
}

fn row(app: &Harness, folder: &Path) -> Value {
    vaults(app)
        .into_iter()
        .find(|row| row["vault_folder"] == json!(folder))
        .unwrap()
}

// Ca 1, 7, bất biến 1–3. Kho gốc đóng lúc phục hồi để so được từng byte.
#[test]
fn a_backup_restores_beside_its_own_vault() {
    let desk = Desk::new();
    let app = desk.app();
    let workspace = desk
        .data()
        .join("vaults")
        .join(desk.vault_id.as_str().unwrap());
    let source = PathBuf::from(desk.package.as_str().unwrap());
    let before = (tree(&workspace), tree(&desk.main), tree(&source));

    let done = desk.restore(&app, "Kho bản sao");
    assert_eq!(done["phase"], "done", "{done}");
    assert!(before == (tree(&workspace), tree(&desk.main), tree(&source)));
    let copy = desk.base().join("Kho bản sao");
    assert!(copy.is_dir());
    assert_ne!(done["receipt"]["vault_id"], desk.vault_id);

    let opened = open(&app, &copy, false);
    assert_eq!(opened["vault_id"], done["receipt"]["vault_id"]);
    assert_eq!(story_count(&app), 1);
    assert_eq!(
        chapter_ids(&app, &desk.story),
        std::slice::from_ref(&desk.chapter)
    );
    open(&app, &desk.main, false);
    assert!(chapter_ids(&app, &desk.story).is_empty());
}

// Ca 1 khi kho gốc đang mở trong chính app, và ca 2: hai lần từ cùng gói.
#[test]
fn restoring_twice_beside_the_open_vault_gives_two_vaults() {
    let desk = Desk::new();
    let app = desk.app();
    assert_eq!(app.open_vault()["vault_id"], desk.vault_id);
    let source = PathBuf::from(desk.package.as_str().unwrap());
    let before = tree(&source);
    // Thư mục trống có sẵn cũng là đích dùng được.
    let ids: Vec<_> = ["Bản một", "Bản hai"]
        .map(|name| {
            fs::create_dir(desk.base().join(name)).unwrap();
            desk.restore(&app, name)
        })
        .iter()
        .map(|done| {
            assert_eq!(done["phase"], "done", "{done}");
            done["receipt"]["vault_id"].clone()
        })
        .collect();
    assert_ne!(ids[0], ids[1]);
    assert!(!ids.contains(&desk.vault_id));
    assert!(before == tree(&source));
    // Kho đang mở vẫn là kho gốc, và nội dung của nó không đổi.
    assert!(chapter_ids(&app, &desk.story).is_empty());
    assert_eq!(row(&app, &desk.main)["is_current"], true);
}

// Ca 3 và 4b: gửi lại đúng việc cũ sau khi mở lại app, thư mục nay đã có tệp.
#[test]
fn resending_a_finished_restore_returns_the_same_vault() {
    let desk = Desk::new();
    let id = Uuid::new_v4();
    let target = desk.base().join("Kho bản sao");
    let first = restore(&desk.app(), id, &desk.package, &target);
    assert_eq!(first["phase"], "done", "{first}");
    fs::write(target.join("ghi chú.txt"), b"x").unwrap();
    let again = restore(&desk.app(), id, &desk.package, &target);
    assert_eq!(again["phase"], "done", "{again}");
    assert_eq!(again["receipt"]["vault_id"], first["receipt"]["vault_id"]);
    assert_eq!(desk.registry()["vaults"].as_array().unwrap().len(), 2);
}

// Ca 3: app tắt ngay sau khi sổ ghi `Verified`, chưa kịp đổi tên vùng tạm. Mở lại thì làm nốt, giữ dấu bản sao.
#[test]
fn a_copy_interrupted_before_the_rename_is_finished_on_reopen() {
    let desk = Desk::new();
    let id = Uuid::new_v4();
    let target = desk.base().join("Kho bản sao");
    let app = desk.app();
    let first = restore(&app, id, &desk.package, &target);
    assert_eq!(first["phase"], "done", "{first}");
    // Lượt dựng chỉ mục chạy sau khi phục hồi xong và còn giữ tệp của kho mới.
    let search_job = serde_json::from_value(first["receipt"]["search_job_id"].clone()).unwrap();
    assert_eq!(finish(&app, search_job)["phase"], "done");
    drop(app);
    let vault_id = first["receipt"]["vault_id"].clone();

    // Lùi sổ và thư mục về đúng lúc đó: chưa có mục kho, bản làm việc còn ở vùng tạm.
    let mut registry = desk.registry();
    let mark = registry["restores"][id.to_string()]["copy_of"].clone();
    assert_eq!(mark["source_vault_id"], desk.vault_id);
    registry["restores"][id.to_string()]["phase"] = json!("Verified");
    registry["vaults"]
        .as_array_mut()
        .unwrap()
        .retain(|entry| entry["vault_id"] != vault_id);
    fs::write(
        desk.data().join("vaults.json"),
        serde_json::to_vec(&registry).unwrap(),
    )
    .unwrap();
    let staging = desk.data().join("vaults.restore").join(id.to_string());
    fs::create_dir_all(staging.parent().unwrap()).unwrap();
    rename_when_released(
        &desk.data().join("vaults").join(vault_id.as_str().unwrap()),
        &staging,
    );

    let app = desk.app();
    app.open_vault();
    let copy = row(&app, &target);
    assert_eq!(copy["copy_of"]["source_vault_id"], desk.vault_id);
    assert!(!staging.exists());
    let again = restore(&app, id, &desk.package, &target);
    assert_eq!(again["phase"], "done", "{again}");
    assert_eq!(again["receipt"]["vault_id"], vault_id);
    assert_eq!(vaults(&app).len(), 2);
    assert_eq!(open(&app, &target, false)["vault_id"], vault_id);
    assert_eq!(
        chapter_ids(&app, &desk.story),
        std::slice::from_ref(&desk.chapter)
    );
}

// Ca 4: đích sai bị từ chối trước khi đọc cả gói. Gói thiếu tệp ở đây, nên đọc gói trước sẽ ra lỗi khác.
#[test]
fn a_bad_destination_is_refused_before_the_package_is_read() {
    let desk = Desk::new();
    let app = desk.app();
    let records = PathBuf::from(desk.package.as_str().unwrap()).join("package/records");
    fs::remove_dir_all(records).unwrap();
    let book = desk.registry();

    let used = desk.base().join("Có tệp");
    fs::create_dir(&used).unwrap();
    fs::write(used.join("Chương 1.docx"), b"docx").unwrap();
    let refused = desk.restore(&app, "Có tệp");
    assert_eq!(reason(&refused), ("conflict.state", "folder_not_empty"));
    assert_eq!(refused["error"]["fields"][0]["field"], "vault_folder");

    let refused = desk.restore(&app, "Kho đang viết");
    assert_eq!(reason(&refused), ("conflict.state", "folder_in_use"));
    fs::create_dir(desk.base().join("OneDrive")).unwrap();
    let refused = desk.restore(&app, "OneDrive/Kho mới");
    assert_eq!(reason(&refused), ("io.unreadable", "synced_destination"));

    // Đích tốt thì mới đọc tới gói hỏng; thư mục con vừa tạo không để lại.
    let failed = desk.restore(&app, "Kho mới");
    assert_eq!(failed["error"]["code"], "io.unreadable", "{failed}");
    assert!(!desk.base().join("Kho mới").exists());
    assert_eq!(desk.registry(), book);
}

// Ca 4, bất biến 2: thư mục của kho đang mất (rút ổ) vẫn thuộc kho đó.
#[test]
fn a_missing_vault_folder_is_still_in_use() {
    let desk = Desk::new();
    let app = desk.app();
    fs::remove_dir_all(&desk.main).unwrap();
    let refused = desk.restore(&app, "Kho đang viết");
    assert_eq!(reason(&refused), ("conflict.state", "folder_in_use"));
    assert!(!desk.main.exists());
}

// P-F88, ca 4b: chỗ nằm trong hay bao ngoài thư mục của một kho trong sổ, cả khi kho đó đang rút ổ. Thư mục chỉ
// chung phần đầu tên, hay chép từ máy cũ mà không có trong sổ, thì vẫn nhận.
#[test]
fn a_vault_is_not_nested_with_a_registered_one() {
    for missing in [false, true] {
        let desk = Desk::new();
        let app = desk.app();
        let shelf = desk.base().join("Kệ");
        let kept = shelf.join("Kho hai");
        fs::create_dir_all(kept.join("Cũ")).unwrap();
        assert_eq!(open(&app, &kept, true)["status"], "opened");
        if missing {
            fs::remove_dir_all(&kept).unwrap();
        }
        let book = desk.registry();
        for name in ["Kho đang viết/Kho mới", "Kệ/Kho hai/Cũ/Kho mới", "Kệ"] {
            let folder = desk.base().join(name);
            // Thư mục cha đang mất thì phục hồi dừng sớm hơn, vì không có chỗ để đặt kho.
            if folder.parent().unwrap().is_dir() {
                let refused = desk.restore(&app, name);
                assert_eq!(
                    reason(&refused),
                    ("conflict.state", "folder_in_use"),
                    "{name}: {refused}"
                );
            }
            let error = app
                .invoke(
                    "vault_open",
                    json!({ "op_id": op(), "vault_folder": folder, "create_new": true }),
                )
                .unwrap_err();
            assert_eq!(error["code"], "conflict.state", "{name}: {error}");
            assert_eq!(error["fields"][0]["reason_key"], "folder_in_use");
        }
        assert_eq!(desk.registry(), book);
        for name in ["Kho đang viết 2", "Kệ/Kho hai mới"] {
            let folder = desk.base().join(name);
            fs::create_dir_all(&folder).unwrap();
            assert_eq!(open(&app, &folder, true)["status"], "opened", "{name}");
        }
    }
}

// Ca 5: kho của gói có trong sổ nhưng bản làm việc hỏng hoặc mất thì không cấp mã mới (P-G11).
#[test]
fn a_broken_original_is_not_replaced_by_a_copy() {
    for remove in [false, true] {
        let desk = Desk::new();
        let app = desk.app();
        let workspace = desk
            .data()
            .join("vaults")
            .join(desk.vault_id.as_str().unwrap());
        if remove {
            fs::remove_dir_all(&workspace).unwrap();
        } else {
            fs::write(workspace.join("workspace.sqlite3"), [7; 4096]).unwrap();
        }
        let book = desk.registry();
        let refused = desk.restore(&app, "Kho bản sao");
        assert_eq!(reason(&refused), ("conflict.state", ""), "{refused}");
        assert_eq!(desk.registry()["vaults"], book["vaults"]);
        assert!(!desk.base().join("Kho bản sao").exists());
        // Dò không được dựng lại bản làm việc trống.
        assert_eq!(workspace.exists(), !remove);
    }
}

// Ca 8, 8b, 8c: danh sách kho, dấu bản sao, kho mở lúc khởi động và «Dùng kho này làm kho chính».
#[test]
fn startup_returns_to_the_main_vault_until_the_copy_is_promoted() {
    let desk = Desk::new();
    let copy = desk.base().join("Kho bản sao");
    {
        let app = desk.app();
        app.open_vault();
        assert_eq!(desk.restore(&app, "Kho bản sao")["phase"], "done");
        let listed = row(&app, &copy);
        assert_eq!(listed["last_opened_utc_ms"], Value::Null);
        assert_eq!(listed["folder_exists"], true);
        open(&app, &copy, false);
        let listed = row(&app, &copy);
        assert_eq!(listed["is_current"], true);
        assert_eq!(listed["copy_of"]["source_vault_id"], desk.vault_id);
        assert_eq!(listed["copy_of"]["source_folder"], json!(desk.main));
        assert!(listed["copy_of"]["backup_utc_ms"].as_i64().unwrap() > 0);
        let main = row(&app, &desk.main);
        assert_eq!(
            (&main["is_current"], &main["copy_of"]),
            (&json!(false), &Value::Null)
        );
        // Trang giao diện tải lại trong cùng lần chạy thì ở nguyên kho đang mở.
        assert_eq!(
            app.open_vault()["vault_status"]["vault_folder"],
            json!(copy)
        );
    }
    {
        let app = desk.app();
        assert_eq!(app.open_vault()["vault_id"], desk.vault_id);
        let request = json!({ "op_id": op(), "vault_folder": copy });
        open(&app, &copy, false);
        app.call("vault_registry_set_primary", request.clone());
        app.call("vault_registry_set_primary", request);
        assert_eq!(row(&app, &copy)["copy_of"], Value::Null);
    }
    let app = desk.app();
    assert_eq!(
        app.open_vault()["vault_status"]["vault_folder"],
        json!(copy)
    );
    let unknown = json!({ "op_id": op(), "vault_folder": desk.base().join("Lạ") });
    assert_eq!(
        app.invoke("vault_registry_set_primary", unknown)
            .unwrap_err()["code"],
        "vault.not_found"
    );
}

// P-F88 ca 5: máy chưa có kho nào, phục hồi rồi mở kho đó; lần mở app sau vào đúng kho này.
#[test]
fn the_first_vault_of_a_machine_can_be_a_restored_one() {
    let desk = Desk::new();
    let fresh = desk.base().join("fresh-data");
    let folder = desk.base().join("Kho phục hồi");
    let restored = {
        let app = Harness::with_picker(&fresh, None);
        assert!(vaults(&app).is_empty());
        assert_eq!(
            restore(&app, Uuid::new_v4(), &desk.package, &folder)["phase"],
            "done"
        );
        open(&app, &folder, false)
    };
    let app = Harness::with_picker(&fresh, None);
    let reopened = app.open_vault();
    assert_eq!(reopened["vault_id"], restored["vault_id"]);
    assert_eq!(reopened["vault_status"]["vault_folder"], json!(folder));
    // Kho gốc không có trong sổ của máy này nên kho phục hồi là kho chính, không mang dấu bản sao.
    let listed = row(&app, &folder);
    assert_eq!(
        (&listed["copy_of"], &listed["primary_folder"]),
        (&Value::Null, &Value::Null)
    );
}

/// Viết vào một bản thảo mới của kho đang mở.
fn write_draft(app: &Harness, text: &str) -> (Value, Value) {
    let shelf = json!({ "offset": 0, "limit": 1, "title_filter": null, "sort": null });
    let context = app.call("lib_shelf_list", shelf)["library_context_id"].clone();
    let draft = json!({ "op_id": op(), "context_id": context, "title": "", "doc_kind": "prose", "language_tag": "" });
    let doc = app.call("ed_doc_create", draft)["doc_id"].clone();
    let target = json!({ "context_id": context, "doc_id": doc });
    let revision = app.open_main(&target)["revision_id"].clone();
    let saved = save_draft(app, &target, &revision, text);
    (target, saved)
}

fn save_draft(app: &Harness, target: &Value, revision: &Value, text: &str) -> Value {
    app.call(
        "ed_doc_save",
        json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                "pane_id": PANE_ID, "expected_rev": revision, "save_kind": "auto",
                "content": text_content(text) }),
    )["revision_id"]
        .clone()
}

// P-F88 ca 24, 24b: kho nào vừa có chữ mới thì sổ giữ giờ viết sau cùng, còn nguyên khi mở app vào kho chính.
#[test]
fn the_registry_remembers_when_each_vault_was_last_written() {
    let desk = Desk::new();
    let copy = desk.base().join("Kho bản sao");
    let first;
    {
        let app = desk.app();
        app.open_vault();
        assert_eq!(desk.restore(&app, "Kho bản sao")["phase"], "done");
        open(&app, &copy, false);
        assert_eq!(row(&app, &copy)["last_written_utc_ms"], Value::Null);
        let (target, saved) = write_draft(&app, "Gió đổi chiều.");
        first = row(&app, &copy)["last_written_utc_ms"].as_i64().unwrap();
        assert_eq!(row(&app, &desk.main)["last_written_utc_ms"], Value::Null);
        // Các lượt lưu sau chỉ vào sổ lúc đóng kho.
        thread::sleep(Duration::from_millis(5));
        save_draft(&app, &target, &saved, "Gió đổi chiều, nước lên.");
        assert_eq!(row(&app, &copy)["last_written_utc_ms"], json!(first));
    }
    let app = desk.app();
    assert_eq!(app.open_vault()["vault_id"], desk.vault_id);
    let last = row(&app, &copy)["last_written_utc_ms"].as_i64().unwrap();
    assert!(last > first, "{last} {first}");
    assert_eq!(row(&app, &desk.main)["last_written_utc_ms"], Value::Null);
}

/// Sổ kho không phụ thuộc máy và giờ chạy: thư mục thành tên ngắn, giờ thành 0, mã thành «id».
fn stable_registry(desk: &Desk, copy: &Path, app: &Harness) -> Value {
    fn walk(value: &mut Value, names: &[(Value, &str)]) {
        match value {
            Value::Array(items) => items.iter_mut().for_each(|item| walk(item, names)),
            Value::Object(fields) => fields.values_mut().for_each(|item| walk(item, names)),
            Value::Number(_) => *value = json!(0),
            Value::String(text) if Uuid::parse_str(text).is_ok() => *value = json!("id"),
            Value::String(_) => {
                if let Some((_, name)) = names.iter().find(|(path, _)| path == value) {
                    *value = json!(name);
                }
            }
            _ => {}
        }
    }
    let mut listed = json!(vaults(app));
    walk(
        &mut listed,
        &[(json!(desk.main), "main"), (json!(copy), "copy")],
    );
    listed
}

// P-F88: cùng chuỗi lệnh, cầu mẫu trả đúng như lõi (`app/src/lib/bridge/sample-vault-registry.test.js`).
#[test]
fn the_sample_registry_matches_the_core() {
    let desk = Desk::new();
    let copy = desk.base().join("Kho bản sao");
    let app = desk.app();
    app.open_vault();
    assert_eq!(desk.restore(&app, "Kho bản sao")["phase"], "done");
    let restored = stable_registry(&desk, &copy, &app);
    open(&app, &copy, false);
    write_draft(&app, "Gió đổi chiều.");
    let written = stable_registry(&desk, &copy, &app);
    open(&app, &desk.main, false);
    let returned = stable_registry(&desk, &copy, &app);
    let actual = json!({ "restored": restored, "written": written, "returned": returned });
    let sample: Value = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-f88/vault-registry.json"
    ))
    .unwrap();
    assert_eq!(actual, sample, "core now returns:\n{actual:#}");
}

// P-F88 ca 24: lưu cùng nội dung không phải chữ mới; sổ đang bận thì lượt lưu vẫn xong ngay, lượt sau mới ghi sổ.
#[test]
fn a_busy_registry_never_holds_a_save() {
    let desk = Desk::new();
    let app = desk.app();
    app.open_vault();
    let lock = fs::OpenOptions::new()
        .write(true)
        .open(desk.data().join("vaults.lock"))
        .unwrap();
    fs2::FileExt::lock_exclusive(&lock).unwrap();
    let (target, saved) = write_draft(&app, "Gió đổi chiều.");
    fs2::FileExt::unlock(&lock).unwrap();
    assert_eq!(row(&app, &desk.main)["last_written_utc_ms"], Value::Null);
    let same = save_draft(&app, &target, &saved, "Gió đổi chiều.");
    assert_eq!(same, saved);
    assert_eq!(row(&app, &desk.main)["last_written_utc_ms"], Value::Null);
    save_draft(&app, &target, &saved, "Gió đổi chiều, nước lên.");
    assert!(row(&app, &desk.main)["last_written_utc_ms"].is_i64());
}

// Ca 8c: máy chỉ còn kho mang dấu, và kho gốc không còn trong sổ thì hết là bản sao.
#[test]
fn a_copy_without_its_original_opens_and_loses_the_mark() {
    let desk = Desk::new();
    let copy = desk.base().join("Kho bản sao");
    {
        let app = desk.app();
        assert_eq!(desk.restore(&app, "Kho bản sao")["phase"], "done");
        open(&app, &copy, false);
    }
    // Thư mục kho gốc tạm rút: dấu còn nguyên.
    let away = desk.base().join("Rút ổ");
    fs::rename(&desk.main, &away).unwrap();
    assert!(row(&desk.app(), &copy)["copy_of"].is_object());
    assert_eq!(row(&desk.app(), &desk.main)["folder_exists"], false);

    let mut book = desk.registry();
    book["vaults"]
        .as_array_mut()
        .unwrap()
        .retain(|entry| entry["vault_id"] != desk.vault_id);
    fs::write(desk.data().join("vaults.json"), book.to_string()).unwrap();
    // Bản làm việc còn đó thì kho gốc tự vào lại sổ (P-C47, bất biến 1).
    assert!(row(&desk.app(), &copy)["copy_of"].is_object());
    let workspace = desk
        .data()
        .join("vaults")
        .join(desk.vault_id.as_str().unwrap());
    fs::remove_dir_all(workspace).unwrap();
    let app = desk.app();
    assert_eq!(row(&app, &copy)["copy_of"], Value::Null);
    assert_eq!(
        app.open_vault()["vault_status"]["vault_folder"],
        json!(copy)
    );
}

// Ca 10b, 11, bất biến 4: kho bản sao tự lưu vào thư mục của nó, danh sách gói không trộn.
#[test]
fn a_copy_keeps_its_own_backups() {
    let desk = Desk::new();
    let elsewhere = desk.base().join("Ổ E");
    fs::create_dir(&elsewhere).unwrap();
    let setting = json!({ "key": "backup.destination", "target": null });
    let app = desk.app();
    app.open_vault();
    app.call(
        "cfg_local_set",
        json!({ "op_id": op(), "key": "backup.destination", "target": null, "value": elsewhere }),
    );
    let package = back_up(&app, &elsewhere)["directory"].clone();
    let before = tree(&elsewhere);
    let copy = desk.base().join("Kho bản sao");
    let done = restore(&app, Uuid::new_v4(), &package, &copy);
    assert_eq!(done["phase"], "done", "{done}");
    open(&app, &copy, false);
    assert_ne!(
        app.call("cfg_local_get", setting)["value"],
        json!(elsewhere)
    );
    back_up(&app, &copy);
    // Gói của kho bản sao đặt ngay cạnh gói của kho gốc cũng không lẫn sang nhau.
    let list = |app: &Harness, folder: &Path| {
        app.call(
            "vault_backup_list",
            json!({ "scope": { "kind": "library" }, "destination": folder }),
        )["generations"]
            .as_array()
            .map_or(0, Vec::len)
    };
    assert_eq!(list(&app, &copy), 1);
    assert_eq!(list(&app, &elsewhere), 0);
    assert!(before == tree(&elsewhere));
}

// TL bổ sung 30/12: dấu chuyển sang kho cũ, và đổi qua lại vẫn chỉ có một kho chính.
#[test]
fn the_replaced_vault_carries_the_mark() {
    let desk = Desk::new();
    let copy = desk.base().join("Kho bản sao");
    let promote = |app: &Harness, folder: &Path| {
        app.call(
            "vault_registry_set_primary",
            json!({ "op_id": op(), "vault_folder": folder }),
        )
    };
    let start = || desk.app().open_vault()["vault_status"]["vault_folder"].clone();
    {
        let app = desk.app();
        app.open_vault();
        assert_eq!(desk.restore(&app, "Kho bản sao")["phase"], "done");
        open(&app, &copy, false);
        assert_eq!(row(&app, &copy)["primary_folder"], json!(desk.main));
        assert_eq!(promote(&app, &copy)["status"], "done");
        // Mở lại kho cũ rồi đóng app: sáng sau vẫn vào kho chính mới.
        open(&app, &desk.main, false);
        assert_eq!(row(&app, &desk.main)["primary_folder"], json!(copy));
        assert_eq!(row(&app, &desk.main)["copy_of"], Value::Null);
        assert_eq!(row(&app, &copy)["primary_folder"], Value::Null);
    }
    assert_eq!(start(), json!(copy));
    // Bản sao khác của kho gốc cũng về kho chính mới.
    let app = desk.app();
    assert_eq!(desk.restore(&app, "Bản hai")["phase"], "done");
    let second = desk.base().join("Bản hai");
    assert_eq!(row(&app, &second)["primary_folder"], json!(copy));
    // Đổi ngược: đúng một kho không mang dấu.
    promote(&app, &desk.main);
    let mains: Vec<_> = vaults(&app)
        .into_iter()
        .filter(|row| row["primary_folder"].is_null())
        .map(|row| row["vault_folder"].clone())
        .collect();
    assert_eq!(mains, [json!(desk.main)]);
    assert_eq!(row(&app, &copy)["primary_folder"], json!(desk.main));
    drop(app);
    assert_eq!(start(), json!(desk.main));
}

// TL bổ sung 30/12: nơi sao lưu riêng của kho cũ phải được hỏi, rồi chuyển hoặc để nguyên.
#[test]
fn promoting_a_copy_asks_about_the_old_backup_folder() {
    for take in [true, false] {
        let desk = Desk::new();
        let elsewhere = desk.base().join("Ổ E");
        fs::create_dir(&elsewhere).unwrap();
        let copy = desk.base().join("Kho bản sao");
        let app = desk.app();
        let destination = |app: &Harness| {
            app.call(
                "cfg_local_get",
                json!({ "key": "backup.destination", "target": null }),
            )["value"]
                .clone()
        };
        app.open_vault();
        app.call(
            "cfg_local_set",
            json!({ "op_id": op(), "key": "backup.destination", "target": null, "value": elsewhere }),
        );
        assert_eq!(desk.restore(&app, "Kho bản sao")["phase"], "done");
        open(&app, &copy, false);
        let mut request = json!({ "op_id": op(), "vault_folder": copy });
        assert_eq!(
            app.call("vault_registry_set_primary", request.clone()),
            json!({ "status": "ask_backup", "destination": elsewhere })
        );
        // Hỏi thì chưa đổi gì.
        assert_eq!(row(&app, &copy)["primary_folder"], json!(desk.main));
        assert_eq!(destination(&app), "");

        request["take_backup_destination"] = json!(take);
        for _ in 0..2 {
            let done = app.call("vault_registry_set_primary", request.clone());
            assert_eq!(done, json!({ "status": "done" }));
        }
        let (new, old) = if take {
            (json!(elsewhere), json!(""))
        } else {
            (json!(""), json!(elsewhere))
        };
        assert_eq!(destination(&app), new);
        open(&app, &desk.main, false);
        assert_eq!(destination(&app), old);
    }
}

// Kho gốc hỏng thì vẫn đổi được kho chính sang bản sao.
#[test]
fn a_broken_original_does_not_block_the_copy_from_becoming_primary() {
    let desk = Desk::new();
    let copy = desk.base().join("Kho bản sao");
    let app = desk.app();
    assert_eq!(desk.restore(&app, "Kho bản sao")["phase"], "done");
    open(&app, &copy, false);
    let workspace = desk
        .data()
        .join("vaults")
        .join(desk.vault_id.as_str().unwrap());
    fs::write(workspace.join("workspace.sqlite3"), [7; 4096]).unwrap();
    let done = app.call(
        "vault_registry_set_primary",
        json!({ "op_id": op(), "vault_folder": copy }),
    );
    assert_eq!(done["status"], "done");
    assert_eq!(row(&app, &copy)["primary_folder"], Value::Null);
}
