//! Bảng ca P-E75: chưa chọn nơi lưu riêng thì thư mục kho là nơi lưu.

use super::*;

impl Desk {
    fn list_library_backup(&self) -> Value {
        self.list(json!({"kind": "library"}))
    }

    /// Gỡ nơi lưu riêng, như «Dùng thư mục kho» ở Cài đặt.
    fn follow_vault(&self) {
        self.choose(Path::new(""));
    }

    fn write_and_leave(&self) -> Chapter {
        let chapter = self.chapter();
        self.save(&chapter.target, "Chữ", "session_end");
        self.report("left_studio");
        self.wait_idle();
        chapter
    }

    fn destination_setting(&self) -> Value {
        self.app.call(
            "cfg_local_get",
            json!({"key": "backup.destination", "target": null}),
        )["value"]
            .clone()
    }
}

fn paths(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(paths(&path));
        } else {
            found.push(path);
        }
    }
    found.sort();
    found
}

/// Mọi tệp dưới `folder`, kèm nội dung.
fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    paths(folder)
        .into_iter()
        .map(|path| (path.clone(), fs::read(&path).unwrap()))
        .collect()
}

#[test]
fn a_new_vault_backs_up_into_its_own_folder() {
    // Ca 1, 10: không chọn gì mà có thế hệ trong thư mục kho; danh sách nói nơi lưu đang theo thư mục kho.
    let (root, _) = root_with_backup();
    let vault = root.path().join("vault");
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    assert!(!desk.report("left_studio"));
    desk.wait_idle();
    assert_eq!(
        desk.published(),
        [(id(&chapter.story), "session_end".into())]
    );
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["state"], "up_to_date", "{listed}");
    assert_eq!(listed["destination"], json!(vault));
    assert_eq!(listed["follows_vault"], true);
    assert_eq!(listed["unavailable"], Value::Null);
    let package = PathBuf::from(listed["generations"][0]["directory"].as_str().unwrap());
    assert!(package.starts_with(vault.canonicalize().unwrap().join("backup")));
    // Bất biến 1: không ghi đường dẫn vào thiết lập.
    assert_eq!(desk.destination_setting(), "");
}

#[test]
fn an_older_vault_catches_up_into_its_folder_on_opening() {
    // Ca 2.
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "auto");
    assert!(!desk.report("opened"));
    desk.wait_idle();
    assert_eq!(desk.published(), [(id(&chapter.story), "catch_up".into())]);
}

#[test]
fn a_manual_backup_uses_the_vault_folder_without_asking() {
    // Ca 1: hộp chọn của bộ thử trả rỗng, nên mở hộp là lượt bị hủy.
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let job = Uuid::new_v4();
    let accepted = desk.app.call(
        "vault_backup_now",
        json!({"op_id": job, "scope": {"kind": "library"}}),
    );
    assert_eq!(accepted["status"], "accepted");
    assert_eq!(finish(&desk.app, job)["phase"], "done");
    assert!(root.path().join("vault/backup").is_dir());
    assert_eq!(desk.destination_setting(), "");
}

#[test]
fn a_chosen_destination_is_the_only_one_until_it_is_dropped() {
    // Ca 3, 8.
    let (root, destination) = root_with_backup();
    let vault = root.path().join("vault");
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.write_and_leave();
    assert!(destination.join("backup").is_dir());
    assert!(!vault.join("backup").exists());
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["destination"], json!(destination));
    assert_eq!(listed["follows_vault"], false);

    desk.follow_vault();
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["destination"], json!(vault));
    assert_eq!(listed["follows_vault"], true);
    assert_eq!(listed["generations"], json!([]));
    // Đổi nơi lưu không tạo bù ngay, chờ lần rời trang viết kế tiếp.
    assert!(!vault.join("backup").exists());
    desk.write_and_leave();
    assert!(vault.join("backup").is_dir());
}

#[test]
fn a_synced_vault_folder_is_never_written() {
    // Ca 4: không ghi, nói đúng lý do, và «Sao lưu ngay» mở hộp chọn (ở đây hộp trả rỗng nên lượt bị hủy).
    for name in ["OneDrive", "Dropbox"] {
        let (root, _) = root_with_backup();
        let desk = Desk::open(root.path(), name);
        let chapter = desk.chapter();
        desk.save(&chapter.target, "Chữ", "session_end");
        assert!(desk.report("left_studio"));
        desk.wait_idle();
        assert!(!root.path().join(name).join("backup").exists());
        let listed = desk.list_library_backup();
        assert_eq!(listed["destination"], Value::Null, "{listed}");
        assert_eq!(listed["follows_vault"], false);
        assert_eq!(listed["unavailable"], "synced");
        assert_eq!(listed["state"], "pending");
        let picked = desk.app.call(
            "vault_backup_now",
            json!({"op_id": Uuid::new_v4(), "scope": {"kind": "library"}}),
        );
        assert_eq!(picked["status"], "cancelled");
    }
}

#[test]
fn a_missing_vault_folder_pauses_the_backups_it_would_hold() {
    // Ca 5, và kho ở nơi đồng bộ mà đang mất thì cũng theo ca 5: tạm dừng, không lỗi, không nhắc chọn nơi lưu.
    for name in ["vault", "Dropbox"] {
        let (root, _) = root_with_backup();
        let (folder, away) = (root.path().join(name), root.path().join("rút"));
        let desk = Desk::open(root.path(), name);
        let chapter = desk.chapter();
        desk.save(&chapter.target, "Chữ", "session_end");
        fs::rename(&folder, &away).unwrap();
        assert!(!desk.report("left_studio"));
        desk.wait_idle();
        let listed = desk.list_story(&chapter.story);
        assert_eq!(listed["state"], "pending", "{listed}");
        assert_eq!(listed["failure"], Value::Null);
        assert_eq!(listed["generations"], json!([]));
        assert_eq!(listed["destination"], json!(folder));
        assert_eq!(listed["follows_vault"], true);
        assert_eq!(listed["unavailable"], "missing");
        assert!(!folder.exists());
        if name == "vault" {
            fs::rename(&away, &folder).unwrap();
            desk.report("left_studio");
            desk.wait_idle();
            assert_eq!(desk.policies(), ["session_end"]);
        }
    }
}

#[test]
fn a_vault_folder_lost_during_a_backup_leaves_the_scope_waiting() {
    // Ca 5: thư mục mất giữa lượt chụp cũng là tạm dừng. Có lại thì lượt sau chạy, không còn dấu lỗi.
    let (root, _) = root_with_backup();
    let (folder, away) = (root.path().join("vault"), root.path().join("rút"));
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    let held = desk.codec.hold_next();
    desk.report("left_studio");
    held.entered();
    fs::rename(&folder, &away).unwrap();
    held.release();
    desk.wait_idle();
    assert!(!folder.exists());
    fs::rename(&away, &folder).unwrap();
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["state"], "pending", "{listed}");
    assert_eq!(listed["failure"], Value::Null);
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.list_story(&chapter.story)["state"], "up_to_date");
}

#[test]
fn a_manual_library_backup_waits_when_the_vault_folder_is_lost() {
    // Nghiệm thu P-F71 hàng 4: lượt tay của cả Thư viện, thư mục kho mất giữa chừng là tạm dừng, không ghi lỗi.
    let (root, _) = root_with_backup();
    let (folder, away) = (root.path().join("vault"), root.path().join("rút"));
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "auto");
    let held = desk.codec.hold_next_library();
    let job = desk.back_up_now(json!({"kind": "library"}));
    held.entered();
    fs::rename(&folder, &away).unwrap();
    held.release();
    assert_eq!(finish(&desk.app, job)["phase"], "failed");
    for back in [false, true] {
        if back {
            fs::rename(&away, &folder).unwrap();
        }
        let listed = desk.list_library_backup();
        assert_eq!(listed["state"], "pending", "{listed}");
        assert_eq!(listed["failure"], Value::Null);
        assert_eq!(listed["follows_vault"], true);
    }
}

#[test]
fn a_full_disk_in_the_vault_folder_keeps_its_reason() {
    // Nghiệm thu P-F71 hàng 4: thư mục kho còn đó mà ổ đầy là lỗi thật, không phải tạm dừng.
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "auto");
    *desk.codec.library_error.lock().unwrap() = Some("io.disk_full");
    let job = desk.back_up_now(json!({"kind": "library"}));
    let ended = finish(&desk.app, job);
    assert_eq!(ended["phase"], "failed");
    assert_eq!(ended["error"]["code"], "io.disk_full");
    let listed = desk.list_library_backup();
    assert_eq!(listed["state"], "failed", "{listed}");
    assert_eq!(listed["failure"]["error"]["code"], "io.disk_full");
    assert_eq!(listed["unavailable"], Value::Null);
    assert_eq!(listed["follows_vault"], true);
}

#[test]
fn a_chosen_destination_still_tells_whether_the_vault_folder_could_be_used() {
    // Nghiệm thu P-F71 hàng 2: `unavailable` nói về nơi đang dùng, `vault_folder_unavailable` về thư mục kho.
    for (name, expected) in [
        ("vault", Value::Null),
        ("OneDrive", json!("synced")),
        ("Dropbox", json!("synced")),
    ] {
        let (root, destination) = root_with_backup();
        let desk = Desk::open(root.path(), name);
        let listed = desk.list_library_backup();
        assert_eq!(listed["vault_folder_unavailable"], expected, "{listed}");
        assert_eq!(listed["unavailable"], expected);

        desk.choose(&destination);
        let listed = desk.list_library_backup();
        assert_eq!(listed["vault_folder_unavailable"], expected, "{listed}");
        assert_eq!(listed["unavailable"], Value::Null);
        assert_eq!(listed["destination"], json!(destination));

        // Thư mục đang mất thì xét trước nơi đồng bộ, như khi theo thư mục kho.
        fs::rename(root.path().join(name), root.path().join("rút")).unwrap();
        let listed = desk.list_library_backup();
        assert_eq!(listed["vault_folder_unavailable"], "missing", "{listed}");
        assert_eq!(listed["unavailable"], Value::Null);
        assert_eq!(listed["follows_vault"], false);
    }
}

#[test]
fn the_authors_own_files_in_the_vault_folder_are_untouched() {
    // Ca 6: kể cả tệp trong một thư mục `backup` có sẵn của tác giả.
    let (root, _) = root_with_backup();
    let vault = root.path().join("vault");
    for folder in ["Tư liệu", "backup/Ảnh cũ"] {
        fs::create_dir_all(vault.join(folder)).unwrap();
    }
    for file in [
        "Bản nháp.docx",
        "Tư liệu/a.txt",
        "backup/ghi chú.txt",
        "backup/Ảnh cũ/b.png",
    ] {
        fs::write(vault.join(file), file).unwrap();
    }
    let before = files(&vault);
    let desk = Desk::open(root.path(), "vault");
    // Quá số thế hệ giữ lại, để lượt dọn cũng chạy qua thư mục này.
    let chapter = desk.chapter();
    for text in ["1", "2", "3", "4", "5", "6", "7"] {
        desk.save(&chapter.target, text, "session_end");
        desk.report("left_studio");
        desk.wait_idle();
    }
    let after = files(&vault);
    assert!(after.len() > before.len());
    for file in before {
        assert!(after.contains(&file), "{:?}", file.0);
    }
    // Bất biến 3: ngoài phần có sẵn, chỉ thêm trong `backup/`.
    for (path, _) in after {
        let inside = path.strip_prefix(&vault).unwrap();
        assert!(
            inside.starts_with("backup")
                || inside.starts_with("Tư liệu")
                || inside == Path::new("Bản nháp.docx"),
            "{inside:?}"
        );
    }
}

#[test]
fn a_file_named_backup_fails_the_listing_and_stays_whole() {
    // Ca 9, 11: mở Cài đặt trước lượt tự động đầu tiên vẫn biết nơi lưu và lý do. Có gửi nơi lưu thì trả lỗi.
    let (root, _) = root_with_backup();
    let vault = root.path().join("vault");
    fs::create_dir(&vault).unwrap();
    fs::write(vault.join("backup"), "của tác giả").unwrap();
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["state"], "failed", "{listed}");
    assert_eq!(listed["destination"], json!(vault));
    assert_eq!(listed["failure"]["scope"]["id"], chapter.story);
    assert_eq!(listed["failure"]["error"]["code"], "io.unreadable");
    let sent = json!({"scope": {"kind": "library"}, "destination": vault});
    assert_eq!(
        desk.app.invoke("vault_backup_list", sent).unwrap_err()["code"],
        "io.unreadable"
    );
    desk.save(&chapter.target, "Chữ", "session_end");
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.list_story(&chapter.story)["state"], "failed");
    assert_eq!(
        fs::read_to_string(vault.join("backup")).unwrap(),
        "của tác giả"
    );
}

#[test]
fn a_vault_without_a_folder_has_no_destination() {
    // Ca 12: `vault_folder` trống thì như chưa có nơi lưu.
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let chapter = desk.chapter();
    desk.save(&chapter.target, "Chữ", "session_end");
    // Chỉ tìm theo tên: Windows khóa tệp SQLite đang mở nên không đọc được nội dung.
    let database = paths(&root.path().join("data"))
        .into_iter()
        .find(|path| path.ends_with("workspace.sqlite3"))
        .unwrap();
    Connection::open(database)
        .unwrap()
        .execute("UPDATE vault_info SET vault_folder = NULL", [])
        .unwrap();
    assert!(desk.report("left_studio"));
    let listed = desk.list_library_backup();
    assert_eq!(listed["destination"], Value::Null, "{listed}");
    assert_eq!(listed["follows_vault"], false);
    assert_eq!(listed["unavailable"], "no_folder");
    assert_eq!(listed["vault_folder_unavailable"], "no_folder");
}

#[test]
fn drives_are_compared_only_when_both_are_known() {
    // Ca 7: chỉ khẳng định khi biết chắc cùng ổ. Đường dẫn không phân giải được thì không rõ.
    use crate::backup::manual::same_drive;
    let (root, destination) = root_with_backup();
    let missing = root.path().join("mất");
    assert_eq!(same_drive(root.path(), &missing), None);
    #[cfg(windows)]
    {
        assert_eq!(same_drive(root.path(), &destination), Some(true));
        // Ổ hệ thống và thư mục tạm có thể khác ổ trên máy CI, nên so ổ hệ thống với chính nó, khác hoa thường.
        let system = std::env::var("SystemDrive").unwrap();
        let root_of = |drive: String| PathBuf::from(format!("{drive}\\"));
        assert_eq!(
            same_drive(
                &root_of(system.to_lowercase()),
                &root_of(system.to_uppercase())
            ),
            Some(true)
        );
    }
    #[cfg(not(windows))]
    assert_eq!(same_drive(root.path(), &destination), None);
}

// P-G59 ca 10, kề bên: vừa hết tạm dừng thì phải báo, kể cả khi lượt chạy tiếp chỉ dùng lại bản cũ.
#[test]
fn resuming_after_a_pause_is_announced_even_without_a_new_package() {
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let folder = root.path().join("vault");
    desk.follow_vault();
    let chapter = desk.write_and_leave();
    let before = desk.list_story(&chapter.story)["generations"].clone();
    assert_eq!(before.as_array().unwrap().len(), 1);

    // Mốc của kho tăng mà Truyện không đổi, nên lượt kế chụp để so.
    let session = desk.state().session().unwrap();
    session
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE workspace_marks SET commit_seq = commit_seq + 1", [])?;
            Ok(())
        })
        .unwrap();
    session
        .automatic
        .note_session_end(serde_json::from_value(chapter.target.clone()).unwrap());
    let held = desk.codec.hold_next();
    desk.report("left_studio");
    held.entered();
    let away = root.path().join("rút");
    fs::rename(&folder, &away).unwrap();
    held.release();
    desk.wait_idle();

    fs::rename(&away, &folder).unwrap();
    let changes = desk.changes();
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.list_story(&chapter.story)["generations"], before);
    assert_eq!(changes.load(Ordering::Acquire), 1);
}
