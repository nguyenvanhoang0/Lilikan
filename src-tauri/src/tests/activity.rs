//! Bộ thử lệnh `cfg_activity_mark`: dấu thao tác editor thành phiên viết, quãng, cụm gõ và dòng đếm
//! của nhật ký (phiếu P-B14; Hợp đồng giao tiếp §2; 17 §6.6 bất biến 1–7).

use std::{thread, time::Duration};

use lilikan_core::{
    common::id::{DocId, OpId, StoryId},
    foundation::{
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, Selection, cfg_module_set,
        },
        n6_framework::session_recorder::{
            Edit, EditPlace, Observation, RecordingScope, Scope, SessionRecorder, TransactionKind,
        },
    },
};
use serde_json::{Value, json};

use super::{
    Harness, PANE_ID,
    journal::{
        Story, count, journal, shifted, standalone_journal, standalone_journal_with, start,
        story_id, usage_sessions,
    },
    op, text_content,
};
use crate::{
    default_parameter,
    journal::{Mark, Signal, Timing, place_mark},
    state::utc_now_ms,
};

mod wiki;

impl Harness {
    pub(super) fn save_text(&self, target: &Value, revision: &Value, text: &str) -> Value {
        self.call(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "expected_rev": revision, "save_kind": "auto",
                    "content": text_content(text) }),
        )["revision_id"]
            .clone()
    }

    pub(super) fn mark(
        &self,
        op_id: &str,
        target: &Value,
        revision: &Value,
        marks: Value,
    ) -> Value {
        self.call(
            "cfg_activity_mark",
            json!({ "op_id": op_id, "doc_id": target["doc_id"], "revision_id": revision,
                    "marks": marks }),
        )
    }

    // Mở Doc ở khung chính, gõ hai lượt trong một nhịp lưu, lưu một lần rồi gửi dấu của lượt lưu đó. Hai
    // lượt gõ xảy ra sau khi mở Doc: chờ lâu hơn tuổi của dấu cũ nhất trước khi lưu.
    pub(super) fn type_twice_in_one_save(&self, target: &Value) {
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
        floor = Some(now.monotonic_ms);
        bursts.push(recorder.record_edit(
            now,
            Edit {
                doc,
                place: EditPlace::Text(Scope::Standalone(doc)),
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
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let doc = DocId::new();
    let edit = |kind, added| Edit {
        doc,
        place: EditPlace::Text(Scope::Standalone(doc)),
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

#[test]
// Duyệt vòng 1 #93 C3 (MHT-06): adapter nhớ mọi `op_id` của lần mở kho. Thứ tự r1(op1) → r2(op2) → r1(op1)
// không đếm lô r1 hai lần.
fn resending_an_older_batch_after_a_newer_one_changes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(1);
    let target = &story.docs[0];
    let opened = app.open_main(target)["revision_id"].clone();
    let first = app.save_text(target, &opened, "Gió");
    let second = app.save_text(target, &first, "Gió lại");
    let typing = json!([{ "kind": "typing", "age_ms": 0, "added": 1, "removed": 0 }]);
    let (op1, op2) = (op(), op());
    for (op_id, revision) in [(&op1, &first), (&op2, &second), (&op1, &first)] {
        assert_eq!(
            app.mark(op_id, target, revision, typing.clone()),
            json!({ "accepted": true })
        );
    }
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT SUM(added) FROM act_counts"), 2);
}

#[test]
// Duyệt vòng 1 #93 B14-Q2: đích của lô lấy từ `revision_id`; revision không có trong lần mở kho, hoặc
// thuộc Doc khác `doc_id` của lô, thì bỏ lô.
fn marks_for_an_unknown_revision_are_dropped() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(2);
    let target = &story.docs[0];
    let opened = app.open_main(target)["revision_id"].clone();
    app.save_text(target, &opened, "Gió lại về");
    app.open_main(&story.docs[1]);
    let typing = json!([{ "kind": "typing", "age_ms": 0, "added": 1, "removed": 0 }]);
    let unknown = json!(uuid::Uuid::new_v4());
    assert_eq!(
        app.mark(&op(), target, &unknown, typing.clone()),
        json!({ "accepted": false })
    );
    assert_eq!(
        app.mark(&op(), &story.docs[1], &opened, typing),
        json!({ "accepted": false })
    );
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_counts"), 0);
}

#[test]
// Duyệt vòng 1 #93 C4 (MHT-04; 17 §6.6 bất biến 8): sau ranh giới `clock_changed`, dấu mới mang mốc của
// miền đồng hồ mới; sàn UTC cũ không kẹp chúng.
fn marks_after_the_clock_goes_back_keep_the_new_clock() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let doc = DocId::new();
    let typing = || Mark {
        age_ms: 0,
        edit: Edit {
            doc,
            place: EditPlace::Text(Scope::Standalone(doc)),
            version_id: None,
            kind: TransactionKind::Typing,
            added: 1,
            removed: 0,
        },
    };
    const HOUR: i64 = 3_600_000;
    // Nhịp hợp lệ ở 4.500 ms; nhịp ở 9.500 ms thấy đồng hồ lùi một giờ; gõ ở 10.900 và 11.900 ms.
    recorder.send(Signal::Tick {
        now: shifted(base, 4_500, 4_500),
    });
    recorder.send(Signal::Tick {
        now: shifted(base, 9_500 - HOUR, 9_500),
    });
    recorder.send(Signal::Marks {
        received: shifted(base, 12_000 - HOUR, 12_000),
        marks: vec![
            Mark {
                age_ms: 1_100,
                ..typing()
            },
            Mark {
                age_ms: 100,
                ..typing()
            },
        ],
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 13_000 - HOUR, 13_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(&conn, "SELECT SUM(measured_ms) FROM act_spans"),
        1_000
    );
    assert_eq!(
        count(&conn, "SELECT MIN(start_utc_ms) FROM act_spans"),
        base.utc_ms + 10_900 - HOUR
    );
}

#[test]
// Duyệt vòng 1 #93 C5 (17 §6.6 bất biến 8; khoảng chưa đo theo vòng đời kho): mở kho khi một phạm vi đang
// tắt ghi rồi tiến trình bị ngắt sau một nhịp, không có tín hiệu đóng → khoảng chưa đo đã ghi bền.
fn a_disabled_scope_at_open_is_durable_before_close() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    recorder.send(Signal::Opened {
        now: base,
        disabled: vec![RecordingScope::Story(StoryId::new())],
    });
    recorder.send(Signal::Tick {
        now: shifted(base, 5_000, 5_000),
    });
    // Ngắt kênh không có `Closed`: bỏ bộ ghi chỉ chờ luồng dừng.
    drop(recorder);

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_unmeasured WHERE scope_kind = 'story'"
        ),
        1
    );
}

#[test]
// Duyệt vòng 1 #93, Nên sửa (ca kết hợp): hai lượt lưu ở hai Doc, lô dấu của Doc A tới chậm, sau khi khung chính
// đã chuyển sang Doc B. Đổi Doc nằm trong cửa sổ sắp xếp (17 §6.6 bất biến 8) nên dấu của A vẫn mang mốc
// theo tuổi, trước mốc đổi Doc, và mỗi Doc có quãng đúng khoảng giữa hai dấu của nó.
// Mốc đặt bằng đồng hồ của bộ thử (P-C48, ca 8): khi đo bằng giờ thật, lệnh gửi dấu tới chậm trên máy bận đẩy lần gõ
// thứ hai của A qua mốc mở B, và quãng của A mất.
fn late_marks_of_the_previous_doc_keep_their_times_after_a_doc_switch() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let (first, second) = (DocId::new(), DocId::new());
    let at = |ms| shifted(base, ms, ms);
    let open = |ms| Signal::DocOpened {
        now: at(ms),
        setting_scope: None,
    };
    // Gõ ở A lúc 100 và 300 ms, lưu, mở B lúc 450 ms; lô của A tới sau đó 450 ms.
    recorder.send(open(0));
    recorder.send(Signal::Activity { now: at(400) });
    recorder.send(open(450));
    recorder.send(Signal::Marks {
        received: at(900),
        marks: vec![typing_mark(first, 800), typing_mark(first, 600)],
    });
    recorder.send(Signal::Activity { now: at(920) });
    recorder.send(Signal::Marks {
        received: at(950),
        marks: vec![typing_mark(second, 300), typing_mark(second, 200)],
    });
    recorder.send(Signal::Closed { now: at(1_000) });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let mut statement = conn
        .prepare("SELECT doc_id, measured_ms FROM act_spans ORDER BY start_utc_ms")
        .unwrap();
    let spans: Vec<(Vec<u8>, i64)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let bytes = |doc: DocId| doc.0.as_bytes().to_vec();
    assert_eq!(spans, [(bytes(first), 200), (bytes(second), 100)]);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'"
        ),
        1
    );
}

#[test]
// Nửa còn lại của ca trên, qua lệnh thật và không xét thời gian: lô của Doc trước tới sau khi đã mở Doc khác vẫn được
// nhận, và chữ của cả hai Doc đều được đếm.
fn late_marks_of_the_previous_doc_are_accepted_after_a_doc_switch() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let story = app.create_story(2);
    let (first, second) = (&story.docs[0], &story.docs[1]);
    let opened = app.open_main(first)["revision_id"].clone();
    let saved = app.save_text(first, &opened, "Gió lại về");
    let reopened = app.open_main(second)["revision_id"].clone();
    let typing = json!([{ "kind": "typing", "age_ms": 0, "added": 1, "removed": 0 }]);
    assert_eq!(
        app.mark(&op(), first, &saved, typing.clone()),
        json!({ "accepted": true })
    );
    let saved_second = app.save_text(second, &reopened, "Mưa");
    assert_eq!(
        app.mark(&op(), second, &saved_second, typing),
        json!({ "accepted": true })
    );
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT SUM(added) FROM act_counts"), 2);
}

// Dấu gõ của một Doc độc lập, tuổi cho trước.
pub(super) fn typing_mark(doc: DocId, age_ms: u32) -> Mark {
    Mark {
        age_ms,
        edit: Edit {
            doc,
            place: EditPlace::Text(Scope::Standalone(doc)),
            version_id: None,
            kind: TransactionKind::Typing,
            added: 1,
            removed: 0,
        },
    }
}

#[test]
// Duyệt vòng 2 #93 C4b (17 §6.6 bất biến 8 (b)): máy thức đúng lúc đồng hồ lùi một giờ. Lý do chốt vẫn là
// `sleep`, nhưng mọi ranh giới đặt lại sàn UTC: dấu sau khi thức mang mốc của miền đồng hồ mới.
fn marks_after_waking_with_the_clock_back_keep_the_new_clock() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let doc = DocId::new();
    const HOUR: i64 = 3_600_000;
    recorder.send(Signal::Tick {
        now: shifted(base, 500, 500),
    });
    recorder.send(Signal::Tick {
        now: shifted(base, 10_500 - HOUR, 10_500),
    });
    recorder.send(Signal::Marks {
        received: shifted(base, 12_000 - HOUR, 12_000),
        marks: vec![typing_mark(doc, 1_400), typing_mark(doc, 400)],
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 13_000 - HOUR, 13_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(&conn, "SELECT SUM(measured_ms) FROM act_spans"),
        1_000
    );
    assert_eq!(
        count(&conn, "SELECT MIN(start_utc_ms) FROM act_spans"),
        base.utc_ms + 10_600 - HOUR
    );
}

#[test]
// Duyệt vòng 2 #93 R2-01 (17 §6.6 bất biến 8 (a)): một lô lưu chứa hai thao tác ở hai phía ranh giới ngủ. Ranh
// giới là mục của dòng sắp xếp tại mốc của nhịp phát hiện; mỗi dấu xếp theo mốc của nó, nên không có cặp viết
// tích cực nào nối qua ranh giới, số đếm vẫn đủ.
fn a_batch_across_a_sleep_boundary_makes_no_span_over_it() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let doc = DocId::new();
    recorder.send(Signal::Tick {
        now: shifted(base, 500, 500),
    });
    recorder.send(Signal::Tick {
        now: shifted(base, 10_500, 10_500),
    });
    recorder.send(Signal::Marks {
        received: shifted(base, 12_000, 12_000),
        marks: vec![typing_mark(doc, 11_400), typing_mark(doc, 1_400)],
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 13_000, 13_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_spans"), 0);
    assert_eq!(count(&conn, "SELECT SUM(added) FROM act_counts"), 2);
    // Phiên viết trước ranh giới chốt với lý do `sleep`, phiên sau mở sau khi thức.
    let reasons: Vec<Option<String>> = conn
        .prepare(
            "SELECT end_reason FROM act_sessions WHERE session_kind = 'writing'
             ORDER BY started_utc_ms",
        )
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        reasons,
        [Some("sleep".to_owned()), Some("closed".to_owned())]
    );
}

#[test]
// Duyệt vòng 2 #93 B14-Q6 (17 §6.6 bất biến 8 (c)): đổi sang Doc ở phạm vi tắt ghi khi dấu của Doc trước còn đi
// qua IPC. Thiết lập ghi khi chuyển Doc là mục của dòng sắp xếp, nên dấu của Doc trước tới sau trong cửa sổ vẫn
// mang mốc thật; khoảng chưa đo vẫn được ghi.
fn late_marks_keep_their_times_after_switching_to_a_disabled_doc() {
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let doc = DocId::new();
    recorder.send(Signal::DocOpened {
        now: Observation {
            recording_enabled: false,
            ..shifted(base, 2_000, 2_000)
        },
        setting_scope: Some(RecordingScope::Story(StoryId::new())),
    });
    recorder.send(Signal::Marks {
        received: shifted(base, 2_500, 2_500),
        marks: vec![typing_mark(doc, 2_000), typing_mark(doc, 1_000)],
    });
    recorder.send(Signal::Closed {
        now: shifted(base, 3_000, 3_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(&conn, "SELECT COALESCE(SUM(measured_ms), 0) FROM act_spans"),
        1_000
    );
    assert_eq!(
        count(&conn, "SELECT MIN(start_utc_ms) FROM act_spans"),
        base.utc_ms + 500
    );
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_unmeasured WHERE scope_kind = 'story'"
        ),
        1
    );
}

// Gốc giờ lịch của bảng ca chung và ca R4-01: 2026-12-15 00:00:04 UTC.
pub(super) const ORIGIN_UTC: i64 = 1_797_292_804_000;

/// Một kiểu đổi đồng hồ của bảng ca chung (17 §6.6 bất biến 10).
#[derive(Clone, Copy, Debug)]
enum ClockChange {
    UtcForward,
    UtcBack,
    Sleep,
    SleepWithUtcBack,
    TimeZoneOnly,
}

impl ClockChange {
    /// Mốc đơn điệu của nhịp phát hiện (ms từ gốc), độ nhảy UTC và độ lệch múi giờ mới (phút).
    fn detection(self) -> (i64, i64, i32) {
        const HOUR: i64 = 3_600_000;
        match self {
            Self::UtcForward => (1_500, 24 * HOUR, 0),
            Self::UtcBack => (1_500, -HOUR, 0),
            Self::Sleep => (10_500, 0, 0),
            Self::SleepWithUtcBack => (10_500, -HOUR, 0),
            Self::TimeZoneOnly => (1_500, 0, -60),
        }
    }
}

// Ngày địa phương `YYYY-MM-DD` của một mốc UTC với độ lệch cho trước, như `act_counts.day`.
pub(super) fn local_day(utc_ms: i64, tz_offset_min: i32) -> String {
    chrono::DateTime::from_timestamp_millis(utc_ms + i64::from(tz_offset_min) * 60_000)
        .unwrap()
        .date_naive()
        .to_string()
}

// Chạy một ô của bảng ca: gốc 2026-12-15 00:00:04 UTC, độ lệch +00:00; nhịp ở +500 ms; nhịp phát hiện thay đổi;
// lô nhận sau nhịp phát hiện 1.500 ms. Lô một phía: hai dấu sau ranh giới (+500, +1.000 ms sau nhịp phát hiện);
// lô hai phía: một dấu ở +1.000 ms (trước) và một dấu 500 ms sau nhịp phát hiện. Kiểm số đếm theo ngày địa phương
// lúc thao tác, quãng và mốc đầu quãng.
fn clock_case(change: ClockChange, two_sided: bool) {
    let case = format!("{change:?}, two_sided = {two_sided}");
    let root = tempfile::tempdir().unwrap();
    let (recorder, base, vault_id) = standalone_journal(root.path());
    let (detected, jump, tz) = change.detection();
    let before = |ms: i64| Observation {
        utc_ms: ORIGIN_UTC + ms,
        tz_offset_min: 0,
        monotonic_ms: base.monotonic_ms + ms,
        recording_enabled: true,
    };
    let after = |ms: i64| Observation {
        utc_ms: ORIGIN_UTC + ms + jump,
        tz_offset_min: tz,
        monotonic_ms: base.monotonic_ms + ms,
        recording_enabled: true,
    };
    let doc = DocId::new();
    let received = detected + 1_500;
    let marks: Vec<i64> = if two_sided {
        vec![1_000, detected + 500]
    } else {
        vec![detected + 500, detected + 1_000]
    };
    recorder.send(Signal::Tick { now: before(500) });
    recorder.send(Signal::Tick {
        now: after(detected),
    });
    recorder.send(Signal::Marks {
        received: after(received),
        marks: marks
            .iter()
            .map(|&ms| typing_mark(doc, u32::try_from(received - ms).unwrap()))
            .collect(),
    });
    recorder.send(Signal::Closed {
        now: after(received + 1_000),
    });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let days: Vec<(String, i64)> = conn
        .prepare("SELECT day, SUM(added) FROM act_counts GROUP BY day ORDER BY day")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let at = |ms: i64| {
        if ms < detected { before(ms) } else { after(ms) }
    };
    let mut expected: Vec<(String, i64)> = Vec::new();
    for &ms in &marks {
        let day = local_day(at(ms).utc_ms, at(ms).tz_offset_min);
        match expected.iter_mut().find(|(known, _)| *known == day) {
            Some((_, added)) => *added += 1,
            None => expected.push((day, 1)),
        }
    }
    expected.sort();
    assert_eq!(days, expected, "{case}: counts by local day");
    let spans: Vec<(i64, i64)> = conn
        .prepare("SELECT start_utc_ms, measured_ms FROM act_spans")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    if two_sided {
        assert_eq!(spans, [], "{case}: no span across the boundary");
    } else {
        assert_eq!(
            spans,
            [(at(detected + 500).utc_ms, 500)],
            "{case}: one span on the new clock"
        );
    }
}

#[test]
// Bảng ca chung của 17 §6.6 bất biến 10 (Dừng vá vòng 3 #93): đổi UTC tới.
fn clock_domains_utc_forward() {
    clock_case(ClockChange::UtcForward, false);
    clock_case(ClockChange::UtcForward, true);
}

#[test]
// Bảng ca chung, bất biến 10: đổi UTC lùi.
fn clock_domains_utc_back() {
    clock_case(ClockChange::UtcBack, false);
    clock_case(ClockChange::UtcBack, true);
}

#[test]
// Bảng ca chung, bất biến 10: ngủ máy.
fn clock_domains_sleep() {
    clock_case(ClockChange::Sleep, false);
    clock_case(ClockChange::Sleep, true);
}

#[test]
// Bảng ca chung, bất biến 10: ngủ máy kèm đổi UTC.
fn clock_domains_sleep_with_utc_back() {
    clock_case(ClockChange::SleepWithUtcBack, false);
    clock_case(ClockChange::SleepWithUtcBack, true);
}

#[test]
// Bảng ca chung, bất biến 10, ca R3-01 của duyệt vòng 3: đổi riêng múi giờ, UTC và đơn điệu vẫn chạy đều.
fn clock_domains_time_zone_only() {
    clock_case(ClockChange::TimeZoneOnly, false);
    clock_case(ClockChange::TimeZoneOnly, true);
}

// Mọi dòng của một truy vấn, mỗi dòng nối các cột, để so nguyên kết quả SQLite giữa hai lượt chạy.
fn rows(conn: &rusqlite::Connection, sql: &str) -> Vec<String> {
    let mut statement = conn.prepare(sql).unwrap();
    let columns = statement.column_count();
    statement
        .query_map([], |row| {
            (0..columns)
                .map(|column| {
                    row.get::<_, rusqlite::types::Value>(column)
                        .map(|value| format!("{value:?}"))
                })
                .collect::<Result<Vec<_>, _>>()
                .map(|values| values.join("|"))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// Kết quả ghi bền của ca R4-01: số đếm theo ngày, lý do kết phiên viết và ảnh chụp các bảng nhật ký (bỏ
/// khóa sinh ngẫu nhiên: `session_id`, `usage_session_id`, `item_no`).
struct LateBatchOutcome {
    days: Vec<(String, i64)>,
    writing_reasons: Vec<Option<String>>,
    snapshot: Vec<String>,
}

// Ca R4-01 của duyệt vòng 4 #93, đúng mốc của người duyệt: Chương mở lúc 2026-12-15 00:00:04 UTC, độ lệch
// +00:00. Lô A gõ ở +100 và +300 ms, lưu ở +1.800 ms; adapter lấy mốc nhận +6.700 ms (+00:00) nhưng IPC chậm.
// Nhịp của worker ở +6.800 ms thấy độ lệch −01:00. Lô B gõ ở +7.000 và +7.250 ms, lưu ở +8.750 ms, nhận ở
// +8.800 ms; rồi đóng kho. UTC luôn tăng theo đơn điệu. `tick_first`: worker xử lý nhịp trước lô A.
fn late_batch_after_a_time_zone_change(doc: DocId, tick_first: bool) -> LateBatchOutcome {
    let root = tempfile::tempdir().unwrap();
    let timing = Timing {
        wait: Duration::from_secs(3600),
        ..Timing::from_defaults().unwrap()
    };
    let (recorder, base, vault_id) =
        standalone_journal_with(root.path(), timing, |opened| Observation {
            utc_ms: ORIGIN_UTC,
            tz_offset_min: 0,
            ..opened
        });
    let at = |ms: i64| Observation {
        utc_ms: ORIGIN_UTC + ms,
        tz_offset_min: if ms < 6_800 { 0 } else { -60 },
        monotonic_ms: base.monotonic_ms + ms,
        recording_enabled: true,
    };
    let batch = |received: i64, marks: [i64; 2]| Signal::Marks {
        received: at(received),
        marks: marks
            .iter()
            .map(|&ms| typing_mark(doc, u32::try_from(received - ms).unwrap()))
            .collect(),
    };
    recorder.send(Signal::Activity { now: at(1_800) });
    let tick = Signal::Tick { now: at(6_800) };
    let late = batch(6_700, [100, 300]);
    if tick_first {
        recorder.send(tick);
        recorder.send(late);
    } else {
        recorder.send(late);
        recorder.send(tick);
    }
    recorder.send(Signal::Activity { now: at(8_750) });
    recorder.send(batch(8_800, [7_000, 7_250]));
    recorder.send(Signal::Closed { now: at(9_000) });
    recorder.close();

    let conn = journal(&root.path().join("data"), &vault_id);
    let days = conn
        .prepare("SELECT day, SUM(added) FROM act_counts GROUP BY day ORDER BY day")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let writing_reasons = conn
        .prepare(
            "SELECT end_reason FROM act_sessions WHERE session_kind = 'writing'
             ORDER BY started_utc_ms",
        )
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let snapshot = [
        "SELECT session_kind, source_code, started_utc_ms, ended_utc_ms, local_day, tz_offset_min,
                rule_version, end_reason, doc_id
         FROM act_sessions ORDER BY started_utc_ms, session_kind",
        "SELECT span_no, start_utc_ms, end_utc_ms, measured_ms, tz_offset_min, area_code,
                activity_code, doc_id
         FROM act_spans ORDER BY start_utc_ms, span_no",
        // `item_no` đánh theo thứ tự `session_id` sinh ngẫu nhiên trong một lô, nên bỏ như `session_id`.
        "SELECT s.started_utc_ms, c.batch_seq, c.day, c.txn_kind, c.added, c.removed,
                c.rule_version, c.doc_id, c.version_id
         FROM act_counts c JOIN act_sessions s USING (session_id)
         ORDER BY s.started_utc_ms, c.batch_seq, c.day, c.txn_kind",
        "SELECT * FROM act_daily_totals ORDER BY day, scope_kind, scope_id",
        "SELECT start_utc_ms, end_utc_ms FROM act_unmeasured ORDER BY start_utc_ms",
    ]
    .iter()
    .flat_map(|sql| rows(&conn, sql))
    .collect();
    LateBatchOutcome {
        days,
        writing_reasons,
        snapshot,
    }
}

#[test]
// Nghiệm thu P-B15, ca R4-01 (duyệt vòng 4 #93; 17 §6.6 bất biến 10): lô IPC cũ đến worker sau nhịp đổi múi
// giờ. Chỉ nhịp mở mốc neo, nên dấu của A thuộc ngày 15/12, dấu của B thuộc ngày 14/12, mỗi ngày 2 tiếng; chỉ
// một lần đổi múi giờ, tại nhịp +6.800 ms. P-M29 giữ cùng phiên qua ranh giới này.
fn a_late_batch_after_a_time_zone_tick_keeps_its_own_day() {
    let outcome = late_batch_after_a_time_zone_change(DocId::new(), true);
    assert_eq!(
        outcome.days,
        [("2026-12-14".to_owned(), 2), ("2026-12-15".to_owned(), 2)]
    );
    assert_eq!(outcome.writing_reasons, [Some("closed".to_owned())]);
}

#[test]
// Nghiệm thu P-B15 (bất biến 3 của phiếu): cùng mọi mốc, đảo thứ tự nhận giữa nhịp và lô A cho kết quả SQLite
// giống hệt.
fn receive_order_of_a_tick_and_a_batch_does_not_change_the_journal() {
    let doc = DocId::new();
    let tick_first = late_batch_after_a_time_zone_change(doc, true);
    let batch_first = late_batch_after_a_time_zone_change(doc, false);
    assert!(!batch_first.snapshot.is_empty());
    assert_eq!(tick_first.snapshot, batch_first.snapshot);
}
