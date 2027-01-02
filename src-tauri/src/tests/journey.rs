//! Nghiệm thu P-B44 qua bộ gọi IPC và kho thật.
use super::{Harness, journal::start, op};
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::OpId,
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};
use lilikan_core::{foundation::n1_vault::storage::DbFile, modules::m08_journey::Journey};
use serde_json::json;
use uuid::Uuid;

mod goal_steps;
mod note_steps;
mod open_session;

// Nghiệm thu P-B44: mọi lệnh đi qua cổng phiên kho, giữ nguyên lỗi khi chưa mở.
#[test]
fn journey_ipc_closed() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(root.path(), None);
    let id = op();
    let mut failures = Vec::new();
    for (cmd, req) in [
        (
            "jour_session_list",
            json!({"from_day":"2026-12-16","through_day":"2026-12-17","filter":"all"}),
        ),
        ("jour_note_list", json!({"session_id":id})),
        ("jour_note_latest_get", json!({"doc_id":id})),
        (
            "jour_note_add",
            json!({"op_id":op(),"session_id":id,"body":"coffee"}),
        ),
        (
            "jour_note_edit",
            json!({"op_id":op(),"session_id":id,"note_no":1,"body":"tea"}),
        ),
        (
            "jour_note_delete",
            json!({"op_id":op(),"session_id":id,"note_no":1}),
        ),
        ("jour_milestone_list", json!({"filter":"all"})),
        (
            "jour_milestone_create",
            json!({"op_id":op(),"scope":"personal","name":"book"}),
        ),
        (
            "jour_milestone_rename",
            json!({"op_id":op(),"milestone_id":id,"name":"book"}),
        ),
        (
            "jour_milestone_reached_set",
            json!({"op_id":op(),"milestone_id":id,"reached_day":null}),
        ),
        (
            "jour_milestone_hidden_set",
            json!({"op_id":op(),"milestone_id":id,"hidden":true}),
        ),
        ("jour_pin_list", json!({})),
        ("jour_pin_add", json!({"op_id":op(),"milestone_id":id})),
        ("jour_pin_remove", json!({"op_id":op(),"milestone_id":id})),
        ("jour_pin_sort", json!({"op_id":op(),"milestone_ids":[id]})),
    ] {
        let error = app.invoke(cmd, req).unwrap_err();
        if error["code"] != "conflict.state" {
            failures.push((cmd, error));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

// Nghiệm thu P-B44: phiên N6 thật qua IPC, kể cả lúc tắt Hành trình.
#[test]
fn journey_ipc_flow() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let session = app.state().session().unwrap();
    set_enabled(&app, true);
    let story = app.create_story(1);
    app.type_twice_in_one_save(&story.docs[0]);
    session.journal.as_ref().unwrap().close();
    let list =
        json!({"from_day":"1970-01-01","through_day":"9999-12-31","filter":{"story":story.id}});
    let sessions = app.call("jour_session_list", list.clone());
    let sid = &sessions["sessions"][0]["session_id"];
    assert!(sid.is_string(), "{sessions}");
    let notes = json!({"session_id":sid});
    let add = json!({"op_id":op(),"session_id":sid,"body":"coffee"});
    let number = app.call("jour_note_add", add.clone());
    assert_eq!(number, app.call("jour_note_add", add.clone()));
    assert_eq!(number["note_no"], 1);
    let edit = json!({"op_id":op(),"session_id":sid,"note_no":1,"body":"tea"});
    let delete = json!({"op_id":op(),"session_id":sid,"note_no":1});
    app.call("jour_note_edit", edit.clone());
    assert_eq!(
        app.call("jour_note_list", notes.clone())["notes"][0]["body"],
        "tea"
    );
    app.call("jour_note_delete", delete.clone());
    assert_eq!(
        app.call("jour_note_list", notes.clone())["notes"],
        json!([])
    );
    assert_eq!(
        app.invoke("jour_note_edit", edit.clone()).unwrap_err()["code"],
        "notfound.object"
    );
    // Nghiệm thu P-F49, ca 8b, 9: Hoàn tác xóa giữ giờ tạo cũ, nên ghi chú mới hơn vẫn là ghi chú mới nhất.
    let latest = || {
        app.call(
            "jour_note_latest_get",
            json!({"doc_id":sessions["sessions"][0]["doc_id"]}),
        )["note"]
            .clone()
    };
    assert_eq!(latest(), json!(null));
    let newer = json!({"op_id":op(),"session_id":sid,"body":"newer"});
    app.call("jour_note_add", newer);
    let kept = latest();
    assert_eq!(kept["body"], "newer");
    assert_eq!(kept["session_id"], *sid);
    assert_eq!(kept["local_day"], sessions["sessions"][0]["local_day"]);
    app.call(
        "jour_note_add",
        json!({"op_id":op(),"session_id":sid,"body":"restored","created_utc_ms":1_000}),
    );
    assert_eq!(latest(), kept);
    let listed = app.call("jour_note_list", notes.clone());
    assert_eq!(
        listed["notes"][1],
        json!({"note_no":3,"body":"restored","created_utc_ms":1_000})
    );
    for note_no in [2, 3] {
        app.call(
            "jour_note_delete",
            json!({"op_id":op(),"session_id":sid,"note_no":note_no}),
        );
    }
    let a = op();
    let b = op();
    let create = json!({"op_id":a,"scope":{"story":story.id},"name":"book"});
    for _ in 0..2 {
        assert_eq!(
            app.call("jour_milestone_create", create.clone())["milestone_id"],
            a
        );
    }
    app.call(
        "jour_milestone_create",
        json!({"op_id":b,"scope":"personal","name":"other"}),
    );
    let rename = json!({"op_id":op(),"milestone_id":a,"name":"first"});
    let reached = json!({"op_id":op(),"milestone_id":a,"reached_day":"2026-12-16"});
    let hide = json!({"op_id":op(),"milestone_id":a,"hidden":true});
    app.call("jour_milestone_rename", rename.clone());
    app.call("jour_milestone_reached_set", reached.clone());
    let mut invalid = reached.clone();
    invalid["reached_day"] = json!("2026-02-30");
    assert_eq!(
        app.invoke("jour_milestone_reached_set", invalid)
            .unwrap_err()["code"],
        "input.invalid"
    );
    let pin = json!({"op_id":op(),"milestone_id":a});
    app.call("jour_pin_add", pin.clone());
    app.call("jour_pin_add", json!({"op_id":op(),"milestone_id":b}));
    let sort = json!({"op_id":op(),"milestone_ids":[b,a]});
    app.call("jour_pin_sort", sort.clone());
    let pins = || app.call("jour_pin_list", json!({}))["pins"].clone();
    let sorted = pins();
    assert_eq!(sorted[0]["milestone"]["milestone_id"], b);
    assert_eq!(sorted[1]["sort"], 1);
    for ids in [
        json!([a]),
        json!([a, a]),
        json!([a, b, op()]),
        json!([a, op()]),
    ] {
        assert_eq!(
            app.invoke("jour_pin_sort", json!({"op_id":op(),"milestone_ids":ids}))
                .unwrap_err()["code"],
            "conflict.state"
        );
        assert_eq!(pins(), sorted);
    }
    app.call("jour_milestone_hidden_set", hide.clone());
    let filter = json!({"filter":{"story":story.id}});
    let milestones = app.call("jour_milestone_list", filter.clone());
    let items = milestones["milestones"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["hidden"], true);
    assert_eq!(items[0]["name"], "first");
    assert_eq!(items[0]["reached_day"], "2026-12-16");
    assert_eq!(
        app.call("jour_milestone_list", json!({"filter":"personal"}))["milestones"][0]["milestone_id"],
        b
    );
    assert_eq!(pins().as_array().unwrap().len(), 1);
    let remove = json!({"op_id":op(),"milestone_id":b});
    app.call("jour_pin_remove", remove.clone());
    set_enabled(&app, false);
    for (cmd, req) in [
        ("jour_note_add", add),
        ("jour_note_edit", edit),
        ("jour_note_delete", delete),
        ("jour_milestone_create", create),
        ("jour_milestone_rename", rename),
        ("jour_milestone_reached_set", reached),
        ("jour_milestone_hidden_set", hide),
        ("jour_pin_add", pin),
        ("jour_pin_remove", remove),
        ("jour_pin_sort", sort),
    ] {
        let e = app.invoke(cmd, req).unwrap_err();
        assert_eq!(e["code"], "module.off", "{cmd}");
        assert_eq!(e["detail"], "jour.goal", "{cmd}");
    }
    assert_eq!(app.call("jour_session_list", list), sessions);
    assert_eq!(app.call("jour_note_list", notes)["notes"], json!([]));
    assert_eq!(app.call("jour_milestone_list", filter), milestones);
    assert_eq!(pins(), json!([]));
}

pub(super) fn set_enabled(app: &Harness, enabled: bool) {
    let session = app.state().session().unwrap();
    let configure = |change| {
        cfg_module_set(
            &session.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Library(session.library_id().unwrap()),
                change,
            },
            utc_now_ms().unwrap(),
        )
        .unwrap()
    };
    if enabled {
        configure(ModuleChange::Module {
            module_code: "m08_journey".into(),
            level: ModuleLevel::Basic.into(),
        });
    }
    configure(ModuleChange::Feature {
        feature_key: "jour.goal".into(),
        enabled: enabled.into(),
    });
}

// Nghiệm thu P-B44 B (hồi quy, xanh trên mã cũ): kho đã mở, từng lệnh đọc phải chuyển nguyên lỗi lõi.
#[test]
fn journey_ipc_read_errors() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let session = app.state().session().unwrap();
    let j = Journey::new(&session.vault, session.library_id().unwrap());
    let id = Uuid::new_v4();
    let error = j.list_session_notes(id).unwrap_err();
    assert_eq!(error.code, "notfound.object");
    assert_eq!(
        app.invoke("jour_note_list", json!({"session_id":id}))
            .unwrap_err(),
        json!(error)
    );
    // Chỉ đổi tên bảng trong kho thử, sau khi chứng minh cả hai truy vấn đọc được.
    let all = json!({"filter":"all"});
    app.call("jour_milestone_list", all.clone());
    app.call("jour_pin_list", json!({}));
    session
        .vault
        .write(DbFile::Journal, |tx| {
            tx.execute_batch("ALTER TABLE journey_milestones RENAME TO unavailable_milestones")?;
            Ok(())
        })
        .unwrap();
    for (cmd, req, error) in [
        ("jour_milestone_list", all, j.list_milestones().unwrap_err()),
        (
            "jour_pin_list",
            json!({}),
            j.list_pinned_milestones().unwrap_err(),
        ),
    ] {
        assert_eq!(error.code, "db.integrity");
        assert_eq!(app.invoke(cmd, req).unwrap_err(), json!(error));
    }
}

// Nghiệm thu P-B44: ngày nhuận và hai đầu khoảng được kiểm riêng.
#[test]
fn journey_ipc_days() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let valid = json!({"from_day":"2024-02-29","through_day":"2024-03-01","filter":"all"});
    app.call("jour_session_list", valid.clone());
    for field in ["from_day", "through_day"] {
        for day in [
            "2023-02-29",
            "2024-2-28",
            "2024-02-30",
            "2024-02-29T00:00:00",
            "",
        ] {
            let mut req = valid.clone();
            req[field] = json!(day);
            let error = app.invoke("jour_session_list", req).unwrap_err();
            assert_eq!(error["code"], "input.invalid");
            assert_eq!(error["fields"][0]["field"], field);
        }
    }
}

const MAX_SAFE_INTEGER: i64 = (1_i64 << 53) - 1;

// Nghiệm thu P-B44: cả sửa và xóa đều kiểm số trước khi tìm phiên.
#[test]
fn journey_ipc_note_bounds() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    set_enabled(&app, true);
    for cmd in ["jour_note_edit", "jour_note_delete"] {
        for n in [
            MAX_SAFE_INTEGER,
            -MAX_SAFE_INTEGER,
            MAX_SAFE_INTEGER + 1,
            -MAX_SAFE_INTEGER - 1,
        ] {
            let mut req = json!({"op_id":op(),"session_id":op(),"note_no":n});
            if cmd == "jour_note_edit" {
                req["body"] = json!("tea");
            }
            let error = app.invoke(cmd, req).unwrap_err();
            assert_eq!(
                error["code"],
                if n.abs() > MAX_SAFE_INTEGER {
                    "input.invalid"
                } else {
                    "notfound.object"
                }
            );
        }
    }
}

fn pin_three(app: &Harness) -> [Uuid; 3] {
    set_enabled(app, true);
    let ids = [1, 2, 3].map(Uuid::from_u128);
    for id in ids {
        app.call(
            "jour_milestone_create",
            json!({"op_id":id,"name":id.to_string(),"scope":"personal"}),
        );
        app.call("jour_pin_add", json!({"op_id":op(),"milestone_id":id}));
    }
    ids
}

// Nghiệm thu P-B44: số thứ tự từ dữ liệu cũ cũng phải biểu diễn chính xác qua IPC.
#[test]
fn journey_ipc_sort_bounds() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let [a, _, _] = pin_three(&app);
    let session = app.state().session().unwrap();
    let j = Journey::new(&session.vault, session.library_id().unwrap());
    for n in [
        MAX_SAFE_INTEGER,
        -MAX_SAFE_INTEGER,
        MAX_SAFE_INTEGER + 1,
        -MAX_SAFE_INTEGER - 1,
    ] {
        j.set_milestone_pin_sort(a, n).unwrap();
        let result = app.invoke("jour_pin_list", json!({}));
        if n.abs() > MAX_SAFE_INTEGER {
            assert_eq!(result.unwrap_err()["code"], "input.invalid");
        } else {
            result.unwrap();
        }
    }
}

// Nghiệm thu P-B44: thứ tự cũ phân xử bằng ID, ghim ẩn giữ ô khi sắp lại.
#[test]
fn journey_ipc_hidden_slots() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let [a, b, c] = pin_three(&app);
    let session = app.state().session().unwrap();
    let j = Journey::new(&session.vault, session.library_id().unwrap());
    for (hidden, visible, expected, positions) in [
        (a, [c, b], [a, c, b], [0, 1, 2]),
        (a, [c, b], [a, c, b], [7; 3]),
        (b, [c, a], [c, b, a], [7; 3]),
        (c, [b, a], [b, a, c], [7; 3]),
    ] {
        for (id, sort) in [a, b, c].into_iter().zip(positions) {
            j.set_milestone_pin_sort(id, sort).unwrap();
        }
        let hide = |value: bool| {
            app.call(
                "jour_milestone_hidden_set",
                json!({"op_id":op(),"milestone_id":hidden,"hidden":value}),
            )
        };
        hide(true);
        let [x, y] = visible;
        let pins = || app.call("jour_pin_list", json!({}))["pins"].clone();
        let before = pins();
        for ids in [
            vec![x],
            vec![x, x],
            vec![x, hidden],
            vec![x, y, hidden],
            vec![x, y, Uuid::new_v4()],
        ] {
            assert_eq!(
                app.invoke("jour_pin_sort", json!({"op_id":op(),"milestone_ids":ids}))
                    .unwrap_err()["code"],
                "conflict.state"
            );
            assert_eq!(pins(), before);
        }
        app.call(
            "jour_pin_sort",
            json!({"op_id":op(),"milestone_ids":visible}),
        );
        hide(false);
        let after = pins();
        for (i, id) in expected.into_iter().enumerate() {
            assert_eq!(after[i]["milestone"]["milestone_id"], json!(id));
            assert_eq!(after[i]["sort"], i);
        }
    }
}

pub(super) const TODAY: &str = "2026-12-28";
const TOMORROW: &str = "2026-12-29";

pub(super) fn goal_create(id: &str) -> serde_json::Value {
    json!({"op_id":id,"start_day":TODAY,"measure":"words","scope":"all","period":"day","target":800,"pin":true})
}

// Nghiệm thu P-E07: mỗi lệnh đi qua IPC tới lỗi lõi, kể cả gỡ ghim vốn chấp nhận ID thiếu.
#[test]
fn goal_ipc_errors() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    set_enabled(&app, false);
    let id = op();
    let write = json!({"op_id":op(),"goal_id":id,"today":TODAY});
    let mut errors = Vec::new();
    for (cmd, req, code) in [
        (
            "jour_goal_list",
            json!({"today":"bad","include_archived":false}),
            "input.invalid",
        ),
        (
            "jour_goal_pin_list",
            json!({"today":"bad"}),
            "input.invalid",
        ),
        (
            "jour_goal_progress_get",
            json!({"goal_id":id,"day":TODAY,"tz_offset_min":420}),
            "notfound.object",
        ),
        ("jour_goal_create", goal_create(&id), "module.off"),
        (
            "jour_goal_target_set",
            json!({"op_id":op(),"goal_id":id,"today":TODAY,"target":1000}),
            "module.off",
        ),
        (
            "jour_goal_paused_set",
            json!({"op_id":op(),"goal_id":id,"today":TODAY,"paused":true}),
            "module.off",
        ),
        ("jour_goal_archive", write.clone(), "module.off"),
        ("jour_goal_restore", write.clone(), "module.off"),
        ("jour_goal_pin_add", write.clone(), "module.off"),
        ("jour_goal_pin_remove", write, "module.off"),
        (
            "jour_goal_pin_sort",
            json!({"op_id":op(),"goal_ids":[]}),
            "module.off",
        ),
    ] {
        let error = app.invoke(cmd, req).unwrap_err();
        if error["code"] != code {
            errors.push((cmd, error));
        }
    }
    assert!(errors.is_empty(), "{errors:?}");
}

// Nghiệm thu P-E07: đồng hồ bên gọi qua nửa đêm, mở lại kho sau mỗi thao tác.
#[test]
fn goal_ipc_reopens_with_daily_progress() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault) = start(root.path());
    let reopen = || {
        let next = Harness::with_picker(&root.path().join("data"), None);
        assert_eq!(next.open_vault()["vault_id"], vault);
        next
    };
    set_enabled(&app, true);
    let story = app.create_story(1).id;
    let id = op();
    let mut create = goal_create(&id);
    create["scope"] = json!({"story":story});
    let story_id: Uuid = serde_json::from_value(json!(story)).unwrap();
    app.state().session().unwrap().vault.write(DbFile::Journal,|tx|{
        tx.execute("INSERT INTO act_daily_totals (day,scope_kind,scope_id,words_added,rule_version) VALUES (?1,'story',?2,320,1)",(TODAY,story_id.as_bytes()))?;
        Ok(())
    }).unwrap();
    assert_eq!(app.call("jour_goal_create", create.clone())["goal_id"], id);
    drop(app);
    let app = reopen();
    assert_eq!(app.call("jour_goal_create", create)["goal_id"], id);
    let list = |app: &Harness, today: &str| {
        app.call(
            "jour_goal_list",
            json!({"scope":story,"today":today,"include_archived":false}),
        )["goals"]
            .clone()
    };
    assert_eq!(list(&app, TODAY).as_array().unwrap().len(), 1);
    assert_eq!(
        app.call("jour_goal_pin_list", json!({"today":TODAY}))["pins"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let progress = json!({"goal_id":id,"day":TODAY,"tz_offset_min":420});
    let before = app.call("jour_goal_progress_get", progress.clone());
    assert_eq!(before["target"], 800.0);
    assert_eq!(before["days"][0]["value"], 320.0);
    assert_eq!(before["days"][0]["status"], "measured");
    app.call(
        "jour_goal_target_set",
        json!({"op_id":op(),"today":TODAY,"goal_id":id,"target":1000,"effective_day":null}),
    );
    drop(app);
    let app = reopen();
    let goals = list(&app, TODAY);
    assert_eq!(goals[0]["target"], 800.0);
    assert_eq!(
        goals[0]["waiting"],
        json!({"start_day":TOMORROW,"target":1000.0})
    );
    assert_eq!(list(&app, TOMORROW)[0]["target"], 1000.0);
    let action = || json!({"op_id":op(),"today":TOMORROW,"goal_id":id});
    app.call("jour_goal_archive", action());
    drop(app);
    let app = reopen();
    assert_eq!(list(&app, TOMORROW), json!([]));
    app.call("jour_goal_restore", action());
    drop(app);
    let app = reopen();
    assert_eq!(list(&app, TOMORROW)[0]["target"], 1000.0);
    assert_eq!(app.call("jour_goal_progress_get", progress), before);
    app.call(
        "jour_goal_paused_set",
        json!({"op_id":op(),"goal_id":id,"today":TOMORROW,"paused":true}),
    );
    assert_eq!(list(&app, TOMORROW)[0]["state"], "paused");
}

// Nghiệm thu P-E07: không dịch ô đã bỏ và không ghi nửa danh sách.
#[test]
fn goal_ipc_preserves_archived_slot() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    set_enabled(&app, true);
    let [a, b, c] = [op(), op(), op()];
    for id in [&a, &b, &c] {
        app.call("jour_goal_create", goal_create(id));
    }
    let pins = || {
        app.call("jour_goal_pin_list", json!({"today":TODAY}))["pins"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["goal"]["goal_id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let action = || json!({"op_id":op(),"goal_id":b,"today":TODAY});
    app.call("jour_goal_archive", action());
    let sort = |ids| json!({"op_id":op(),"goal_ids":ids});
    for ids in [json!([a]), json!([c, c]), json!([c, a, b]), json!([c, b])] {
        assert_eq!(
            app.invoke("jour_goal_pin_sort", sort(ids)).unwrap_err()["code"],
            "conflict.state"
        );
        assert_eq!(pins(), [a.as_str(), c.as_str()]);
    }
    app.call("jour_goal_pin_sort", sort(json!([c, a])));
    app.call("jour_goal_restore", action());
    assert_eq!(pins(), [c.as_str(), b.as_str(), a.as_str()]);
    app.call("jour_goal_pin_remove", action());
    assert_eq!(pins(), [c.as_str(), a.as_str()]);
    app.call("jour_goal_pin_add", action());
    assert_eq!(pins(), [c.as_str(), a.as_str(), b.as_str()]);
}

// Nghiệm thu P-M95: bốn phạm vi qua IPC; hôm nay lấy từ đồng hồ của adapter, lỗi lõi giữ nguyên.
#[test]
fn output_ipc_reads_every_scope() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    set_enabled(&app, false);
    let story = app.create_story(1).id;
    let story_id: Uuid = serde_json::from_value(json!(story)).unwrap();
    let session = Uuid::new_v4();
    app.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms,
                     ended_utc_ms, local_day, tz_offset_min, rule_version, scope_id)
                 VALUES (?1, 'writing', 'auto', 1, 2, '2025-03-01', 420, 1, ?2)",
                (session.as_bytes(), story_id.as_bytes()),
            )?;
            tx.execute(
                "INSERT INTO act_counts (session_id, batch_seq, item_no, day, txn_kind, added,
                     rule_version, scope_kind, scope_id)
                 VALUES (?1, 1, 0, '2025-03-01', 'typing', 320, 1, 'story', ?2)",
                (session.as_bytes(), story_id.as_bytes()),
            )?;
            tx.execute(
                "INSERT INTO act_session_day_totals VALUES (?1, '2025-03-01', 90000)",
                [session.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let request = |scope: serde_json::Value, from: &str, to: &str| json!({"scope":scope,"from":from,"to":to,"tz_offset_min":420});
    let written = json!({"words":320,"minutes":1.5,"sessions":1});
    let none = json!({"words":0,"minutes":0.0,"sessions":0});

    for (scope, expected) in [
        (json!("all"), &written),
        (json!({"story":story}), &written),
        (json!("standalone"), &none),
    ] {
        let output = app.call(
            "jour_output_get",
            request(scope, "2025-03-01", "2025-03-02"),
        );
        assert_eq!(
            output,
            json!({
                "days":[
                    {"day":"2025-03-01","amounts":expected,"status":"measured"},
                    {"day":"2025-03-02","amounts":none,"status":"measured"}
                ],
                "total":expected
            })
        );
    }
    // P-C32: vắng `include_wiki` thì kết quả như trên. Có thì kèm phần Wiki, `standalone` bị từ chối.
    let with_wiki = |scope| {
        let mut req = request(scope, "2025-03-01", "2025-03-01");
        req["include_wiki"] = json!(true);
        app.invoke("jour_output_get", req)
    };
    assert_eq!(
        with_wiki(json!("all")).unwrap()["total"],
        json!({"words":320,"minutes":1.5,"sessions":1,"wiki_words":0,"wiki_minutes":0.0})
    );
    assert_eq!(
        with_wiki(json!("standalone")).unwrap_err()["code"],
        "input.invalid"
    );
    let future = app.call(
        "jour_output_get",
        request(json!("all"), "9000-01-01", "9000-01-01"),
    );
    assert_eq!(future["days"][0]["status"], "upcoming");
    assert_eq!(future["total"]["words"], json!(null));
    for (scope, to, code) in [
        (json!("all"), "2025-02-28", "input.invalid"),
        (json!({"volume":op()}), "2025-03-01", "notfound.object"),
    ] {
        let error = app
            .invoke("jour_output_get", request(scope, "2025-03-01", to))
            .unwrap_err();
        assert_eq!(error["code"], code);
    }
}
