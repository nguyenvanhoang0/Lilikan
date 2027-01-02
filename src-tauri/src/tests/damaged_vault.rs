//! P-G11 qua IPC thật: bản làm việc hỏng hoặc mất thì phục hồi được bản sao lưu vào đúng kho đó.

use std::{
    fs::{self, OpenOptions},
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use lilikan_core::foundation::n1_vault::storage::Vault;
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

use super::{
    Harness, op,
    vault_discovery::{back_up, open, restore, story_count},
};

mod lost_registry;

/// Kho «Truyện của tôi» có một Truyện trong bản sao lưu và một Truyện viết sau đó.
struct Desk {
    root: TempDir,
    folder: PathBuf,
    package: Value,
    vault_id: String,
}

impl Desk {
    fn new() -> Self {
        Self::with_settings(&[])
    }

    fn with_settings(settings: &[(&str, Value)]) -> Self {
        let root = tempfile::tempdir().unwrap();
        let base = root.path().canonicalize().unwrap();
        let folder = base.join("Truyện của tôi");
        fs::create_dir(&folder).unwrap();
        fs::create_dir(base.join("Sao lưu")).unwrap();
        let app = Harness::with_picker(&base.join("data"), Some(folder.clone()));
        let vault_id = app.open_vault()["vault_id"].as_str().unwrap().to_owned();
        app.call("lib_story_create", json!({ "op_id": op() }));
        for (key, value) in settings {
            set(&app, key, value);
        }
        let package = back_up(&app, &base.join("Sao lưu"))["directory"].clone();
        app.call("lib_story_create", json!({ "op_id": op() }));
        Self {
            root,
            folder,
            package,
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

    fn workspace(&self) -> PathBuf {
        self.data().join("vaults").join(&self.vault_id)
    }

    fn kept(&self) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(self.data().join("vaults.replaced").join(&self.vault_id))
        else {
            return Vec::new();
        };
        let mut kept: Vec<_> = entries.map(|entry| entry.unwrap().path()).collect();
        kept.sort();
        kept
    }

    fn registry(&self) -> Value {
        serde_json::from_slice(&fs::read(self.data().join("vaults.json")).unwrap()).unwrap()
    }

    fn restore(&self, app: &Harness) -> Value {
        restore(app, Uuid::new_v4(), &self.package, &self.folder)
    }

    fn check(&self, app: &Harness, backup_folder: Option<&Path>) -> Value {
        app.call(
            "vault_workspace_check",
            json!({ "vault_folder": self.folder, "backup_folder": backup_folder }),
        )
    }
}

pub(super) fn set(app: &Harness, key: &str, value: &Value) {
    app.call(
        "cfg_local_set",
        json!({ "op_id": op(), "key": key, "target": null, "value": value }),
    );
}

fn setting(app: &Harness, key: &str) -> Value {
    app.call("cfg_local_get", json!({ "key": key, "target": null }))["value"].clone()
}

/// Ghi đè phần đầu tệp như ổ đĩa hỏng: SQLite không còn nhận ra tệp.
pub(super) fn wreck(workspace: &Path) {
    let mut file = OpenOptions::new()
        .write(true)
        .open(workspace.join("workspace.sqlite3"))
        .unwrap();
    file.write_all(&[0xA5; 8192]).unwrap();
}

/// Ghi đè gốc của một bảng: kho vẫn mở được, đọc bảng đó mới báo hỏng.
pub(super) fn wreck_table(workspace: &Path, table: &str) {
    let path = workspace.join("workspace.sqlite3");
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    let page: u64 = conn
        .query_row(
            "SELECT rootpage FROM sqlite_schema WHERE name = ?1",
            [table],
            |row| row.get::<_, i64>(0),
        )
        .unwrap()
        .try_into()
        .unwrap();
    let size: u64 = conn
        .pragma_query_value(None, "page_size", |row| row.get::<_, i64>(0))
        .unwrap()
        .try_into()
        .unwrap();
    drop(conn);
    let mut file = OpenOptions::new().write(true).open(path).unwrap();
    file.seek(SeekFrom::Start((page - 1) * size)).unwrap();
    file.write_all(&vec![0xA5; usize::try_from(size).unwrap()])
        .unwrap();
}

fn failure(app: &Harness, folder: &Path) -> String {
    app.invoke(
        "vault_open",
        json!({ "op_id": op(), "vault_folder": folder, "create_new": false }),
    )
    .unwrap_err()["code"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn code(status: &Value) -> &str {
    status["error"]["code"].as_str().unwrap_or_default()
}

// Ca 1, bất biến 1, 5: kho hỏng mở lại được từ bản sao lưu, đúng mã, thư mục và chỗ trong sổ.
#[test]
fn a_damaged_vault_is_restored_in_place() {
    let desk = Desk::new();
    let before = desk.registry()["vaults"][0].clone();
    wreck(&desk.workspace());
    let wrecked = fs::read(desk.workspace().join("workspace.sqlite3")).unwrap();
    let app = desk.app();
    assert_eq!(failure(&app, &desk.folder), "io.unreadable");

    let done = desk.restore(&app);
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(done["receipt"]["vault_id"], json!(desk.vault_id));
    assert_eq!(done["receipt"]["vault_folder"], json!(desk.folder));
    assert_eq!(done["receipt"]["replaced"], true);
    assert_eq!(done["receipt"]["old_copy_kept"], true);
    assert_eq!(desk.registry()["vaults"], json!([before]));

    let opened = open(&app, &desk.folder, false);
    assert_eq!(opened["vault_id"], json!(desk.vault_id));
    assert_eq!(opened["vault_status"]["vault_folder"], json!(desk.folder));
    assert_eq!(story_count(&app), 1);
    // Bản cũ còn nguyên từng byte ở chỗ cất.
    let [kept] = desk.kept().try_into().unwrap();
    assert_eq!(fs::read(kept.join("workspace.sqlite3")).unwrap(), wrecked);
}

// P-F88 ca 4b chỉ chặn chỗ đặt kho mới: hai kho đã lồng nhau từ bản app cũ thì kho hỏng vẫn phục hồi đúng chỗ.
#[test]
fn a_damaged_vault_inside_another_one_is_restored_in_place() {
    let desk = Desk::new();
    let mut registry = desk.registry();
    let mut outer = registry["vaults"][0].clone();
    let outer_id = Uuid::new_v4().to_string();
    outer["vault_id"] = json!(outer_id);
    outer["workspace"] = json!(outer_id);
    outer["folder"] = json!(desk.base());
    registry["vaults"].as_array_mut().unwrap().push(outer);
    fs::write(
        desk.data().join("vaults.json"),
        serde_json::to_vec(&registry).unwrap(),
    )
    .unwrap();
    wreck(&desk.workspace());

    let app = desk.app();
    let done = desk.restore(&app);
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(done["receipt"]["replaced"], true);
    open(&app, &desk.folder, false);
    assert_eq!(story_count(&app), 1);
}

// Ca 2: thư mục bản làm việc bị xóa hẳn. Lượt mở hỏng trước đó không được dựng kho trống vào chỗ này.
#[test]
fn a_deleted_workspace_is_restored_in_place() {
    let desk = Desk::new();
    fs::remove_dir_all(desk.workspace()).unwrap();
    let app = desk.app();
    assert_eq!(failure(&app, &desk.folder), "io.unreadable");
    assert!(!desk.workspace().exists());
    assert_eq!(desk.check(&app, None)["workspace_lost"], true);

    let done = desk.restore(&app);
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(
        open(&app, &desk.folder, false)["vault_id"],
        json!(desk.vault_id)
    );
    assert_eq!(story_count(&app), 1);
    assert_eq!(done["receipt"]["old_copy_kept"], false);
    assert!(desk.kept().is_empty());
}

// Ca 2: bản app cũ đã lỡ dựng một kho trống vào chỗ vừa mất.
#[test]
fn an_empty_workspace_left_by_an_older_build_counts_as_lost() {
    let desk = Desk::new();
    for entry in fs::read_dir(desk.workspace()).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            fs::remove_file(path).unwrap();
        }
    }
    fs::write(desk.workspace().join("workspace.sqlite3"), []).unwrap();
    let app = desk.app();
    // Lượt mở dựng đủ bảng vào tệp rỗng, nên lượt sau gặp một kho trống lành lặn.
    for _ in 0..2 {
        assert_eq!(failure(&app, &desk.folder), "io.unreadable");
        assert_eq!(desk.check(&app, None)["state"], "damaged");
    }
    assert_eq!(desk.restore(&app)["phase"], "done");
    assert_eq!(desk.kept().len(), 1);
    assert_eq!(
        open(&app, &desk.folder, false)["vault_id"],
        json!(desk.vault_id)
    );
}

// Ca 2: kho trống dựng thay chỗ kho đã mất, mở lúc khởi động (không nêu thư mục). Thiết lập của nó chỉ là mặc định
// nên phải lấy tệp chép (ca 10b), và không có tệp chép thì nói rõ.
#[test]
fn a_blank_workspace_in_place_of_the_vault_is_reported_and_its_settings_are_ignored() {
    for copied in [true, false] {
        let desk = Desk::with_settings(&[("ui.theme", json!("dark"))]);
        fs::remove_dir_all(desk.workspace()).unwrap();
        drop(Vault::open(desk.workspace()).unwrap());
        if !copied {
            fs::remove_dir_all(desk.data().join("vaults.settings")).unwrap();
        }
        let app = desk.app();
        let error = app
            .invoke(
                "vault_open",
                json!({ "op_id": op(), "vault_folder": null, "create_new": false }),
            )
            .unwrap_err();
        assert_eq!(error["code"], "io.unreadable", "{error}");

        let done = desk.restore(&app);
        assert_eq!(done["phase"], "done", "{done}");
        assert_eq!(done["receipt"]["settings_lost"], json!(!copied), "{done}");
        open(&app, &desk.folder, false);
        assert_eq!(
            setting(&app, "ui.theme"),
            if copied { "dark" } else { "sys" }
        );
    }
}

// Ca 3, bất biến 4: kho lành, kho bản mới hơn, kho có tiến trình khác giữ đều không bị thay.
#[test]
fn a_usable_vault_is_never_replaced() {
    let desk = Desk::new();
    let app = desk.app();
    assert_eq!(desk.check(&app, None)["state"], "ok");
    let refused = desk.restore(&app);
    assert_eq!(code(&refused), "conflict.state", "{refused}");
    assert_eq!(refused["error"]["fields"][0]["reason_key"], "folder_in_use");

    let lock = super::hold_vault_lock(&desk.data(), &desk.vault_id);
    assert_eq!(desk.check(&app, None)["state"], "busy");
    assert_eq!(code(&desk.restore(&app)), "vault.locked");
    drop(lock);

    let conn = rusqlite::Connection::open(desk.workspace().join("workspace.sqlite3")).unwrap();
    conn.execute(
        "INSERT INTO vault_capabilities
             (capability_key, owner_part, format_version, need_to_open, need_to_write, first_app_version, added_utc_ms)
         VALUES ('future.feature', 'n1', 1, 1, 1, '9.0.0', 0)",
        [],
    )
    .unwrap();
    drop(conn);
    assert_eq!(failure(&app, &desk.folder), "vault.format_newer");
    assert_eq!(desk.check(&app, None)["state"], "ok");
    assert_eq!(code(&desk.restore(&app)), "conflict.state");
    assert!(desk.kept().is_empty());
}

// Ca 4: thư mục kho cũng mất. Bản sao lưu ở nơi khác vẫn dựng lại được, sau đó là kho vắng thư mục.
#[test]
fn the_vault_folder_may_be_missing_too() {
    let desk = Desk::new();
    wreck(&desk.workspace());
    fs::remove_dir_all(&desk.folder).unwrap();
    let app = desk.app();
    let found = desk.check(&app, None);
    assert_eq!(found["state"], "damaged");
    let chosen = desk.check(&app, Some(&desk.base().join("Sao lưu")));
    assert_eq!(chosen["backup"]["kind"], "library", "{chosen}");
    assert_eq!(chosen["other_vault"], false);
    assert_eq!(chosen["workspace_lost"], false);

    let done = desk.restore(&app);
    assert_eq!(done["phase"], "done", "{done}");
    assert!(!desk.folder.exists());
    let opened = open(&app, &desk.folder, false);
    assert_eq!(opened["vault_status"]["folder_exists"], false, "{opened}");
}

// Ca 6c: kho mở được mà một bảng hỏng. Phiên đang mở được đóng rồi mới thay.
#[test]
fn an_open_vault_with_a_damaged_table_is_replaced_after_closing() {
    let desk = Desk::new();
    wreck_table(&desk.workspace(), "content_blobs");
    let app = desk.app();
    assert_eq!(app.open_vault()["status"], "opened");
    let found = app.call(
        "vault_workspace_check",
        json!({ "vault_folder": null, "backup_folder": null }),
    );
    assert_eq!(found["state"], "damaged", "{found}");
    // Lượt sao lưu ghi nơi lưu riêng ở kho; kho hỏng thì vẫn tìm ra bản ở đó.
    assert_eq!(found["vault_folder"], json!(desk.folder));

    let done = desk.restore(&app);
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(open(&app, &desk.folder, false)["status"], "opened");
    assert_eq!(desk.check(&app, None)["state"], "ok");
    assert_eq!(desk.kept().len(), 1);
}

// Ca 6b: chưa đọc được tệp không chứng minh tệp hỏng. Một thư mục nằm đúng chỗ tệp làm mọi lượt mở lỗi, như khi
// phần mềm khác giữ tệp, ở mọi hệ điều hành.
#[test]
fn an_unreadable_file_is_not_called_damaged() {
    let desk = Desk::new();
    let file = desk.workspace().join("workspace.sqlite3");
    let held = desk.workspace().join("held");
    fs::rename(&file, &held).unwrap();
    fs::create_dir(&file).unwrap();
    let app = desk.app();
    // Mã tùy SQLite gặp lỗi lúc mở hay lúc đọc tệp.
    let error = failure(&app, &desk.folder);
    assert!(
        ["io.unreadable", "db.integrity"].contains(&error.as_str()),
        "{error}"
    );
    assert_eq!(desk.check(&app, None)["state"], "busy");
    let refused = desk.restore(&app);
    assert_eq!(code(&refused), "op.timeout", "{refused}");
    assert!(desk.kept().is_empty());
    // Nhả tệp ra thì kho mở lại như cũ.
    fs::remove_dir(&file).unwrap();
    fs::rename(&held, &file).unwrap();
    assert_eq!(open(&app, &desk.folder, false)["status"], "opened");
}

// Ca 7: gói của kho khác bị từ chối, và phép kiểm nói rõ nơi chọn chỉ có gói của kho khác.
#[test]
fn a_package_of_another_vault_is_refused() {
    let desk = Desk::new();
    let other = Desk::new();
    wreck(&desk.workspace());
    let app = desk.app();
    let found = desk.check(&app, Some(&other.base().join("Sao lưu")));
    assert_eq!(found["other_vault"], true, "{found}");
    let refused = restore(&app, Uuid::new_v4(), &other.package, &desk.folder);
    assert_eq!(code(&refused), "vault.id_mismatch", "{refused}");
    assert!(desk.kept().is_empty());
    assert!(desk.workspace().is_dir());
}

// Bất biến 2: gói hỏng thì kho cũ còn đúng chỗ cũ, và lượt sau với gói tốt vẫn chạy.
#[test]
fn a_bad_package_leaves_the_old_vault_in_place() {
    let desk = Desk::new();
    wreck(&desk.workspace());
    let wrecked = fs::read(desk.workspace().join("workspace.sqlite3")).unwrap();
    let package = PathBuf::from(desk.package.as_str().unwrap());
    let package = [package.join("package"), package]
        .into_iter()
        .find(|path| path.join("manifest.json").is_file())
        .unwrap();
    let manifest = fs::read(package.join("manifest.json")).unwrap();
    fs::write(package.join("manifest.json"), b"{").unwrap();
    let app = desk.app();
    assert_eq!(desk.restore(&app)["phase"], "failed");
    assert_eq!(
        fs::read(desk.workspace().join("workspace.sqlite3")).unwrap(),
        wrecked
    );
    assert!(desk.kept().is_empty());
    fs::write(package.join("manifest.json"), manifest).unwrap();
    assert_eq!(desk.restore(&app)["phase"], "done");
}

// Ca 8: bản mới lại hỏng thì phục hồi lần hai, hai bản cũ cùng còn. Gửi lại lượt đã xong không làm gì thêm.
#[test]
fn a_second_restore_keeps_both_old_copies() {
    let desk = Desk::new();
    let app = desk.app();
    wreck(&desk.workspace());
    let first = Uuid::new_v4();
    assert_eq!(
        restore(&app, first, &desk.package, &desk.folder)["phase"],
        "done"
    );
    wreck(&desk.workspace());
    assert_eq!(desk.restore(&app)["phase"], "done");
    assert_eq!(desk.kept().len(), 2);

    let again = desk.app();
    assert_eq!(
        restore(&again, first, &desk.package, &desk.folder)["phase"],
        "done"
    );
    assert_eq!(desk.kept().len(), 2);
    assert_eq!(desk.registry()["vaults"].as_array().unwrap().len(), 1);
}

// Ca 10, bất biến 5: chỉ một bảng hỏng nên thiết lập còn đọc được trong kho cũ.
#[test]
fn machine_settings_survive_a_restore() {
    let desk = Desk::with_settings(&[("ui.theme", json!("nga"))]);
    let app = desk.app();
    app.open_vault();
    set(&app, "ed.font_size", &json!("large"));
    // P-G98, ca 8: thay kho hỏng trên cùng máy thì giữ số phút ngừng tay đã đặt.
    set(&app, "journal.active_gap_min", &json!(7));
    drop(app);
    // Bỏ tệp chép: giá trị phải tới từ chính bản cũ.
    fs::remove_dir_all(desk.data().join("vaults.settings")).unwrap();
    wreck_table(&desk.workspace(), "content_blobs");
    let app = desk.app();
    let done = desk.restore(&app);
    assert_eq!(done["receipt"]["settings_lost"], false, "{done}");
    open(&app, &desk.folder, false);
    assert_eq!(setting(&app, "ui.theme"), "nga");
    assert_eq!(setting(&app, "ed.font_size"), "large");
    assert_eq!(setting(&app, "journal.active_gap_min"), 7);
}

// Ca 10b: kho hỏng nặng, nơi sao lưu riêng ở ổ E. Thiết lập lấy từ tệp chép cạnh sổ kho.
#[test]
fn settings_come_from_the_copy_when_the_old_vault_is_unreadable() {
    let desk = Desk::new();
    let own = desk.base().join("Ổ E");
    fs::create_dir(&own).unwrap();
    let app = desk.app();
    app.open_vault();
    set(&app, "ui.theme", &json!("dark"));
    set(&app, "backup.destination", &json!(own));
    let newest = back_up(&app, &own)["directory"].clone();
    drop(app);
    wreck(&desk.workspace());
    let app = desk.app();
    // Không cần chỉ nơi: bản mới nhất ở nơi lưu riêng được tìm thấy.
    let found = desk.check(&app, None);
    assert_eq!(found["backup"]["generations"][0]["directory"], newest);
    let done = desk.restore(&app);
    assert_eq!(done["receipt"]["backup_destination"], json!(own), "{done}");
    assert_eq!(done["receipt"]["settings_lost"], false);
    open(&app, &desk.folder, false);
    assert_eq!(setting(&app, "ui.theme"), "dark");
    assert_eq!(setting(&app, "backup.destination"), json!(own));
}

// Ca 10b: chưa có tệp chép thì nói rõ đang dùng mặc định.
#[test]
fn lost_settings_are_reported() {
    let desk = Desk::with_settings(&[("ui.theme", json!("nga"))]);
    fs::remove_dir_all(desk.data().join("vaults.settings")).unwrap();
    wreck(&desk.workspace());
    let app = desk.app();
    let done = desk.restore(&app);
    assert_eq!(done["receipt"]["settings_lost"], true, "{done}");
    open(&app, &desk.folder, false);
    assert_eq!(setting(&app, "ui.theme"), "sys");
}

// Ca 10: kho chưa có trên máy mang theo thiết lập hiển thị của kho đang mở; nơi sao lưu chỉ được nêu để hỏi.
#[test]
fn a_vault_new_to_this_machine_takes_display_settings_only() {
    let desk = Desk::new();
    let other = Desk::new();
    let own = desk.base().join("Ổ E");
    let app = desk.app();
    app.open_vault();
    set(&app, "ui.theme", &json!("dark"));
    set(&app, "backup.destination", &json!(own));
    set(&app, "journal.active_gap_min", &json!(7));
    let folder = desk.base().join("Kho mang tới");
    let done = restore(&app, Uuid::new_v4(), &other.package, &folder);
    assert_eq!(done["receipt"]["backup_destination"], json!(own), "{done}");
    assert_eq!(done["receipt"]["replaced"], false);
    open(&app, &folder, false);
    assert_eq!(setting(&app, "ui.theme"), "dark");
    assert_eq!(setting(&app, "backup.destination"), "");
    // P-G98, ca 8: máy khác hay kho mới thì về 3 phút.
    assert_eq!(setting(&app, "journal.active_gap_min"), 3);

    // Bản sao cạnh kho đang tốt (P-G43, ca 10b): không hỏi nơi sao lưu.
    let app = desk.app();
    open(&app, &desk.folder, false);
    let beside = desk.base().join("Bản sao");
    let done = restore(&app, Uuid::new_v4(), &desk.package, &beside);
    assert_eq!(done["receipt"]["backup_destination"], Value::Null, "{done}");
}

/// Số dòng nhật ký của kho đang đóng.
fn journal_rows(workspace: &Path) -> i64 {
    rusqlite::Connection::open(workspace.join("journal.sqlite3"))
        .unwrap()
        .query_row("SELECT count(*) FROM kept_note", [], |row| row.get(0))
        .unwrap_or(0)
}

// Hợp đồng «Nhật ký»: nhật ký của bản cũ sang bản mới, kể cả phần còn nằm ở `-wal`.
#[test]
fn the_old_journal_moves_to_the_new_workspace() {
    let desk = Desk::new();
    let journal = desk.workspace().join("journal.sqlite3");
    let conn = rusqlite::Connection::open(&journal).unwrap();
    conn.execute_batch(
        "PRAGMA wal_autocheckpoint = 0; CREATE TABLE kept_note (id INTEGER); INSERT INTO kept_note VALUES (1);",
    )
    .unwrap();
    // Chép tệp lúc kết nối còn mở, như kho bị ngắt giữa phiên: dòng vừa ghi chỉ có ở `-wal`.
    let names = [
        "journal.sqlite3",
        "journal.sqlite3-wal",
        "journal.sqlite3-shm",
    ];
    let files: Vec<_> = names
        .iter()
        .map(|name| fs::read(desk.workspace().join(name)).unwrap())
        .collect();
    drop(conn);
    for (name, bytes) in names.iter().zip(files) {
        fs::write(desk.workspace().join(name), bytes).unwrap();
    }
    wreck(&desk.workspace());
    let app = desk.app();
    assert_eq!(desk.restore(&app)["phase"], "done");
    drop(app);
    assert_eq!(journal_rows(&desk.workspace()), 1);
}

// Phép kiểm chỉ nhận kho có trong sổ, không đọc thư mục tùy ý.
#[test]
fn an_unknown_vault_cannot_be_checked() {
    let desk = Desk::new();
    let app = desk.app();
    let error = app
        .invoke(
            "vault_workspace_check",
            json!({ "vault_folder": desk.base().join("Lạ"), "backup_folder": null }),
        )
        .unwrap_err();
    assert_eq!(error["code"], "vault.not_found");
}

fn sorted_keys(value: &Value) -> Vec<&String> {
    let mut keys: Vec<_> = value.as_object().unwrap().keys().collect();
    keys.sort();
    keys
}

// Cùng tệp mẫu với `app/src/lib/bridge/sample-damaged-vault.test.js`: cầu mẫu và lõi trả cùng hình dạng, cùng mã.
#[test]
fn the_sample_bridge_follows_the_same_sequence() {
    let expected: Value = serde_json::from_str(include_str!(
        "../../../docs/phat-trien/hop-dong/mau-kho/damaged_vault.json"
    ))
    .unwrap();
    let desk = Desk::new();
    let app = desk.app();
    app.open_vault();
    back_up(&app, &desk.folder);
    drop(app);
    wreck(&desk.workspace());

    let app = desk.app();
    assert_eq!(expected["open_damaged"], json!(failure(&app, &desk.folder)));
    let found = desk.check(&app, None);
    assert_eq!(json!(sorted_keys(&found)), expected["check"]);
    assert_eq!(
        json!(sorted_keys(&found["backup"])),
        expected["check_backup"]
    );
    let done = desk.restore(&app);
    for (key, value) in expected["receipt"].as_object().unwrap() {
        assert_eq!(&done["receipt"][key], value, "{key}");
    }
    open(&app, &desk.folder, false);
    assert_eq!(desk.check(&app, None), expected["check_after"]);
    let error = desk.restore(&app)["error"].clone();
    assert_eq!(
        json!({ "code": error["code"], "field": error["fields"][0]["field"], "reason_key": error["fields"][0]["reason_key"] }),
        expected["restore_sound"]
    );
}
