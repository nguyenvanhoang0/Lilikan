//! Bộ thử nối bộ ghi phiên và trạng thái khung qua adapter (phiếu P-B12).

use std::{path::Path, thread, time::Duration};

use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::{
        n3_editor::Editor,
        n6_framework::{
            configuration::{
                CfgLocalSetReq, CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, Selection,
                cfg_local_set, cfg_module_set,
            },
            session_recorder::Observation,
        },
    },
};
use serde_json::{Value, json};
use tauri::Manager;

use super::{Harness, PANE_ID, WORKSPACE_KEY, op, text_content};
use crate::{
    journal::{Clock, Journal, Signal, Timing},
    state::{AppState, utc_now_ms},
};

// Khoảng nghỉ ngắn giữa hai thao tác, để mốc đơn điệu tăng.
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
// Nghiệm thu P-B12 (quyết định 07/12, duyệt #86 C1): gõ ở hai Doc rồi đóng kho, nhật ký có phiên
// đúng khi M8 tắt; không có quãng hay dòng đếm suy từ lần lưu (việc của P-B14).
fn records_sessions_without_spans_or_counts_in_two_docs_while_journey_is_off() {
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
        0
    );
    // Đóng kho khép mọi phiên tại mốc đóng.
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE ended_utc_ms IS NULL OR end_reason IS NOT 'closed'"
        ),
        0
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_counts"), 0);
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
// Duyệt #86 C2: mở lại kho khi Truyện vẫn tắt ghi mở khoảng chưa đo mới tại mốc mở kho, kể cả khi
// chưa mở Doc nào (17 §6.6 bất biến 3).
fn reopening_with_recording_off_starts_a_new_gap_before_any_doc_opens() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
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
    drop(session);
    app.open_main(&story.docs[0]);
    app.state().close_vault();
    drop(app);

    let app = Harness::with_picker(&data, None);
    assert_eq!(app.open_vault()["status"], json!("opened"));
    thread::sleep(BETWEEN_SAVES);
    app.state().close_vault();

    let conn = journal(&data, &vault_id);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(DISTINCT gap_id) FROM act_unmeasured WHERE scope_kind = 'story'"
        ),
        2
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_unmeasured WHERE end_utc_ms IS NULL"
        ),
        0
    );
}

// Bộ ghi riêng trên kho vừa mở, với nhịp quan sát dài để chỉ các mốc của bộ thử được xử lý.
fn standalone_journal(root: &Path) -> (Journal, Clock, Value) {
    let (app, vault_id) = start(root);
    let vault = app.state().session().unwrap().vault.clone();
    app.state().close_vault();
    drop(app);
    let clock = Clock::new();
    let timing = Timing {
        tick: Duration::from_secs(3600),
        ..Timing::from_defaults().unwrap()
    };
    let editor = Editor::new(vault.clone());
    let journal = Journal::start(&editor, &vault, clock, timing).unwrap();
    (journal, clock, vault_id)
}

fn shifted(base: Observation, utc_ms: i64, monotonic_ms: i64) -> Observation {
    Observation {
        utc_ms: base.utc_ms + utc_ms,
        monotonic_ms: base.monotonic_ms + monotonic_ms,
        ..base
    }
}

fn usage_sessions(conn: &rusqlite::Connection) -> Vec<(i64, Option<i64>)> {
    let mut statement = conn
        .prepare(
            "SELECT started_utc_ms, ended_utc_ms FROM act_sessions
             WHERE session_kind = 'usage' ORDER BY started_utc_ms",
        )
        .unwrap();
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
// Duyệt #86 C3: đồng hồ hệ thống chỉnh tới 1 giờ giữa hai tín hiệu cách 1 giây đơn điệu thì chốt
// phiên ở mốc quan sát hợp lệ cuối và mở phiên mới từ thao tác sau.
fn a_forward_clock_change_between_two_signals_splits_the_session() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, clock, vault_id) = standalone_journal(root.path());
    let base = clock.observe(true).unwrap();
    recorder.send(Signal::Activity { now: base });
    recorder.send(Signal::Activity {
        now: shifted(base, 3_601_000, 1_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0], (base.utc_ms, Some(base.utc_ms)));
    assert_eq!(sessions[1].0, base.utc_ms + 3_601_000);
}

#[test]
// Duyệt #86 C3: mô phỏng ngủ máy, đồng hồ đơn điệu chỉ tiến một nhịp trong khi giờ UTC tiến 2 giờ;
// nhịp quan sát nhận ranh giới, thao tác sau mở phiên mới.
fn a_sleep_seen_by_the_observation_tick_splits_the_session() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, clock, vault_id) = standalone_journal(root.path());
    let base = clock.observe(true).unwrap();
    recorder.send(Signal::Activity { now: base });
    recorder.send(Signal::Tick {
        now: shifted(base, 7_200_000, 5_000),
    });
    recorder.send(Signal::Activity {
        now: shifted(base, 7_200_500, 5_500),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0], (base.utc_ms, Some(base.utc_ms)));
    assert_eq!(sessions[1].0, base.utc_ms + 7_200_500);
}
