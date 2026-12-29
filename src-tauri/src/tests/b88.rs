//! Kiểm tra mốc qua IPC, mở lại và phục hồi bản sao.
use super::*;

pub(super) fn setup(root: &Path) -> (Harness, Value, Value, Value, Value) {
    let folder = root.join("vault");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.join("data"), Some(folder));
    app.open_vault();
    let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":story,"context_id":null,"volume_id":null}),
    );
    let q = json!({"context_id":context,"chapter_id":chapter["chapter_id"],"language_tag":"vi"});
    let doc = app.call(
        "ed_doc_open",
        json!({
            "context_id":context,
            "doc_id":chapter["doc_id"],
            "pane_id":PANE_ID,
            "is_main_pane":true,
            "workspace_key":WORKSPACE_KEY
        }),
    );
    let save = app.call(
        "ed_doc_save",
        json!({
            "op_id":op(),
            "context_id":context,
            "doc_id":chapter["doc_id"],
            "pane_id":PANE_ID,
            "expected_rev":doc["revision_id"],
            "save_kind":"session_end",
            "content":text_content("Gió lại về bến.")
        }),
    );
    let mut draft = q.clone();
    draft["op_id"] = json!(op());
    draft["stage_code"] = json!("draft_done");
    draft["doc_id"] = chapter["doc_id"].clone();
    draft["revision_id"] = doc["revision_id"].clone();
    let mut edited = draft.clone();
    edited["op_id"] = json!(op());
    edited["stage_code"] = json!("edited");
    edited["revision_id"] = save["revision_id"].clone();
    assert_ne!(draft["revision_id"], edited["revision_id"]);
    (app, story, q, draft, edited)
}

// Nghiệm thu P-B88: giữ hai revision qua mở lại, chỉ thu hồi mốc sau.
#[test]
fn reopen_and_revoke() {
    let root = tempfile::tempdir().unwrap();
    let (app, _, q, a, b) = setup(root.path());
    for req in [&a, &b] {
        assert_eq!(
            app.call("lib_progress_confirm", req.clone())["progress_id"],
            req["op_id"]
        );
    }
    drop(app);
    let app = Harness::with_picker(&root.path().join("data"), Some(root.path().join("vault")));
    app.open_vault();
    let stages = app.call("lib_progress_get", q.clone());
    for (i, r) in [&a, &b].into_iter().enumerate() {
        assert_eq!(stages["stages"][i]["revision_id"], r["revision_id"]);
    }
    assert_eq!(
        app.call(
            "lib_progress_revoke",
            json!({"op_id":op(),"progress_id":b["op_id"]})
        ),
        json!({})
    );
    assert_eq!(
        app.call("lib_progress_get", q)["stages"],
        json!([stages["stages"][0]])
    );
}

// Nghiệm thu P-B88: lỗi trường do N2 trả qua IPC.
#[test]
fn validation_fields() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, _, mut a, mut b) = setup(root.path());
    a["language_tag"] = json!("en");
    let other = app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":story,"context_id":null,"volume_id":null}),
    );
    b["chapter_id"] = other["chapter_id"].clone();
    b["doc_id"] = other["doc_id"].clone();
    for (req, field) in [(a, "language_tag"), (b, "revision_id")] {
        let e = app.invoke("lib_progress_confirm", req).unwrap_err();
        assert_eq!(e["code"], "input.invalid", "{e}");
        assert_eq!(e["fields"][0]["field"], field);
    }
}

// Nghiệm thu P-B88: bản sao Truyện giữ cả hai mốc và ID.
#[test]
fn backup_preserves_stages() {
    let root = tempfile::tempdir().unwrap();
    let (app, story, q, a, b) = setup(root.path());
    for req in [a, b] {
        app.call("lib_progress_confirm", req);
    }
    let before = app.call("lib_progress_get", q.clone());
    assert_eq!(before["stages"].as_array().unwrap().len(), 2);
    let destination = root.path().join("backup");
    let folder = root.path().join("restored");
    std::fs::create_dir(&destination).unwrap();
    std::fs::create_dir(&folder).unwrap();
    let job = Uuid::new_v4();
    app.call(
        "vault_backup_now",
        json!({
            "op_id":job,
            "destination":destination,
            "scope":{"kind":"story",
            "id":story},
            "policy_version":1,
            "config_version":1
        }),
    );
    let done = finish(&app, job);
    assert_eq!(done["phase"], "done", "{done}");
    let package = Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package");
    let target = Harness::with_picker(&root.path().join("target"), Some(folder.clone()));
    let restore = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({"op_id":restore,"package_directory":package,"vault_folder":folder}),
    );
    let result = finish(&target, restore);
    assert_eq!(result["phase"], "done", "{result}");
    target.call("vault_open", json!({"op_id":op(),"vault_folder":folder}));
    assert_eq!(target.call("lib_progress_get", q), before);
}

// Nghiệm thu P-B88: hai mốc công việc không cần Doc, thứ tự không theo bảng chữ cái.
#[test]
fn orders_unpinned_stages() {
    let root = tempfile::tempdir().unwrap();
    let (app, _, q, draft, edited) = setup(root.path());
    for req in [edited, draft] {
        app.call("lib_progress_confirm", req);
    }
    for stage in ["writing", "planned"] {
        let mut req = q.clone();
        req["op_id"] = json!(op());
        req["stage_code"] = json!(stage);
        app.call("lib_progress_confirm", req);
    }
    let result = app.call("lib_progress_get", q);
    let rows = result["stages"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["stage_code"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["planned", "writing", "draft_done", "edited"]
    );
    assert!(rows[0]["revision_id"].is_null());
}
