//! P-E78: lần đầu mở app tự có kho, và mọi trường hợp không được tự tạo.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

use super::{Harness, finish, hold_vault_lock, op, open_request, register_vaults};
use crate::{
    state::{AppState, HomeFolders},
    vault::{CRASH_AFTER, CreateStep, open_vault},
};

/// Một máy có tài khoản «Hạnh»: vùng dữ liệu của app, Documents và hồ sơ người dùng.
struct Machine {
    root: TempDir,
    documents: PathBuf,
}

impl Machine {
    fn new() -> Self {
        Self::with_documents("Hạnh/Documents")
    }

    fn with_documents(documents: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        // Ghép từng tên: lõi trả đường dẫn đã chuẩn hóa dấu phân cách của Windows.
        let documents = documents
            .split('/')
            .fold(root.path().to_path_buf(), |path, name| path.join(name));
        fs::create_dir_all(&documents).unwrap();
        fs::create_dir_all(root.path().join("Hạnh")).unwrap();
        Self { root, documents }
    }

    fn data(&self) -> PathBuf {
        self.root.path().join("data")
    }

    fn profile(&self) -> PathBuf {
        self.root.path().join("Hạnh")
    }

    fn state(&self) -> AppState {
        AppState::new(self.data(), Box::new(|| None), None).with_home_folders(HomeFolders {
            documents: Some(self.documents.clone()),
            profile: Some(self.profile()),
        })
    }

    fn app(&self) -> Harness {
        Harness::start(self.state())
    }

    fn registry(&self) -> Option<Value> {
        fs::read(self.data().join("vaults.json"))
            .ok()
            .map(|bytes| serde_json::from_slice(&bytes).unwrap())
    }

    fn vaults(&self) -> Vec<Value> {
        self.registry()
            .map(|file| file["vaults"].as_array().unwrap().clone())
            .unwrap_or_default()
    }

    /// Không tạo thư mục «Lilikan» nào ở hai chỗ mặc định.
    fn assert_nothing_created(&self) {
        assert_eq!(names(&self.documents), Vec::<String>::new());
        assert!(!self.profile().join("Lilikan").exists());
    }
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Đúng yêu cầu giao diện gửi lúc khởi động.
fn startup(app: &Harness) -> Value {
    app.call("vault_open", json!({ "op_id": op(), "vault_folder": null }))
}

fn assert_opened_at(opened: &Value, folder: &Path) {
    assert_eq!(opened["status"], "opened", "{opened}");
    assert_eq!(opened["vault_status"]["vault_folder"], json!(folder));
    assert!(folder.is_dir());
}

fn foreign(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join("Ảnh cưới.jpg"), b"jpg").unwrap();
}

/// Gói Toàn Thư viện thật ở `folder`, như bộ tệp chép từ máy cũ sang.
fn back_up_into(root: &Path, folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    let app = Harness::with_picker(&root.join("old"), Some(folder.to_path_buf()));
    app.open_vault();
    app.call("lib_story_create", json!({ "op_id": op() }));
    let id = Uuid::new_v4();
    app.call(
        "vault_backup_now",
        json!({ "op_id": id, "destination": folder, "scope": { "kind": "library" } }),
    );
    assert_eq!(finish(&app, id)["phase"], "done");
}

// Ca 1. Lần sau mở lại đúng kho đó.
#[test]
fn first_startup_opens_a_new_vault_in_documents() {
    let machine = Machine::new();
    let opened = startup(&machine.app());
    assert_opened_at(&opened, &machine.documents.join("Lilikan"));
    assert_eq!(names(&machine.documents), ["Lilikan"]);
    // Phép thử quyền ghi không để lại gì trong thư mục kho.
    assert!(names(&machine.documents.join("Lilikan")).is_empty());
    assert!(!machine.profile().join("Lilikan").exists());

    let again = startup(&machine.app());
    assert_eq!(again["vault_id"], opened["vault_id"]);
    assert_eq!(machine.vaults().len(), 1);
}

// Ca 1: không có Documents lẫn hồ sơ người dùng thì về màn Chưa mở kho.
#[test]
fn first_startup_without_home_folders_opens_nothing() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(root.path().into()));
    assert_eq!(startup(&app), json!({ "status": "cancelled" }));
}

// Ca 1, bất biến 1: hai lượt mở cùng lúc chỉ dựng một kho.
#[test]
fn concurrent_first_startups_share_one_vault() {
    let machine = Machine::new();
    let state = machine.state();
    std::thread::scope(|scope| {
        let opens: Vec<_> = (0..2)
            .map(|_| {
                scope.spawn(|| super::opened_id(open_vault(&state, open_request(None)).unwrap()))
            })
            .collect();
        let ids: Vec<_> = opens.into_iter().map(|open| open.join().unwrap()).collect();
        assert_eq!(ids[0], ids[1]);
    });
    state.close_vault();
    assert_eq!(machine.vaults().len(), 1);
    assert_eq!(names(&machine.documents), ["Lilikan"]);
}

// Ca 2.
#[test]
fn synced_documents_fall_back_to_the_profile() {
    for documents in [
        "Hạnh/OneDrive/Documents",
        "Hạnh/OneDrive - Công ty/Tài liệu",
        "Hạnh/Dropbox/Documents",
    ] {
        // Thư mục cùng tên đã có ở nơi đồng bộ cũng không được dùng hay hỏi tới; chưa có thì không được tạo.
        for existing in [&[][..], &["Lilikan"]] {
            let machine = Machine::with_documents(documents);
            for name in existing {
                fs::create_dir(machine.documents.join(name)).unwrap();
            }
            let opened = startup(&machine.app());
            assert_opened_at(&opened, &machine.profile().join("Lilikan"));
            assert_eq!(names(&machine.documents), existing);
            for name in existing {
                assert!(names(&machine.documents.join(name)).is_empty());
            }
        }
    }
}

// P-F88, ca 2: tạo được thư mục mà không ghi thử được thì không để lại thư mục trống; thư mục trống có sẵn thì
// giữ. Đường dẫn sát hạn 4.096 byte của Linux: đủ chỗ cho «Lilikan», không đủ cho tệp ghi thử, kể cả khi chạy
// bằng root.
#[cfg(target_os = "linux")]
#[test]
fn a_folder_that_cannot_be_written_is_not_left_behind() {
    for existing in [&[][..], &["Lilikan"]] {
        let mut machine = Machine::new();
        let mut documents = machine.documents.clone();
        while documents.as_os_str().len() < 4_060 {
            let left = 4_070 - documents.as_os_str().len();
            documents.push("d".repeat(left.min(200)));
        }
        fs::create_dir_all(&documents).unwrap();
        for name in existing {
            fs::create_dir(documents.join(name)).unwrap();
        }
        machine.documents = documents;
        assert_opened_at(&startup(&machine.app()), &machine.profile().join("Lilikan"));
        assert_eq!(names(&machine.documents), existing);
    }
}

// Ca 2: Documents là liên kết trỏ vào nơi đồng bộ, đường dẫn không có chữ OneDrive.
#[cfg(unix)]
#[test]
fn documents_linked_into_onedrive_fall_back_to_the_profile() {
    let mut machine = Machine::with_documents("Hạnh/OneDrive/Documents");
    let link = machine.profile().join("Documents");
    std::os::unix::fs::symlink(&machine.documents, &link).unwrap();
    let synced = std::mem::replace(&mut machine.documents, link);
    assert_opened_at(&startup(&machine.app()), &machine.profile().join("Lilikan"));
    assert!(names(&synced).is_empty());
}

// Ca 3: hỏi như P-E71, chưa ghi gì; chọn tạo thì kho nằm đúng thư mục đó.
#[test]
fn an_existing_backup_is_asked_about_before_creating() {
    let machine = Machine::new();
    let folder = machine.documents.join("Lilikan");
    back_up_into(machine.root.path(), &folder);
    let app = machine.app();
    let found = startup(&app);
    assert_eq!(found["status"], "unknown", "{found}");
    assert_eq!(found["vault_folder"], json!(folder));
    assert_eq!(found["backup"]["kind"], "library");
    assert_eq!(found["backup"]["generations"][0]["story_count"], 1);
    assert_eq!(machine.registry(), None);
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": null, "last_attempt": null })
    );
    assert_eq!(names(&machine.documents), ["Lilikan"]);
    let created = app.call(
        "vault_open",
        json!({ "op_id": op(), "vault_folder": folder, "create_new": true }),
    );
    assert_opened_at(&created, &folder);
}

// Ca 4, bất biến 2.
#[test]
fn folders_with_other_files_are_skipped() {
    let machine = Machine::new();
    foreign(&machine.documents.join("Lilikan"));
    fs::write(machine.documents.join("Lilikan 2"), b"tep").unwrap();
    assert_opened_at(
        &startup(&machine.app()),
        &machine.documents.join("Lilikan 3"),
    );
    assert_eq!(names(&machine.documents.join("Lilikan")), ["Ảnh cưới.jpg"]);
}

// Ca 4: thư mục trống có sẵn thì dùng luôn.
#[test]
fn an_empty_folder_is_used_as_is() {
    let machine = Machine::new();
    fs::create_dir(machine.documents.join("Lilikan")).unwrap();
    assert_opened_at(&startup(&machine.app()), &machine.documents.join("Lilikan"));
    assert_eq!(names(&machine.documents), ["Lilikan"]);
}

// Ca 4: gặp bản sao lưu ở thư mục có số thì dừng lại hỏi.
#[test]
fn a_backup_in_a_numbered_folder_is_asked_about() {
    let machine = Machine::new();
    foreign(&machine.documents.join("Lilikan"));
    let folder = machine.documents.join("Lilikan 2");
    back_up_into(machine.root.path(), &folder);
    let found = startup(&machine.app());
    assert_eq!(found["status"], "unknown", "{found}");
    assert_eq!(found["vault_folder"], json!(folder));
    assert_eq!(machine.registry(), None);
    assert_eq!(names(&machine.documents), ["Lilikan", "Lilikan 2"]);
}

// Ca 4: cả trăm tên đều bận thì thôi, như ca 5; tên thứ 100 vẫn dùng được.
#[test]
fn creation_stops_after_one_hundred_names() {
    let machine = Machine::new();
    foreign(&machine.documents.join("Lilikan"));
    for number in 2..100 {
        foreign(&machine.documents.join(format!("Lilikan {number}")));
    }
    let last = machine.documents.join("Lilikan 100");
    foreign(&last);
    let app = machine.app();
    let request = json!({ "op_id": op(), "vault_folder": null });
    let error = app.invoke("vault_open", request).unwrap_err();
    assert_eq!(error["code"], "conflict.state", "{error}");
    assert_eq!(names(&machine.documents).len(), 100);
    assert!(!machine.profile().join("Lilikan").exists());
    assert!(machine.vaults().is_empty());

    fs::remove_dir_all(&last).unwrap();
    assert_opened_at(&startup(&app), &last);
}

// Ca 5, bất biến 4: trả lý do, không ghi lần mở nào; sửa xong chỗ hỏng thì lần sau tạo được.
#[test]
fn unwritable_homes_report_the_reason_and_leave_no_trace() {
    let machine = Machine::new();
    fs::remove_dir(&machine.documents).unwrap();
    // Tệp nằm đúng chỗ của thư mục: không tạo được gì bên trong, kể cả khi chạy bằng quyền quản trị.
    fs::write(&machine.documents, b"tep").unwrap();
    let blocked =
        AppState::new(machine.data(), Box::new(|| None), None).with_home_folders(HomeFolders {
            documents: Some(machine.documents.clone()),
            profile: Some(machine.documents.clone()),
        });
    let app = Harness::start(blocked);
    let request = json!({ "op_id": op(), "vault_folder": null });
    let error = app.invoke("vault_open", request).unwrap_err();
    assert_eq!(error["code"], "io.unreadable", "{error}");
    assert!(machine.vaults().is_empty());
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": null, "last_attempt": null })
    );

    // Chỉ Documents hỏng thì dùng hồ sơ người dùng.
    assert_opened_at(&startup(&machine.app()), &machine.profile().join("Lilikan"));
}

// Ca 5: thư mục tạo sẵn mà không ghi được cũng phải sang chỗ kế. Tài khoản quản trị ghi được mọi chỗ nên bỏ qua.
#[cfg(unix)]
#[test]
fn an_empty_read_only_folder_falls_back_to_the_profile() {
    use std::os::unix::fs::PermissionsExt;
    let machine = Machine::new();
    let folder = machine.documents.join("Lilikan");
    fs::create_dir(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::create_dir(folder.join("quyen")).is_ok() {
        return;
    }
    assert_opened_at(&startup(&machine.app()), &machine.profile().join("Lilikan"));
}

// Ca 6 và 7b: ngắt ở mọi bước rồi mở lại thì vẫn đúng một kho, không có «Lilikan 2».
#[test]
fn an_interrupted_first_startup_finishes_the_same_vault() {
    for step in [
        CreateStep::Pending,
        CreateStep::Built,
        CreateStep::VaultIdSaved,
        CreateStep::Renamed,
        CreateStep::Committed,
        CreateStep::WorkspaceOpened,
    ] {
        let machine = Machine::new();
        CRASH_AFTER.with(|crash| crash.set(Some(step)));
        assert!(
            open_vault(&machine.state(), open_request(None)).is_err(),
            "{step:?}"
        );
        assert_eq!(CRASH_AFTER.with(std::cell::Cell::take), None, "{step:?}");
        assert!(
            !machine.profile().join("Lilikan").exists(),
            "{step:?}: an interrupted creation must not start another one"
        );
        let known = names_or_empty(&machine.data().join("vaults"));

        let opened = startup(&machine.app());
        assert_opened_at(&opened, &machine.documents.join("Lilikan"));
        assert_eq!(names(&machine.documents), ["Lilikan"], "{step:?}");
        assert_eq!(machine.vaults().len(), 1, "{step:?}");
        for id in known {
            assert_eq!(json!(id), opened["vault_id"], "{step:?}");
        }
    }
}

fn names_or_empty(folder: &Path) -> Vec<String> {
    if folder.exists() {
        names(folder)
    } else {
        Vec::new()
    }
}

// Ca 7b: lần mở đầu bị lỗi thì báo đúng thư mục đang vướng, hết vướng thì mở tiếp chính nó.
#[test]
fn a_locked_new_vault_is_retried_not_replaced() {
    let machine = Machine::new();
    CRASH_AFTER.with(|crash| crash.set(Some(CreateStep::Committed)));
    assert!(open_vault(&machine.state(), open_request(None)).is_err());
    let id = machine.vaults()[0]["vault_id"].as_str().unwrap().to_owned();
    let app = machine.app();
    let lock = hold_vault_lock(&machine.data(), &id);
    let request = json!({ "op_id": op(), "vault_folder": null });
    let error = app.invoke("vault_open", request).unwrap_err();
    assert_eq!(error["code"], "vault.locked");
    let folder = machine.documents.join("Lilikan");
    assert_eq!(
        app.call("vault_last_get", json!({}))["last_attempt"]["vault_folder"],
        json!(folder)
    );
    drop(lock);
    let opened = startup(&app);
    assert_opened_at(&opened, &folder);
    assert_eq!(opened["vault_id"], json!(id));
    assert_eq!(names(&machine.documents), ["Lilikan"]);
}

// Ca 7: kho đã từng mở mà nay hỏng thì báo lỗi của nó.
#[test]
fn a_broken_known_vault_is_not_replaced() {
    let machine = Machine::new();
    let registered = register_vaults(machine.root.path(), &machine.data(), &["Kho A"]);
    let workspace = machine.data().join("vaults").join(&registered[0].0);
    fs::write(workspace.join("workspace.sqlite3"), b"khong phai SQLite").unwrap();
    let request = json!({ "op_id": op(), "vault_folder": null });
    assert!(machine.app().invoke("vault_open", request).is_err());
    machine.assert_nothing_created();
    assert_eq!(machine.vaults().len(), 1);
}

// Bất biến 1: sổ có hai kho chưa từng mở, hay còn phần dành chỗ phục hồi, thì không tự chọn và không tạo.
#[test]
fn unfinished_entries_block_automatic_creation() {
    let machine = Machine::new();
    fs::create_dir_all(machine.data()).unwrap();
    let entry = |name: &str| {
        let id = Uuid::new_v4();
        json!({ "folder": machine.root.path().join(name), "vault_id": id, "workspace": id,
                "open_seq": 0, "last_opened_utc_ms": null })
    };
    let reserved = json!({ "manifest_sha256": vec![0; 32], "folder": machine.root.path().join("Kho C"),
                           "vault_id": Uuid::new_v4(), "phase": "Reserved" });
    for (vaults, restores) in [
        (vec![entry("Kho A"), entry("Kho B")], json!({})),
        (vec![], json!({ (Uuid::new_v4().to_string()): reserved })),
    ] {
        let file = json!({ "open_seq": 0, "vaults": vaults, "pending": [], "restores": restores });
        fs::write(machine.data().join("vaults.json"), file.to_string()).unwrap();
        assert_eq!(startup(&machine.app()), json!({ "status": "cancelled" }));
        machine.assert_nothing_created();
    }
}

// Ca 7c. Từ P-C47: mất sổ thì tìm lại đúng kho đó thay vì về màn Chưa mở kho; vẫn không dựng kho mới.
#[test]
fn a_lost_registry_does_not_start_over() {
    let machine = Machine::new();
    let registered = register_vaults(machine.root.path(), &machine.data(), &["Kho A"]);
    for entry in fs::read_dir(machine.data()).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            fs::remove_file(path).unwrap();
        }
    }
    let opened = startup(&machine.app());
    assert_opened_at(&opened, &registered[0].1);
    assert_eq!(opened["vault_id"], json!(registered[0].0));
    machine.assert_nothing_created();
    assert_eq!(machine.vaults().len(), 1);
}
