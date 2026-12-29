//! Bảng ca P-E76: thư mục kho vắng lúc khởi động không chặn viết, qua IPC thật.

use std::sync::atomic::Ordering;

use super::*;

/// Dữ liệu máy và các kho đã đăng ký; kho cuối là kho mở gần nhất.
struct Machine {
    root: tempfile::TempDir,
    data: PathBuf,
    vaults: Vec<(String, PathBuf)>,
}

impl Machine {
    fn with_vaults(names: &[&str]) -> Self {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("data");
        let vaults = register_vaults(root.path(), &data, names);
        Self { root, data, vaults }
    }

    fn folder(&self) -> &Path {
        &self.vaults.last().unwrap().1
    }

    fn database(&self) -> PathBuf {
        self.data
            .join("vaults")
            .join(&self.vaults.last().unwrap().0)
            .join("workspace.sqlite3")
    }

    fn away(&self) -> PathBuf {
        self.root.path().join("ổ đã rút")
    }

    fn unplug(&self) {
        std::fs::rename(self.folder(), self.away()).unwrap();
    }

    fn plug_in(&self) {
        std::fs::rename(self.away(), self.folder()).unwrap();
    }

    /// Chạy app một phiên; hộp chọn nếu bật sẽ trả kho đầu tiên, để thấy lượt mở nhảy nhầm kho.
    fn launch(&self) -> Launch {
        let (state, picks) = counting_picker(&self.data, Some(self.vaults[0].1.clone()));
        Launch {
            app: Harness::start(state),
            picks,
        }
    }
}

struct Launch {
    app: Harness,
    picks: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Launch {
    fn picks(&self) -> usize {
        self.picks.load(Ordering::SeqCst)
    }

    fn open_doc(&self, target: &Value) -> Value {
        self.app.call(
            "ed_doc_open",
            json!({ "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY }),
        )
    }

    fn save(&self, target: &Value, text: &str) -> Value {
        let doc = self.open_doc(target);
        self.app.call(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "expected_rev": doc["revision_id"],
                    "save_kind": "session_end", "content": text_content(text) }),
        )
    }
}

#[test]
// Ca 1, 3: ổ vắng qua hai lần mở app vẫn về đúng Chương, đúng con trỏ và lưu được; không dựng lại thư
// mục. Cắm lại ổ thì lần mở sau không còn gì để báo.
fn writing_continues_while_the_vault_folder_is_away() {
    let machine = Machine::with_vaults(&["Kho Lilikan"]);
    let caret = json!({ "paragraph_id": "p-viet", "offset": 9 });
    let target = {
        let launch = machine.launch();
        launch.app.open_vault();
        let story = launch
            .app
            .call("lib_story_create", json!({ "op_id": op() }));
        let story_id = &story["story_id"];
        let context = launch
            .app
            .call("lib_story_get", json!({ "story_id": story_id }))["context_id"]
            .clone();
        let chapter = launch.app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null }),
        );
        let target = json!({ "context_id": context, "doc_id": chapter["doc_id"] });
        let version = launch.open_doc(&target)["version_id"].clone();
        let saved = launch.save(&target, "Gió lại về bến.");
        launch.app.call(
            "ed_resume_set",
            json!({ "op_id": op(), "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" },
                    "point": { "target": target, "version_id": version,
                               "revision_id": saved["revision_id"], "caret": caret,
                               "scroll_ratio": 0.5 } }),
        );
        target
    };
    machine.unplug();

    for text in ["Viết khi ổ vắng.", "Hôm sau ổ vẫn vắng."] {
        let launch = machine.launch();
        let opened = launch.app.open_vault();
        assert_eq!(launch.picks(), 0);
        assert_eq!(opened["status"], json!("opened"));
        assert_eq!(opened["vault_status"]["folder_exists"], json!(false));
        assert_eq!(opened["vault_status"]["folder_state"], json!("missing"));
        assert_eq!(
            opened["vault_status"]["vault_folder"],
            json!(machine.folder())
        );
        // Màn 4c lấy đường dẫn từ đích của lượt mở.
        assert_eq!(
            launch.app.call("vault_last_get", json!({}))["last_attempt"],
            json!({ "vault_folder": machine.folder(), "folder_exists": false })
        );
        let resume = launch.app.call(
            "ed_resume_get",
            json!({ "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" } }),
        );
        assert_eq!(resume["point"]["target"], target);
        assert_eq!(resume["point"]["caret"], caret);
        launch.save(&target, text);
        assert_eq!(launch.open_doc(&target)["content"], text_content(text));
        assert!(!machine.folder().exists());
    }

    machine.plug_in();
    let launch = machine.launch();
    let opened = launch.app.open_vault();
    assert_eq!(launch.picks(), 0);
    assert_eq!(opened["vault_status"]["folder_exists"], json!(true));
    assert_eq!(
        launch.open_doc(&target)["content"],
        text_content("Hôm sau ổ vẫn vắng.")
    );
}

#[test]
// Ca 4: cắm lại ổ khi màn 4c đang mở rồi gửi lại cùng `op_id` kèm đường dẫn, như nút Thử lại.
fn retry_after_plugging_the_drive_back_reports_the_folder() {
    let machine = Machine::with_vaults(&["Kho A", "Kho B"]);
    machine.unplug();
    let launch = machine.launch();
    let op_id = op();
    let first = launch.app.call(
        "vault_open",
        json!({ "op_id": op_id, "vault_folder": null }),
    );
    let retry = json!({ "op_id": op_id, "vault_folder": machine.folder() });
    let still_away = launch.app.call("vault_open", retry.clone());
    assert_eq!(still_away["vault_status"]["folder_exists"], json!(false));

    machine.plug_in();
    let returned = launch.app.call("vault_open", retry);
    assert_eq!(returned["vault_status"]["folder_exists"], json!(true));
    assert_eq!(returned["vault_id"], first["vault_id"]);
    assert_eq!(first["vault_id"], json!(machine.vaults[1].0));
    assert_eq!(launch.picks(), 0);
}

#[test]
// Ca 5, bất biến 4: bản làm việc không mở được thì báo đúng lỗi đó, kể cả khi thư mục kho cũng vắng.
fn startup_reports_why_the_workspace_did_not_open() {
    type Break = fn(&Machine) -> Option<std::fs::File>;
    let cases: [(&str, Break); 3] = [
        ("vault.locked", |machine| {
            Some(hold_vault_lock(&machine.data, &machine.vaults[1].0))
        }),
        ("io.unreadable", |machine| {
            std::fs::write(machine.database(), "không phải SQLite").unwrap();
            None
        }),
        ("vault.format_newer", |machine| {
            rusqlite::Connection::open(machine.database())
                .unwrap()
                .execute(
                    "INSERT INTO vault_capabilities
                        (capability_key, owner_part, format_version, need_to_open, need_to_write,
                         first_app_version, added_utc_ms)
                     VALUES ('n1.future', 'n1', 1, 1, 1, '99.0.0', 0)",
                    [],
                )
                .unwrap();
            None
        }),
    ];
    for (code, break_workspace) in cases {
        for folder_away in [false, true] {
            let machine = Machine::with_vaults(&["Kho A", "Kho B"]);
            let _held = break_workspace(&machine);
            if folder_away {
                machine.unplug();
            }
            let launch = machine.launch();
            let error = launch
                .app
                .invoke("vault_open", json!({ "op_id": op(), "vault_folder": null }))
                .unwrap_err();
            assert_eq!(error["code"], json!(code), "folder_away: {folder_away}");
            assert_eq!(launch.picks(), 0, "{code}, folder_away: {folder_away}");
            assert_eq!(
                launch.app.call("vault_last_get", json!({}))["last_attempt"],
                json!({ "vault_folder": machine.folder(), "folder_exists": !folder_away })
            );
        }
    }
}
