//! Nghiệm thu P-G98 qua lệnh và luồng nhật ký thật: số phút ngừng tay tác giả đặt có hiệu lực đúng lúc đổi.
use std::{path::Path, sync::mpsc};

use lilikan_core::{common::id::DocId, foundation::n6_framework::session_recorder::Observation};

use super::{
    activity::typing_mark,
    journal::{count, journal, shifted, standalone_journal, start},
    *,
};
use crate::journal::{Clock, Journal, Signal};

const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;

fn set_gap(app: &Harness, minutes: i64) {
    app.call(
        "cfg_local_set",
        json!({ "op_id": op(), "key": "journal.active_gap_min", "target": null, "value": minutes }),
    );
}

fn measured(root: &Path, vault_id: &Value) -> i64 {
    count(
        &journal(&root.join("data"), vault_id),
        "SELECT COALESCE(SUM(measured_ms), 0) FROM act_spans",
    )
}

fn typed(recorder: &Journal, doc: DocId, received: Observation, age_ms: i64) {
    recorder.send(Signal::Marks {
        received,
        marks: vec![typing_mark(doc, u32::try_from(age_ms).unwrap())],
    });
}

fn change(recorder: &Journal, now: Observation, minutes: i64) {
    recorder.send(Signal::ActiveGapChanged {
        now: Observation {
            active_gap_ms: minutes * MINUTE,
            ..now
        },
    });
}

/// Hai lượt gõ cách nhau bốn phút trên bộ ghi của chính kho đang mở, sau mọi mốc thật của bộ thử.
fn type_four_minutes_apart(app: &Harness) {
    let session = app.state().session().unwrap();
    let recorder = session.journal.as_ref().unwrap();
    let later = Observation {
        monotonic_ms: 1_000 * MINUTE,
        ..Clock::new().observe(true).unwrap()
    };
    let doc = DocId::new();
    typed(recorder, doc, later, 0);
    typed(recorder, doc, shifted(later, 4 * MINUTE, 4 * MINUTE), 0);
}

// Ca 3: lệnh ghi thiết lập báo ngay cho bộ ghi. Ca 7: kho chưa đặt số thì khoảng bốn phút không tính.
#[test]
fn the_command_changes_the_limit_of_the_open_vault() {
    for (minutes, expected) in [(None, 0), (Some(5), 4 * MINUTE), (Some(1), 0)] {
        let root = tempfile::tempdir().unwrap();
        let (app, vault_id) = start(root.path());
        if let Some(minutes) = minutes {
            set_gap(&app, minutes);
        }
        type_four_minutes_apart(&app);
        app.state().close_vault();
        assert_eq!(measured(root.path(), &vault_id), expected, "{minutes:?}");
    }
}

// Ca 2, 3: số đã đặt còn hiệu lực ở lần mở kho sau.
#[test]
fn the_saved_limit_is_used_after_reopening() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    set_gap(&app, 5);
    app.state().close_vault();
    drop(app);
    let app = Harness::with_picker(&root.path().join("data"), None);
    assert_eq!(app.open_vault()["status"], "opened");
    type_four_minutes_apart(&app);
    app.state().close_vault();
    assert_eq!(measured(root.path(), &vault_id), 4 * MINUTE);
}

// Ca 2: lệnh gửi 0 hay 500 thì lõi từ chối và số đang có giữ nguyên.
#[test]
fn the_command_refuses_minutes_outside_the_range() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    for value in [json!(0), json!(500), json!(2.5), json!("")] {
        let error = app
            .invoke(
                "cfg_local_set",
                json!({ "op_id": op(), "key": "journal.active_gap_min", "target": null, "value": value }),
            )
            .unwrap_err();
        assert_eq!(error["code"], "input.invalid", "{value}");
    }
    let saved = app.call(
        "cfg_local_get",
        json!({ "key": "journal.active_gap_min", "target": null }),
    );
    assert_eq!(saved["value"], 3);
}

// Ca 3, Bất biến 1, 3: đổi 3 sang 5 giữa buổi. Lượt gõ trước lúc đổi mà dấu tới sau, kể cả khi một lượt sao lưu đã xả
// cửa sổ ở giữa, vẫn theo số cũ. Lượt gõ sau lúc đổi theo số mới. Phần đã đo còn nguyên, vẫn một phiên viết.
#[test]
fn a_late_mark_keeps_the_limit_of_the_moment_it_was_typed() {
    for settled in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (recorder, base, vault_id) = standalone_journal(root.path());
        let doc = DocId::new();
        let at = |ms: i64| shifted(base, ms, ms);
        typed(&recorder, doc, at(SECOND), 0);
        typed(&recorder, doc, at(2 * MINUTE), 0);
        // Gõ ở phút thứ 6, đổi số một giây sau; dấu tới sau lúc đổi ba giây.
        change(&recorder, at(6 * MINUTE + SECOND), 5);
        if settled {
            let now = at(6 * MINUTE + 2 * SECOND);
            let (done, settled) = mpsc::channel();
            recorder.send(Signal::Activity { now });
            recorder.send(Signal::Settle { now, done });
            settled.recv().unwrap();
        }
        typed(&recorder, doc, at(6 * MINUTE + 4 * SECOND), 4 * SECOND);
        typed(&recorder, doc, at(10 * MINUTE), 0);
        recorder.send(Signal::Closed {
            now: at(10 * MINUTE + SECOND),
        });
        recorder.close();

        let conn = journal(&root.path().join("data"), &vault_id);
        // Mốc của lượt tới muộn kẹp vào mốc đã phát cuối khi cửa sổ đã xả.
        let clamped = if settled { 2 * SECOND } else { 0 };
        let spans: Vec<i64> = conn
            .prepare("SELECT measured_ms FROM act_spans ORDER BY start_utc_ms")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(
            spans,
            [2 * MINUTE - SECOND, 4 * MINUTE - clamped],
            "settled = {settled}"
        );
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'"
            ),
            1
        );
    }
}
