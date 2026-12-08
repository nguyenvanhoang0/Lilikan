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
            session_recorder::{Observation, RecordingScope},
        },
    },
};
use serde_json::{Value, json};
use tauri::Manager;
use uuid::Uuid;

use super::{Harness, PANE_ID, WORKSPACE_KEY, op, text_content};
use crate::{
    default_parameter,
    journal::{Clock, Journal, Signal, Timing},
    state::{AppState, utc_now_ms},
};

// Khoảng nghỉ ngắn giữa hai thao tác, để mốc đơn điệu tăng.
const BETWEEN_SAVES: Duration = Duration::from_millis(20);

pub(super) struct Story {
    pub(super) id: Value,
    pub(super) docs: Vec<Value>,
}

impl Harness {
    pub(super) fn state(&self) -> tauri::State<'_, AppState> {
        self._app.state::<AppState>()
    }

    pub(super) fn create_story(&self, chapters: usize) -> Story {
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

    pub(super) fn open_main(&self, target: &Value) -> Value {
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

pub(super) fn story_id(story: &Story) -> StoryId {
    serde_json::from_value(story.id.clone()).unwrap()
}

pub(super) fn journal(data: &Path, vault_id: &Value) -> rusqlite::Connection {
    let path = data
        .join("vaults")
        .join(vault_id.as_str().unwrap())
        .join("journal.sqlite3");
    rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

pub(super) fn count(conn: &rusqlite::Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

pub(super) fn start(root: &Path) -> (Harness, Value) {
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

// Bộ ghi riêng trên kho vừa mở. Luồng chờ rất lâu trước khi tự tạo tick, để chỉ các mốc của bộ thử
// được xử lý; ngưỡng ranh giới vẫn theo tham số sinh. Trả kèm mốc mở kho: đó là mốc neo đầu (17 §6.6 bất biến
// 10), nên các mốc bộ thử dựng từ nó có giờ lịch đúng tới mili giây.
pub(super) fn standalone_journal(root: &Path) -> (Journal, Observation, Value) {
    let timing = Timing {
        wait: Duration::from_secs(3600),
        ..Timing::from_defaults().unwrap()
    };
    let (journal, _, opened, vault_id) = standalone_journal_with(root, timing, |opened| opened);
    (journal, opened, vault_id)
}

// Như `standalone_journal`, với nhịp cho trước và mốc mở kho sửa từ mốc thật của đồng hồ (giữ mốc đơn điệu,
// đặt UTC hoặc múi giờ của ca). Trả kèm đồng hồ của luồng để bộ thử lấy mốc cùng gốc.
pub(super) fn standalone_journal_with(
    root: &Path,
    timing: Timing,
    opened: impl FnOnce(Observation) -> Observation,
) -> (Journal, Clock, Observation, Value) {
    let (app, vault_id) = start(root);
    let vault = app.state().session().unwrap().vault.clone();
    app.state().close_vault();
    drop(app);
    let clock = Clock::new();
    let editor = Editor::new(vault.clone());
    let opened = opened(clock.observe(true).unwrap());
    let journal = Journal::start_at(&editor, &vault, clock, timing, Some(opened)).unwrap();
    (journal, clock, opened, vault_id)
}

pub(super) fn shifted(base: Observation, utc_ms: i64, monotonic_ms: i64) -> Observation {
    Observation {
        utc_ms: base.utc_ms + utc_ms,
        monotonic_ms: base.monotonic_ms + monotonic_ms,
        ..base
    }
}

pub(super) fn usage_sessions(
    conn: &rusqlite::Connection,
) -> Vec<(i64, Option<i64>, Option<String>)> {
    let mut statement = conn
        .prepare(
            "SELECT started_utc_ms, ended_utc_ms, end_reason FROM act_sessions
             WHERE session_kind = 'usage' ORDER BY started_utc_ms",
        )
        .unwrap();
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

// Ngưỡng của tham số sinh: Δ đơn điệu vượt nhịp cộng mức lệch là khoảng trống của luồng tick.
fn tick_gap_limit_ms() -> i64 {
    let defaults = Timing::from_defaults().unwrap();
    i64::try_from(defaults.tick.as_millis()).unwrap() + defaults.boundary_ms
}

// Bất biến ranh giới phiên (quyết định 07/12 sau duyệt vòng 2 #86, C3), mỗi bất biến một bộ thử:
// B1 hai mốc liên tiếp trong ngưỡng thì không tách phiên;
// B2 `|ΔUTC − Δđơn điệu|` > `lech_ranh_gioi` thì chốt phiên ở mốc hợp lệ cuối, lý do `clock_changed`;
// B3 `Δđơn điệu` > `nhip_quan_sat + lech_ranh_gioi` (luồng tick không chạy) thì chốt, lý do `sleep`;
// B4 ranh giới không cắt khoảng chưa đo: khoảng vẫn tính theo đồng hồ đơn điệu.
// Các ca dưới gửi thẳng mốc cho luồng nhật ký với nhịp thật dài, nên không có tick trung gian nào
// ngoài các mốc của bộ thử, như khi luồng tick bị dừng lúc máy ngủ.

#[test]
// B1: hoạt động, tick, hoạt động cách nhau đúng ngưỡng (không vượt) vẫn là một phiên.
fn observations_within_both_thresholds_keep_one_session() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let limit = tick_gap_limit_ms();
    let skew = Timing::from_defaults().unwrap().boundary_ms;
    recorder.send(Signal::Activity { now: base });
    recorder.send(Signal::Tick {
        now: shifted(base, limit + skew, limit),
    });
    recorder.send(Signal::Activity {
        now: shifted(base, 2 * limit + skew, 2 * limit),
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 2 * limit + skew + 1_000, 2 * limit + 1_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].2.as_deref(), Some("closed"));
}

#[test]
// B2, duyệt #86 C3: đồng hồ hệ thống chỉnh tới 1 giờ giữa hai tín hiệu cách 1 giây đơn điệu thì nhịp kế
// chốt phiên ở mốc quan sát hợp lệ cuối và thao tác sau mở phiên mới. Chỉ nhịp phát hiện ranh giới (17 §6.6
// bất biến 10, phiếu P-B15), nên nhịp nằm giữa hai tín hiệu.
fn a_forward_clock_change_between_two_signals_splits_the_session() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    recorder.send(Signal::Activity { now: base });
    recorder.send(Signal::Tick {
        now: shifted(base, 3_600_500, 500),
    });
    recorder.send(Signal::Activity {
        now: shifted(base, 3_601_000, 1_000),
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 3_602_000, 2_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 2);
    assert_eq!(
        sessions[0],
        (base.utc_ms, Some(base.utc_ms), Some("clock_changed".into()))
    );
    assert_eq!(sessions[1].0, base.utc_ms + 3_601_000);
}

#[test]
// B3, duyệt vòng 2 #86 C3 (ca của người duyệt): Windows ngủ một phút. QPC chạy cả lúc ngủ nên
// ΔUTC = Δđơn điệu = 60.000 ms, nhưng luồng tick không chạy nên không có tick trung gian. Hoạt động
// trước và sau khi ngủ thuộc hai phiên sử dụng, phiên trước khép ở mốc hợp lệ cuối với lý do `sleep`.
fn a_windows_sleep_without_intermediate_ticks_splits_the_session() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    recorder.send(Signal::Activity { now: base });
    recorder.send(Signal::Tick {
        now: shifted(base, 60_000, 60_000),
    });
    recorder.send(Signal::Activity {
        now: shifted(base, 61_000, 61_000),
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 62_000, 62_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 2);
    assert_eq!(
        sessions[0],
        (base.utc_ms, Some(base.utc_ms), Some("sleep".into()))
    );
    assert_eq!(
        sessions[1],
        (
            base.utc_ms + 61_000,
            Some(base.utc_ms + 61_000),
            Some("closed".into())
        )
    );
}

#[test]
// B3, phiếu P-B15: chỉ nhịp phát hiện ranh giới, nên tín hiệu đến dày hơn nhịp (lưu khi gõ liên tục) không được
// hoãn nhịp; nếu không, khoảng giữa hai nhịp vượt ngưỡng và sinh ranh giới `sleep` giả. Nhịp ngắn thật, tín hiệu
// cách nhau 100 ms trong 2,5 giây rồi nghỉ hai nhịp: vẫn một phiên sử dụng.
fn dense_signals_do_not_delay_the_tick() {
    let root = tempfile::tempdir().unwrap();
    let timing = Timing {
        tick: Duration::from_millis(250),
        wait: Duration::from_millis(250),
        boundary_ms: 750,
        ..Timing::from_defaults().unwrap()
    };
    let (recorder, clock, _, vault_id) =
        standalone_journal_with(root.path(), timing, |opened| opened);
    for _ in 0..25 {
        recorder.send(Signal::Activity {
            now: clock.observe(true).unwrap(),
        });
        thread::sleep(Duration::from_millis(100));
    }
    // Hai nhịp sau tín hiệu cuối, trước khi đóng.
    thread::sleep(Duration::from_millis(500));
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let reasons: Vec<Option<String>> = usage_sessions(&conn)
        .into_iter()
        .map(|(_, _, reason)| reason)
        .collect();
    assert_eq!(reasons, [Some("closed".to_owned())]);
}

#[test]
// B2 trên nền tảng có đồng hồ đơn điệu dừng khi ngủ: đơn điệu chỉ tiến một nhịp trong khi UTC tiến
// 2 giờ; nhịp quan sát nhận ranh giới theo độ lệch hai đồng hồ, thao tác sau mở phiên mới.
fn a_utc_jump_over_a_paused_monotonic_clock_splits_the_session() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    recorder.send(Signal::Activity { now: base });
    recorder.send(Signal::Tick {
        now: shifted(base, 7_200_000, 5_000),
    });
    recorder.send(Signal::Activity {
        now: shifted(base, 7_200_500, 5_500),
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 7_201_000, 6_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 2);
    assert_eq!(
        sessions[0],
        (base.utc_ms, Some(base.utc_ms), Some("clock_changed".into()))
    );
    assert_eq!(sessions[1].0, base.utc_ms + 7_200_500);
}

#[test]
// B4: ngủ máy khi phạm vi đang tắt ghi không cắt khoảng chưa đo; khoảng kéo tới mốc đóng theo đồng
// hồ đơn điệu (17 §6.6, MHT-04).
fn a_sleep_boundary_keeps_the_unmeasured_gap_on_the_monotonic_clock() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, opened, vault_id) = standalone_journal(root.path());
    let base = Observation {
        recording_enabled: false,
        ..opened
    };
    let scope = RecordingScope::Story(StoryId(Uuid::new_v4()));
    recorder.send(Signal::Opened {
        now: base,
        disabled: vec![scope],
    });
    recorder.send(Signal::Tick {
        now: shifted(base, 60_000, 60_000),
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 62_000, 62_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_sessions"), 0);
    let gaps: Vec<(i64, i64)> = conn
        .prepare("SELECT start_utc_ms, end_utc_ms FROM act_unmeasured")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(gaps, vec![(base.utc_ms, base.utc_ms + 62_000)]);
}

#[test]
// Duyệt vòng 2 #86 C5 (MHT-06): lượt lưu đầu đã commit nhưng phản hồi không tới giao diện; giao diện
// gửi lại nguyên yêu cầu cùng `op_id` sau `[luu] cho_ket_qua_toi_da`. Hai lượt trả cùng revision, và
// lượt gửi lại không phải hoạt động mới nên mốc kết phiên sử dụng không đổi.
fn resending_the_same_save_keeps_the_usage_session_end() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let opened = app.open_main(target);
    thread::sleep(BETWEEN_SAVES);
    let save = json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                       "pane_id": PANE_ID, "expected_rev": opened["revision_id"], "save_kind": "auto",
                       "content": text_content("Mưa về") });
    let first = app.call("ed_doc_save", save.clone());
    let first_returned = utc_now_ms().unwrap();
    let wait = default_parameter("luu", "cho_ket_qua_toi_da").unwrap();
    thread::sleep(Duration::from_millis(u64::try_from(wait).unwrap()));
    let resent = app.call("ed_doc_save", save);
    assert_eq!(resent["revision_id"], first["revision_id"]);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 1);
    let ended = sessions[0].1.unwrap();
    // Giờ lịch suy từ mốc neo (17 §6.6 bất biến 10) lệch UTC thật dưới `lech_ranh_gioi`; lượt gửi lại đến sau
    // `cho_ket_qua_toi_da`, xa hơn nhiều.
    let skew = Timing::from_defaults().unwrap().boundary_ms;
    assert!(
        ended <= first_returned + skew,
        "usage session ended {} ms after the first save returned",
        ended - first_returned
    );
}
