//! Nghiệm thu P-F20 Phần 2 qua IPC: đóng rồi mở app khi chỗ đang viết đã vào Lưu trữ. Bản trả của lõi so với tệp mẫu
//! `resume-archive.json`; cầu mẫu của giao diện so với cùng tệp đó (`sample-resume.test.js`), nên hai bên cùng hình dạng.
use super::{journal::start, *};

struct Case {
    app: Harness,
    story: Value,
    context: Value,
}

impl Case {
    fn new(root: &Path) -> Self {
        let (app, _) = start(root);
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let context = app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
        Self {
            app,
            story,
            context,
        }
    }

    fn target(&self, doc: &Value) -> Value {
        json!({ "context_id": self.context, "doc_id": doc })
    }

    fn chapter(&self, volume: &Value) -> Value {
        self.app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": self.story, "context_id": null, "volume_id": volume }),
        )
    }

    /// Mở ở khung chính, viết một câu rồi đặt điểm của không gian vào đó.
    fn write(&self, target: &Value) {
        let opened = self.app.open_main(target);
        let saved = self.app.call(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "expected_rev": opened["revision_id"],
                    "save_kind": "session_end", "content": text_content("Gió lại về bến.") }),
        );
        self.app.call(
            "ed_resume_set",
            json!({ "op_id": op(), "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" },
                    "point": { "target": target, "version_id": opened["version_id"],
                               "revision_id": saved["revision_id"], "caret": null, "scroll_ratio": null } }),
        );
    }

    fn archive(&self, id: &Value) {
        self.app
            .call("vault_archive", json!({ "op_id": op(), "object_id": id }));
    }

    /// Đóng app rồi mở lại, đọc điểm như lúc khởi động.
    fn reopened(self, root: &Path) -> (Harness, Value) {
        drop(self.app);
        let app = Harness::with_picker(&root.join("data"), None);
        app.open_vault();
        let found = app.call(
            "ed_resume_get",
            json!({ "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" } }),
        );
        (app, found)
    }
}

/// So với tệp mẫu, ID thật của mục được thay bằng `<item>`.
fn assert_matches_sample(name: &str, found: &Value, item: &Value) {
    let samples: Value = serde_json::from_str(include_str!(
        "../../../docs/phat-trien/hop-dong/mau-viet-tiep/resume-archive.json"
    ))
    .unwrap();
    let text = found.to_string().replace(item.as_str().unwrap(), "<item>");
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
        samples[name],
        "{name}"
    );
}

#[test]
// Ca 8b, 11: cất Chương duy nhất rồi mở lại; lấy lại thì điểm trở về.
fn the_only_chapter_archived_before_reopening() {
    let root = tempfile::tempdir().unwrap();
    let case = Case::new(root.path());
    let chapter = case.chapter(&Value::Null);
    let target = case.target(&chapter["doc_id"]);
    case.write(&target);
    case.archive(&chapter["chapter_id"]);
    let (app, found) = case.reopened(root.path());
    assert_matches_sample("chapter", &found, &chapter["chapter_id"]);
    // Mở lại hay đặt điểm vào Chương đã cất: cùng một lỗi, cầu mẫu cũng so với tệp này.
    let mut open = json!({ "context_id": target["context_id"], "doc_id": target["doc_id"], "pane_id": PANE_ID,
                           "is_main_pane": true, "workspace_key": WORKSPACE_KEY, "continue_writing": false });
    assert_eq!(
        app.invoke("ed_doc_open", open.clone()).unwrap_err(),
        found["reason"]
    );
    open["workspace_key"] = Value::Null;
    let tip = app.call("ed_doc_open", open);
    for scope in [
        json!({ "kind": "space" }),
        json!({ "kind": "doc", "target": target }),
    ] {
        let refused = app.invoke(
            "ed_resume_set",
            json!({ "op_id": op(), "workspace_key": WORKSPACE_KEY, "scope": scope,
                    "point": { "target": target, "version_id": tip["version_id"],
                               "revision_id": tip["revision_id"], "caret": null, "scroll_ratio": null } }),
        );
        assert_eq!(refused.unwrap_err(), found["reason"]);
    }
    let rows = app.call("vault_archive_list", json!({ "limit": 24 }));
    assert_eq!(
        rows["items"][0]["object_id"],
        found["lost_archive_item"]["id"]
    );
    app.call(
        "vault_restore",
        json!({ "op_id": op(), "object_id": chapter["chapter_id"], "outside_volume": false }),
    );
    let back = app.call(
        "ed_resume_get",
        json!({ "workspace_key": WORKSPACE_KEY, "scope": { "kind": "space" } }),
    );
    assert_eq!(back["point"]["target"], target);
    assert_eq!(back["lost_archive_item"], Value::Null);
}

#[test]
// Ca 8: khung chính còn tài liệu khác thì mở tài liệu đó, vẫn nêu hàng của Chương đã cất.
fn another_document_opens_and_the_archived_chapter_is_named() {
    let root = tempfile::tempdir().unwrap();
    let case = Case::new(root.path());
    let chapter = case.chapter(&Value::Null);
    case.write(&case.target(&chapter["doc_id"]));
    let other = case.target(&case.chapter(&Value::Null)["doc_id"]);
    case.app.open_main(&other);
    case.archive(&chapter["chapter_id"]);
    let (_app, found) = case.reopened(root.path());
    assert_eq!(found["point"]["target"], other);
    assert_eq!(found["point_source"], json!("main_pane"));
    assert_eq!(found["reason"]["code"], json!("notfound.archived"));
    assert_eq!(
        found["lost_archive_item"],
        json!({ "kind": "chapter", "id": chapter["chapter_id"] })
    );
}

#[test]
// Ca 9: cả Quyển vào Lưu trữ thì nêu Quyển; bản thảo thì nêu chính nó.
fn a_volume_and_a_draft_name_their_own_row() {
    let root = tempfile::tempdir().unwrap();
    let case = Case::new(root.path());
    let volume = case.app.call(
        "lib_volume_create",
        json!({ "op_id": op(), "story_id": case.story }),
    )["volume_id"]
        .clone();
    let chapter = case.chapter(&volume);
    case.write(&case.target(&chapter["doc_id"]));
    case.app.call(
        "lib_volume_delete",
        json!({ "op_id": op(), "story_id": case.story, "volume_id": volume, "mode": "archive" }),
    );
    let (_app, found) = case.reopened(root.path());
    assert_matches_sample("volume", &found, &volume);

    let root = tempfile::tempdir().unwrap();
    let case = Case::new(root.path());
    let draft = case.app.call(
        "ed_doc_create",
        json!({ "op_id": op(), "context_id": case.context, "title": "Cửa sông", "doc_kind": "prose", "language_tag": "vi" }),
    )["doc_id"]
        .clone();
    case.write(&case.target(&draft));
    case.archive(&draft);
    let (_app, found) = case.reopened(root.path());
    assert_matches_sample("doc", &found, &draft);
}
