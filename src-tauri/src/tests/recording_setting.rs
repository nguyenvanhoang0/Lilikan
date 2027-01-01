//! Nghiệm thu P-F51 phần 2 qua lệnh thật: đổi `journal.enabled` thì phiên và khoảng chưa đo theo ngay lúc đổi.
use std::{thread, time::Duration};

use super::{
    journal::{Story, count, journal, start},
    *,
};

// Đủ xa để mốc lúc đổi tách khỏi mốc lúc đóng kho.
const LATER: Duration = Duration::from_millis(300);

fn set_recording(app: &Harness, target: &Value, value: Value) {
    app.call(
        "cfg_local_set",
        json!({ "op_id": op(), "key": "journal.enabled", "target": target, "value": value }),
    );
}

fn story_target(story: &Story) -> Value {
    json!({ "kind": "story", "id": story.id })
}

fn session_ends(conn: &rusqlite::Connection) -> Vec<(String, String, i64)> {
    conn.prepare(
        "SELECT session_kind, end_reason, ended_utc_ms FROM act_sessions ORDER BY started_utc_ms, session_kind",
    )
    .unwrap()
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

fn gaps(conn: &rusqlite::Connection) -> Vec<(String, i64, i64)> {
    conn.prepare(
        "SELECT scope_kind, start_utc_ms, end_utc_ms FROM act_unmeasured ORDER BY start_utc_ms",
    )
    .unwrap()
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

#[test]
// Ca 1, 1b: tắt ở Cài đặt rồi không mở Chương nào nữa. Phiên khép tại lúc tắt, khoảng chưa đo bắt đầu từ đó.
fn turning_recording_off_ends_the_open_sessions_and_opens_a_gap() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    app.type_twice_in_one_save(&story.docs[0]);
    set_recording(&app, &Value::Null, json!(false));
    thread::sleep(LATER);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    let ends = session_ends(&conn);
    assert_eq!(ends.len(), 2, "{ends:?}");
    for (kind, reason, _) in &ends {
        assert_eq!(reason, "recording_disabled", "{kind}");
    }
    let gaps = gaps(&conn);
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].0, "library");
    assert!(gaps[0].2 - gaps[0].1 >= 300, "{gaps:?}");
}

#[test]
// Ca 1: gõ tiếp sau khi tắt không thêm phiên, quãng hay chữ; chữ của Chương vẫn lưu (Bất biến 1, 3).
// Ca 2: bật lại thì ghi từ lúc bật, khoảng giữa giữ nguyên.
fn typing_while_off_adds_nothing_and_turning_on_records_again() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let doc = &story.docs[0];
    app.type_twice_in_one_save(doc);
    set_recording(&app, &Value::Null, json!(false));
    let opened = app.open_main(doc)["revision_id"].clone();
    thread::sleep(LATER);
    let saved = app.save_text(doc, &opened, "Gió lại về bến");
    app.mark(
        &op(),
        doc,
        &saved,
        json!([{ "kind": "typing", "age_ms": 50, "added": 1, "removed": 0 }]),
    );
    assert_ne!(saved, opened);
    set_recording(&app, &Value::Null, json!(true));
    // Không mở lại Chương: bộ ghi biết ngay từ lệnh ghi thiết lập.
    thread::sleep(LATER);
    let again = app.save_text(doc, &saved, "Gió lại về bến xưa");
    app.mark(
        &op(),
        doc,
        &again,
        json!([
            { "kind": "typing", "age_ms": 100, "added": 1, "removed": 0 },
            { "kind": "typing", "age_ms": 50, "added": 1, "removed": 0 },
        ]),
    );
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(
            &conn,
            "SELECT SUM(words_added) FROM act_daily_totals WHERE scope_kind = 'all'"
        ),
        4
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'"
        ),
        2
    );
    let gaps = gaps(&conn);
    assert_eq!(gaps.len(), 1);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions, act_unmeasured
             WHERE session_kind = 'writing' AND started_utc_ms < end_utc_ms
               AND ended_utc_ms > start_utc_ms"
        ),
        0
    );
}

#[test]
// Ca 3: Thư viện bật, tắt riêng một Truyện rồi chọn lại «Theo Thư viện»: khoảng của Truyện khép ngay lúc chọn lại.
fn choosing_the_library_setting_again_closes_the_story_gap() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    app.type_twice_in_one_save(&story.docs[0]);
    set_recording(&app, &story_target(&story), json!(false));
    thread::sleep(LATER);
    set_recording(&app, &story_target(&story), Value::Null);
    thread::sleep(LATER * 2);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    for (kind, reason, _) in session_ends(&conn) {
        assert_eq!(reason, "recording_disabled", "{kind}");
    }
    let gaps = gaps(&conn);
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].0, "story");
    let length = gaps[0].2 - gaps[0].1;
    assert!((300..600).contains(&length), "{length}");
}

#[test]
// Ca 3: tắt riêng Truyện B khi đang viết Truyện A thì phiên của A không bị khép.
fn turning_another_story_off_keeps_the_open_session() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let other = app.create_story(1);
    app.type_twice_in_one_save(&story.docs[0]);
    set_recording(&app, &story_target(&other), json!(false));
    thread::sleep(LATER);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    for (kind, reason, _) in session_ends(&conn) {
        assert_eq!(reason, "closed", "{kind}");
    }
    assert_eq!(gaps(&conn).len(), 1);
}
