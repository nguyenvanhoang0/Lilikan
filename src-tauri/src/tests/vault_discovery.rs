//! P-E71 qua IPC thật: mở thư mục chưa có trong sổ, và phục hồi làm lại được sau khi lỗi.

use std::{fs, path::PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

use super::{Harness, counting_picker, finish, op};
use crate::state::AppState;

struct Machines {
    root: TempDir,
    /// Thư mục kho có gói Toàn Thư viện, như vừa chép từ máy cũ sang.
    folder: PathBuf,
    vault_id: Value,
}

/// Máy cũ có một Truyện, rồi «Sao lưu ngay» Toàn Thư viện vào chính thư mục kho.
fn old_machine() -> Machines {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Kho cũ");
    fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("old"), Some(folder.clone()));
    let vault_id = app.open_vault()["vault_id"].clone();
    app.call("lib_story_create", json!({ "op_id": op() }));
    back_up(&app, &folder);
    Machines {
        root,
        folder,
        vault_id,
    }
}

pub(super) fn back_up(app: &Harness, folder: &PathBuf) -> Value {
    let id = Uuid::new_v4();
    app.call(
        "vault_backup_now",
        json!({ "op_id": id, "destination": folder, "scope": { "kind": "library" } }),
    );
    let done = finish(app, id);
    assert_eq!(done["phase"], "done", "{done}");
    done["receipt"].clone()
}

impl Machines {
    fn new_machine(&self) -> Harness {
        Harness::with_picker(&self.root.path().join("new"), None)
    }

    fn registry(&self) -> Option<Value> {
        fs::read(self.root.path().join("new/vaults.json"))
            .ok()
            .map(|bytes| serde_json::from_slice(&bytes).unwrap())
    }

    fn empty_folder(&self, name: &str) -> PathBuf {
        let folder = self.root.path().join(name);
        fs::create_dir(&folder).unwrap();
        folder
    }
}

pub(super) fn open(app: &Harness, folder: &PathBuf, create_new: bool) -> Value {
    app.call(
        "vault_open",
        json!({ "op_id": op(), "vault_folder": folder, "create_new": create_new }),
    )
}

pub(super) fn restore(app: &Harness, id: Uuid, package: &Value, folder: &PathBuf) -> Value {
    app.call(
        "vault_backup_restore",
        json!({ "op_id": id, "package_directory": package, "vault_folder": folder }),
    );
    finish(app, id)
}

pub(super) fn story_count(app: &Harness) -> Value {
    app.call(
        "lib_shelf_list",
        json!({ "offset": null, "limit": null, "title_filter": null, "sort": null }),
    )["total_stories"]
        .clone()
}

/// Thư mục thế hệ, đúng giá trị giao diện gửi lại cho `vault_backup_restore`.
fn package(found: &Value, index: usize) -> Value {
    found["backup"]["generations"][index]["directory"].clone()
}

// Ca 1, bất biến 1 và 2.
#[test]
fn a_copied_vault_folder_is_recognized_then_restored() {
    let machines = old_machine();
    let app = machines.new_machine();
    let found = open(&app, &machines.folder, false);
    assert_eq!(found["status"], "unknown", "{found}");
    assert_eq!(found["backup"]["kind"], "library");
    assert_eq!(found["backup"]["generations"][0]["story_count"], 1);
    assert!(found["backup"]["generations"][0]["published_utc_ms"].is_i64());
    assert_eq!(found["backup"]["registered_folder"], Value::Null);
    // Chưa ghi gì: sổ chưa có, lượt mở gần nhất vẫn trống.
    assert_eq!(machines.registry(), None);
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": null, "last_attempt": null })
    );

    let target = machines.empty_folder("Kho mới");
    let done = restore(&app, Uuid::new_v4(), &package(&found, 0), &target);
    assert_eq!(done["phase"], "done", "{done}");
    let folder = PathBuf::from(done["receipt"]["vault_folder"].as_str().unwrap());
    assert_eq!(open(&app, &folder, false)["vault_id"], machines.vault_id);
    assert_eq!(story_count(&app), 1);

    // Ca 13: kho của gói đã có trên máy thì chỉ ra thư mục đang có.
    let again = open(&app, &machines.folder, false);
    assert_eq!(again["backup"]["registered_folder"], json!(folder));
}

// Ca 2 và 3: thư mục không có gì của Lilikan chỉ thành kho khi tác giả chọn tạo.
#[test]
fn an_empty_folder_becomes_a_vault_only_when_asked() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Truyện của tôi");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("Chương 1.docx"), b"docx").unwrap();
    let data = root.path().join("data");
    let app = Harness::with_picker(&data, None);
    let found = open(&app, &folder, false);
    assert_eq!(
        found,
        json!({ "status": "unknown", "vault_folder": folder, "backup": { "kind": "none" } })
    );
    let missing = app.invoke(
        "vault_open",
        json!({ "op_id": op(), "vault_folder": root.path().join("Không có") }),
    );
    assert_eq!(missing.unwrap_err()["code"], "vault.not_found");
    assert!(!data.join("vaults.json").exists() && !data.join("vaults").exists());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);

    // Ca 8: mất phản hồi rồi gửi lại cùng `op_id`.
    let request = json!({ "op_id": op(), "vault_folder": folder, "create_new": true });
    let first = app.call("vault_open", request.clone());
    assert_eq!(first["status"], "opened");
    assert_eq!(
        app.call("vault_open", request)["vault_id"],
        first["vault_id"]
    );
    assert_eq!(fs::read_dir(data.join("vaults")).unwrap().count(), 1);
}

// Ca 4, bất biến 3.
#[test]
fn creating_beside_a_backup_keeps_every_old_file() {
    let machines = old_machine();
    let app = machines.new_machine();
    let found = open(&app, &machines.folder, false);
    let generation = PathBuf::from(package(&found, 0).as_str().unwrap()).join("package");
    let manifest = fs::read(generation.join("manifest.json")).unwrap();
    let created = open(&app, &machines.folder, true);
    assert_eq!(created["status"], "opened");
    assert_ne!(created["vault_id"], machines.vault_id);
    back_up(&app, &machines.folder);
    assert_eq!(
        fs::read(generation.join("manifest.json")).unwrap(),
        manifest
    );
    let restored = restore(
        &machines_elsewhere(&machines),
        Uuid::new_v4(),
        &package(&found, 0),
        &machines.empty_folder("Kho phục hồi"),
    );
    assert_eq!(restored["phase"], "done", "{restored}");
}

fn machines_elsewhere(machines: &Machines) -> Harness {
    Harness::with_picker(&machines.root.path().join("elsewhere"), None)
}

// Ca 5 qua IPC: có lý do và không dựng kho.
#[test]
fn an_unreadable_backup_is_not_an_empty_folder() {
    let machines = old_machine();
    let app = machines.new_machine();
    let found = open(&app, &machines.folder, false);
    let manifest =
        PathBuf::from(package(&found, 0).as_str().unwrap()).join("package/manifest.json");
    fs::write(manifest, b"{}").unwrap();
    let found = open(&app, &machines.folder, false);
    assert_eq!(found["backup"]["kind"], "unreadable", "{found}");
    assert_eq!(found["backup"]["error"]["code"], "io.unreadable");
    assert_eq!(machines.registry(), None);
}

// Ca 6: sổ trống thì khởi động không bật hộp chọn, dù hộp chọn sẵn sàng trả một thư mục. Từ P-E78 ca 1 thì
// có ngay kho ở Documents.
#[test]
fn first_startup_never_shows_the_picker() {
    let root = tempfile::tempdir().unwrap();
    let (state, picks) = counting_picker(&root.path().join("data"), Some(root.path().into()));
    let state = state.with_home_folders(crate::state::HomeFolders {
        documents: Some(root.path().join("Documents")),
        profile: None,
    });
    let opened = crate::vault::open_vault(&state, super::open_request(None)).unwrap();
    assert!(matches!(opened, crate::vault::VaultOpenRes::Opened { .. }));
    assert!(root.path().join("Documents/Lilikan").is_dir());
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
}

// Ca 12: kê khai của gói mới nhất đúng nhưng gói thiếu tệp. Phục hồi báo lỗi, gói cũ hơn vẫn chọn được.
#[test]
fn an_older_generation_restores_when_the_newest_lost_a_file() {
    let machines = old_machine();
    let app = machines.new_machine();
    let older = package(&open(&app, &machines.folder, false), 0);
    let old = Harness::with_picker(
        &machines.root.path().join("old"),
        Some(machines.folder.clone()),
    );
    old.open_vault();
    let newest = back_up(&old, &machines.folder)["directory"].clone();
    let records = PathBuf::from(newest.as_str().unwrap()).join("package/records");
    fs::remove_dir_all(records).unwrap();
    let found = open(&app, &machines.folder, false);
    // Biên nhận sao lưu nêu đường dẫn đã chuẩn hóa, còn lượt dò giữ đường dẫn tác giả chọn.
    let real = |package: &Value| fs::canonicalize(package.as_str().unwrap()).unwrap();
    assert_eq!(
        [real(&package(&found, 0)), real(&package(&found, 1))],
        [real(&newest), real(&older)]
    );
    let target = machines.empty_folder("Kho mới");
    let failed = restore(&app, Uuid::new_v4(), &package(&found, 0), &target);
    assert_eq!(failed["error"]["code"], "io.unreadable", "{failed}");
    let done = restore(&app, Uuid::new_v4(), &older, &target);
    assert_eq!(done["phase"], "done", "{done}");
}

// Ca 9: lượt lỗi sau bước dành chỗ, rồi `op_id` mới với cùng thư mục hoặc thư mục khác.
#[test]
fn a_failed_restore_does_not_block_the_next_one() {
    for same_folder in [true, false] {
        let machines = old_machine();
        let app = machines.new_machine();
        let package = package(&open(&app, &machines.folder, false), 0);
        let target = machines.empty_folder("Kho mới");
        let failed = Uuid::new_v4();
        // Tệp chiếm chỗ vùng tạm của đúng lượt này: bước dựng ngay sau khi dành chỗ bị lỗi.
        let staging = machines.root.path().join("new/vaults.restore");
        fs::create_dir_all(&staging).unwrap();
        fs::write(staging.join(failed.to_string()), b"").unwrap();
        assert_eq!(restore(&app, failed, &package, &target)["phase"], "failed");
        assert_eq!(machines.registry().unwrap().get("restores"), None);

        let target = if same_folder {
            target
        } else {
            machines.empty_folder("Kho khác")
        };
        let done = restore(&app, Uuid::new_v4(), &package, &target);
        assert_eq!(done["phase"], "done", "{done}");
    }
}

// Ca 9, app tắt giữa chừng: sổ còn mục dành chỗ của việc không còn chạy.
#[test]
fn a_reservation_left_by_a_closed_app_is_dropped() {
    let machines = old_machine();
    let package = {
        let app = machines.new_machine();
        package(&open(&app, &machines.folder, false), 0)
    };
    let target = machines.empty_folder("Kho mới");
    let leftover = Uuid::new_v4();
    let registry = json!({
        "open_seq": 0, "vaults": [], "pending": [],
        "restores": { leftover.to_string(): {
            "manifest_sha256": vec![0; 32], "folder": target,
            "vault_id": machines.vault_id, "phase": "Reserved",
        }},
    });
    let staging = machines
        .root
        .path()
        .join("new/vaults.restore")
        .join(leftover.to_string());
    let write = || {
        fs::write(
            machines.root.path().join("new/vaults.json"),
            registry.to_string(),
        )
        .unwrap();
        fs::create_dir_all(&staging).unwrap();
    };
    write();
    // Thư mục đích không bị báo «đang bị giữ» mãi.
    assert_eq!(
        open(&machines.new_machine(), &target, false)["status"],
        "unknown"
    );
    write();
    let app = machines.new_machine();
    let done = restore(&app, Uuid::new_v4(), &package, &target);
    assert_eq!(done["phase"], "done", "{done}");
    assert!(!staging.exists());
}

// Rủi ro nêu ở mô phỏng: không được bỏ phần dành chỗ của việc đang chạy.
#[test]
fn a_running_restore_keeps_its_reservation() {
    let machines = old_machine();
    let target = machines.empty_folder("Kho mới");
    let running = Uuid::new_v4();
    let data = machines.root.path().join("new");
    fs::create_dir_all(&data).unwrap();
    let registry = json!({
        "open_seq": 0, "vaults": [], "pending": [],
        "restores": { running.to_string(): {
            "manifest_sha256": vec![0; 32], "folder": target,
            "vault_id": machines.vault_id, "phase": "Reserved",
        }},
    });
    fs::write(data.join("vaults.json"), registry.to_string()).unwrap();
    let state = AppState::new(data, Box::new(|| None), None);
    let (stop, wait) = std::sync::mpsc::channel::<()>();
    state
        .jobs
        .start(
            running,
            Value::Null,
            None,
            false,
            || Ok(()),
            move |_| {
                let _ = wait.recv();
                Err(lilikan_core::common::error::AppError::new("op.cancelled"))
            },
        )
        .unwrap();
    let error = crate::vault::open_vault(&state, super::open_request(target.to_str())).unwrap_err();
    assert_eq!(error.code, "vault.locked");
    drop(stop);
    assert_eq!(
        machines.registry().unwrap()["restores"][running.to_string()]["phase"],
        "Reserved"
    );
}

// Nghiệm thu P-F70, Phần 2: đọc được khi chưa có kho, và trùng số lõi ghi vào kho.
#[test]
fn the_app_version_needs_no_vault_and_matches_the_one_stored_in_it() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Kho");
    fs::create_dir(&folder).unwrap();
    let data = root.path().join("data");
    let app = Harness::with_picker(&data, Some(folder));
    let info = app.call("vault_app_info_get", json!({}));
    let commit = env!("LILIKAN_BUILD_COMMIT");
    assert_eq!(
        info["commit"],
        if commit.is_empty() {
            Value::Null
        } else {
            json!(commit)
        }
    );

    let opened = app.open_vault();
    assert_eq!(app.call("vault_app_info_get", json!({})), info);
    let stored: String = rusqlite::Connection::open_with_flags(
        data.join("vaults")
            .join(opened["vault_id"].as_str().unwrap())
            .join("workspace.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .query_row("SELECT created_app_version FROM vault_info", [], |row| {
        row.get(0)
    })
    .unwrap();
    assert_eq!(info["version"], json!(stored));
}
