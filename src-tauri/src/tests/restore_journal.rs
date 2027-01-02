//! P-G65 qua IPC thật: sao lưu, phục hồi ở máy mới, rồi đọc nhật ký qua lệnh của Hành trình viết.

use std::{fs, path::PathBuf};

use lilikan_core::foundation::n1_vault::storage::Vault;
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

use super::{
    Harness,
    damaged_vault::wreck,
    journey,
    vault_discovery::{back_up, open, restore, story_count},
};

struct OldMachine {
    root: TempDir,
    folder: PathBuf,
    /// Thư mục thế hệ của gói Toàn Thư viện.
    backup: PathBuf,
    journey: Value,
}

/// Mọi điều tác giả đọc được ở Hành trình viết sau khi viết, đặt mục tiêu, cột mốc và ghi chú phiên.
fn read_journey(app: &Harness) -> Value {
    let sessions = app.call(
        "jour_session_list",
        json!({ "from_day": "1970-01-01", "through_day": "9999-12-31", "filter": "all" }),
    );
    let session = &sessions["sessions"][0]["session_id"];
    json!({
        "notes": app.call("jour_note_list", json!({ "session_id": session })),
        "milestones": app.call("jour_milestone_list", json!({ "filter": "personal" })),
        "goals": app.call("jour_goal_list", json!({ "today": journey::TODAY, "include_archived": false })),
        "sessions": sessions,
    })
}

fn old_machine() -> OldMachine {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Kho cũ");
    fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("old"), Some(folder.clone()));
    app.open_vault();
    journey::set_enabled(&app, true);
    let story = app.create_story(1);
    app.type_twice_in_one_save(&story.docs[0]);
    app.state()
        .session()
        .unwrap()
        .journal
        .as_ref()
        .unwrap()
        .close();
    let sessions = app.call(
        "jour_session_list",
        json!({ "from_day": "1970-01-01", "through_day": "9999-12-31", "filter": "all" }),
    );
    app.call(
        "jour_note_add",
        json!({ "op_id": Uuid::new_v4(), "session_id": sessions["sessions"][0]["session_id"], "body": "Xong cảnh cầu" }),
    );
    app.call(
        "jour_milestone_create",
        json!({ "op_id": Uuid::new_v4(), "scope": "personal", "name": "Bản thảo đầu" }),
    );
    app.call(
        "jour_goal_create",
        journey::goal_create(&Uuid::new_v4().to_string()),
    );
    let journey = read_journey(&app);
    assert_eq!(journey["notes"]["notes"][0]["body"], "Xong cảnh cầu");
    back_up(&app, &folder);
    drop(app);
    let found = Harness::with_picker(&root.path().join("probe"), None);
    let backup = open(&found, &folder, false)["backup"]["generations"][0]["directory"].clone();
    OldMachine {
        root,
        folder,
        backup: backup.as_str().unwrap().into(),
        journey,
    }
}

impl OldMachine {
    fn restore_into(&self, app: &Harness, job: Uuid) -> Value {
        let target = self.root.path().join("Kho mới");
        fs::create_dir(&target).unwrap();
        let done = restore(app, job, &json!(self.backup), &target);
        assert_eq!(done["phase"], "done", "{done}");
        done["receipt"].clone()
    }
}

/// Kho gốc của máy cũ, sau khi bản sao lưu đã có.
impl OldMachine {
    fn app(&self) -> Harness {
        Harness::with_picker(&self.root.path().join("old"), None)
    }

    fn workspace(&self) -> PathBuf {
        let vaults = self.root.path().join("old").join("vaults");
        let mut entries = fs::read_dir(vaults).unwrap();
        entries.next().unwrap().unwrap().path()
    }

    /// Ghi thêm một cột mốc sau bản sao lưu, rồi đóng app.
    fn write_after_the_backup(&self) -> Value {
        let app = self.app();
        assert_eq!(open(&app, &self.folder, false)["status"], "opened");
        app.call(
            "jour_milestone_create",
            json!({ "op_id": Uuid::new_v4(), "scope": "personal", "name": "Sau bản sao lưu" }),
        );
        let journey = read_journey(&app);
        assert_ne!(journey, self.journey);
        journey
    }
}

fn open_restored(app: &Harness, receipt: &Value) {
    let folder = PathBuf::from(receipt["vault_folder"].as_str().unwrap());
    assert_eq!(open(app, &folder, false)["status"], "opened");
    journey::set_enabled(app, true);
}

// Nghiệm thu P-G65, ca 1: máy mới đọc được đúng phiên, ghi chú, cột mốc, mục tiêu của máy cũ.
#[test]
fn a_new_machine_reads_the_journey_of_the_old_one() {
    let old = old_machine();
    let app = Harness::with_picker(&old.root.path().join("new"), None);
    let receipt = old.restore_into(&app, Uuid::new_v4());
    assert_eq!(receipt["journal"], "restored");
    open_restored(&app, &receipt);
    assert_eq!(story_count(&app), 1);
    assert_eq!(read_journey(&app), old.journey);
}

// Nghiệm thu P-G65, ca 4, 7b: nhật ký sai băm thì truyện vẫn về đủ; mở lại app vẫn đọc được đúng lý do.
#[test]
fn a_damaged_journal_is_reported_and_remembered() {
    let old = old_machine();
    let journal = old.backup.join("journal.sqlite3");
    let mut bytes = fs::read(&journal).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    fs::write(&journal, bytes).unwrap();

    let data = old.root.path().join("new");
    let job = Uuid::new_v4();
    let app = Harness::with_picker(&data, None);
    let receipt = old.restore_into(&app, job);
    assert_eq!(receipt["journal"], "damaged");
    drop(app);

    let app = Harness::with_picker(&data, None);
    let status = app.call("vault_job_status", json!({ "job_id": job }));
    assert_eq!(status["phase"], "done", "{status}");
    assert_eq!(status["receipt"]["journal"], "damaged");
    let target = old.root.path().join("Kho mới");
    let again = restore(&app, job, &json!(old.backup), &target);
    assert_eq!(again["receipt"]["journal"], "damaged", "{again}");
    open_restored(&app, &receipt);
    assert_eq!(story_count(&app), 1);
}

// Nghiệm thu P-G65, ca 1c, 3, 4b, 4c: danh sách nói đúng tình trạng tệp nhật ký, và lượt phục hồi trả đúng kết
// quả đó. Playwright dùng cùng tệp mẫu này (`backup-b28.spec.js`).
#[test]
fn the_listing_and_the_receipt_match_the_shared_sample() {
    let sample: Vec<Value> =
        serde_json::from_str(include_str!("../../../app/tests/backup-journal.json")).unwrap();
    for case in &sample {
        let old = old_machine();
        let journal = old.backup.join("journal.sqlite3");
        match case["journal"]["status"].as_str().unwrap() {
            "damaged" => fs::write(&journal, b"broken").unwrap(),
            "missing" => fs::remove_file(&journal).unwrap(),
            "not_included" => {
                let path = old.backup.join("publication.json");
                let mut info: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                info["journal_hash"] = Value::Null;
                fs::write(&path, info.to_string()).unwrap();
            }
            _ => {}
        }
        let app = Harness::with_picker(&old.root.path().join("new"), None);
        let found = open(&app, &old.folder, false);
        let mut listed = found["backup"]["generations"][0].clone();
        assert_eq!(listed["directory"], json!(old.backup), "{found}");
        if case["journal"]["status"] == "present" {
            // Ghi chú, cột mốc, mục tiêu là lượt ghi cuối của máy cũ, trước lúc công bố.
            let note = old.journey["notes"]["notes"][0]["created_utc_ms"]
                .as_i64()
                .unwrap();
            let through = listed["journal"]["through_utc_ms"].as_i64().unwrap();
            assert!(note <= through, "{note} {through}");
            assert!(through < listed["published_utc_ms"].as_i64().unwrap());
            listed["journal"]["through_utc_ms"] = json!(0);
        }
        assert_eq!(listed["journal"], case["journal"]);
        let receipt = old.restore_into(&app, Uuid::new_v4());
        assert_eq!(receipt["journal"], case["result"]);
    }
}

// Nghiệm thu P-G65, ca 8: phục hồi cạnh kho đang viết; mỗi kho giữ nhật ký riêng.
#[test]
fn the_open_vault_keeps_its_own_journal() {
    let old = old_machine();
    let app = Harness::with_picker(&old.root.path().join("old"), None);
    assert_eq!(open(&app, &old.folder, false)["status"], "opened");
    app.call(
        "jour_milestone_create",
        json!({ "op_id": Uuid::new_v4(), "scope": "personal", "name": "Chỉ ở kho đang viết" }),
    );
    let current = read_journey(&app);
    assert_ne!(current, old.journey);

    let receipt = old.restore_into(&app, Uuid::new_v4());
    assert_eq!(receipt["journal"], "restored");
    assert_eq!(read_journey(&app), current);
    open_restored(&app, &receipt);
    assert_eq!(read_journey(&app), old.journey);
}

// Nghiệm thu P-G65, ca 11: tắt ghi rồi sao lưu ngay trong cùng lần mở app, không mở lại kho hay mở Chương nào.
// Máy mới vẫn tắt đúng mức đó; bật lại trước khi sao lưu thì máy mới ghi như thường.
#[test]
fn recording_turned_off_just_before_the_backup_stays_off_on_the_new_machine() {
    const OFF: Value = Value::Bool(false);
    const ON: Value = Value::Bool(true);
    const INHERITED: Value = Value::Null;
    for (level, choices, library, story) in [
        ("library", &[OFF][..], false, false),
        ("library", &[OFF, ON][..], true, true),
        ("story", &[OFF][..], true, false),
        ("story", &[OFF, INHERITED][..], true, true),
    ] {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Kho cũ");
        fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("old"), Some(folder.clone()));
        app.open_vault();
        let written = app.create_story(1);
        app.type_twice_in_one_save(&written.docs[0]);
        let story_target = json!({ "kind": "story", "id": written.id });
        for choice in choices {
            let target = if level == "story" {
                &story_target
            } else {
                &Value::Null
            };
            app.call(
                "cfg_local_set",
                json!({ "op_id": Uuid::new_v4(), "key": "journal.enabled", "target": target,
                        "value": choice }),
            );
        }
        let receipt = back_up(&app, &folder);
        drop(app);

        let app = Harness::with_picker(&root.path().join("new"), None);
        let target = root.path().join("Kho mới");
        fs::create_dir(&target).unwrap();
        let done = restore(&app, Uuid::new_v4(), &receipt["directory"], &target);
        assert_eq!(done["receipt"]["journal"], "restored", "{done}");
        open_restored(&app, &done["receipt"]);
        let enabled = |target: &Value| {
            app.call(
                "cfg_local_get",
                json!({ "key": "journal.enabled", "target": target }),
            )["value"]
                .clone()
        };
        assert_eq!(enabled(&Value::Null), library, "{level} {choices:?}");
        assert_eq!(enabled(&story_target), story, "{level} {choices:?}");
    }
}

/// Nhật ký của lượt thay kho hỏng lấy từ đâu.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    Machine,
    Backup,
    Nowhere,
}

// Quyết định TL 1/1 16:50: lượt thay kho hỏng (P-G11) cũng có lại nhật ký và nói kết quả như lượt phục hồi
// thường. Nhật ký tại máy còn đọc được thì giữ; không thì lấy của bản sao lưu.
#[test]
fn a_replaced_vault_has_its_journal_and_reports_it() {
    for (local, in_backup, result, source) in [
        ("sound", "sound", "restored", Source::Machine),
        ("sound", "damaged", "restored", Source::Machine),
        ("damaged", "sound", "restored", Source::Backup),
        ("damaged", "damaged", "damaged", Source::Nowhere),
        ("deleted", "sound", "restored", Source::Backup),
        // Bản app cũ đã dựng một kho trống vào chỗ vừa mất: nhật ký trống đó không được đè nhật ký của gói.
        ("blank", "sound", "restored", Source::Backup),
    ] {
        let name = format!("{local}, {in_backup}");
        let old = old_machine();
        let latest = old.write_after_the_backup();
        let workspace = old.workspace();
        match local {
            "deleted" => fs::remove_dir_all(&workspace).unwrap(),
            "blank" => {
                fs::remove_dir_all(&workspace).unwrap();
                drop(Vault::open(&workspace).unwrap());
            }
            _ => wreck(&workspace),
        }
        if local == "damaged" {
            fs::write(workspace.join("journal.sqlite3"), [0xA5; 8192]).unwrap();
        }
        if in_backup == "damaged" {
            fs::write(old.backup.join("journal.sqlite3"), b"broken").unwrap();
        }

        let job = Uuid::new_v4();
        let app = old.app();
        let done = restore(&app, job, &json!(old.backup), &old.folder);
        assert_eq!(done["phase"], "done", "{name}: {done}");
        assert_eq!(done["receipt"]["replaced"], true, "{name}: {done}");
        assert_eq!(done["receipt"]["journal"], result, "{name}: {done}");
        open_restored(&app, &done["receipt"]);
        assert_eq!(story_count(&app), 1, "{name}");
        let journey = app.call("jour_milestone_list", json!({ "filter": "personal" }));
        match source {
            Source::Machine => assert_eq!(read_journey(&app), latest, "{name}"),
            Source::Backup => assert_eq!(read_journey(&app), old.journey, "{name}"),
            Source::Nowhere => assert_eq!(journey["milestones"], json!([]), "{name}"),
        }
        drop(app);

        let app = old.app();
        let again = app.call("vault_job_status", json!({ "job_id": job }));
        assert_eq!(again["receipt"]["journal"], result, "{name}: {again}");
    }
}

// P-G11 bất biến 5 cùng P-G65 ca 11: thiết lập «Ghi hoạt động» đang dùng trên máy thắng lựa chọn tắt cũ mà nhật ký
// của gói còn nhớ.
#[test]
fn a_replaced_vault_keeps_the_current_recording_choice() {
    for (in_backup, after, expected) in [
        (json!(false), Value::Null, true),
        (json!(false), json!(true), true),
        (Value::Null, json!(false), false),
        (json!(false), json!(false), false),
    ] {
        let name = format!("{in_backup} -> {after}");
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Kho cũ");
        fs::create_dir(&folder).unwrap();
        let data = root.path().join("old");
        let app = Harness::with_picker(&data, Some(folder.clone()));
        let opened = app.open_vault();
        let written = app.create_story(1);
        app.type_twice_in_one_save(&written.docs[0]);
        let target = json!({ "kind": "story", "id": written.id });
        let choose = |value: &Value| {
            app.call(
                "cfg_local_set",
                json!({ "op_id": Uuid::new_v4(), "key": "journal.enabled", "target": target,
                        "value": value }),
            );
        };
        choose(&in_backup);
        let receipt = back_up(&app, &folder);
        choose(&after);
        drop(app);
        wreck(
            &data
                .join("vaults")
                .join(opened["vault_id"].as_str().unwrap()),
        );

        let app = Harness::with_picker(&data, None);
        let done = restore(&app, Uuid::new_v4(), &receipt["directory"], &folder);
        assert_eq!(done["receipt"]["replaced"], true, "{name}: {done}");
        assert_eq!(done["receipt"]["settings_lost"], false, "{name}: {done}");
        open_restored(&app, &done["receipt"]);
        let enabled = app.call(
            "cfg_local_get",
            json!({ "key": "journal.enabled", "target": target }),
        );
        assert_eq!(enabled["value"], expected, "{name}: {enabled}");
    }
}

// Nghiệm thu P-C50, hàng 16: kho hỏng mất luôn bản chép thiết lập mà nhật ký tại máy còn thì «Ghi hoạt động» theo
// nhật ký đó; gói chỉ dùng khi nhật ký cũng mất.
#[test]
fn a_replaced_vault_without_settings_follows_the_journal_of_the_machine() {
    for (in_backup, after, journal_lost, expected) in [
        (json!(false), json!(true), false, true),
        (json!(true), json!(false), false, false),
        (json!(false), json!(false), false, false),
        (json!(false), json!(true), true, false),
    ] {
        let name = format!("{in_backup} -> {after}, journal lost: {journal_lost}");
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("Kho cũ");
        fs::create_dir(&folder).unwrap();
        let data = root.path().join("old");
        let app = Harness::with_picker(&data, Some(folder.clone()));
        let opened = app.open_vault();
        let vault_id = opened["vault_id"].as_str().unwrap();
        let written = app.create_story(1);
        app.type_twice_in_one_save(&written.docs[0]);
        let target = json!({ "kind": "story", "id": written.id });
        let choose = |value: &Value| {
            app.call(
                "cfg_local_set",
                json!({ "op_id": Uuid::new_v4(), "key": "journal.enabled", "target": target,
                        "value": value }),
            );
        };
        choose(&in_backup);
        let receipt = back_up(&app, &folder);
        choose(&after);
        // Viết tiếp ở Truyện khác: bật lại mà chưa ghi gì thì nhật ký không phân biệt được với đang tắt.
        let other = app.create_story(1);
        app.type_twice_in_one_save(&other.docs[0]);
        drop(app);
        let workspace = data.join("vaults").join(vault_id);
        wreck(&workspace);
        fs::remove_file(
            data.join("vaults.settings")
                .join(format!("{vault_id}.json")),
        )
        .unwrap();
        if journal_lost {
            fs::write(workspace.join("journal.sqlite3"), [0xA5; 8192]).unwrap();
        }

        let app = Harness::with_picker(&data, None);
        let done = restore(&app, Uuid::new_v4(), &receipt["directory"], &folder);
        assert_eq!(done["receipt"]["journal"], "restored", "{name}: {done}");
        assert_eq!(done["receipt"]["settings_lost"], true, "{name}: {done}");
        open_restored(&app, &done["receipt"]);
        let enabled = app.call(
            "cfg_local_get",
            json!({ "key": "journal.enabled", "target": target }),
        );
        assert_eq!(enabled["value"], expected, "{name}: {enabled}");
    }
}
