//! Mốc cuối phiên qua lệnh thật (P-F44): chạy lại đúng chuỗi lượt lưu mà giao diện gửi, ghi ở `session-saves.json` và
//! được `session-end.test.js` so với phiên viết thật.

use serde::Deserialize;
use serde_json::{Value, json};
use tauri::Manager;

use super::{
    Harness, PANE_ID,
    journal::{count, journal, start},
    op, revision_count, text_content,
};
use crate::state::AppState;

const LAST_NIGHT: &str = "Bản tối qua";

#[derive(Deserialize)]
struct Scenario {
    name: String,
    saves: Vec<Save>,
    new_revisions: i64,
    marks: usize,
}

#[derive(Deserialize)]
struct Save {
    save_kind: String,
    text: String,
}

fn scenarios() -> Vec<Scenario> {
    serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-f44/session-saves.json"
    ))
    .unwrap()
}

/// Chương có bản của tối qua chưa gắn mốc, như sau khi app sập; trả thêm revision của bản đó.
fn chapter_after_a_crash(app: &Harness) -> (Value, Value) {
    let target = app.create_story(1).docs[0].clone();
    let opened = app.open_main(&target);
    let last_night = save(
        app,
        &target,
        &opened["revision_id"],
        &op(),
        "auto",
        LAST_NIGHT,
    );
    app.open_main(&target);
    (target, last_night)
}

fn save(
    app: &Harness,
    target: &Value,
    expected_rev: &Value,
    op_id: &str,
    save_kind: &str,
    text: &str,
) -> Value {
    app.call(
        "ed_doc_save",
        json!({
            "op_id": op_id, "context_id": target["context_id"], "doc_id": target["doc_id"],
            "pane_id": PANE_ID, "expected_rev": expected_rev, "save_kind": save_kind,
            "content": text_content(text),
        }),
    )["revision_id"]
        .clone()
}

/// Revision của mọi mốc cuối phiên của Doc.
fn session_marks(app: &Harness, target: &Value) -> Vec<Value> {
    let list = app.call(
        "ver_list",
        json!({ "context_id": target["context_id"], "doc_id": target["doc_id"] }),
    );
    list["checkpoints"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|mark| mark["checkpoint_kind"] == "session_end")
        .map(|mark| mark["revision_id"].clone())
        .collect()
}

#[test]
// Ca 1, 2, 3, 5b: phiên có sửa có đúng một mốc ở bản cuối; phiên không sửa không gắn mốc cho bản tối qua.
fn the_saves_of_the_page_leave_one_mark_on_the_last_text() {
    for scenario in scenarios() {
        let root = tempfile::tempdir().unwrap();
        let (app, vault_id) = start(root.path());
        let (target, last_night) = chapter_after_a_crash(&app);
        let data = root.path().join("data");
        let before = revision_count(&data, &vault_id, &target["doc_id"]);

        let mut revision = last_night;
        for step in &scenario.saves {
            revision = save(&app, &target, &revision, &op(), &step.save_kind, &step.text);
        }

        let name = &scenario.name;
        assert_eq!(
            revision_count(&data, &vault_id, &target["doc_id"]) - before,
            scenario.new_revisions,
            "{name}"
        );
        let expected = vec![revision; scenario.marks];
        assert_eq!(session_marks(&app, &target), expected, "{name}");
    }
}

#[test]
// Ca 5: lượt ghi mốc đã ghi mà mất phản hồi; gửi lại cùng `op_id` hay lượt khép sau không thêm mốc.
fn resending_the_mark_keeps_one() {
    let root = tempfile::tempdir().unwrap();
    let (app, _vault_id) = start(root.path());
    let (target, last_night) = chapter_after_a_crash(&app);
    let written = save(&app, &target, &last_night, &op(), "auto", "Tối nay");
    let mark = op();
    for op_id in [&mark, &mark, &op()] {
        assert_eq!(
            save(&app, &target, &written, op_id, "session_end", "Tối nay"),
            written
        );
    }
    assert_eq!(session_marks(&app, &target), [written]);
}

#[test]
// Ca 7: lượt chỉ gắn mốc không phải một lần viết, nên Hành trình viết không có thêm dòng nào.
fn the_mark_alone_adds_nothing_to_the_journal() {
    let totals = |with_mark: bool| {
        let root = tempfile::tempdir().unwrap();
        let (app, vault_id) = start(root.path());
        let (target, last_night) = chapter_after_a_crash(&app);
        let written = save(&app, &target, &last_night, &op(), "auto", "Tối nay");
        if with_mark {
            save(&app, &target, &written, &op(), "session_end", "Tối nay");
        }
        app.webview.state::<AppState>().close_vault();
        let conn = journal(&root.path().join("data"), &vault_id);
        [
            "act_sessions",
            "act_spans",
            "act_counts",
            "act_daily_totals",
        ]
        .map(|table| count(&conn, &format!("SELECT COUNT(*) FROM {table}")))
    };
    assert_eq!(totals(true), totals(false));
}
