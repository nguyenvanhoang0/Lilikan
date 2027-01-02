//! P-C47 Phần 1: sổ kho hỏng, rỗng hay mất vẫn tìm lại được kho; việc dở của một kho không chặn kho khác.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use lilikan_core::foundation::n1_vault::rebuild::{RestoreIdentity, RestoreRegistry};
use serde_json::{Value, json};
use tauri::Manager;
use tempfile::TempDir;
use uuid::Uuid;

use super::{Harness, failure_codes, hold_vault_lock, op, register_vaults, with_recorder};
use crate::{state::AppState, vault::restore::RegistryRestore};

struct Machine {
    root: TempDir,
    /// `vault_id` và thư mục của từng kho, theo thứ tự mở.
    vaults: Vec<(String, PathBuf)>,
}

impl Machine {
    fn new(names: &[&str]) -> Self {
        let root = tempfile::tempdir().unwrap();
        let vaults = register_vaults(root.path(), &root.path().join("data"), names);
        let machine = Self { root, vaults };
        // Mở thêm một lần như hôm sau: bản sổ liền trước cũng đã ghi kho cuối là kho mở gần nhất.
        startup(&machine.app());
        machine
    }

    fn data(&self) -> PathBuf {
        self.root.path().join("data")
    }

    fn app(&self) -> Harness {
        Harness::with_picker(&self.data(), None)
    }

    fn book(&self) -> PathBuf {
        self.data().join("vaults.json")
    }

    fn read_book(&self) -> Value {
        serde_json::from_slice(&fs::read(self.book()).unwrap()).unwrap()
    }

    fn edit_book(&self, edit: impl FnOnce(&mut Value)) {
        let mut book = self.read_book();
        edit(&mut book);
        fs::write(self.book(), book.to_string()).unwrap();
    }

    fn workspace(&self, vault: usize) -> PathBuf {
        self.data().join("vaults").join(&self.vaults[vault].0)
    }

    /// Mọi bản sổ trên máy đều không đọc được.
    fn damage_every_book(&self) {
        for entry in fs::read_dir(self.data()).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if path.is_file() && name.starts_with("vaults.json") {
                fs::write(path, b"").unwrap();
            }
        }
    }

    fn folder(&self, vault: usize) -> &str {
        self.vaults[vault].1.to_str().unwrap()
    }
}

fn startup(app: &Harness) -> Value {
    app.call("vault_open", json!({ "op_id": op(), "vault_folder": null }))
}

fn open(app: &Harness, folder: &str) -> Value {
    app.call(
        "vault_open",
        json!({ "op_id": op(), "vault_folder": folder }),
    )
}

fn list(app: &Harness) -> Value {
    app.call("vault_registry_list", json!({}))
}

/// Tên và độ dài tệp SQLite chính của từng bản làm việc: không kho nào bị xóa hay dựng lại.
fn workspaces(data: &Path) -> BTreeMap<String, bool> {
    fs::read_dir(data.join("vaults"))
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let file = entry.path().join("workspace.sqlite3");
            (
                entry.file_name().into_string().unwrap(),
                fs::metadata(file).is_ok_and(|file| file.len() > 0),
            )
        })
        .collect()
}

// Ca 1: tệp rỗng, JSON cụt và tệp mất đều đọc bản liền trước.
#[test]
fn a_damaged_registry_falls_back_to_the_previous_one() {
    for damage in [Some(b"" as &[u8]), Some(b"{\"open_seq\": 4, \"vau"), None] {
        let machine = Machine::new(&["Kho A", "Kho B"]);
        let before = workspaces(&machine.data());
        match damage {
            Some(bytes) => fs::write(machine.book(), bytes).unwrap(),
            None => fs::remove_file(machine.book()).unwrap(),
        }
        let opened = startup(&machine.app());
        assert_eq!(opened["status"], "opened", "{damage:?}");
        assert_eq!(opened["vault_id"], json!(machine.vaults[1].0), "{damage:?}");
        // Mở được thì sổ lành lại, đủ cả hai kho.
        assert_eq!(machine.read_book()["vaults"].as_array().unwrap().len(), 2);
        assert_eq!(workspaces(&machine.data()), before);
    }
}

// Ca 1: đúng một dòng chẩn đoán, kể cả khi màn đọc sổ nhiều lần.
#[test]
fn a_damaged_registry_leaves_one_diagnostic_line() {
    with_recorder(
        "tests::registry::a_damaged_registry_leaves_one_diagnostic_line",
        |root, recorder| {
            let data = root.join("data");
            let vaults = register_vaults(root, &data, &["Kho A"]);
            fs::write(data.join("vaults.json"), b"").unwrap();
            let app = Harness::start(AppState::new(data, Box::new(|| None), Some(recorder)));
            app.call("vault_last_get", json!({}));
            list(&app);
            assert_eq!(startup(&app)["status"], "opened");
            open(&app, vaults[0].1.to_str().unwrap());
            app.webview.state::<AppState>().finish_recorder();
            assert_eq!(
                failure_codes(root),
                [("restore_failed".to_owned(), "io.unreadable".to_owned())]
            );
        },
    );
}

// Ca 1: bản hỏng không được chép đè lên bản liền trước, kể cả khi lượt mở ghi sổ lại.
#[test]
fn a_damaged_registry_never_replaces_the_good_copy() {
    let machine = Machine::new(&["Kho A", "Kho B"]);
    for _ in 0..2 {
        fs::write(machine.book(), b"{").unwrap();
        assert_eq!(
            startup(&machine.app())["vault_id"],
            json!(machine.vaults[1].0)
        );
    }
}

// Ca 2: còn đúng một kho thì mở luôn.
#[test]
fn a_lost_registry_opens_the_only_vault_left() {
    let machine = Machine::new(&["Kho A"]);
    machine.damage_every_book();
    let opened = startup(&machine.app());
    assert_eq!(opened["status"], "opened");
    assert_eq!(opened["vault_id"], json!(machine.vaults[0].0));
    let app = machine.app();
    let listed = list(&app);
    assert_eq!(
        listed["vaults"][0]["vault_folder"],
        json!(machine.folder(0))
    );
}

// Ca 2: bản làm việc không đọc được thì nói đúng lỗi, không đụng tới nó.
#[test]
fn a_lost_registry_without_a_readable_vault_says_so() {
    let machine = Machine::new(&["Kho A"]);
    let file = machine.workspace(0).join("workspace.sqlite3");
    fs::write(
        &file,
        b"not a database, long enough to be refused by SQLite",
    )
    .unwrap();
    let damaged = fs::read(&file).unwrap();
    machine.damage_every_book();
    let error = machine
        .app()
        .invoke("vault_open", json!({ "op_id": op(), "vault_folder": null }))
        .unwrap_err();
    assert_eq!(error["code"], "io.unreadable", "{error}");
    assert_eq!(fs::read(&file).unwrap(), damaged);
}

// Ca 2b: không tự mở, danh sách đủ để chọn; chọn xong thì cờ tắt.
#[test]
fn a_lost_registry_with_two_vaults_lets_the_author_choose() {
    let machine = Machine::new(&["Kho A", "Kho B"]);
    {
        let app = machine.app();
        open(&app, machine.folder(0));
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story }),
        );
    }
    machine.damage_every_book();
    let app = machine.app();
    for _ in 0..2 {
        assert_eq!(startup(&app), json!({ "status": "cancelled" }));
        let listed = list(&app);
        assert_eq!(listed["rebuilt"], true);
        let vaults = listed["vaults"].as_array().unwrap();
        assert_eq!(vaults.len(), 2);
        let of = |vault: usize| {
            vaults
                .iter()
                .find(|item| item["vault_folder"] == json!(machine.folder(vault)))
                .unwrap()
        };
        assert_eq!(of(0)["chapter_count"], 1);
        assert!(of(0)["last_modified_utc_ms"].as_i64().unwrap() > 0);
        assert_eq!(of(1)["chapter_count"], 0);
    }
    let opened = open(&app, machine.folder(0));
    assert_eq!(opened["vault_id"], json!(machine.vaults[0].0));
    let listed = list(&app);
    assert_eq!(listed["rebuilt"], false);
    assert_eq!(listed["vaults"].as_array().unwrap().len(), 2);
    assert_eq!(listed["vaults"][0]["chapter_count"], Value::Null);
    drop(app);
    assert_eq!(startup(&machine.app())["vault_id"], opened["vault_id"]);
}

// Ca 2, 2b: một kho đọc được nhưng còn bản làm việc không đọc được thì cũng để tác giả chọn.
#[test]
fn an_unreadable_neighbour_stops_the_automatic_choice() {
    let machine = Machine::new(&["Kho A", "Kho B"]);
    fs::write(machine.workspace(1).join("workspace.sqlite3"), b"broken").unwrap();
    machine.damage_every_book();
    let app = machine.app();
    assert_eq!(startup(&app), json!({ "status": "cancelled" }));
    let listed = list(&app);
    assert_eq!(listed["rebuilt"], true);
    assert_eq!(listed["vaults"].as_array().unwrap().len(), 1);
    assert_eq!(listed["unreadable_count"], 1);
}

// Bất biến 1: kho còn lành nhưng đang bị giữ lúc dựng lại sổ không mất khỏi danh sách. Tác giả mở kho kia rồi, đọc được
// lại thì kho này hiện ra, trong cùng lần chạy hay sau khi mở lại app.
#[test]
fn a_vault_held_during_the_rebuild_returns_once_it_can_be_read() {
    for restarted in [false, true] {
        let machine = Machine::new(&["Kho A", "Kho B"]);
        machine.damage_every_book();
        let lock = hold_vault_lock(&machine.data(), &machine.vaults[1].0);
        let mut app = machine.app();
        assert_eq!(startup(&app), json!({ "status": "cancelled" }));
        let first = list(&app);
        assert_eq!(first["vaults"].as_array().unwrap().len(), 1);
        open(&app, machine.folder(0));
        drop(lock);
        if restarted {
            drop(app);
            app = machine.app();
            // Kho vừa tìm lại chưa được chọn nên app vẫn vào kho đang viết.
            assert_eq!(startup(&app)["vault_id"], json!(machine.vaults[0].0));
        }
        let listed = list(&app);
        assert_eq!(listed["vaults"].as_array().unwrap().len(), 2, "{listed}");
        assert_eq!(listed["rebuilt"], false);
        assert_eq!(
            open(&app, machine.folder(1))["vault_id"],
            json!(machine.vaults[1].0)
        );
        assert_eq!(first["unreadable_count"], 1);
        assert_eq!(listed["unreadable_count"], 0);
    }
}

// Ca 2c: hai bản làm việc cùng thư mục kho, mở được đúng từng bản, không bản nào bị bỏ.
#[test]
fn two_workspaces_of_one_folder_are_both_listed_and_opened() {
    let machine = Machine::new(&["Kho A", "Kho B"]);
    // Kho B được nối sang thư mục của kho A ở cả sổ lẫn bản làm việc, như sổ cũ từng đánh mất kho A.
    let workspace = machine.workspace(1).join("workspace.sqlite3");
    let db = rusqlite::Connection::open(workspace).unwrap();
    let changed = db
        .execute(
            "UPDATE vault_info SET vault_folder = ?1",
            [machine.folder(0)],
        )
        .unwrap();
    assert_eq!(changed, 1);
    drop(db);
    machine.damage_every_book();
    let app = machine.app();
    assert_eq!(startup(&app), json!({ "status": "cancelled" }));
    for vault in [1, 0, 1] {
        let listed = list(&app);
        let mut names: Vec<_> = listed["vaults"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["workspace"].as_str().unwrap().to_owned())
            .collect();
        names.sort();
        let mut ids: Vec<_> = machine.vaults.iter().map(|(id, _)| id.clone()).collect();
        ids.sort();
        assert_eq!(names, ids);
        let opened = app.call(
            "vault_open",
            json!({
                "op_id": op(),
                "vault_folder": machine.folder(0),
                "workspace": machine.vaults[vault].0,
            }),
        );
        assert_eq!(opened["vault_id"], json!(machine.vaults[vault].0));
    }
}

// Ca 4: lượt nối thư mục dở của kho A không chặn kho B; lần sau làm nốt.
#[test]
fn an_unfinished_relink_blocks_only_its_own_vault() {
    let machine = Machine::new(&["Kho A", "Kho B"]);
    machine.edit_book(|book| {
        book["relink"] = json!({
            "op_id": op(), "vault_id": machine.vaults[0].0, "folder": machine.folder(0),
        });
    });
    let away = machine.root.path().join("away");
    fs::rename(machine.workspace(0), &away).unwrap();
    {
        let app = machine.app();
        assert_eq!(startup(&app)["vault_id"], json!(machine.vaults[1].0));
        let request = json!({ "op_id": op(), "vault_folder": machine.folder(0) });
        app.invoke("vault_open", request).unwrap_err();
        assert!(machine.read_book()["relink"].is_object());
    }
    let _ = fs::remove_dir_all(machine.workspace(0));
    fs::rename(&away, machine.workspace(0)).unwrap();
    let app = machine.app();
    assert_eq!(
        open(&app, machine.folder(0))["vault_id"],
        json!(machine.vaults[0].0)
    );
    assert_eq!(machine.read_book().get("relink"), None);
}

// Ca 4: lượt phục hồi đã kiểm mà mất vùng tạm chỉ báo ở thư mục của nó.
#[test]
fn an_unfinished_restore_blocks_only_its_own_folder() {
    let machine = Machine::new(&["Kho A"]);
    let target = machine.root.path().join("Kho phục hồi");
    fs::create_dir(&target).unwrap();
    let job = Uuid::new_v4().to_string();
    machine.edit_book(|book| {
        book["restores"] = json!({ job.clone(): {
            "manifest_sha256": vec![0; 32], "folder": target, "vault_id": Uuid::new_v4(),
            "phase": "Verified",
        }});
    });
    let app = machine.app();
    assert_eq!(startup(&app)["vault_id"], json!(machine.vaults[0].0));
    let request = json!({ "op_id": op(), "vault_folder": target, "create_new": true });
    let error = app.invoke("vault_open", request).unwrap_err();
    assert_eq!(error["code"], "io.unreadable", "{error}");
    assert!(machine.read_book()["restores"][&job].is_object());
}

// Ca 5: kho phục hồi vào A đã nối sang B, nên A nhận được lượt phục hồi khác; A còn là của kho thì không.
#[test]
fn a_folder_left_by_a_restored_vault_can_be_restored_into() {
    let machine = Machine::new(&["Kho B"]);
    let left = machine.root.path().join("Kho A");
    fs::create_dir(&left).unwrap();
    machine.edit_book(|book| {
        book["restores"] = json!({ Uuid::new_v4().to_string(): {
            "manifest_sha256": vec![0; 32], "folder": left, "vault_id": machine.vaults[0].0,
            "phase": "Registered",
        }});
    });
    let data = machine.data();
    let lookup = |folder: &Path| {
        RegistryRestore(&data).lookup(&RestoreIdentity {
            job_id: Uuid::new_v4(),
            manifest_sha256: [1; 32],
            vault_folder: folder.to_path_buf(),
            source_vault_id: None,
            backup_utc_ms: 0,
            replaces_damaged: false,
        })
    };
    assert_eq!(lookup(&left).unwrap(), None);
    assert_eq!(
        lookup(&machine.vaults[0].1).unwrap_err().code,
        "conflict.state"
    );
}

/// So các trường mà tệp mẫu nêu. `@number` là một số bất kỳ.
fn assert_answers(actual: &Value, expected: &Value, place: &str) {
    match expected {
        Value::String(kind) if kind == "@number" => assert!(actual.is_number(), "{place}"),
        Value::Object(fields) => {
            for (name, field) in fields {
                assert_answers(&actual[name], field, &format!("{place}.{name}"));
            }
        }
        Value::Array(items) => {
            assert_eq!(
                actual.as_array().map(Vec::len),
                Some(items.len()),
                "{place}"
            );
            for (index, item) in items.iter().enumerate() {
                assert_answers(&actual[index], item, &format!("{place}[{index}]"));
            }
        }
        other => assert_eq!(actual, other, "{place}"),
    }
}

// Cùng tệp mẫu với cầu mẫu (`sample-vaults.test.js`), để màn chạy đúng trên cầu mẫu cũng đúng trên kho thật.
#[test]
fn the_sample_bridge_steps_answer_the_same_here() {
    let steps: Value = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-c47/vault-steps.json"
    ))
    .unwrap();
    for (scene, names) in [
        ("screens", &["Kho A"] as &[&str]),
        ("rebuilt", &["Kho A", "Kho B"]),
        ("partial", &["Kho A", "Kho B"]),
        ("unreadable", &["Kho A"]),
    ] {
        let machine = Machine::new(names);
        match scene {
            "rebuilt" => machine.damage_every_book(),
            "partial" | "unreadable" => {
                fs::write(
                    machine.workspace(names.len() - 1).join("workspace.sqlite3"),
                    b"broken",
                )
                .unwrap();
                machine.damage_every_book();
            }
            _ => {}
        }
        let app = machine.app();
        let mut known = BTreeMap::from([("@folder".to_owned(), json!(machine.folder(0)))]);
        if scene == "screens" {
            startup(&app);
            let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
            known.insert("@story".to_owned(), story);
        }
        for (index, step) in steps[scene].as_array().unwrap().iter().enumerate() {
            let command = step["command"].as_str().unwrap();
            let place = format!("{scene} {index}: {command}");
            let mut req = step["req"].clone();
            fill(&mut req, &mut known);
            let answer = app.invoke(command, req);
            let error = answer.as_ref().err().map(|error| &error["code"]);
            assert_eq!(error, step.get("error"), "{place}: {answer:?}");
            if let Some(expected) = step.get("expect") {
                assert_answers(&answer.unwrap(), expected, &place);
            }
        }
    }
}

/// Thay tên `@…` bằng giá trị đã biết, tên mới nhận một ID mới.
fn fill(value: &mut Value, known: &mut BTreeMap<String, Value>) {
    match value {
        Value::String(name) if name.starts_with('@') => {
            *value = known
                .entry(name.clone())
                .or_insert_with(|| json!(Uuid::new_v4()))
                .clone();
        }
        Value::Object(fields) => fields.values_mut().for_each(|field| fill(field, known)),
        _ => {}
    }
}
