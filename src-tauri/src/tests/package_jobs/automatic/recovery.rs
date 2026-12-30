//! Bảng ca P-E90 qua IPC: nối lại hoặc dựng lại thư mục kho rồi sao lưu chạy tiếp ngay trong phiên.

use super::*;

/// Kho đã sao lưu một Truyện vào thư mục của chính nó.
struct Vault {
    root: tempfile::TempDir,
    folder: PathBuf,
}

impl Vault {
    fn new() -> (Self, Desk, Chapter) {
        let (root, _) = root_with_backup();
        let folder = root.path().join("vault");
        let desk = Desk::open(root.path(), "vault");
        let chapter = desk.chapter();
        desk.write(&chapter, "Chữ");
        assert!(folder.join("backup").is_dir());
        (Self { root, folder }, desk, chapter)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn registry(&self) -> Vec<u8> {
        fs::read(self.path("data").join("vaults.json")).unwrap()
    }

    fn registered_folder(&self) -> Value {
        let file: Value = serde_json::from_slice(&self.registry()).unwrap();
        file["vaults"][0]["folder"].clone()
    }

    fn launch(&self) -> Desk {
        let desk = Desk {
            app: Harness::start(AppState::new(
                self.path("data"),
                Box::new(|| panic!("The picker opened by itself")),
                None,
            )),
            codec: Arc::default(),
        };
        desk.app.open_vault();
        desk
    }
}

impl Desk {
    fn write(&self, chapter: &Chapter, text: &str) {
        self.save(&chapter.target, text, "session_end");
        self.report("left_studio");
        self.wait_idle();
    }

    /// Số thế hệ kho đã ghi nhận, kể cả thế hệ do lượt dựng lại tạo.
    fn generations(&self) -> i64 {
        let vault = self.state().session().unwrap().vault.clone();
        vault
            .read(DbFile::Workspace, |db| {
                Ok(
                    db.query_row("SELECT count(*) FROM backup_publications", [], |row| {
                        row.get(0)
                    })?,
                )
            })
            .unwrap()
    }

    fn library(&self) -> Value {
        self.list(json!({"kind": "library"}))
    }

    fn folder_exists(&self) -> bool {
        self.app.call("vault_status", json!({"path": null}))["folder_exists"]
            .as_bool()
            .unwrap()
    }

    fn relink(&self, folder: &Path) -> Value {
        let job = Uuid::new_v4();
        self.app.call(
            "vault_folder_relink",
            json!({"op_id": job, "vault_folder": folder}),
        );
        finish(&self.app, job)
    }

    fn rebuild(&self, folder: &Path) -> Value {
        let job = Uuid::new_v4();
        self.app.call(
            "vault_rebuild_folder",
            json!({"op_id": job, "destination": folder, "policy_version": 1, "config_version": 1}),
        );
        finish(&self.app, job)
    }

    /// «Sao lưu ngay». Trang Cài đặt gửi kèm nơi lưu đang hiện; không gửi thì lệnh tự tìm.
    fn back_up_by_hand(&self, scope: &Value, destination: Option<&Path>) -> Value {
        let job = Uuid::new_v4();
        self.app.call(
            "vault_backup_now",
            json!({"op_id": job, "scope": scope, "destination": destination}),
        );
        finish(&self.app, job)
    }

    /// Như giao diện sau khi nối xong: báo như lúc vừa mở rồi đọc nơi lưu.
    fn assert_backs_up_into(&self, folder: &Path, chapter: &Chapter, before: i64) {
        self.report("opened");
        self.wait_idle();
        assert!(self.generations() > before, "no backup ran");
        let listed = self.list_story(&chapter.story);
        assert_eq!(listed["destination"], json!(folder));
        assert_eq!(listed["unavailable"], Value::Null);
        assert_eq!(listed["state"], "up_to_date", "{listed}");
    }
}

#[test]
fn a_moved_folder_is_relinked_and_backed_up_without_reopening() {
    // Ca 1 (mất trước khi mở app), ca 2 (mất khi app đang mở), ca 3 (chỉ có gói Truyện).
    for reopened in [true, false] {
        let (vault, mut desk, chapter) = Vault::new();
        let moved = vault.path("moved");
        // Chỉ để lại gói Truyện.
        for entry in fs::read_dir(vault.folder.join("backup")).unwrap() {
            let _ = fs::remove_dir_all(entry.unwrap().path().join("library"));
        }
        if reopened {
            drop(desk);
            fs::rename(&vault.folder, &moved).unwrap();
            desk = vault.launch();
        } else {
            desk.report("opened");
            desk.wait_idle();
            fs::rename(&vault.folder, &moved).unwrap();
        }
        desk.write(&chapter, "Viết khi thư mục vắng");
        assert!(!desk.folder_exists());
        assert_eq!(desk.library()["unavailable"], "missing");
        let before = desk.generations();

        let done = desk.relink(&moved);
        assert_eq!(done["phase"], "done", "{done}");
        assert_eq!(done["receipt"]["vault_folder"], json!(moved));
        assert_eq!(vault.registered_folder(), json!(moved));
        assert!(desk.folder_exists());
        desk.assert_backs_up_into(&moved, &chapter, before);
        assert!(!vault.folder.exists());
    }
}

#[test]
fn an_unsuitable_folder_is_refused_and_nothing_is_written() {
    // Ca 4, bất biến 1, 3: thư mục của kho khác (kể cả còn trống), thư mục chưa có bản sao lưu.
    let (vault, desk, _) = Vault::new();
    let other = vault.path("other");
    desk.switch(&other);
    let story = desk.chapter();
    desk.write(&story, "Kho khác");
    let unused = vault.path("unused");
    desk.switch(&unused);
    desk.switch(&vault.folder);
    let empty = vault.path("empty");
    fs::create_dir(&empty).unwrap();
    fs::remove_dir_all(&vault.folder).unwrap();
    let registry = vault.registry();

    let refused = |status: Value, code: &str, reason: Value| {
        assert_eq!(status["error"]["code"], code, "{status}");
        assert_eq!(status["error"]["fields"][0]["reason_key"], reason);
        assert_eq!(vault.registry(), registry);
        assert!(!desk.folder_exists());
    };
    refused(desk.relink(&other), "vault.id_mismatch", Value::Null);
    refused(desk.relink(&empty), "io.unreadable", json!("no_backup"));
    refused(desk.rebuild(&other), "vault.id_mismatch", Value::Null);
    refused(desk.rebuild(&unused), "vault.id_mismatch", Value::Null);
    for folder in [&empty, &unused] {
        assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
    }
}

#[test]
fn a_rebuilt_folder_becomes_the_vault_folder() {
    // Ca 5; ca 7: lượt trước dựng xong mà chưa kịp nối thì lượt sau đi thẳng tới nối.
    for interrupted in [false, true] {
        let (vault, desk, chapter) = Vault::new();
        let rebuilt = vault.path("rebuilt");
        fs::create_dir(&rebuilt).unwrap();
        if interrupted {
            // Thư mục cũ còn nên lượt này chỉ dựng: đúng trạng thái đĩa của lượt bị ngắt trước khi nối.
            assert_eq!(desk.rebuild(&rebuilt)["phase"], "done");
        }
        fs::remove_dir_all(&vault.folder).unwrap();
        let done = desk.rebuild(&rebuilt);
        assert_eq!(done["phase"], "done", "{done}");
        assert_eq!(done["receipt"]["vault_folder"], json!(rebuilt));
        assert_eq!(vault.registered_folder(), json!(rebuilt));
        assert!(desk.folder_exists());
        // Đúng một gói của lượt dựng, dù có lượt trước hay không.
        let listed = desk.library();
        assert_eq!(listed["generations"].as_array().unwrap().len(), 1);
        let before = desk.generations();
        desk.assert_backs_up_into(&rebuilt, &chapter, before);
    }
}

#[test]
fn a_folder_rebuilt_at_its_old_path_is_connected() {
    // Ca 5 ở đúng đường dẫn cũ: tác giả tạo lại thư mục trống trong hộp chọn nên trạng thái kho coi là «còn».
    for reopened in [true, false] {
        let (vault, mut desk, chapter) = Vault::new();
        if reopened {
            drop(desk);
            fs::remove_dir_all(&vault.folder).unwrap();
            desk = vault.launch();
        } else {
            fs::remove_dir_all(&vault.folder).unwrap();
        }
        assert!(!desk.folder_exists());
        fs::create_dir(&vault.folder).unwrap();
        // Kề bên, ca 6: có tệp lạ thì vẫn từ chối.
        let note = vault.folder.join("ghi chú.txt");
        fs::write(&note, "của tác giả").unwrap();
        let refused = desk.rebuild(&vault.folder);
        assert_eq!(
            refused["error"]["fields"][0]["reason_key"], "folder_not_empty",
            "{refused}"
        );
        fs::remove_file(note).unwrap();
        // Lượt hai là bấm lại sau khi lượt đầu đã dựng xong (ca 7).
        for _ in 0..2 {
            let done = desk.rebuild(&vault.folder);
            assert_eq!(done["phase"], "done", "{done}");
            assert_eq!(done["receipt"]["vault_folder"], json!(vault.folder));
        }
        assert_eq!(vault.registered_folder(), json!(vault.folder));
        assert!(desk.folder_exists());
        let listed = desk.library();
        assert_eq!(listed["generations"].as_array().unwrap().len(), 1);
        let before = desk.generations();
        desk.assert_backs_up_into(&vault.folder, &chapter, before);
    }
}

#[test]
fn a_separate_destination_keeps_running_without_the_vault_folder() {
    // Ca 8b.
    let (root, destination) = root_with_backup();
    let folder = root.path().join("vault");
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapter = desk.chapter();
    fs::remove_dir_all(&folder).unwrap();
    desk.write(&chapter, "Viết khi rút USB");
    assert_eq!(
        desk.published(),
        [(id(&chapter.story), "session_end".into())]
    );
    assert!(!desk.folder_exists());
    let listed = desk.list_story(&chapter.story);
    assert_eq!(listed["state"], "up_to_date", "{listed}");
    assert_eq!(listed["unavailable"], Value::Null);
    // Sao lưu tay vào nơi riêng cũng vẫn chạy.
    let library = json!({"kind": "library"});
    for sent in [Some(destination.as_path()), None] {
        let done = desk.back_up_by_hand(&library, sent);
        assert_eq!(done["phase"], "done", "{done}");
    }

    // Kề bên: nơi lưu riêng cũng mất thì là lỗi thật của nơi đó, không bị che.
    fs::remove_dir_all(&destination).unwrap();
    desk.write(&chapter, "Viết tiếp");
    assert_eq!(desk.list_story(&chapter.story)["state"], "failed");
    assert_ne!(desk.library()["failure"], Value::Null);
    assert!(!folder.exists());
}

#[test]
fn another_vault_at_the_same_path_is_not_written() {
    // Ca 9, bất biến 3: lượt tự động lẫn «Sao lưu ngay», kể cả khi tác giả tự chọn đúng thư mục kho làm nơi lưu.
    for chosen in [false, true] {
        let (vault, desk, chapter) = Vault::new();
        let (away, other) = (vault.path("away"), vault.path("other"));
        desk.switch(&other);
        let foreign = desk.chapter();
        desk.write(&foreign, "Kho khác");
        desk.switch(&vault.folder);
        if chosen {
            desk.choose(&vault.folder);
        }
        let scopes = [
            json!({"kind": "library"}),
            json!({"kind": "story", "id": chapter.story}),
        ];
        let refuse_manual = || {
            for scope in &scopes {
                for sent in [Some(vault.folder.as_path()), None] {
                    let status = desk.back_up_by_hand(scope, sent);
                    assert_eq!(status["error"]["code"], "conflict.state", "{status}");
                }
            }
        };
        fs::rename(&vault.folder, &away).unwrap();
        fs::rename(&other, &vault.folder).unwrap();
        let listing = || {
            let mut names: Vec<_> = fs::read_dir(vault.folder.join("backup"))
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .collect();
            names.sort();
            names
        };
        let before = listing();
        desk.write(&chapter, "Không ghi vào kho khác");
        assert_eq!(listing(), before);
        refuse_manual();
        assert_eq!(listing(), before);
        assert!(!desk.folder_exists());
        let listed = desk.library();
        assert_eq!(listed["unavailable"], "missing");
        assert_eq!(listed["failure"], Value::Null, "{listed}");
        // Trang Cài đặt gửi kèm nơi đã chọn khi đọc danh sách.
        let sent = json!({"scope": scopes[0], "destination": vault.folder});
        assert_eq!(desk.app.call("vault_backup_list", sent), listed);

        // Kề bên: đường dẫn cũ không còn gì thì cũng không tự tạo lại thư mục ở đó.
        fs::rename(&vault.folder, &other).unwrap();
        refuse_manual();
        assert!(!vault.folder.exists());

        let count = desk.generations();
        assert_eq!(desk.relink(&away)["phase"], "done");
        if chosen {
            desk.choose(Path::new(""));
        }
        desk.assert_backs_up_into(&away, &chapter, count);
    }
}
