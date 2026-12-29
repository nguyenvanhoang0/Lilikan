//! Mục tiêu của P-A78 qua IPC: đóng app, mở lại, sao lưu rồi phục hồi thì điều đã bỏ qua vẫn còn.
use super::*;

#[test]
fn dismissals_survive_reopening_and_backup() {
    let root = tempfile::tempdir().unwrap();
    let (data, folder) = (root.path().join("data"), root.path().join("vault"));
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&data, Some(folder.clone()));
    app.open_vault();
    let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    let context = app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
    let doc = app.call(
        "lib_chapter_create",
        json!({ "op_id": op(), "story_id": story, "context_id": context, "volume_id": null }),
    )["doc_id"]
        .clone();
    let query = json!({ "context_id": context, "doc_id": doc });
    let add = |scope: &str, key: &str, title: &str| {
        let req = json!({ "op_id": op(), "context_id": context, "doc_id": doc, "scope": scope, "key": key,
                          "paragraph_ids": [], "title": title, "detail": "Chương 12" });
        let row = app.call("ed_check_dismissal_add", req.clone())["dismissal"].clone();
        assert_eq!(row["dismissal_id"], req["op_id"]);
        assert_eq!(app.call("ed_check_dismissal_add", req)["dismissal"], row);
        row
    };
    let word = add("doc", "repeat:bỗng", "bỗng");
    let sentence = add("here", "sentence:p7:gió thổi qua cầu bến", "Câu 62 tiếng");
    let whole_story = add("story", "repeat:gió", "gió");
    assert!(whole_story["doc_id"].is_null());
    let before = app.call("ed_check_dismissal_list", query.clone());
    assert_eq!(before["dismissals"].as_array().unwrap().len(), 3);

    drop(app);
    let app = Harness::with_picker(&data, Some(folder));
    app.open_vault();
    assert_eq!(app.call("ed_check_dismissal_list", query.clone()), before);

    let (destination, restored) = (root.path().join("backup"), root.path().join("restored"));
    std::fs::create_dir(&destination).unwrap();
    std::fs::create_dir(&restored).unwrap();
    let job = Uuid::new_v4();
    app.call(
        "vault_backup_now",
        json!({ "op_id": job, "destination": destination, "scope": { "kind": "story", "id": story },
                "policy_version": 1, "config_version": 1 }),
    );
    let done = finish(&app, job);
    assert_eq!(done["phase"], "done", "{done}");
    let package = Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package");
    let target = Harness::with_picker(&root.path().join("target"), Some(restored.clone()));
    let job = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({ "op_id": job, "package_directory": package, "vault_folder": restored }),
    );
    let done = finish(&target, job);
    assert_eq!(done["phase"], "done", "{done}");
    target.call(
        "vault_open",
        json!({ "op_id": op(), "vault_folder": restored }),
    );
    assert_eq!(
        target.call("ed_check_dismissal_list", query.clone()),
        before
    );

    // Báo lại từng điều: gỡ một thì hai điều kia còn nguyên.
    for (gone, left) in [(&word, 2), (&sentence, 1), (&whole_story, 0)] {
        let req = json!({ "op_id": op(), "dismissal_id": gone["dismissal_id"] });
        target.call("ed_check_dismissal_remove", req);
        let rows = target.call("ed_check_dismissal_list", query.clone());
        let rows = rows["dismissals"].as_array().unwrap();
        assert_eq!(rows.len(), left);
        assert!(!rows.contains(gone));
    }
}
