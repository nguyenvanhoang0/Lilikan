//! Nghiệm thu P-G20 qua luồng nhật ký và bộ gọi IPC thật: đọc phiên khi tác giả còn đang viết.
use std::{
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use lilikan_core::{
    common::id::{DocId, StoryId},
    foundation::{
        n3_editor::Editor,
        n6_framework::session_recorder::{Edit, EditPlace, Observation, Scope, TransactionKind},
    },
};
use serde_json::{Value, json};
use tauri::{
    ipc::{CallbackFn, InvokeBody, InvokeResponse},
    test::INVOKE_KEY,
    webview::InvokeRequest,
};
use uuid::Uuid;

use super::{
    super::journal::{shifted, start},
    Harness,
};
use crate::journal::{Clock, Journal, Mark, Signal, Timing};

const DAY: &str = "2026-01-15";
const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;
/// 19:10 ngày `DAY` ở UTC+07:00.
const EVENING: i64 = 1_768_479_000_000;

const STORY: StoryId = StoryId(Uuid::from_u128(0x10));
const FIRST: DocId = DocId(Uuid::from_u128(0x20));
const SECOND_DOC: DocId = DocId(Uuid::from_u128(0x21));

/// Một lượt gõ: mốc từ lúc mở kho, Doc, số tiếng.
type Typed = (i64, DocId, u32);

/// Thay bộ ghi của phiên kho bằng bộ ghi nhận mốc của bộ thử, trên cùng kho và cùng luồng nhật ký thật.
fn recorder_at(app: &Harness, utc_ms: i64) -> (Journal, Observation) {
    let session = app.state().session().unwrap();
    session.journal.as_ref().unwrap().close();
    let clock = Clock::new();
    let opened = Observation {
        utc_ms,
        tz_offset_min: 420,
        ..clock.observe(true).unwrap()
    };
    let timing = Timing {
        wait: Duration::from_secs(3600),
        ..Timing::from_defaults().unwrap()
    };
    let editor = Editor::new(session.vault.clone());
    let recorder = Journal::start_at(&editor, &session.vault, clock, timing, Some(opened)).unwrap();
    (recorder, opened)
}

/// Gửi các lượt gõ xen với nhịp quan sát thật cho tới `until`.
fn write(recorder: &Journal, opened: Observation, typed: &[Typed], until: i64) {
    let tick = i64::try_from(Timing::from_defaults().unwrap().tick.as_millis()).unwrap();
    let mut typed = typed.iter().peekable();
    for now in (tick..=until).step_by(usize::try_from(tick).unwrap()) {
        while let Some(&(at, doc, added)) = typed.next_if(|typed| typed.0 <= now) {
            recorder.send(Signal::Marks {
                received: shifted(opened, at, at),
                marks: vec![Mark {
                    age_ms: 0,
                    edit: Edit {
                        doc,
                        place: EditPlace::Text(Scope::Story(STORY)),
                        version_id: None,
                        kind: TransactionKind::Typing,
                        added,
                        removed: 0,
                    },
                }],
            });
        }
        recorder.send(Signal::Tick {
            now: shifted(opened, now, now),
        });
    }
}

/// Mốc muộn nhất một lượt gõ được đọc thấy: `cua_so_sap_xep` cộng `nhip_quan_sat`.
fn delay() -> i64 {
    let timing = Timing::from_defaults().unwrap();
    timing.window_ms + i64::try_from(timing.tick.as_millis()).unwrap()
}

fn output(app: &Harness) -> Value {
    app.call(
        "jour_output_get",
        json!({"scope":"all","from":DAY,"to":DAY,"tz_offset_min":420}),
    )["total"]
        .clone()
}

fn sessions(app: &Harness, from: &str, to: &str) -> Value {
    app.call(
        "jour_session_list",
        json!({"from_day":from,"through_day":to,"filter":{"story":STORY}}),
    )
}

/// Luồng nhật ký nhận tín hiệu không đồng bộ: chờ tới khi đọc đủ chữ.
fn wait_for_words(app: &Harness, words: i64) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while output(app)["words"] != words {
        assert!(Instant::now() < deadline, "{}", output(app));
        thread::sleep(Duration::from_millis(20));
    }
}

fn reopen(app: Harness, root: &Path) -> Harness {
    app.state().close_vault();
    drop(app);
    let app = Harness::with_picker(&root.join("data"), None);
    assert_eq!(app.open_vault()["status"], "opened");
    app
}

// Nghiệm thu P-G20, ca 1, 2: buổi đầu viết liền, mở Hành trình khi phiên còn mở, rồi đóng và mở lại app.
#[test]
fn the_first_evening_is_readable_before_and_after_closing_the_app() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let (recorder, opened) = recorder_at(&app, EVENING);
    let length = 98 * MINUTE;
    let typed: Vec<Typed> = (0..=196)
        .map(|n| (n * 30 * SECOND, FIRST, if n == 0 { 12 } else { 5 }))
        .collect();
    // Dừng nhịp ngay ở mốc trễ nhất: lượt gõ cuối phải đọc được từ đó.
    write(&recorder, opened, &typed, length + delay());
    wait_for_words(&app, 992);

    let while_open = output(&app);
    assert_eq!(while_open, json!({"words":992,"minutes":98.0,"sessions":1}));
    let listed = sessions(&app, DAY, DAY);
    let session = &listed["sessions"][0];
    assert_eq!(session["open"], true, "{listed}");
    assert_eq!(session["started_utc_ms"], EVENING);
    assert_eq!(session["ended_utc_ms"], Value::Null);
    assert_eq!(session["active_ms"], length);
    assert_eq!(session["docs"][0]["words"], 992);

    recorder.send(Signal::Closed {
        now: shifted(opened, length + delay(), length + delay()),
    });
    recorder.close();
    let app = reopen(app, root.path());
    assert_eq!(output(&app), while_open);
    let listed = sessions(&app, DAY, DAY);
    let closed = &listed["sessions"][0];
    assert_eq!(listed["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(closed["session_id"], session["session_id"]);
    assert_eq!(closed["open"], false);
    assert_eq!(closed["end_estimated"], false);
    assert_eq!(closed["ended_utc_ms"], EVENING + length);
    assert_eq!(closed["active_ms"], length);
    assert_eq!(closed["docs"], session["docs"]);
}

// Nghiệm thu P-G20, ca 4: kỳ không có phiên nào trả ngày của phiên gần nhất ở hai phía.
#[test]
fn an_empty_period_names_the_nearest_days_with_a_session() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let empty = sessions(&app, "2026-01-01", DAY);
    assert_eq!(
        empty,
        json!({"sessions":[],"nearest_before_day":null,"nearest_after_day":null})
    );
    let (recorder, opened) = recorder_at(&app, EVENING);
    write(&recorder, opened, &[(0, FIRST, 3)], delay());
    wait_for_words(&app, 3);

    let later = sessions(&app, "2026-02-01", "2026-02-07");
    assert_eq!(later["sessions"], json!([]));
    assert_eq!(later["nearest_before_day"], DAY);
    assert_eq!(later["nearest_after_day"], Value::Null);
    let earlier = sessions(&app, "2026-01-01", "2026-01-07");
    assert_eq!(earlier["nearest_before_day"], Value::Null);
    assert_eq!(earlier["nearest_after_day"], DAY);
}

// Nghiệm thu P-G20, ca 5: bài viết nhiều đứng trước, dù phiên bắt đầu ở bài khác.
#[test]
fn a_session_lists_every_doc_with_the_longest_first() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let (recorder, opened) = recorder_at(&app, EVENING);
    let mut typed = vec![(0, FIRST, 2), (30 * SECOND, FIRST, 1)];
    typed.extend((0..=196).map(|n| ((40 + n * 30) * SECOND, SECOND_DOC, 5)));
    let end = 40 * SECOND + 98 * MINUTE;
    write(&recorder, opened, &typed, end + delay() + 5 * SECOND);
    wait_for_words(&app, 988);

    let listed = sessions(&app, DAY, DAY);
    let session = &listed["sessions"][0];
    assert_eq!(session["doc_id"], json!(FIRST));
    assert_eq!(
        session["docs"],
        json!([
            {"doc_id":SECOND_DOC,"story_id":STORY,"words":985,"active_ms":98 * MINUTE},
            {"doc_id":FIRST,"story_id":STORY,"words":3,"active_ms":30 * SECOND},
        ])
    );
    recorder.close();
}

// Quyết định TL 31/12 ở P-G20: lọc theo Quyển có thể dò lâu, nên lệnh không giữ luồng cửa sổ. Lệnh đồng bộ
// trả lời ngay trên luồng gửi.
#[test]
fn listing_sessions_does_not_run_on_the_window_thread() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let (sender, receiver) = mpsc::channel();
    app.webview.as_ref().clone().on_message(
        InvokeRequest {
            cmd: "jour_session_list".into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: app.webview.url().unwrap(),
            body: InvokeBody::Json(
                json!({"req":{"from_day":DAY,"through_day":DAY,"filter":"all"}}),
            ),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.into(),
        },
        Box::new(move |_, _, response, _, _| {
            let listed = matches!(response, InvokeResponse::Ok(_));
            sender.send((listed, thread::current().id())).unwrap();
        }),
    );
    let (listed, answered_on) = receiver.recv_timeout(Duration::from_secs(60)).unwrap();
    assert!(listed);
    assert_ne!(answered_on, thread::current().id());
}
