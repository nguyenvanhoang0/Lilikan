//! Bảng ca P-E94: lỗi sao lưu trả kèm danh sách, sự kiện sau mỗi lượt và đọc không chờ lượt chụp dài.

use lilikan_core::foundation::n1_vault::package::PackageScope;
use tauri::Listener;

use super::*;

impl Desk {
    /// Đếm sự kiện từ lúc gọi.
    pub(super) fn changes(&self) -> Arc<AtomicUsize> {
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        self.app
            ._app
            .listen_any("lilikan://backup-changed", move |event| {
                assert_eq!(event.payload(), "null");
                seen.fetch_add(1, Ordering::AcqRel);
            });
        count
    }

    fn rename_story(&self, story: &Value, title: &str) {
        let vault = self.state().session().unwrap().vault.clone();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE stories SET title = ?1 WHERE story_id = ?2",
                    rusqlite::params![title, id(story).as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }

    fn list_library(&self) -> Value {
        self.list(json!({"kind": "library"}))
    }

    fn leave(&self) {
        self.report("left_studio");
        self.wait_idle();
    }

    fn back_up(&self, scope: &Value) -> Value {
        let job = Uuid::new_v4();
        self.app
            .call("vault_backup_now", json!({"op_id": job, "scope": scope}));
        finish(&self.app, job)
    }

    /// Ghi thẳng một lỗi, cho ca mà bộ thử không tạo được bằng tệp thật trên mọi hệ điều hành.
    fn record_error(&self, scope: PackageScope, destination: &Path, code: &'static str) {
        let error: Result<(), AppError> = Err(AppError::new(code));
        let session = self.state().session().unwrap();
        session
            .automatic
            .settle(scope, destination.to_str().unwrap(), &error);
    }
}

fn story_scope(story: &Value) -> Value {
    json!({"kind": "story", "id": story})
}

#[test]
fn a_lost_drive_names_the_story_and_the_reason_on_every_listing() {
    // Ca 1, 3, 4: lỗi đi kèm mọi phạm vi, giữ cả lý do; lượt sau xong thì hết, và Truyện có giờ sao lưu.
    let (root, destination) = root_with_backup();
    let away = root.path().join("rút");
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.rename_story(&chapter.story, "Mùa gió chướng");
    assert_eq!(desk.list_story(&chapter.story)["failure"], Value::Null);
    let changes = desk.changes();
    fs::rename(&destination, &away).unwrap();
    desk.save(&chapter.target, "Chữ", "session_end");
    desk.leave();
    assert_eq!(changes.load(Ordering::Acquire), 1);
    for listed in [desk.list_library(), desk.list_story(&chapter.story)] {
        let failure = &listed["failure"];
        assert_eq!(failure["scope"], story_scope(&chapter.story), "{listed}");
        assert_eq!(failure["title"], "Mùa gió chướng");
        assert_eq!(failure["error"]["code"], "io.unreadable");
        let detail = failure["error"]["detail"].as_str().unwrap();
        // Chỉ Windows phân biệt được ổ rút (mã Win32, P-A23). Ở đây cần thấy lý do của lõi đi nguyên ra ngoài.
        let reason = if cfg!(windows) {
            "target_lost"
        } else {
            "unclassified"
        };
        assert_eq!(
            serde_json::from_str::<Value>(detail).unwrap()["reason"],
            reason
        );
    }

    fs::rename(&away, &destination).unwrap();
    assert_ne!(desk.list_story(&chapter.story)["failure"], Value::Null);
    desk.save(&chapter.target, "Chữ nữa", "session_end");
    desk.leave();
    // Hai phạm vi: Truyện, rồi gói Toàn Thư viện đầu tiên (P-A92).
    assert_eq!(changes.load(Ordering::Acquire), 3);
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["failure"], Value::Null);
    assert_eq!(listed["generations"].as_array().unwrap().len(), 1);
}

#[test]
fn a_failure_of_another_story_leaves_the_written_one_dated() {
    // Ca 2: nơi lưu còn đọc được, chỉ thư mục của một Truyện hỏng.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let (broken, written) = (desk.chapter(), desk.chapter());
    desk.save(&broken.target, "Chữ", "session_end");
    desk.save(&written.target, "Chữ", "session_end");
    desk.leave();
    let listed = desk.list_story(&broken.story);
    let folder = Path::new(listed["generations"][0]["directory"].as_str().unwrap())
        .parent()
        .unwrap();
    fs::remove_dir_all(folder).unwrap();
    fs::write(folder, "chặn").unwrap();
    desk.save(&broken.target, "Chữ mới", "session_end");
    desk.save(&written.target, "Chữ mới", "session_end");
    desk.leave();
    let listed = desk.list_story(&written.story);
    assert_eq!(listed["failure"]["scope"], story_scope(&broken.story));
    assert_eq!(listed["state"], "up_to_date");
    assert_eq!(listed["generations"].as_array().unwrap().len(), 2);
}

#[test]
fn a_paused_vault_or_no_destination_is_not_a_failure() {
    // Ca 8. Thư mục kho trở lại thì lỗi đã biết hiện lại. Nơi lưu riêng không bị thư mục kho che lỗi (P-E90, ca 8b).
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let failure = || desk.list_library()["failure"].clone();
    assert_eq!(failure(), Value::Null);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    desk.leave();
    let listed = desk.list_story(&chapter.story);
    let blocked = Path::new(listed["generations"][0]["directory"].as_str().unwrap())
        .parent()
        .unwrap();
    fs::remove_dir_all(blocked).unwrap();
    fs::write(blocked, "chặn").unwrap();
    desk.save(&chapter.target, "Chữ mới", "session_end");
    desk.leave();
    assert_ne!(failure(), Value::Null);
    let (folder, away) = (root.path().join("vault"), root.path().join("kho rút"));
    fs::rename(&folder, &away).unwrap();
    assert_eq!(failure(), Value::Null);
    fs::rename(&away, &folder).unwrap();
    assert_ne!(failure(), Value::Null);
}

#[test]
fn moving_a_failed_draft_drops_its_failure() {
    // Ca 10, và kề bên: lượt đang chạy của bản thảo ghi lỗi sau khi nó đã dời đi.
    for recorded_late in [false, true] {
        let (root, destination) = root_with_backup();
        let away = root.path().join("rút");
        let desk = Desk::open(root.path(), "vault");
        desk.choose(&destination);
        let story = desk.chapter();
        let draft = desk.draft();
        desk.save(&draft, "Bản thảo", "session_end");
        fs::rename(&destination, &away).unwrap();
        desk.leave();
        let listed = desk.list_library();
        assert_eq!(
            listed["failure"]["scope"],
            json!({"kind": "library_item", "id": draft["doc_id"]})
        );
        assert_eq!(listed["failure"]["title"], "Bản thảo");
        desk.app.call(
            "lib_draft_move",
            json!({"op_id": Uuid::new_v4(), "doc_id": draft["doc_id"],
                   "from_context_id": draft["context_id"], "story_id": story.story,
                   "volume_id": null}),
        );
        if recorded_late {
            let scope = PackageScope::LibraryItem(id(&draft["doc_id"]));
            desk.record_error(scope, &destination, "io.unreadable");
        }
        fs::rename(&away, &destination).unwrap();
        // Trước mọi lượt mới: lượt Toàn Thư viện bên dưới cũng xóa lỗi của bản thảo nên che mất phép kiểm này.
        assert_eq!(desk.list_library()["failure"], Value::Null);
        desk.save(&story.target, "Chữ", "session_end");
        desk.leave();
        let listed = desk.list_story(&story.story);
        assert_eq!(listed["failure"], Value::Null, "{listed}");
        assert_eq!(listed["state"], "up_to_date");
        assert_ne!(desk.list_library()["state"], "failed");
    }
}

#[test]
fn the_library_row_names_its_own_failure_before_a_draft() {
    // Mục Nên sửa của #1322: lỗi cũ của bản thảo che lỗi mới của chính Toàn Thư viện.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    let draft = desk.draft();
    let item = PackageScope::LibraryItem(id(&draft["doc_id"]));
    desk.record_error(item, &destination, "io.unreadable");
    let failure = |listed: Value| listed["failure"].clone();
    assert_eq!(
        failure(desk.list_library())["scope"]["kind"],
        "library_item"
    );
    desk.record_error(PackageScope::Library, &destination, "io.disk_full");
    let library = failure(desk.list_library());
    assert_eq!(library["scope"]["kind"], "library");
    assert_eq!(library["error"]["code"], "io.disk_full");
    // Dòng khác vẫn nhận lỗi đầu tiên (P-E94).
    assert_eq!(
        failure(desk.list_story(&chapter.story))["scope"]["kind"],
        "library_item"
    );
    // Truyện lỗi trước thì vẫn được nêu tên trước.
    let story = PackageScope::Story(id(&chapter.story));
    for scope in [item, PackageScope::Library] {
        desk.state().session().unwrap().automatic.settle(
            scope,
            destination.to_str().unwrap(),
            &Ok(()),
        );
    }
    desk.record_error(story, &destination, "io.unreadable");
    desk.record_error(PackageScope::Library, &destination, "io.disk_full");
    assert_eq!(failure(desk.list_library())["scope"]["kind"], "story");
}

#[test]
fn a_manual_backup_reports_its_end_and_its_failure() {
    // Ca 13: xong hay lỗi đều báo, và lỗi còn hiện sau khi rời Cài đặt.
    let (root, destination) = root_with_backup();
    let away = root.path().join("rút");
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "auto");
    let scope = story_scope(&chapter.story);
    let changes = desk.changes();
    assert_eq!(desk.back_up(&scope)["phase"], "done");
    assert_eq!(changes.load(Ordering::Acquire), 1);
    assert_eq!(desk.list_story(&chapter.story)["failure"], Value::Null);

    fs::rename(&destination, &away).unwrap();
    assert_eq!(desk.back_up(&scope)["phase"], "failed");
    assert_eq!(changes.load(Ordering::Acquire), 2);
    let failure = || desk.list_story(&chapter.story)["failure"].clone();
    assert_eq!(failure()["scope"], scope);

    fs::rename(&away, &destination).unwrap();
    assert_eq!(desk.back_up(&scope)["phase"], "done");
    assert_eq!(failure(), Value::Null);

    // Nơi lưu khác mà tác giả chỉ thử một lần không thành lỗi của nơi đang dùng.
    let job = Uuid::new_v4();
    desk.app.call(
        "vault_backup_now",
        json!({"op_id": job, "scope": scope, "destination": root.path().join("mất")}),
    );
    assert_eq!(finish(&desk.app, job)["phase"], "failed");
    assert_eq!(failure(), Value::Null);
}

#[test]
fn a_full_disk_stays_reported_after_the_drive_is_pulled() {
    // Ca 14: lỗi nay (`io.unreadable`) khác lỗi đã nhớ (`io.disk_full`).
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    let scope = PackageScope::Story(id(&chapter.story));
    desk.record_error(scope, &destination, "io.disk_full");
    fs::rename(&destination, root.path().join("rút")).unwrap();
    for listed in [desk.list_library(), desk.list_story(&chapter.story)] {
        assert_eq!(listed["failure"]["error"]["code"], "io.disk_full");
        assert_eq!(listed["generations"], json!([]));
    }
}

#[test]
fn a_story_listing_does_not_wait_for_the_library_capture() {
    // Ca 15: app đang tự chụp Toàn Thư viện, thẻ của Truyện vẫn mở được.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    let held = desk.codec.hold_next_library();
    desk.report("left_studio");
    held.entered();
    // Lượt bị giữ tự hỏng sau `WAIT`: lệnh này mà chờ nó thì Toàn Thư viện bên dưới không còn «up_to_date».
    let listed = desk.list_story(&chapter.story);
    held.release();
    desk.wait_idle();
    assert_eq!(desk.list_library()["state"], "up_to_date");
    assert_eq!(listed["state"], "up_to_date");
    assert_eq!(listed["generations"].as_array().unwrap().len(), 1);
}

#[test]
fn a_library_failure_has_no_title_and_is_announced() {
    // Lỗi của gói Toàn Thư viện tự động (P-A92) đi cùng đường; gói của Truyện vẫn xong.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    *desk.codec.library_error.lock().unwrap() = Some("io.disk_full");
    let changes = desk.changes();
    desk.leave();
    assert_eq!(changes.load(Ordering::Acquire), 2);
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["state"], "up_to_date");
    let failure = &listed["failure"];
    assert_eq!(failure["scope"]["kind"], "library");
    assert_eq!(failure["title"], "");
    assert_eq!(failure["error"]["code"], "io.disk_full");
}

// P-G59 ca 10: tạo bù 3 Truyện mà chỉ một Truyện có chữ mới thì chỉ Truyện đó và Toàn Thư viện báo.
#[test]
fn a_scope_without_anything_new_is_not_announced() {
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapters = [desk.chapter(), desk.chapter(), desk.chapter()];
    for chapter in &chapters {
        desk.save(&chapter.target, "Chữ", "session_end");
    }
    let changes = desk.changes();
    desk.leave();
    assert_eq!(changes.swap(0, Ordering::AcqRel), 4);

    desk.save(&chapters[1].target, "Thêm chữ", "session_end");
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(changes.swap(0, Ordering::AcqRel), 1);
    // Các Truyện kia đã được so, không phải bị bỏ qua.
    for chapter in &chapters {
        assert_eq!(desk.list_story(&chapter.story)["state"], "up_to_date");
    }
    desk.leave();
    assert_eq!(changes.load(Ordering::Acquire), 0);
}

// P-G59 ca 10, 10b: cùng một lỗi lặp lại thì không báo lần hai. Lượt sau dùng lại bản cũ vẫn báo, để dòng lỗi
// mất ngay.
#[test]
fn a_failure_is_announced_when_it_appears_and_when_it_goes() {
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    desk.leave();
    let scope = PackageScope::Story(id(&chapter.story));
    desk.record_error(scope, &destination, "io.disk_full");
    assert_eq!(desk.list_story(&chapter.story)["state"], "failed");

    let changes = desk.changes();
    let before = desk.list_story(&chapter.story)["generations"].clone();
    let session = desk.state().session().unwrap();
    session
        .automatic
        .note_session_end(serde_json::from_value(chapter.target.clone()).unwrap());
    desk.leave();
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["generations"], before);
    assert_eq!(listed["failure"], Value::Null);
    assert_eq!(changes.load(Ordering::Acquire), 1);

    let settle = |code: &'static str| {
        let result: Result<(), _> = Err(AppError::new(code));
        let automatic = &session.automatic;
        automatic.settle(scope, destination.to_str().unwrap(), &result)
    };
    assert!(settle("io.disk_full"));
    assert!(!settle("io.disk_full"));
    assert!(settle("io.permission"));
}

// P-G59 ca 1, 3: danh sách nêu riêng bản cũ không dùng được, không để lẫn vào `generations`.
#[test]
fn the_listing_names_an_old_package_that_cannot_be_used() {
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    let scope = story_scope(&chapter.story);
    for text in ["Một", "Hai"] {
        desk.save(&chapter.target, text, "auto");
        assert_eq!(desk.back_up(&scope)["phase"], "done");
    }
    let listed = desk.list_story(&chapter.story);
    let old = &listed["generations"][0];
    assert_eq!(old["checked"], true);
    let folder = Path::new(old["directory"].as_str().unwrap());
    fs::write(folder.join("package").join("manifest.json"), "{}").unwrap();

    let damaged = desk.list_story(&chapter.story);
    assert_eq!(damaged["generations"], json!([listed["generations"][1]]));
    assert_eq!(
        damaged["unreadable"],
        json!([{"number": 1, "published_utc_ms": old["published_utc_ms"], "reason": "invalid"}])
    );
    assert_eq!(desk.list_library()["unreadable"], json!([]));
}

// P-G59 ca 11: gói hỏng nội dung sau lần kiểm cuối vẫn có trong danh sách, vì danh sách chỉ đọc kê khai. Phục hồi
// từ gói đó vẫn kiểm đủ trước, nên từ chối và không để lại kho nào.
#[test]
fn restoring_still_checks_a_package_the_listing_did_not() {
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    desk.chapter();
    assert_eq!(desk.back_up(&json!({"kind": "library"}))["phase"], "done");
    let listed = desk.list_library();
    let package =
        Path::new(listed["generations"][0]["directory"].as_str().unwrap()).join("package");
    let manifest: Value =
        serde_json::from_slice(&fs::read(package.join("manifest.json")).unwrap()).unwrap();
    let records = manifest["files"][0]["path"].as_str().unwrap();
    fs::write(package.join(records), "{}\n").unwrap();
    assert_eq!(desk.list_library()["generations"], listed["generations"]);

    let target = root.path().join("phục hồi");
    let directory = &listed["generations"][0]["directory"];
    let failed =
        crate::tests::vault_discovery::restore(&desk.app, Uuid::new_v4(), directory, &target);
    assert_eq!(failed["phase"], "failed", "{failed}");
    assert_eq!(failed["error"]["code"], "io.unreadable");
    assert!(!target.exists());
}
