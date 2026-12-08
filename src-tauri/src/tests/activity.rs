//! Bộ thử lệnh `cfg_activity_mark`: dấu thao tác editor thành phiên viết, quãng, cụm gõ và dòng đếm
//! của nhật ký (phiếu P-B14; Hợp đồng giao tiếp §2; 17 §6.6 bất biến 1–7).

use std::{thread, time::Duration};

use lilikan_core::{
    common::id::{DocId, OpId},
    foundation::{
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, Selection, cfg_module_set,
        },
        n6_framework::session_recorder::{Edit, Scope, SessionRecorder, TransactionKind},
    },
};
use serde_json::{Value, json};

use super::{
    Harness, PANE_ID,
    journal::{
        Story, count, journal, shifted, standalone_journal, start, story_id, usage_sessions,
    },
    op, text_content,
};
use crate::{
    default_parameter,
    journal::{Mark, Signal, place_mark},
    state::utc_now_ms,
};

impl Harness {
    fn save_text(&self, target: &Value, revision: &Value, text: &str) -> Value {
        self.call(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "expected_rev": revision, "save_kind": "auto",
                    "content": text_content(text) }),
        )["revision_id"]
            .clone()
    }

    fn mark(&self, op_id: &str, target: &Value, revision: &Value, marks: Value) -> Value {
        self.call(
            "cfg_activity_mark",
            json!({ "op_id": op_id, "doc_id": target["doc_id"], "revision_id": revision,
                    "marks": marks }),
        )
    }

    // Mở Doc ở khung chính, gõ hai lượt trong một nhịp lưu, lưu một lần rồi gửi dấu của lượt lưu đó. Hai
    // lượt gõ xảy ra sau khi mở Doc: chờ lâu hơn tuổi của dấu cũ nhất trước khi lưu.
    fn type_twice_in_one_save(&self, target: &Value) {
        let opened = self.open_main(target)["revision_id"].clone();
        thread::sleep(Duration::from_millis(400));
        let revision = self.save_text(target, &opened, "Gió lại về");
        let res = self.mark(
            &op(),
            target,
            &revision,
            json!([
                { "kind": "typing", "age_ms": 300, "added": 1, "removed": 0 },
                { "kind": "typing", "age_ms": 100, "added": 1, "removed": 0 },
            ]),
        );
        assert_eq!(res, json!({ "accepted": true }));
    }
}

fn set_journey_off(app: &Harness, story: &Story) {
    let session = app.state().session().unwrap();
    cfg_module_set(
        &session.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story_id(story)),
            change: ModuleChange::Module {
                module_code: "m08_journey".into(),
                level: Selection::Explicit(ModuleLevel::Off),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
}

fn active_gap_ms() -> i64 {
    default_parameter("phien", "cap_thao_tac_tich_cuc").unwrap() * 1000
}

#[test]
// Nghiệm thu P-B14, C1 của duyệt #86: gõ hai lượt trong một nhịp lưu ở mỗi Doc (M8 tắt) → mỗi Doc có
// quãng viết đúng `cap_thao_tac_tich_cuc`, có phiên viết.
fn two_edits_in_one_save_give_each_doc_a_span_and_a_writing_session() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(2);
    set_journey_off(&app, &story);

    app.type_twice_in_one_save(&story.docs[0]);
    app.type_twice_in_one_save(&story.docs[1]);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'"
        ),
        1
    );
    assert_eq!(usage_sessions(&conn).len(), 1);
    let mut statement = conn
        .prepare("SELECT doc_id, measured_ms FROM act_spans ORDER BY start_utc_ms")
        .unwrap();
    let spans: Vec<(Vec<u8>, i64)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(spans.len(), 2);
    for ((doc, measured), target) in spans.iter().zip(&story.docs) {
        let doc_id: DocId = serde_json::from_value(target["doc_id"].clone()).unwrap();
        assert_eq!(doc, &doc_id.0.as_bytes().to_vec());
        // Hai dấu cách 200 ms theo tuổi; trong `cap_thao_tac_tich_cuc`.
        assert_eq!(*measured, 200);
        assert!(*measured <= active_gap_ms());
    }
    // Mỗi Doc một dòng đếm `typing`, phạm vi là Truyện (bất biến 6).
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_counts WHERE txn_kind = 'typing' AND added = 2
               AND removed = 0 AND scope_kind = 'story'"
        ),
        2
    );
}

#[test]
// Nghiệm thu P-B14: gõ năm phím cách nhau 1 giây rồi dừng → một cụm gõ; dừng 6 giây rồi gõ tiếp → cụm
// mới (`cum_go`). Mốc quy từ tuổi của dấu ở adapter; cụm do N6 tính (`record_edit`).
fn five_keys_a_second_apart_make_one_typing_burst() {
    let root = tempfile::tempdir().unwrap();
    let (app, _vault_id) = start(root.path());
    let story = app.create_story(1);
    let vault = app.state().session().unwrap().vault.clone();
    app.state().close_vault();
    drop(app);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    let doc: DocId = serde_json::from_value(story.docs[0]["doc_id"].clone()).unwrap();
    let received = crate::journal::Clock::new().observe(true).unwrap();
    let received = shifted(received, 20_000, 20_000);
    let mut floor = None;
    let mut bursts = Vec::new();
    for age_ms in [11_000, 10_000, 9_000, 8_000, 7_000, 1_000, 0] {
        let now = place_mark(received, age_ms, floor);
        floor = Some(now);
        bursts.push(recorder.record_edit(
            now,
            Edit {
                doc,
                scope: Scope::Standalone(doc),
                version_id: None,
                kind: TransactionKind::Typing,
                added: 1,
                removed: 0,
            },
        ));
    }
    let second = Some(Duration::from_secs(1));
    assert_eq!(
        bursts,
        [None, second, second, second, second, None, second],
        "four pairs one second apart, then a 6 s pause starts a new burst"
    );
}

#[test]
// Nghiệm thu P-B14: dán và hoàn tác ghi dòng đếm với `txn_kind` đúng, không tạo cặp viết tích cực
// (17 §6.6: cặp bản 1 gồm gõ và xóa).
fn paste_and_undo_count_without_active_pairs() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let opened = app.open_main(target)["revision_id"].clone();
    let revision = app.save_text(target, &opened, "Hà Nội, 2026");
    app.mark(
        &op(),
        target,
        &revision,
        json!([
            { "kind": "paste", "age_ms": 2_000, "added": 2, "removed": 0 },
            { "kind": "undo", "age_ms": 1_000, "added": 0, "removed": 2 },
            { "kind": "paste", "age_ms": 0, "added": 2, "removed": 0 },
        ]),
    );
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 0);
    let mut statement = conn
        .prepare("SELECT txn_kind, added, removed FROM act_counts ORDER BY txn_kind")
        .unwrap();
    let rows: Vec<(String, i64, i64)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        rows,
        [("paste".to_owned(), 4, 0), ("undo".to_owned(), 0, 2)]
    );
}

#[test]
// Nghiệm thu P-B14 (MHT-06): gửi lại `cfg_activity_mark` cùng `op_id` không tăng dòng đếm, không đổi quãng.
fn resending_the_same_marks_changes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let opened = app.open_main(target)["revision_id"].clone();
    thread::sleep(Duration::from_millis(400));
    let revision = app.save_text(target, &opened, "Gió lại về");
    let op_id = op();
    let marks = json!([
        { "kind": "typing", "age_ms": 300, "added": 1, "removed": 0 },
        { "kind": "delete", "age_ms": 100, "added": 0, "removed": 1 },
    ]);
    for _ in 0..2 {
        assert_eq!(
            app.mark(&op_id, target, &revision, marks.clone()),
            json!({ "accepted": true })
        );
    }
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 1);
    assert_eq!(count(&conn, "SELECT SUM(measured_ms) FROM act_spans"), 200);
    assert_eq!(count(&conn, "SELECT SUM(added) FROM act_counts"), 1);
    assert_eq!(count(&conn, "SELECT SUM(removed) FROM act_counts"), 1);
}

#[test]
// Nghiệm thu P-B14 (bất biến 5): không có thao tác thì không có dòng `act_counts` nào; lưu chỉ báo hoạt
// động của phiên sử dụng.
fn no_marks_leave_no_count_rows() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(2);
    let target = &story.docs[0];
    let opened = app.open_main(target)["revision_id"].clone();
    let revision = app.save_text(target, &opened, "Gió lại về");
    // Dấu của Doc chưa mở ở khung chính trong lần mở kho này không được nhận.
    let typing = json!([{ "kind": "typing", "age_ms": 0, "added": 1, "removed": 0 }]);
    assert_eq!(
        app.mark(&op(), &story.docs[1], &revision, typing),
        json!({ "accepted": false })
    );
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_counts"), 0);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 0);
    assert_eq!(usage_sessions(&conn).len(), 1);
}

#[test]
// P-B14: dấu đến sau hoạt động của lượt lưu và sau nhịp quan sát vẫn giữ mốc theo tuổi: quãng đo đúng
// khoảng giữa hai dấu, không có ranh giới đồng hồ giả.
fn marks_older_than_the_save_and_the_tick_keep_their_own_times() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, clock, vault_id) = standalone_journal(root.path());
    let base = clock.observe(true).unwrap();
    let doc = DocId::new();
    let edit = |kind, added| Edit {
        doc,
        scope: Scope::Standalone(doc),
        version_id: None,
        kind,
        added,
        removed: 0,
    };
    // Gõ ở 0 và 4.000 ms; nhịp quan sát ở 3.000 ms; lượt lưu xong ở 6.000 ms; dấu đến ở 6.100 ms.
    recorder.send(Signal::Tick {
        now: shifted(base, 3_000, 3_000),
    });
    recorder.send(Signal::Activity {
        now: shifted(base, 6_000, 6_000),
    });
    recorder.send(Signal::Marks {
        received: shifted(base, 6_100, 6_100),
        marks: vec![
            Mark {
                age_ms: 6_100,
                edit: edit(TransactionKind::Typing, 1),
            },
            Mark {
                age_ms: 2_100,
                edit: edit(TransactionKind::Typing, 1),
            },
        ],
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 7_000, 7_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let sessions = usage_sessions(&conn);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].2.as_deref(), Some("closed"));
    assert_eq!(
        count(&conn, "SELECT SUM(measured_ms) FROM act_spans"),
        4_000
    );
    assert_eq!(
        count(&conn, "SELECT MIN(start_utc_ms) FROM act_spans"),
        base.utc_ms
    );
}
