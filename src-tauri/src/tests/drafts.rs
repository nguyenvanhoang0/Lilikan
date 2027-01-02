//! Tạo và liệt kê Bản thảo qua IPC (phiếu P-B59), trên kho thật.
use super::{
    journal::{count, journal, start},
    *,
};

fn create(app: &Harness, context: &Value, volume: Option<&Value>) -> Value {
    // Như giao diện gửi: tên và ngôn ngữ trống, chỉ có `volume_id` khi ở trang Quyển.
    let mut req = json!({ "op_id": op(), "context_id": context, "title": "",
                          "doc_kind": "prose", "language_tag": "" });
    if let Some(volume) = volume {
        req["volume_id"] = volume.clone();
    }
    app.call("ed_doc_create", req)
}

fn list(app: &Harness, context: &Value, volume: &Value) -> Value {
    app.call(
        "lib_draft_list",
        json!({ "context_id": context, "volume_id": volume, "offset": 0, "limit": 10 }),
    )
}

fn library_context(app: &Harness) -> Value {
    app.call(
        "lib_shelf_list",
        json!({ "offset": 0, "limit": 1, "title_filter": null, "sort": null }),
    )["library_context_id"]
        .clone()
}

fn write(app: &Harness, target: &Value, text: &str) -> (Value, Value) {
    let opened = app.open_main(target);
    assert_eq!(opened["can_edit"], json!(true));
    let saved = app.call(
        "ed_doc_save",
        json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                "pane_id": PANE_ID, "expected_rev": opened["revision_id"],
                "save_kind": "session_end", "content": text_content(text) }),
    );
    (opened["version_id"].clone(), saved["revision_id"].clone())
}

#[test]
// Nghiệm thu P-B59: kho mới tạo được ngay, bản còn trống thì mở lại chính nó, mở app lại vào đúng chỗ đang viết.
fn a_library_draft_is_created_reused_and_resumed() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let (target, caret);
    {
        let (app, _) = start(root.path());
        let context = library_context(&app);
        let first = create(&app, &context, None);
        assert_eq!(first["reused"], json!(false));
        let again = create(&app, &context, None);
        assert_eq!(again, json!({ "doc_id": first["doc_id"], "reused": true }));
        assert_eq!(list(&app, &context, &Value::Null)["total"], json!(1));

        target = json!({ "context_id": context, "doc_id": first["doc_id"] });
        let (version, revision) = write(&app, &target, "Chiều nay nước lên…");
        let drafts = list(&app, &context, &Value::Null);
        assert_eq!(drafts["total"], json!(1));
        assert_eq!(drafts["drafts"][0]["title"], json!(""));
        assert_eq!(drafts["drafts"][0]["first_line"], json!("Mở đầu."));

        caret = json!({ "paragraph_id": "p-viet", "offset": 5 });
        app.call(
            "ed_resume_set",
            json!({ "op_id": op(), "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" },
                    "point": { "target": target, "version_id": version, "revision_id": revision,
                               "caret": caret, "scroll_ratio": null } }),
        );
        // Bản đầu đã có chữ nên lượt tạo sau là bản mới.
        assert_eq!(create(&app, &context, None)["reused"], json!(false));
    }

    let app = Harness::with_picker(&data, None);
    app.open_vault();
    let resume = app.call(
        "ed_resume_get",
        json!({ "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" } }),
    );
    assert_eq!(resume["point"]["target"], target);
    assert_eq!(resume["point"]["caret"], caret);
}

#[test]
// Nghiệm thu P-B59: bản thảo tạo ở một Quyển chỉ có trong danh sách của Quyển đó.
fn a_volume_draft_is_listed_only_in_its_volume() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let story = app.create_story(1);
    let context = &story.docs[0]["context_id"];
    // Đặt tên từng Quyển: Quyển còn trống và chưa có tên thì lượt tạo sau mở lại chính nó.
    let volumes = ["Quyển đầu", "Quyển sau"].map(|title| {
        let volume = app.call(
            "lib_volume_create",
            json!({ "op_id": op(), "story_id": story.id }),
        )["volume_id"]
            .clone();
        app.call(
            "lib_volume_update",
            json!({ "op_id": op(), "story_id": story.id, "volume_id": volume, "title": title }),
        );
        volume
    });
    let draft = create(&app, context, Some(&volumes[1]));

    let listed = list(&app, context, &volumes[1]);
    assert_eq!(listed["total"], json!(1));
    assert_eq!(listed["drafts"][0]["doc_id"], draft["doc_id"]);
    assert_eq!(list(&app, context, &volumes[0])["total"], json!(0));
    assert_eq!(list(&app, context, &Value::Null)["total"], json!(0));
    assert_eq!(
        list(&app, &library_context(&app), &Value::Null)["total"],
        json!(0)
    );
}

#[test]
// Nghiệm thu P-B59: bộ ghi phiên nhận Doc của Thư viện, không cần Truyện.
fn the_recorder_accepts_a_library_draft() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let context = library_context(&app);
    let doc = create(&app, &context, None)["doc_id"].clone();
    let target = json!({ "context_id": context, "doc_id": doc });
    let (_, revision) = write(&app, &target, "Gió lại về bến.");
    let accepted = app.call(
        "cfg_activity_mark",
        json!({ "op_id": op(), "doc_id": doc, "revision_id": revision,
                "marks": [{ "kind": "typing", "age_ms": 0, "added": 15, "removed": 0 }] }),
    );
    assert_eq!(accepted["accepted"], json!(true));
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing' AND end_reason = 'closed'"
        ),
        1
    );
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_unmeasured"), 0);
}

fn move_to(target: &Value, story: &Value) -> Value {
    json!({ "op_id": op(), "doc_id": target["doc_id"], "from_context_id": target["context_id"],
            "story_id": story, "volume_id": null })
}

fn save(app: &Harness, target: &Value, revision: &Value, text: &str) -> Result<Value, Value> {
    app.invoke(
        "ed_doc_save",
        json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                "pane_id": PANE_ID, "expected_rev": revision, "save_kind": "auto",
                "content": text_content(text) }),
    )
}

#[test]
// Nghiệm thu P-B60 ca 1: viết xong dời ngay, khung chính vẫn giữ quyền của Doc; mở ở chỗ mới thì viết tiếp được.
fn a_draft_just_written_is_moved_and_written_in_its_story() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let story = app.create_story(1);
    let library = library_context(&app);
    let doc = create(&app, &library, None)["doc_id"].clone();
    let target = json!({ "context_id": library, "doc_id": doc });
    let (_, revision) = write(&app, &target, "Chiều nay nước lên…");

    let req = move_to(&target, &story.id);
    let moved = app.call("lib_draft_move", req.clone());
    assert_eq!(moved["context_id"], story.docs[0]["context_id"]);
    assert_eq!(list(&app, &library, &Value::Null)["total"], json!(0));

    let there = json!({ "context_id": moved["context_id"], "doc_id": doc });
    let opened = app.open_main(&there);
    assert_eq!(opened["can_edit"], json!(true));
    assert_eq!(opened["revision_id"], revision);
    // MHT-06: gửi lại khi Doc đã mở ở chỗ mới trả cùng kết quả và không lấy mất quyền.
    assert_eq!(app.call("lib_draft_move", req), moved);
    save(&app, &there, &revision, "Viết tiếp trong Truyện.").unwrap();

    let chapter = app.call(
        "lib_draft_to_chapter",
        json!({ "op_id": op(), "context_id": there["context_id"], "doc_id": doc,
                "volume_id": null, "after_chapter_id": null }),
    );
    let place = app.call(
        "lib_doc_place_get",
        json!({ "context_id": there["context_id"], "doc_id": doc }),
    );
    assert_eq!(place["chapter_id"], chapter["chapter_id"]);
}

#[test]
// Nghiệm thu P-F89 ca 1 trên lõi thật: phiên khép ở chỗ cũ rồi mới dời, và bản đang viết (v2) mở lại được ở chỗ mới dù
// bản chính là v1. Lượt lưu còn mang ngữ cảnh cũ thì bị từ chối, nên giao diện phải khép phiên trước khi dời.
fn a_moved_draft_reopens_at_the_version_being_written() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let story = app.create_story(1);
    let library = library_context(&app);
    let doc = create(&app, &library, None)["doc_id"].clone();
    let target = json!({ "context_id": library, "doc_id": doc });
    let (first, revision) = write(&app, &target, "Bản một.");
    let made = app.call(
        "ver_create",
        json!({ "op_id": op(), "context_id": library, "doc_id": doc, "expected_rev": revision,
                "source_revision_id": null, "label": null }),
    );
    app.call(
        "ver_set_main",
        json!({ "op_id": op(), "context_id": library, "doc_id": doc,
                "expected_rev": made["revision_id"], "version_id": first }),
    );
    let revision =
        save(&app, &target, &made["revision_id"], "Bản hai.").unwrap()["revision_id"].clone();

    let moved = app.call("lib_draft_move", move_to(&target, &story.id));
    assert!(save(&app, &target, &revision, "Lưu muộn ở chỗ cũ.").is_err());

    let there = json!({ "context_id": moved["context_id"], "doc_id": doc });
    assert_eq!(app.open_main(&there)["version_id"], first);
    let working = app.call(
        "ed_doc_open",
        json!({ "context_id": there["context_id"], "doc_id": doc, "pane_id": PANE_ID,
                "is_main_pane": true, "workspace_key": null }),
    );
    assert_eq!(working["version_id"], made["version_id"]);
    assert_eq!(working["revision_id"], revision);
    save(&app, &there, &revision, "Viết tiếp bản hai.").unwrap();
}

#[test]
// Nghiệm thu P-B60 ca 2: dời một bản thảo không đụng quyền của Doc khác đang mở.
fn moving_a_draft_keeps_the_rights_of_another_open_doc() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let story = app.create_story(1);
    let library = library_context(&app);
    let doc = create(&app, &library, None)["doc_id"].clone();
    let target = json!({ "context_id": library, "doc_id": doc });
    write(&app, &target, "Chiều nay nước lên…");
    let open = app.open_main(&story.docs[0]);

    app.call("lib_draft_move", move_to(&target, &story.id));
    save(
        &app,
        &story.docs[0],
        &open["revision_id"],
        "Chương vẫn viết được.",
    )
    .unwrap();
}

#[test]
// Nghiệm thu P-B60 ca 3: dời lỗi thì nhận lại quyền ở chỗ cũ, chữ sau đó vẫn lưu được.
fn a_failed_move_keeps_the_draft_writable_where_it_was() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let library = library_context(&app);
    let doc = create(&app, &library, None)["doc_id"].clone();
    let target = json!({ "context_id": library, "doc_id": doc });
    let (_, revision) = write(&app, &target, "Chiều nay nước lên…");

    let error = app
        .invoke("lib_draft_move", move_to(&target, &json!(op())))
        .unwrap_err();
    assert_eq!(error["code"], json!("notfound.object"));
    save(&app, &target, &revision, "Vẫn ở Thư viện.").unwrap();
    assert_eq!(list(&app, &library, &Value::Null)["total"], json!(1));
}

fn move_many(from: &Value, story: &Value, volume: Option<&Value>, docs: &[&Value]) -> Value {
    let moves: Vec<_> = docs
        .iter()
        .map(|doc| json!({ "doc_id": doc, "before_doc_id": null }))
        .collect();
    json!({ "op_id": op(), "from_context_id": from, "story_id": story, "volume_id": volume, "moves": moves })
}

#[test]
// Nghiệm thu P-A97 ca 7: bản vừa viết xong rồi rời trang dời được cả lượt, và về lại được khi chưa sửa trong Truyện.
fn drafts_just_written_or_opened_move_together_and_back() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let story = app.create_story(1);
    let library = library_context(&app);
    let first = create(&app, &library, None)["doc_id"].clone();
    let target = json!({ "context_id": library, "doc_id": first });
    let (_, revision) = write(&app, &target, "Chiều nay nước lên…");
    let second = create(&app, &library, None)["doc_id"].clone();

    let req = move_many(&library, &story.id, None, &[&second, &first]);
    let moved = app.call("lib_drafts_move", req.clone());
    let context = moved["context_id"].clone();
    assert_eq!(context, story.docs[0]["context_id"]);
    let listed = app.call(
        "lib_draft_list",
        json!({ "context_id": context, "volume_id": null, "offset": 0, "limit": 10, "sort": "manual" }),
    );
    let ids: Vec<_> = (0..2).map(|n| &listed["drafts"][n]["doc_id"]).collect();
    assert_eq!(ids, [&second, &first]);

    // Mở xem trong Truyện mà chưa sửa thì khung chính giữ quyền; hoàn tác trả quyền rồi mới đưa về.
    let there = json!({ "context_id": context, "doc_id": first });
    assert_eq!(app.open_main(&there)["can_edit"], json!(true));
    assert_eq!(app.call("lib_drafts_move", req.clone()), moved);
    app.call(
        "lib_drafts_move_undo",
        json!({ "op_id": op(), "move_op_id": req["op_id"] }),
    );
    let opened = app.open_main(&target);
    assert_eq!(opened["can_edit"], json!(true));
    assert_eq!(opened["revision_id"], revision);
}

#[test]
// Nghiệm thu P-A97 ca 2, 7: xếp lại trong cùng Truyện không lấy quyền của bản đang mở; lượt lỗi trả lại quyền.
fn reordering_or_failing_keeps_the_open_draft_writable() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let story = app.create_story(1);
    let context = story.docs[0]["context_id"].clone();
    let doc = create(&app, &context, None)["doc_id"].clone();
    let target = json!({ "context_id": context, "doc_id": doc });
    let (_, revision) = write(&app, &target, "Chiều nay nước lên…");
    let req = move_many(&context, &story.id, None, &[&doc]);
    app.call("lib_drafts_move", req.clone());
    let revision = save(&app, &target, &revision, "Vẫn viết được.").unwrap()["revision_id"].clone();
    app.call(
        "lib_drafts_move_undo",
        json!({ "op_id": op(), "move_op_id": req["op_id"] }),
    );
    save(&app, &target, &revision, "Hoàn tác xong vẫn viết được.").unwrap();

    let library = library_context(&app);
    let doc = create(&app, &library, None)["doc_id"].clone();
    let target = json!({ "context_id": library, "doc_id": doc });
    let (_, revision) = write(&app, &target, "Ở Thư viện.");
    let error = app
        .invoke(
            "lib_drafts_move",
            move_many(&library, &story.id, None, &[&doc, &json!(op())]),
        )
        .unwrap_err();
    assert_eq!(error["code"], json!("notfound.object"));
    save(&app, &target, &revision, "Vẫn ở Thư viện.").unwrap();
}
