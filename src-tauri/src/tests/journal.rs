//! Bộ thử nối bộ ghi phiên và trạng thái khung qua adapter (phiếu P-B12).

use std::{path::Path, thread, time::Duration};

use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::n6_framework::configuration::{
        CfgLocalSetReq, CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, Selection,
        cfg_local_set, cfg_module_set,
    },
};
use serde_json::{Value, json};
use tauri::Manager;

use super::{Harness, PANE_ID, WORKSPACE_KEY, op, text_content};
use crate::state::{AppState, utc_now_ms};

// Hai lần lưu cách nhau đủ để đồng hồ đơn điệu tăng: cặp thao tác cần khoảng dương (17 §6.6).
const BETWEEN_SAVES: Duration = Duration::from_millis(20);

struct Story {
    id: Value,
    docs: Vec<Value>,
}

impl Harness {
    fn state(&self) -> tauri::State<'_, AppState> {
        self._app.state::<AppState>()
    }

    fn create_story(&self, chapters: usize) -> Story {
        let id = self.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let context_id =
            self.call("lib_story_get", json!({ "story_id": id }))["context_id"].clone();
        let docs = (0..chapters)
            .map(|_| {
                let chapter = self.call(
                    "lib_chapter_create",
                    json!({ "op_id": op(), "story_id": id, "context_id": null, "volume_id": null }),
                );
                json!({ "context_id": context_id, "doc_id": chapter["doc_id"] })
            })
            .collect();
        Story { id, docs }
    }

    fn open_main(&self, target: &Value) -> Value {
        self.call(
            "ed_doc_open",
            json!({ "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY }),
        )
    }

    // Mở Doc ở khung chính rồi lưu hai lần, như hai nhịp tự lưu khi đang gõ.
    fn type_twice(&self, target: &Value) {
        let mut revision = self.open_main(target)["revision_id"].clone();
        for text in ["Gió lại", "Gió lại về bến."] {
            thread::sleep(BETWEEN_SAVES);
            revision = self.call(
                "ed_doc_save",
                json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                        "pane_id": PANE_ID, "expected_rev": revision, "save_kind": "auto",
                        "content": text_content(text) }),
            )["revision_id"]
                .clone();
        }
    }
}

fn story_id(story: &Story) -> StoryId {
    serde_json::from_value(story.id.clone()).unwrap()
}

fn journal(data: &Path, vault_id: &Value) -> rusqlite::Connection {
    let path = data
        .join("vaults")
        .join(vault_id.as_str().unwrap())
        .join("journal.sqlite3");
    rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

fn count(conn: &rusqlite::Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn start(root: &Path) -> (Harness, Value) {
    let data = root.join("data");
    let folder = root.join("Kho truyện");
    std::fs::create_dir_all(&folder).unwrap();
    let app = Harness::with_picker(&data, Some(folder));
    let vault_id = app.open_vault()["vault_id"].clone();
    (app, vault_id)
}

#[test]
// Nghiệm thu P-B12: gõ ở hai Doc rồi đóng kho, nhật ký có phiên và quãng đúng khi M8 tắt.
fn records_sessions_and_spans_in_two_docs_while_journey_is_off() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(2);
    let session = app.state().session().unwrap();
    cfg_module_set(
        &session.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story_id(&story)),
            change: ModuleChange::Module {
                module_code: "m08_journey".into(),
                level: Selection::Explicit(ModuleLevel::Off),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();

    app.type_twice(&story.docs[0]);
    app.type_twice(&story.docs[1]);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'usage'"
        ),
        1
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'"
        ),
        1
    );
    // Đóng kho khép mọi phiên tại mốc đóng.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE ended_utc_ms IS NULL OR end_reason IS NOT 'closed'"
        ),
        0
    );
    // Đổi Doc cắt quãng: mỗi Doc một quãng từ cặp lưu của chính nó (C03-2).
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 2);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_spans WHERE measured_ms <= 0"
        ),
        0
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_unmeasured"), 0);
}

#[test]
// P-B12: cờ ghi là giá trị hiệu lực tại Doc; Truyện tắt ghi thì không có phiên mà có khoảng chưa đo
// của Truyện, khép khi đóng kho.
fn a_story_with_recording_off_leaves_an_unmeasured_gap_only() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let session = app.state().session().unwrap();
    cfg_local_set(
        &session.vault,
        CfgLocalSetReq {
            op_id: OpId::new(),
            key: "journal.enabled".into(),
            target: Some(ScopeTarget::Story(story_id(&story))),
            value: json!(false),
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();

    app.type_twice(&story.docs[0]);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_sessions"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 0);
    let story_bytes = story_id(&story).0.as_bytes().to_vec();
    let (kind, scope, open): (String, Vec<u8>, i64) = conn
        .query_row(
            "SELECT scope_kind, scope_id, end_utc_ms IS NULL FROM act_unmeasured",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((kind.as_str(), scope, open), ("story", story_bytes, 0));
}

#[test]
// Nghiệm thu P-B12: xóa điểm Viết tiếp cấp không gian, khởi động lại thì Viết tiếp lấy Doc của khung
// chính theo `local_panes` và báo nguồn dự phòng cho SD-02.
fn startup_without_a_space_point_falls_back_to_the_main_pane() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let (app, vault_id) = start(root.path());
    let story = app.create_story(2);
    let opened = app.open_main(&story.docs[0]);
    let point = json!({ "target": story.docs[0], "version_id": opened["version_id"],
                        "revision_id": opened["revision_id"], "caret": null, "scroll_ratio": null });
    app.call(
        "ed_resume_set",
        json!({ "op_id": op(), "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" }, "point": point }),
    );
    app.open_main(&story.docs[1]);
    let saved = app.call(
        "ed_resume_get",
        json!({ "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" } }),
    );
    assert_eq!(saved["point"]["target"], story.docs[0]);
    assert_eq!(saved["point_source"], json!("saved_point"));
    app.state().close_vault();
    drop(app);

    let workspace = data
        .join("vaults")
        .join(vault_id.as_str().unwrap())
        .join("workspace.sqlite3");
    rusqlite::Connection::open(workspace)
        .unwrap()
        .execute(
            "DELETE FROM local_resume_points WHERE workspace_key = ?1 AND resume_kind = 'space'",
            [WORKSPACE_KEY],
        )
        .unwrap();

    let app = Harness::with_picker(&data, None);
    assert_eq!(app.open_vault()["status"], json!("opened"));
    let fallback = app.call(
        "ed_resume_get",
        json!({ "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" } }),
    );
    assert_eq!(fallback["point"]["target"], story.docs[1]);
    assert_eq!(fallback["point_source"], json!("main_pane"));
    assert_eq!(fallback["reason"], Value::Null);
    app.state().close_vault();
}

#[test]
// MHT-06: gửi lại cùng `op_id` không thành thao tác gõ thứ hai, nên một lần lưu không tạo cặp quãng.
fn resending_a_save_is_not_a_second_edit() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let revision = app.open_main(target)["revision_id"].clone();
    let save = json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                       "pane_id": PANE_ID, "expected_rev": revision, "save_kind": "auto",
                       "content": text_content("Gió lại") });
    let first = app.call("ed_doc_save", save.clone());
    thread::sleep(BETWEEN_SAVES);
    assert_eq!(app.call("ed_doc_save", save), first);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'"
        ),
        1
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 0);
}
