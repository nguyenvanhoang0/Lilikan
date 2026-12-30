//! Nghiệm thu P-E52: Duyệt nhanh qua IPC trên kho thật.
use super::*;
use lilikan_core::foundation::n1_vault::archive::{self, ArchiveOperation};

fn review(a: &Harness, s: Uuid) -> Value {
    a.call("idea_review_open", json!({"scope_id":s}))["session"].clone()
}

fn begin(a: &Harness, s: Uuid) -> Value {
    let res = a.call("idea_review_begin", json!({"op_id":op(),"scope_id":s}));
    assert_eq!(res["kind"], "ready", "{res}");
    res["session_id"].clone()
}

fn next(a: &Harness, r: &Value) -> Value {
    a.call("idea_review_next", json!({"op_id":op(),"session_id":r}))
}

fn rate(a: &Harness, r: &Value, id: &Value, action: &str) {
    let req = json!({"op_id":op(),"session_id":r,"idea_id":id,"action":action});
    assert_eq!(
        a.call("idea_review_rate", req),
        json!({"kind":"ready"}),
        "{action}"
    );
}

fn undo(a: &Harness, r: &Value, force: bool) -> Result<Value, Value> {
    a.invoke(
        "idea_review_undo",
        json!({"op_id":op(),"session_id":r,"force":force}),
    )
}

fn enable(a: &Harness, s: Uuid, feature: &str, on: bool) {
    cfg_module_set(
        &a.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(s)),
            change: ModuleChange::Feature {
                feature_key: feature.into(),
                enabled: on.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
}

// P-B54: worker của phiên tự bắt kịp. Chiếm hàng ghi Index để giữ chỉ mục ở trạng thái chưa kịp,
// nhả ra thì đợi worker bắt kịp thật.
fn while_index_lags<T>(a: &Harness, run: impl FnOnce() -> T) -> T {
    let session = a.state().session().unwrap();
    crate::tests::search::drained(&session);
    let vault = &session.vault;
    let result = std::thread::scope(|scope| {
        let (entered, holding) = std::sync::mpsc::channel();
        let (release, held) = std::sync::mpsc::channel::<()>();
        scope.spawn(move || {
            vault
                .write(DbFile::Index, |_| {
                    entered.send(()).unwrap();
                    // Hết chờ khi đầu gửi bị thả, kể cả lúc ca thử đỏ giữa chừng.
                    let _ = held.recv();
                    Ok(())
                })
                .unwrap();
        });
        holding.recv().unwrap();
        let result = run();
        drop(release);
        result
    });
    crate::tests::search::drained(&session);
    result
}

// Xóa vĩnh viễn chưa có lệnh, nên gọi thẳng ca dùng của N1.
fn purge(a: &Harness, id: &Value) {
    let root_object_id: Uuid = serde_json::from_value(id.clone()).unwrap();
    let operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now: utc_now_ms().unwrap(),
    };
    let session = a.state().session().unwrap();
    session
        .vault
        .write(DbFile::Workspace, |tx| archive::purge(tx, &operation, &[]))
        .unwrap();
}

// Nghiệm thu P-E52, Mục tiêu: 12 ý Mới, chấm tới thẻ 4, đóng app rồi làm tiếp từ thẻ 4.
#[test]
fn resumes_at_the_fourth_card_after_the_app_closes() {
    let (root, a, s) = setup(ModuleLevel::Adv);
    for n in 1..=12 {
        create(&a, s, &format!("Ý {n}"));
    }
    assert_eq!(review(&a, s), Value::Null);
    let r = begin(&a, s);
    let mut cards = Vec::new();
    for (n, action) in ["keep", "keep", "archive"].into_iter().enumerate() {
        let res = next(&a, &r);
        assert_eq!(res["card"]["kind"], "card");
        assert_eq!((&res["position"], &res["total"]), (&json!(n), &json!(12)));
        let id = res["card"]["idea"]["id"].clone();
        rate(&a, &r, &id, action);
        cards.push(id);
    }
    assert_eq!(get(&a, &cards[2])["idea"]["archived"], true);
    let step = review(&a, s)["last_step"].clone();
    let title = get(&a, &cards[2])["idea"]["title"].clone();
    assert_eq!(
        step,
        json!({"idea_id":cards[2],"title":title,"action":"archive","returns_to":"new"})
    );

    assert_eq!(undo(&a, &r, false).unwrap(), json!({}));
    let back = next(&a, &r);
    assert_eq!(back["card"]["idea"]["id"], cards[2]);
    assert_eq!(back["card"]["idea"]["archived"], false);
    assert_eq!(back["position"], 2);
    rate(&a, &r, &cards[2], "later");
    let fourth = next(&a, &r)["card"]["idea"]["id"].clone();
    drop(a);

    let a = Harness::with_picker(&root.path().join("data"), None);
    a.open_vault();
    let resumed = review(&a, s);
    assert_eq!(resumed["session_id"], r);
    assert_eq!(resumed["lifecycle_code"], "new");
    assert_eq!(
        (
            &resumed["position"],
            &resumed["total"],
            &resumed["rated_count"]
        ),
        (&json!(3), &json!(12), &json!(3))
    );
    assert_eq!(resumed["card"]["idea"]["id"], fourth);
    assert_eq!(resumed["last_step"]["action"], "later");
    for (id, code) in cards.iter().zip(["keep", "keep", "later"]) {
        assert_eq!(get(&a, id)["idea"]["lifecycle_code"], code);
    }
    rate(&a, &r, &fourth, "skip");
    assert_eq!(next(&a, &r)["position"], 4);
}

// Nghiệm thu P-E52: gửi lại cùng op_id không làm thêm lần nữa.
#[test]
fn replays_each_write_once() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    for title in ["Một", "Hai"] {
        create(&a, s, title);
    }
    let twice = |cmd: &str, req: Value| {
        let first = a.call(cmd, req.clone());
        assert_eq!(a.call(cmd, req), first, "{cmd}");
        first
    };
    let r = twice("idea_review_begin", json!({"op_id":op(),"scope_id":s}))["session_id"].clone();
    let card = twice("idea_review_next", json!({"op_id":op(),"session_id":r}));
    let id = &card["card"]["idea"]["id"];
    twice(
        "idea_review_rate",
        json!({"op_id":op(),"session_id":r,"idea_id":id,"action":"keep"}),
    );
    assert_eq!(review(&a, s)["rated_count"], 1);
    assert_eq!(review(&a, s)["position"], 1);
    twice(
        "idea_review_undo",
        json!({"op_id":op(),"session_id":r,"force":false}),
    );
    assert_eq!(review(&a, s)["rated_count"], 0);
    assert_eq!(review(&a, s)["last_step"], Value::Null);
    assert_eq!(
        undo(&a, &r, false).unwrap_err()["code"],
        "conflict.state",
        "no step left"
    );
    assert_eq!(
        twice("idea_review_close", json!({"op_id":op(),"session_id":r})),
        json!({})
    );
    assert_eq!(review(&a, s), Value::Null);
    let closed = a.invoke("idea_review_next", json!({"op_id":op(),"session_id":r}));
    assert_eq!(closed.unwrap_err()["code"], "notfound.object");
}

// Nghiệm thu P-E52: ý đổi ở nơi khác thì báo trước điều hoàn tác sẽ làm, rồi mới ép.
#[test]
fn forced_undo_does_what_the_last_step_says() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    let id = create(&a, s, "Hải đăng");
    let r = begin(&a, s);
    rate(&a, &r, &id, "archive");
    a.call("idea_restore", json!({"op_id":op(),"idea_id":id}));
    a.call(
        "idea_lifecycle_set",
        json!({"op_id":op(),"idea_id":id,"lifecycle_code":"keep"}),
    );
    assert_eq!(undo(&a, &r, false).unwrap_err()["code"], "conflict.state");
    assert_eq!(review(&a, s)["last_step"]["returns_to"], "keep");
    undo(&a, &r, true).unwrap();
    let idea = &get(&a, &id)["idea"];
    assert_eq!(
        (&idea["lifecycle_code"], &idea["archived"]),
        (&json!("keep"), &json!(false))
    );
    assert_eq!(review(&a, s)["last_step"], Value::Null);
}

// Nghiệm thu P-E52: ý mất giữa lượt thì lượt còn nguyên, ép hoàn tác chỉ lùi vị trí.
#[test]
fn an_idea_lost_during_review_keeps_the_session() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    create(&a, s, "Một");
    create(&a, s, "Hai");
    let r = begin(&a, s);
    let id = next(&a, &r)["card"]["idea"]["id"].clone();
    rate(&a, &r, &id, "archive");
    purge(&a, &id);
    assert_eq!(undo(&a, &r, false).unwrap_err()["code"], "notfound.object");
    let read = review(&a, s);
    assert_eq!(read["session_id"], r);
    assert_eq!(
        read["last_step"],
        json!({"idea_id":id,"title":null,"action":"archive","returns_to":null})
    );
    undo(&a, &r, true).unwrap();
    // Thẻ đã mất nên vị trí nhảy tới thẻ còn lại.
    let read = review(&a, s);
    assert_eq!(
        (&read["position"], &read["last_step"]),
        (&json!(1), &Value::Null)
    );
    // `open` không ghi vị trí mới, nên phải tới thẻ kế rồi mới chấm được.
    let last = read["card"]["idea"]["id"].clone();
    let early = json!({"op_id":op(),"session_id":r,"idea_id":last,"action":"skip"});
    let error = a.invoke("idea_review_rate", early).unwrap_err();
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(next(&a, &r)["card"], read["card"]);
    rate(&a, &r, &last, "skip");
    let end = next(&a, &r);
    assert_eq!(end, json!({"card":{"kind":"done"},"position":2,"total":2}));
    assert_eq!(review(&a, s)["last_step"]["returns_to"], Value::Null);
}

// Nghiệm thu P-E52: chỉ mục chưa kịp không bị báo thành hết thẻ, gọi lại cùng op_id là chạy tiếp.
#[test]
fn a_stale_search_index_is_not_the_end_of_the_cards() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    let pending = json!({"kind":"index_pending"});
    let start = json!({"op_id":op(),"scope_id":s,"text":"Hải"});
    let id = while_index_lags(&a, || {
        let id = create(&a, s, "Hải đăng");
        assert_eq!(a.call("idea_review_begin", start.clone()), pending);
        id
    });
    let r = a.call("idea_review_begin", start)["session_id"].clone();
    let idea = get(&a, &id)["idea"].clone();
    let step = json!({"op_id":op(),"session_id":r});
    let keep = json!({"op_id":op(),"session_id":r,"idea_id":id,"action":"keep"});
    while_index_lags(&a, || {
        a.call(
            "idea_update",
            json!({"op_id":op(),"idea_id":id,"expected_rev":idea["revision_id"],
                "expected_title":"Hải đăng","title":"Hải đăng","body":"Gió"}),
        );
        let read = review(&a, s);
        assert_eq!((&read["card"], &read["text"]), (&pending, &json!("Hải")));
        let waiting = a.call("idea_review_next", step.clone());
        assert_eq!(waiting, json!({"card":pending,"position":0,"total":1}));
        assert_eq!(a.call("idea_review_rate", keep.clone()), pending);
    });
    assert_eq!(a.call("idea_review_next", step)["card"]["idea"]["id"], id);
    assert_eq!(a.call("idea_review_rate", keep), json!({"kind":"ready"}));
}

// Nghiệm thu P-E52: tắt duyệt chỉ chặn mở lượt và chấm; Lưu trữ cần thêm Ghi nhanh.
#[test]
fn only_begin_and_rate_need_the_feature() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    create(&a, s, "Một");
    create(&a, s, "Hai");
    let r = begin(&a, s);
    let id = next(&a, &r)["card"]["idea"]["id"].clone();
    rate(&a, &r, &id, "keep");
    let second = next(&a, &r)["card"]["idea"]["id"].clone();
    let off = |cmd: &str, req: Value, feature: &str| {
        let error = a.invoke(cmd, req).unwrap_err();
        assert_eq!(
            (&error["code"], &error["detail"]),
            (&json!("module.off"), &json!(feature)),
            "{cmd}"
        );
    };
    let archive = json!({"op_id":op(),"session_id":r,"idea_id":second,"action":"archive"});
    enable(&a, s, "idea.quick", false);
    off("idea_review_rate", archive.clone(), "idea.quick");
    enable(&a, s, "idea.quick", true);
    enable(&a, s, "idea.review", false);
    off("idea_review_rate", archive, "idea.review");
    off(
        "idea_review_begin",
        json!({"op_id":op(),"scope_id":s}),
        "idea.review",
    );
    assert_eq!(review(&a, s)["position"], 1);
    undo(&a, &r, false).unwrap();
    assert_eq!(get(&a, &id)["idea"]["lifecycle_code"], "new");
    assert_eq!(next(&a, &r)["card"]["idea"]["id"], id);
    a.call("idea_review_close", json!({"op_id":op(),"session_id":r}));
    assert_eq!(review(&a, s), Value::Null);
}

// Nghiệm thu P-E52: kho chỉ đọc vẫn xem được thẻ đang dừng, mọi lệnh ghi bị từ chối.
#[test]
fn a_read_only_vault_still_shows_the_waiting_card() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    create(&a, s, "Một");
    create(&a, s, "Hai");
    let r = begin(&a, s);
    let first = next(&a, &r)["card"]["idea"]["id"].clone();
    rate(&a, &r, &first, "skip");
    let waiting = next(&a, &r)["card"].clone();
    a.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities
                    (capability_key, owner_part, format_version, need_to_write,
                     first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    a.state().close_vault();
    a.open_vault();
    assert!(a.state().session().unwrap().vault.is_read_only());
    let read = review(&a, s);
    assert_eq!((&read["card"], &read["position"]), (&waiting, &json!(1)));
    let id = &waiting["idea"]["id"];
    for (cmd, req) in [
        ("idea_review_begin", json!({"op_id":op(),"scope_id":s})),
        ("idea_review_next", json!({"op_id":op(),"session_id":r})),
        (
            "idea_review_rate",
            json!({"op_id":op(),"session_id":r,"idea_id":id,"action":"keep"}),
        ),
        (
            "idea_review_undo",
            json!({"op_id":op(),"session_id":r,"force":false}),
        ),
        ("idea_review_close", json!({"op_id":op(),"session_id":r})),
    ] {
        let error = a.invoke(cmd, req).unwrap_err();
        assert_eq!(error["code"], "vault.read_only", "{cmd}: {error}");
    }
}
