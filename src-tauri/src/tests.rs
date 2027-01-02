//! Bộ thử tích hợp adapter thật trên kho tạm, gọi lệnh qua IPC giả của Tauri.

use std::{
    collections::BTreeSet,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Instant,
};

use lilikan_core::{
    common::id::OpId,
    foundation::{
        n1_vault::storage::Vault,
        n6_framework::diagnostics::{Recorder, RunKind},
    },
};
use serde_json::{Value, json};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{Manager, WebviewWindow};
use uuid::Uuid;

use crate::{register_commands, state::AppState};

// Khuôn kho của bộ thử (P-C52).
#[path = "../../crates/lilikan-core/tests/common/template.rs"]
pub(crate) mod template;

// Bảng ca ngắt khi tạo kho (P-B11), thay ca C8 một lần ngắt của P-B05.
mod recovery;

// Nối bộ ghi phiên và trạng thái khung qua adapter (P-B12).
mod b88;
mod journal;

// Chương đầu tiên của một Quyển trống (P-G74).
mod empty_volume;

// Gom Chương, hoàn tác lượt gom và nhãn Chương (P-E11).
mod gather;
mod journey;
mod layout;
mod publishing;
mod translation;
mod version;

// Dấu thao tác editor cho nhật ký (P-B14).
mod active_gap;
mod activity;

// Hỏi trước khi lưu trữ, hoàn tác xóa Quyển trống (P-A83).
mod archive_preview;

// Đọc bản văn, dòng đầu và Arc ở Lưu trữ (P-G30).
mod archive_doc;

// Đọc cấu hình hiệu lực và library_id cho màn (P-C26).
mod configuration;
// Đặt ngôn ngữ mặc định cho Truyện, Quyển (P-C40).
mod recording_setting;
mod scope_setting;
mod story_settings;
mod writing_settings;

// Đóng và đọc kết cục sự cố cửa sổ (P-B16).
mod incident;

// Điều đã bỏ qua ở cột Kiểm tra (P-A78).
mod check_dismissals;

// Đổi tên Truyện, Quyển, Chương và Bản thảo (P-B57).
mod rename;

// Tạo và liệt kê Bản thảo (P-B59).
mod drafts;
mod edit_rights;

// Mốc cuối phiên theo chuỗi lượt lưu của giao diện (P-F44).
mod session_end;

// Mốc cũ hỏng không chặn lượt mở (P-G40).
mod damaged_history;

mod idea;

// Ảnh bìa: nhập, liệt kê và đọc ảnh (P-B58).
mod image;
// Điểm nối chung và lượt xét lại (P-A84).
pub(crate) mod module_hooks;

// Lần đầu mở app tự có kho (P-E78).
mod first_run;

// Phục hồi cạnh kho đang có, danh sách kho và kho chính (P-G43).
mod side_vault;

// Sổ kho hỏng hoặc mất, và việc dở của một kho (P-C47).
mod registry;

// Phục hồi đúng kho có bản làm việc hỏng hoặc mất (P-G11).
mod damaged_vault;

// Thư mục kho vắng lúc khởi động (P-E76).
mod missing_folder;
// Nhập bản thảo từ tệp rời (P-G35).
mod file_import;
mod package_export;
mod package_jobs;
mod relation;
mod restore_journal;
mod restore_later;
mod resume_archive;
mod search;
mod search_sources;
mod timeline;
mod vault_discovery;
mod wiki;
mod wiki_defaults;
mod wiki_volumes;
pub(crate) use package_jobs::finish;

// Lưu, sao lưu, phục hồi lỗi để lại một dòng chẩn đoán (P-G41).
mod save_outages;

#[cfg(windows)]
mod reopen;

const WORKSPACE_KEY: &str = "main";
const PANE_ID: &str = "main";

/// Lượt dựng kho được phép chép từ khuôn, theo `op_id`.
static FROM_TEMPLATE: Mutex<BTreeSet<Uuid>> = Mutex::new(BTreeSet::new());

/// Cho lượt dựng kho kế tiếp mang `op_id` chép từ khuôn. Ca không gọi hàm này thì vẫn chạy đủ migration.
fn use_template(op_id: Uuid) {
    FROM_TEMPLATE.lock().unwrap().insert(op_id);
}

/// Lượt dựng kho gọi ngay trước khi lõi mở bản làm việc tạm.
pub(crate) fn seed_workspace(staging: &Path, op_id: OpId) {
    if FROM_TEMPLATE.lock().unwrap().remove(&op_id.0) {
        template::seed(staging);
    }
}

// Tauri có thể còn giữ handle sau khi ca thử kết thúc. Đóng phiên trước khi
// thả app và trước khi thư mục tạm của kho bị xóa.
struct CloseVault(tauri::AppHandle<MockRuntime>);

impl Drop for CloseVault {
    fn drop(&mut self) {
        self.0.state::<AppState>().close_vault();
    }
}

pub(crate) struct Harness {
    // Thứ tự trường quyết định thứ tự hủy, kể cả khi ca thử tách webview.
    _close: CloseVault,
    _app: tauri::App<MockRuntime>,
    webview: WebviewWindow<MockRuntime>,
}

impl Harness {
    fn start(state: AppState) -> Self {
        let app = register_commands(mock_builder())
            .build(mock_context(noop_assets()))
            .unwrap();
        app.manage(state);
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        Self {
            _close: CloseVault(app.handle().clone()),
            _app: app,
            webview,
        }
    }

    pub(crate) fn with_picker(workspace: &Path, picked: Option<PathBuf>) -> Self {
        Self::start(AppState::new(
            workspace.to_path_buf(),
            Box::new(move || picked.clone()),
            None,
        ))
    }

    fn invoke(&self, cmd: &str, req: Value) -> Result<Value, Value> {
        self.invoke_raw(cmd, req)
            .map(|response| response.deserialize().unwrap())
    }

    fn invoke_raw(&self, cmd: &str, req: Value) -> Result<tauri::ipc::InvokeResponseBody, Value> {
        get_ipc_response(
            &self.webview,
            InvokeRequest {
                cmd: cmd.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: if cfg!(windows) {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: InvokeBody::Json(json!({ "req": req })),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
    }

    pub(crate) fn call(&self, cmd: &str, req: Value) -> Value {
        self.invoke(cmd, req)
            .unwrap_or_else(|error| panic!("{cmd} failed: {error}"))
    }

    /// Mở kho gần nhất như lúc khởi động. Chưa từng có kho thì lấy thư mục từ hộp chọn giả và dựng kho.
    fn open_vault(&self) -> Value {
        let recent = self.call(
            "vault_open",
            json!({ "op_id": Uuid::new_v4(), "vault_folder": null }),
        );
        if recent["status"] != "cancelled" {
            return recent;
        }
        let Some(folder) = self._app.state::<AppState>().pick_folder() else {
            return recent;
        };
        self.create_vault(&folder)
    }

    /// Dựng kho ở `folder`, bản làm việc chép từ khuôn. Thư mục đã có kho thì mở kho đó.
    fn create_vault(&self, folder: &Path) -> Value {
        let op_id = Uuid::new_v4();
        use_template(op_id);
        self.call(
            "vault_open",
            json!({ "op_id": op_id, "vault_folder": folder, "create_new": true }),
        )
    }
}

/// Bộ ghi chẩn đoán chỉ mở được một lần mỗi tiến trình, nên ca cần nó chạy trong tiến trình con.
/// `test` là đường dẫn đầy đủ của ca.
pub(crate) fn with_recorder(test: &str, body: impl FnOnce(&Path, Recorder)) {
    const CHILD: &str = "LILIKAN_G41_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let root = tempfile::tempdir().unwrap();
        let recorder = Recorder::start(
            &root.path().join("machine"),
            Instant::now(),
            true,
            RunKind::Cold,
            "test",
            NonZeroUsize::new(64).unwrap(),
        );
        body(root.path(), recorder.unwrap());
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && report.contains("1 passed"),
        "{report}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// `(loại, mã, mili giây)` của các dòng P-G41 trong nhật ký ở `root`, theo thứ tự ghi. Gọi sau khi bộ ghi đã đóng.
pub(crate) fn failure_lines(root: &Path) -> Vec<(String, String, u64)> {
    let db =
        rusqlite::Connection::open(root.join("machine/diagnostics/diagnostics.sqlite3")).unwrap();
    let mut rows = db
        .prepare(
            "SELECT sample_kind, result_code, value_ms FROM diag_samples
             WHERE sample_kind IN
                ('save_recovered', 'save_unrecovered', 'backup_failed', 'restore_failed')
             ORDER BY rowid",
        )
        .unwrap();
    rows.query_map([], |row| {
        let millis: i64 = row.get(2)?;
        Ok((row.get(0)?, row.get(1)?, millis.try_into().unwrap()))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

/// Loại và mã của `failure_lines`, cho ca không xét thời gian.
pub(crate) fn failure_codes(root: &Path) -> Vec<(String, String)> {
    let lines = failure_lines(root);
    lines
        .into_iter()
        .map(|(kind, code, _)| (kind, code))
        .collect()
}

fn op() -> String {
    Uuid::new_v4().to_string()
}

// Số revision bền của Doc, đọc thẳng từ bản làm việc của kho.
fn revision_count(data: &Path, vault_id: &Value, doc_id: &Value) -> i64 {
    let path = data
        .join("vaults")
        .join(vault_id.as_str().unwrap())
        .join("workspace.sqlite3");
    let conn =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let doc_id: Uuid = serde_json::from_value(doc_id.clone()).unwrap();
    conn.query_row(
        "SELECT COUNT(*) FROM doc_revisions WHERE doc_id = ?1",
        [doc_id.as_bytes().as_slice()],
        |row| row.get(0),
    )
    .unwrap()
}

// quy-uoc-ma.md §3: nội dung đọc ra qua IPC phải khớp schema nội dung editor.
fn assert_matches_content_schema(content: &Value) {
    let schema: Value = serde_json::from_str(include_str!(
        "../../docs/phat-trien/sqlite/json/noi_dung.schema.json"
    ))
    .unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(content)
        .unwrap();
}

fn text_content(text: &str) -> Value {
    json!({
        "type": "doc",
        "content": [
            { "type": "paragraph", "attrs": { "id": "p-mo-dau" },
              "content": [{ "type": "text", "text": "Mở đầu." }] },
            { "type": "paragraph", "attrs": { "id": "p-viet" },
              "content": [{ "type": "text", "text": text }] },
        ],
    })
}

#[test]
// Nghiệm thu P-B05: tạo Truyện, Chương, lưu, mở lại Viết tiếp đúng Doc và vị trí.
fn reopens_resume_point_at_saved_doc_and_caret() {
    let root = tempfile::tempdir().unwrap();
    let workspace = root.path().join("workspace");
    let folder = root.path().join("Kho truyện");
    std::fs::create_dir(&folder).unwrap();

    let target;
    let vault_id;
    let caret = json!({ "paragraph_id": "p-viet", "offset": 9 });
    {
        let app = Harness::with_picker(&workspace, Some(folder.clone()));
        let opened = app.open_vault();
        assert_eq!(opened["status"], json!("opened"));
        assert_eq!(opened["vault_status"]["folder_exists"], json!(true));
        vault_id = opened["vault_id"].clone();

        let story_id = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let story = app.call("lib_story_get", json!({ "story_id": story_id }));
        let chapter = app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null }),
        );
        target = json!({ "context_id": story["context_id"], "doc_id": chapter["doc_id"] });
        let chapters = app.call(
            "lib_chapter_list",
            json!({ "story_id": story_id, "context_id": null, "scope": "story", "volume_id": null }),
        );
        assert_eq!(chapters["chapters"].as_array().unwrap().len(), 1);

        let doc = app.call(
            "ed_doc_open",
            json!({ "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY }),
        );
        assert_eq!(doc["can_edit"], json!(true));
        let save = json!({
            "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
            "pane_id": PANE_ID, "expected_rev": doc["revision_id"], "save_kind": "session_end",
            "content": text_content("Gió lại về bến."),
        });
        let before = revision_count(&workspace, &vault_id, &target["doc_id"]);
        let saved = app.call("ed_doc_save", save.clone());
        // MHT-06: gửi lại cùng op_id khi lượt đầu chưa trả kết quả không tạo revision thứ hai.
        assert_eq!(app.call("ed_doc_save", save), saved);
        assert_eq!(
            revision_count(&workspace, &vault_id, &target["doc_id"]),
            before + 1
        );

        let point = json!({ "target": target, "version_id": doc["version_id"],
                            "revision_id": saved["revision_id"], "caret": caret, "scroll_ratio": 0.5 });
        for scope in [
            json!({ "kind": "doc", "target": target }),
            json!({ "kind": "space" }),
        ] {
            app.call(
                "ed_resume_set",
                json!({ "op_id": op(), "workspace_key": WORKSPACE_KEY, "scope": scope, "point": point }),
            );
        }
    }

    // Mở lại: kho đã có thư mục, không hỏi lại hộp chọn.
    let app = Harness::with_picker(&workspace, None);
    let reopened = app.open_vault();
    assert_eq!(reopened["status"], json!("opened"));
    assert_eq!(reopened["vault_status"]["folder_exists"], json!(true));
    let resume = app.call(
        "ed_resume_get",
        json!({ "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" } }),
    );
    assert_eq!(resume["point"]["target"], target);
    let doc = app.call(
        "ed_doc_open",
        json!({ "context_id": target["context_id"], "doc_id": target["doc_id"],
                "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY }),
    );
    assert_eq!(doc["content"], text_content("Gió lại về bến."));
    assert_matches_content_schema(&doc["content"]);
    assert_eq!(doc["resume"]["caret"], caret);
    assert_eq!(doc["can_edit"], json!(true));
}

#[test]
fn rejects_commands_before_the_vault_is_open() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(root.path(), None);
    let error = app
        .invoke(
            "lib_shelf_list",
            json!({ "offset": null, "limit": null, "title_filter": null, "sort": null }),
        )
        .unwrap_err();
    assert_eq!(error["code"], json!("conflict.state"));
}

#[test]
// Bất biến B8 (duyệt vòng 3, C6): bấm Hủy hộp chọn là kết quả bình thường `cancelled`.
fn returns_cancelled_when_the_picker_is_cancelled() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(&root.path().join("data"), None);
    assert_eq!(
        app.call("vault_open", json!({ "op_id": op(), "vault_folder": null })),
        json!({ "status": "cancelled" })
    );
}

#[test]
fn refuses_save_from_a_pane_without_edit_rights() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("kho");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("workspace"), Some(folder));
    app.open_vault();
    let story_id = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    let story = app.call("lib_story_get", json!({ "story_id": story_id }));
    let chapter = app.call(
        "lib_chapter_create",
        json!({ "op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null }),
    );
    let doc = app.call(
        "ed_doc_open",
        json!({ "context_id": story["context_id"], "doc_id": chapter["doc_id"],
                "pane_id": "reference", "is_main_pane": false, "workspace_key": null }),
    );
    assert_eq!(doc["can_edit"], json!(false));
    let error = app
        .invoke(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": story["context_id"], "doc_id": chapter["doc_id"],
                    "pane_id": "reference", "expected_rev": doc["revision_id"], "save_kind": "auto",
                    "content": text_content("x") }),
        )
        .unwrap_err();
    assert_eq!(error["code"], json!("conflict.edit_rights"));
}

#[test]
// Nghiệm thu P-B05: HP-01 và SD-02 có dòng trong diagnostics.sqlite3 sau một vòng mở, viết, đóng.
fn records_ready_marks_and_resume_sample() {
    let root = tempfile::tempdir().unwrap();
    let machine = root.path().join("machine");
    let recorder = Recorder::start(
        &machine,
        Instant::now(),
        true,
        RunKind::Cold,
        "test",
        NonZeroUsize::new(8).unwrap(),
    )
    .expect("recorder starts once per process");
    let app = Harness::start(AppState::new(
        root.path().join("workspace"),
        Box::new(|| None),
        Some(recorder),
    ));
    for mark in ["first_window", "library_ready", "resume_editable"] {
        let res = app.call(
            "cfg_diag_mark",
            json!({ "op_id": op(), "observation": { "kind": "ready", "mark": mark } }),
        );
        assert_eq!(res["accepted"], json!(true));
    }
    let res = app.call(
        "cfg_diag_mark",
        json!({ "op_id": op(), "observation": {
            "kind": "resume", "entry": "automatic", "requested_utc_ms": 1_765_000_000_000_i64,
            "editable_ms": 420, "first_useful_ms": null, "result": "right_doc_right_position" } }),
    );
    assert_eq!(res["accepted"], json!(true));
    app.webview.state::<AppState>().finish_recorder();

    let conn = rusqlite::Connection::open(machine.join("diagnostics/diagnostics.sqlite3")).unwrap();
    let count = |kind: &str| -> i64 {
        conn.query_row(
            "SELECT count(*) FROM diag_samples WHERE sample_kind = ?1",
            [kind],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert!(count("HP-01") >= 1);
    assert_eq!(count("SD-02"), 1);
    let (result, editable): (String, i64) = conn
        .query_row(
            "SELECT result_code, value_ms FROM diag_samples WHERE sample_kind = 'SD-02'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(result, "automatic.right_doc_right_position");
    assert_eq!(editable, 420);
}

#[test]
// B05-Q2: sức chứa hàng đợi chẩn đoán lấy từ tham_so_mac_dinh.toml, không đặt trong mã.
fn reads_diagnostics_queue_capacity_from_defaults() {
    let defaults: toml::Value = toml::from_str(include_str!(
        "../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    ))
    .unwrap();
    let expected = defaults["chan_doan"]["hang_doi_chan_doan"]["gia_tri"]
        .as_integer()
        .unwrap();
    assert_eq!(
        crate::diagnostics_queue_capacity().unwrap().get(),
        usize::try_from(expected).unwrap()
    );
}

#[test]
// Nghiệm thu P-B05 (B05-Q1): hai kho mở lần lượt không dùng chung bản làm việc.
fn keeps_one_workspace_per_vault() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let [first, second] = ["Kho một", "Kho hai"].map(|name| {
        let folder = root.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        folder.to_str().unwrap().to_owned()
    });
    let app = Harness::with_picker(&data, None);
    let open = |folder: &str| {
        app.call(
            "vault_open",
            json!({ "op_id": op(), "vault_folder": folder, "create_new": true }),
        )["vault_id"]
            .clone()
    };
    let shelf = || {
        app.call(
            "lib_shelf_list",
            json!({ "offset": null, "limit": null, "title_filter": null, "sort": null }),
        )["total_stories"]
            .clone()
    };

    let first_id = open(&first);
    app.call("lib_story_create", json!({ "op_id": op() }));
    let second_id = open(&second);
    assert_ne!(first_id, second_id);
    assert_eq!(shelf(), json!(0));
    assert_eq!(open(&first), first_id);
    assert_eq!(shelf(), json!(1));

    let mut directories: Vec<String> = std::fs::read_dir(data.join("vaults"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    directories.sort();
    let mut expected = [first_id, second_id].map(|id| id.as_str().unwrap().to_owned());
    expected.sort();
    assert_eq!(directories, expected);
}

fn open_request(folder: Option<&str>) -> crate::vault::VaultOpenReq {
    serde_json::from_value(
        json!({ "op_id": op(), "vault_folder": folder, "create_new": folder.is_some() }),
    )
    .unwrap()
}

fn workspace_directories(data: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(data.join("vaults"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
// Bất biến B1 (duyệt vòng 1, C1): hai lượt mở lần đầu cùng thư mục chỉ dựng một bản làm việc.
fn concurrent_first_opens_share_one_workspace() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let folder = root.path().join("Kho chung");
    std::fs::create_dir(&folder).unwrap();
    // Cả hai lượt đều đã vào hộp chọn trước khi một lượt được xác nhận.
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let states: Vec<AppState> = (0..2)
        .map(|_| {
            let barrier = std::sync::Arc::clone(&barrier);
            let folder = folder.clone();
            AppState::new(
                data.clone(),
                Box::new(move || {
                    barrier.wait();
                    Some(folder.clone())
                }),
                None,
            )
        })
        .collect();
    let ids: Vec<Value> = std::thread::scope(|scope| {
        let handles: Vec<_> = states
            .iter()
            .map(|state| {
                scope.spawn(move || {
                    let folder = state.pick_folder().unwrap();
                    crate::vault::open_vault(state, open_request(folder.to_str()))
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| json!(opened_id(handle.join().unwrap().unwrap())))
            .collect()
    });
    assert_eq!(ids[0], ids[1]);
    assert_eq!(
        workspace_directories(&data),
        [ids[0].as_str().unwrap().to_owned()]
    );
}

#[test]
// Bất biến B2 (duyệt vòng 1, C2): bản làm việc dựng dở không chặn tự mở kho duy nhất đã gắn thư mục.
fn opens_single_bound_vault_beside_interrupted_staging() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let folder = root.path().join("Kho A");
    std::fs::create_dir(&folder).unwrap();
    let vault_id = {
        let app = Harness::with_picker(&data, Some(folder.clone()));
        let id = app.open_vault()["vault_id"].clone();
        app.call("lib_story_create", json!({ "op_id": op() }));
        id
    };
    // Lượt dựng kho B bị ngắt sau khi tạo SQLite, trước khi gắn thư mục kho.
    drop(Vault::open(data.join("vaults").join(op())).unwrap());

    let app = Harness::with_picker(&data, None);
    assert_eq!(app.open_vault()["vault_id"], vault_id);
}

#[test]
// Duyệt vòng 1 (Nên sửa): mở đích mới thất bại thì khung vẫn giữ quyền sửa ở đích cũ.
fn keeps_edit_rights_when_switching_to_a_missing_doc_fails() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("kho");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story_id = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    let story = app.call("lib_story_get", json!({ "story_id": story_id }));
    let chapter = app.call(
        "lib_chapter_create",
        json!({ "op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null }),
    );
    let open = |doc_id: &Value| {
        app.invoke(
            "ed_doc_open",
            json!({ "context_id": story["context_id"], "doc_id": doc_id,
                    "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY }),
        )
    };
    let doc = open(&chapter["doc_id"]).unwrap();
    let missing = open(&json!(op())).unwrap_err();
    assert_eq!(missing["code"], json!("notfound.object"));
    app.call(
        "ed_doc_save",
        json!({ "op_id": op(), "context_id": story["context_id"], "doc_id": chapter["doc_id"],
                "pane_id": PANE_ID, "expected_rev": doc["revision_id"], "save_kind": "auto",
                "content": text_content("Vẫn viết tiếp được.") }),
    );
}

// Đăng ký các kho theo thứ tự bằng AppState riêng, bị hủy ngay để kho đóng hẳn và nhả khóa N1.
fn register_vaults(root: &Path, data: &Path, names: &[&str]) -> Vec<(String, PathBuf)> {
    names
        .iter()
        .map(|name| {
            let folder = root.join(name);
            std::fs::create_dir(&folder).unwrap();
            let state = AppState::new(data.to_path_buf(), Box::new(|| None), None);
            let op_id = Uuid::new_v4();
            use_template(op_id);
            let req = json!({ "op_id": op_id, "vault_folder": folder, "create_new": true });
            let opened =
                crate::vault::open_vault(&state, serde_json::from_value(req).unwrap()).unwrap();
            (opened_id(opened), folder)
        })
        .collect()
}

fn opened_id(res: crate::vault::VaultOpenRes) -> String {
    serde_json::to_value(res).unwrap()["vault_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

// Giữ khóa N1 của một kho như một tiến trình khác.
fn hold_vault_lock(data: &Path, vault_id: &str) -> std::fs::File {
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(
            data.join("vaults")
                .join(vault_id)
                .join("workspace.sqlite3.lock"),
        )
        .unwrap();
    fs2::FileExt::try_lock_exclusive(&lock).unwrap();
    lock
}

fn counting_picker(
    data: &Path,
    picked: Option<PathBuf>,
) -> (AppState, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let picks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = std::sync::Arc::clone(&picks);
    let state = AppState::new(
        data.to_path_buf(),
        Box::new(move || {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            picked.clone()
        }),
        None,
    );
    (state, picks)
}

#[test]
// Phiếu P-E76, bất biến 3, 4 (thay B5): kho gần nhất đang bị giữ thì báo đúng lỗi, không bật hộp chọn.
fn locked_recent_vault_is_reported_without_the_picker() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A", "Kho B"]);
    let _lock = hold_vault_lock(&data, &registered[1].0);
    let (state, picks) = counting_picker(&data, Some(registered[0].1.clone()));
    let error = crate::vault::open_vault(&state, open_request(None)).unwrap_err();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(error.code, "vault.locked");
}

#[test]
// Bất biến B6 (duyệt vòng 3, C4): khởi động không chỉ định kho thì mở kho mở thành công gần nhất.
fn startup_opens_the_most_recently_opened_vault() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A", "Kho B"]);
    let (state, picks) = counting_picker(&data, Some(registered[0].1.clone()));
    let opened = crate::vault::open_vault(&state, open_request(None)).unwrap();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(opened_id(opened), registered[1].0);
}

#[test]
// Bất biến B7 (duyệt vòng 3, C5): yêu cầu kho rảnh không nhận khóa của kho khác.
fn opening_a_free_vault_ignores_locks_on_other_vaults() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let mut registered = register_vaults(root.path(), &data, &["Kho A", "Kho B"]);
    registered.sort();
    let _lock = hold_vault_lock(&data, &registered[0].0);
    let state = AppState::new(data.clone(), Box::new(|| None), None);
    let opened = crate::vault::open_vault(
        &state,
        open_request(Some(registered[1].1.to_str().unwrap())),
    )
    .unwrap();
    assert_eq!(opened_id(opened), registered[1].0);
}

#[test]
// Phiếu P-E76, ca 2 (thay B6): kho gần nhất mất thư mục vẫn mở được, không nhảy sang kho kia.
fn startup_opens_the_recent_vault_when_its_folder_is_gone() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A", "Kho B"]);
    std::fs::rename(&registered[1].1, root.path().join("Kho B đã dời")).unwrap();
    let (state, picks) = counting_picker(&data, Some(registered[0].1.clone()));
    let opened = crate::vault::open_vault(&state, open_request(None)).unwrap();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(opened_id(opened), registered[1].0);
}

#[test]
// Bất biến B11 (duyệt vòng 4, C9): kho gần nhất theo thứ tự lần mở đã ghi, không theo giờ hệ thống.
fn startup_follows_open_order_when_the_clock_moves_back() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A", "Kho B"]);
    // Giờ hệ thống lùi 60 phút sau lần mở A: mốc của A lớn hơn mốc của B.
    let registry = data.join("vaults.json");
    let mut file: Value = serde_json::from_slice(&std::fs::read(&registry).unwrap()).unwrap();
    for entry in file["vaults"].as_array_mut().unwrap() {
        if entry["vault_id"] == json!(registered[0].0) {
            let opened = entry["last_opened_utc_ms"].as_i64().unwrap();
            entry["last_opened_utc_ms"] = json!(opened + 3_600_000);
        }
    }
    std::fs::write(&registry, serde_json::to_vec(&file).unwrap()).unwrap();
    let (state, picks) = counting_picker(&data, None);
    let opened = crate::vault::open_vault(&state, open_request(None)).unwrap();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(opened_id(opened), registered[1].0);
}

#[test]
// Nghiệm thu P-B22: lệnh đọc đi qua IPC ở lần đầu dùng.
fn b22_last_vault_is_empty_on_first_run() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let app = Harness::with_picker(&data, None);
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": null, "last_attempt": null })
    );
    // Lần đọc đầu chỉ khởi tạo đầu mối khóa, chưa tạo sổ hay vùng dựng kho.
    let mut entries = data.read_dir().unwrap();
    let lock = entries.next().unwrap().unwrap();
    assert_eq!(lock.file_name(), "vaults.lock");
    assert_eq!(lock.metadata().unwrap().len(), 0);
    assert!(entries.next().is_none());
}

#[test]
// Nghiệm thu P-B22: mục có thứ tự lớn nhất được đọc, không phục hồi mục đang dựng.
fn b22_last_vault_reads_registry_without_recovery() {
    use crate::vault::{CRASH_AFTER, CreateStep, open_vault};
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A", "Kho B có dấu"]);
    let pending = root.path().join("Kho đang dựng");
    std::fs::create_dir(&pending).unwrap();
    let state = AppState::new(data.clone(), Box::new(|| None), None);
    CRASH_AFTER.with(|step| step.set(Some(CreateStep::Built)));
    assert!(open_vault(&state, open_request(pending.to_str())).is_err());
    assert_eq!(CRASH_AFTER.with(std::cell::Cell::get), None);

    let registry = data.join("vaults.json");
    let before = std::fs::read(&registry).unwrap();
    let contents: Value = serde_json::from_slice(&before).unwrap();
    let staging = data
        .join("vaults.staging")
        .join(contents["pending"][0]["staging"].as_str().unwrap());
    let mut staged: Vec<_> = staging
        .read_dir()
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    staged.sort();
    assert!(!staged.is_empty());
    let app = Harness::with_picker(&data, None);
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({
            "last_opened": { "vault_folder": registered[1].1, "folder_exists": true },
            "last_attempt": null
        })
    );
    assert_eq!(std::fs::read(registry).unwrap(), before);
    let mut after: Vec<_> = staging
        .read_dir()
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    after.sort();
    assert_eq!(after, staged);
    assert!(
        !data
            .join("vaults")
            .join(
                contents["pending"][0]["vault_id"]
                    .as_str()
                    .unwrap_or("unset")
            )
            .exists()
    );
}

#[test]
// Nghiệm thu P-B22, đổi theo P-E76: tự mở B mất thư mục rồi tác giả chọn A đang bị khóa; đích của lượt mở
// theo kho vừa chọn, mở được A vẫn giữ đích.
fn b22_last_attempt_tracks_the_chosen_vault_instead_of_the_recent_one() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A", "Kho B"]);
    std::fs::rename(&registered[1].1, root.path().join("Kho B đã dời")).unwrap();
    let lock = hold_vault_lock(&data, &registered[0].0);
    let (state, picks) = counting_picker(&data, Some(registered[0].1.clone()));
    let app = Harness::start(state);
    app.open_vault();
    let recent = json!({ "vault_folder": registered[1].1, "folder_exists": false });
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": recent, "last_attempt": recent })
    );
    let chosen = json!({ "op_id": op(), "vault_folder": registered[0].1 });
    let error = app.invoke("vault_open", chosen.clone()).unwrap_err();
    assert_eq!(error["code"], json!("vault.locked"));
    let target = json!({ "vault_folder": registered[0].1, "folder_exists": true });
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": recent, "last_attempt": target })
    );
    drop(lock);
    let opened = app.call("vault_open", chosen);
    assert_eq!(opened["status"], json!("opened"));
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": target, "last_attempt": target })
    );
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[test]
// Nghiệm thu P-B22: mất thư mục sau khi hiện 4a, Mở lại vẫn mở được bản làm việc.
fn b22_reopen_retains_the_missing_folder_target() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho B"]);
    let app = Harness::with_picker(&data, None);
    let path = app.call("vault_last_get", json!({}))["last_opened"]["vault_folder"].clone();
    assert_eq!(path, json!(registered[0].1));
    std::fs::rename(&registered[0].1, root.path().join("Kho B đã dời")).unwrap();
    assert_eq!(
        app.call("vault_last_get", json!({}))["last_opened"]["folder_exists"],
        json!(false)
    );
    let opened = app.call("vault_open", json!({ "op_id": op(), "vault_folder": path }));
    assert_eq!(opened["status"], json!("opened"));
    assert_eq!(opened["vault_status"]["folder_exists"], json!(false));
    assert_eq!(
        app.call("vault_last_get", json!({}))["last_attempt"],
        json!({ "vault_folder": path, "folder_exists": false })
    );
}

#[test]
// Nghiệm thu P-B22: cầu nối hộp chọn không tự mở kho, đích chưa được ghi.
fn b22_desktop_picker_does_not_open_vault() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let picked = root.path().join("Kho được chọn");
    std::fs::create_dir(&picked).unwrap();
    let app = Harness::with_picker(&data, Some(picked.clone()));
    assert_eq!(app.call("vault_folder_pick", json!({})), json!(picked));
    assert!(!data.join("vaults.json").exists());
    assert_eq!(
        app.call("vault_last_get", json!({})),
        json!({ "last_opened": null, "last_attempt": null })
    );
}

#[test]
// Nghiệm thu P-B22: cầu nối Explorer từ chối yêu cầu từ màn cũ.
fn b22_desktop_rejects_explorer_requests_for_other_vaults() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A", "Kho B"]);
    let app = Harness::with_picker(&data, None);
    app.open_vault();
    let error = app
        .invoke(
            "vault_folder_show",
            json!({ "vault_folder": registered[0].1, "parent": true }),
        )
        .unwrap_err();
    assert_eq!(error["code"], json!("conflict.state"));
}

#[test]
// Nghiệm thu P-A72: mỗi lệnh qua IPC thành công và giữ mã lỗi lõi.
fn review_queue_ipc() {
    use lilikan_core::foundation::n1_vault::storage::DbFile;
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    app.create_story(1);
    let id = Uuid::new_v4();
    app.state().session().unwrap().vault.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
             SELECT randomblob(16),'tl_scene','m04_tl',scope_id,1,1 FROM scopes WHERE scope_kind='story';
             INSERT INTO tl_scenes(context_id,scene_id,title,created_utc_ms)
             SELECT c.context_id,o.object_id,'Cảnh',1 FROM objects o
             JOIN contexts c ON c.scope_id=o.owner_scope_id AND c.context_kind='main'
             WHERE o.kind='tl_scene';"
        )?;
        tx.execute(
            "INSERT INTO review_queue(item_id,scope_id,context_id,source_part,item_kind,dedupe_key,
                                      target_id,target_kind,created_utc_ms)
             SELECT ?1,c.scope_id,c.context_id,'m04_tl','anchor_relink','anchor',s.scene_id,'tl_scene',1
             FROM tl_scenes s JOIN contexts c USING(context_id)",
            [id.as_bytes()],
        )?;
        Ok(())
    }).unwrap();
    let list = "lib_review_list";
    let resolve = "lib_review_resolve";
    let page = app.call(list, json!({"state":"open","limit":24}));
    assert_eq!(page["items"][0]["item_id"], json!(id));
    assert_eq!(page["items"][0]["target_title"], "Cảnh");
    assert_eq!(
        app.invoke(list, json!({"state":"open","limit":0}))
            .unwrap_err()["code"],
        "input.invalid"
    );
    let req =
        |state: &str| json!({"op_id":op(),"item_id":id,"expected_state":"open","state":state});
    let closed = app.call(resolve, req("done"));
    assert_eq!(closed["item"]["state"], "done");
    assert_eq!(closed["item"]["target_title"], "Cảnh");
    assert_eq!(
        app.invoke(resolve, req("dismissed")).unwrap_err()["code"],
        "conflict.stale"
    );
    // Nghiệm thu P-A73: IPC giữ mã lỗi khi Truyện vào Lưu trữ sau lúc tải.
    app.state().session().unwrap().vault.write(DbFile::Workspace, |tx| {
        tx.execute_batch("INSERT INTO archive_ops(op_id,op_kind,root_object_id,requested_utc_ms)
            SELECT randomblob(16),'archive',object_id,2 FROM objects WHERE kind='story';
            UPDATE objects SET lifecycle='archived',archive_op_id=(SELECT op_id FROM archive_ops) WHERE kind='story'")?;
        Ok(())
    }).unwrap();
    assert_eq!(
        app.invoke(resolve, req("dismissed")).unwrap_err()["code"],
        "notfound.archived"
    );
}

// P-B54: hủy Harness phải dừng worker ngay cả khi Tauri còn giữ handle.
#[test]
fn b54_harness_closes_before_app_handles_are_released() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let handle = app._app.handle().clone();
    let cancelled = app.state().session().unwrap().search_cancellation();
    drop(app);
    assert!(cancelled.load(std::sync::atomic::Ordering::Acquire));
    assert!(handle.state::<AppState>().session().is_err());
}

#[test]
// Nghiệm thu P-A74: ba lệnh đi qua IPC và giữ mã lỗi.
fn archive_ipc() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.call("lib_story_create", json!({"op_id":op()}));
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":story["story_id"]}),
    );
    let req = || json!({"op_id":op(),"object_id":chapter["chapter_id"],"outside_volume":false});
    let list = "vault_archive_list";
    assert_eq!(
        app.invoke(list, json!({"limit":0})).unwrap_err()["code"],
        "input.invalid"
    );
    app.call("vault_archive", req());
    assert_eq!(
        app.invoke("vault_archive", req()).unwrap_err()["code"],
        "notfound.archived"
    );
    assert_eq!(
        app.call(list, json!({"limit":1}))["items"][0]["object_id"],
        chapter["chapter_id"]
    );
    app.call("vault_restore", req());
    assert_eq!(
        app.invoke("vault_restore", req()).unwrap_err()["code"],
        "conflict.state"
    );
}

#[test]
// Nghiệm thu P-A74, ca 11–13: không bật mô-đun, vẫn đọc tên và gốc qua IPC.
fn archive_ipc_names() {
    use lilikan_core::{
        common::id::{OpId, StoryId},
        foundation::n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::DbFile,
        },
        foundation::n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    };
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let s = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let b = app.call("lib_volume_create", json!({"op_id":op(),"story_id":s}))["volume_id"].clone();
    let mut expected = vec![b.clone()];
    for title in ["Một", "Hai"] {
        let id = app.call(
            "lib_chapter_create",
            json!({"op_id":op(),"story_id":s,"volume_id":b}),
        )["chapter_id"]
            .clone();
        app.call(
            "lib_chapter_update",
            json!({"op_id":op(),"story_id":s,"chapter_id":id,"title":title}),
        );
        expected.push(id);
    }
    assert_ne!(expected[1], expected[2]);
    app.call(
        "lib_volume_delete",
        json!({"op_id":op(),"story_id":s,"volume_id":b,"mode":"archive"}),
    );
    let scene = Uuid::new_v4();
    app.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects(object_id,kind,owner_part,
             owner_scope_id,created_utc_ms,updated_utc_ms)
             SELECT ?1,'tl_scene','m04_tl',scope_id,1,1 FROM scopes WHERE scope_kind='story'",
                [scene.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tl_scenes(context_id,scene_id,title,created_utc_ms)
             SELECT context_id,?1,'Cảnh',1 FROM contexts WHERE context_kind='main'",
                [scene.as_bytes()],
            )?;
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: scene,
                    reason: None,
                    now: 1,
                },
                &[],
            )
        })
        .unwrap();
    // Tạo bằng lệnh thật, sau đó tắt Wiki trước khi đọc tên từ trang chung.
    let wiki = |level: ModuleLevel| {
        cfg_module_set(
            &app.state().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(StoryId(serde_json::from_value(s.clone()).unwrap())),
                change: ModuleChange::Module {
                    module_code: "m02_wiki".into(),
                    level: level.into(),
                },
            },
            crate::state::utc_now_ms().unwrap(),
        )
        .unwrap();
    };
    wiki(ModuleLevel::Basic);
    let profile = app.call(
        "wiki_profile_create",
        json!({"op_id":op(),"scope_id":s,"title":"Thu Hạnh","type_codes":[]}),
    )["profile_id"]
        .clone();
    app.call(
        "wiki_profile_archive",
        json!({"op_id":op(),"profile_id":profile,"reason":"test"}),
    );
    wiki(ModuleLevel::Off);
    let page = app.call(
        "vault_archive_list",
        json!({"limit":1,"item_kinds":["wiki_profile"]}),
    );
    assert_eq!(page["items"][0]["object_id"], profile);
    assert_eq!(page["items"][0]["title"], "Thu Hạnh");
    assert_eq!(page["items"][0]["root_id"], profile);
    let mut after = Value::Null;
    expected.push(json!(scene));
    for (i, id) in expected.iter().enumerate() {
        let page = app.call(
            "vault_archive_list",
            json!({"limit":1,"after":after,"item_kinds":["volume","chapter","tl_scene"]}),
        );
        assert_eq!(
            page["counts"].as_array().unwrap().len(),
            if i == 0 { 4 } else { 0 }
        );
        let item = &page["items"][0];
        if i == 3 {
            assert_eq!(item["title"], "Cảnh");
            assert_eq!(item["root_id"], json!(scene));
        } else {
            assert_eq!(item["root_id"], b);
        }
        assert_eq!(&item["object_id"], id);
        if i < 3 {
            // Quyển 1, rồi Chương 1 và 2 của cùng lượt (P-E20).
            assert_eq!(item["number"], json!([1, 1, 2][i]));
        }
        if i == 1 || i == 2 {
            assert_eq!(item["volume"]["number"], 1);
        }
        after = page["next"].clone();
    }
    assert!(after.is_null());
}

#[test]
// Nghiệm thu P-A74, ca 1: lấy ID từ Chương và bản thảo thật.
fn archive_ipc_draft() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let s = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let c = app.call("lib_story_get", json!({"story_id":s}))["context_id"].clone();
    let b = app.call("lib_volume_create", json!({"op_id":op(),"story_id":s}))["volume_id"].clone();
    let h = app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":s,"volume_id":b}),
    );
    let d=app.call("ed_doc_create",json!({"op_id":op(),"context_id":c,"volume_id":b,"title":"Cửa sông","doc_kind":"prose","language_tag":"vi"}));
    for id in [&h["chapter_id"], &d["doc_id"]] {
        app.call("vault_archive", json!({"op_id":op(),"object_id":id}));
    }
    let rows = app.call("vault_archive_list", json!({"limit":24}));
    assert_eq!(rows["items"].as_array().unwrap().len(), 2);
    app.call(
        "vault_restore",
        json!({"op_id":op(),"object_id":d["doc_id"],"outside_volume":false}),
    );
    let drafts = app.call(
        "lib_draft_list",
        json!({"context_id":c,"volume_id":b,"offset":0,"limit":10}),
    );
    assert_eq!(drafts["drafts"][0]["doc_id"], d["doc_id"]);
}

#[test]
// Nghiệm thu P-A74, ca 7: nhả quyền Chính khi rời Soạn thảo, bảo toàn chữ đã lưu.
fn archive_ipc_after_editing() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let s = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let c = app.call("lib_story_get", json!({"story_id":s}))["context_id"].clone();
    let d = app.call(
        "ed_doc_create",
        json!({"op_id":op(),"context_id":c,"title":"Bến","doc_kind":"prose","language_tag":"vi"}),
    );
    let target = json!({"context_id":c,"doc_id":d["doc_id"]});
    let opened = app.open_main(&target);
    let content = text_content("Còn đủ chữ sau khi rời khung Chính.");
    app.call("ed_doc_save",json!({"op_id":op(),"context_id":c,"doc_id":d["doc_id"],"pane_id":PANE_ID,"expected_rev":opened["revision_id"],"save_kind":"auto","content":content}));
    app.call(
        "vault_archive",
        json!({"op_id":op(),"object_id":d["doc_id"]}),
    );
    app.call(
        "vault_restore",
        json!({"op_id":op(),"object_id":d["doc_id"],"outside_volume":false}),
    );
    assert_eq!(app.open_main(&target)["content"], content);
}

#[test]
// Nghiệm thu P-A81, ca 6, 7: hoàn tác khôi phục Quyển qua IPC với điểm nối thật của Timeline và Ý tưởng.
fn undo_volume_restore_ipc() {
    use lilikan_core::{
        common::id::{ContextId, OpId, StoryId, VolumeId},
        foundation::n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
        modules::m01_idea::{idea_volume, place_idea_in_volume},
    };
    fn id<T: serde::de::DeserializeOwned>(value: &Value) -> T {
        serde_json::from_value(value.clone()).unwrap()
    }
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let s = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let c = app.call("lib_story_get", json!({"story_id":s}))["context_id"].clone();
    for module in ["m01_idea", "m04_tl"] {
        cfg_module_set(
            &app.state().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(id::<StoryId>(&s)),
                change: ModuleChange::Module {
                    module_code: module.into(),
                    level: ModuleLevel::Basic.into(),
                },
            },
            crate::state::utc_now_ms().unwrap(),
        )
        .unwrap();
    }
    let b = app.call("lib_volume_create", json!({"op_id":op(),"story_id":s}))["volume_id"].clone();
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":s,"volume_id":b}),
    );
    let draft = app.call(
        "ed_doc_create",
        json!({"op_id":op(),"context_id":c,"volume_id":b,"title":"Cửa sông","doc_kind":"prose","language_tag":"vi"}),
    )["doc_id"]
        .clone();
    app.call(
        "lib_volume_delete",
        json!({"op_id":op(),"story_id":s,"volume_id":b,"mode":"archive"}),
    );
    let restore = || {
        let r = op();
        app.call(
            "vault_restore",
            json!({"op_id":r,"object_id":b,"outside_volume":false}),
        );
        r
    };
    let r = restore();

    // Sau lượt khôi phục, tác giả thêm một cảnh dự kiến, một ý tưởng, và viết tiếp Chương.
    let scene = app.call(
        "tl_scene_create",
        json!({"op_id":op(),"context_id":c,"timeline_name":"Timeline chính",
               "fields":{"title":"Trả kiếm"},"position":{"volume_id":b,"before_scene_id":null}}),
    )["scene_id"]
        .clone();
    let idea = app.call(
        "idea_create",
        json!({"scope_id":s,"op_id":op(),"title":"Hải đăng","body":"Mưa"}),
    )["idea_id"]
        .clone();
    place_idea_in_volume(
        &app.state().session().unwrap().vault,
        OpId::new(),
        id(&idea),
        id::<ContextId>(&c),
        id::<VolumeId>(&b),
        crate::state::utc_now_ms().unwrap(),
    )
    .unwrap();
    let target = json!({"context_id":c,"doc_id":chapter["doc_id"]});
    let opened = app.open_main(&target);
    let content = text_content("Chữ vừa lưu trước khi hoàn tác.");
    app.call(
        "ed_doc_save",
        json!({"op_id":op(),"context_id":c,"doc_id":chapter["doc_id"],"pane_id":PANE_ID,
               "expected_rev":opened["revision_id"],"save_kind":"auto","content":content}),
    );

    // Cảnh và ý tưởng về Truyện khi Quyển vào Lưu trữ, và theo Quyển về khi khôi phục (P-G33).
    let placed = |in_volume: bool| {
        let timeline =
            app.call("tl_timeline_list", json!({"context_id":c}))["timelines"][0]["timeline_id"]
                .clone();
        let view = app.call(
            "tl_view_get",
            json!({"context_id":c,"timeline_id":timeline}),
        );
        let group = if in_volume {
            &view["volumes"][0]["planned_scenes"]
        } else {
            &view["unallocated"]
        };
        assert_eq!(group[0]["scene_id"], scene, "{view}");
        let vault = app.state().session().unwrap().vault.clone();
        assert_eq!(
            idea_volume(&vault, id(&idea), id::<ContextId>(&c)).unwrap(),
            in_volume.then(|| id::<VolumeId>(&b))
        );
    };
    let undo = json!({"op_id":op(),"object_id":b,"undo_of_op_id":r});
    app.call("vault_archive", undo.clone());
    placed(false);
    let rows = app.call("vault_archive_list", json!({"limit":24}));
    let mut ids: Vec<Value> = rows["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            assert_eq!(item["root_id"], b);
            item["object_id"].clone()
        })
        .collect();
    let mut expected = vec![b.clone(), chapter["chapter_id"].clone(), draft.clone()];
    ids.sort_by_key(Value::to_string);
    expected.sort_by_key(Value::to_string);
    assert_eq!(ids, expected);
    app.call("vault_archive", undo);

    restore();
    placed(true);
    let drafts = app.call(
        "lib_draft_list",
        json!({"context_id":c,"volume_id":b,"offset":0,"limit":10}),
    );
    assert_eq!(drafts["drafts"][0]["doc_id"], draft);
    assert_eq!(app.open_main(&target)["content"], content);
    for (req, code) in [
        (
            json!({"op_id":op(),"object_id":b,"undo_of_op_id":r}),
            "conflict.state",
        ),
        (json!({"op_id":op(),"object_id":b}), "input.invalid"),
    ] {
        assert_eq!(app.invoke("vault_archive", req).unwrap_err()["code"], code);
    }
}
