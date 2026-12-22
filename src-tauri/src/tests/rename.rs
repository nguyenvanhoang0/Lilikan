//! Đổi tên qua IPC (phiếu P-B57): năm lệnh của P-A49 đã đăng ký và đi thẳng tới ca dùng lõi.
use super::*;
use lilikan_core::{
    common::id::{ContextId, OpId},
    foundation::n3_editor::{DocKind, EdDocCreateReq},
};

struct Opened {
    app: Harness,
    story: Value,
    context: Value,
    volume: Value,
    chapter: Value,
    doc: Value,
}

impl Opened {
    fn new(root: &Path) -> Self {
        let folder = root.join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.join("data"), Some(folder));
        app.open_vault();
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let context =
            app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
        let volume = app.call(
            "lib_volume_create",
            json!({ "op_id": op(), "story_id": story }),
        )["volume_id"]
            .clone();
        let created = app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story, "context_id": context, "volume_id": volume }),
        );
        Self {
            app,
            story,
            context,
            volume,
            chapter: created["chapter_id"].clone(),
            doc: created["doc_id"].clone(),
        }
    }

    // Chưa có lệnh tạo Bản thảo (P-B59) nên tạo thẳng qua lõi của phiên đang mở.
    fn draft(&self, title: &str) -> Value {
        let session = self.app._app.state::<AppState>().session().unwrap();
        let created = session
            .editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId(Uuid::new_v4()),
                context_id: serde_json::from_value::<ContextId>(self.context.clone()).unwrap(),
                volume_id: None,
                title: title.into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap();
        serde_json::to_value(created.doc_id).unwrap()
    }

    fn open_doc(&self, doc: &Value) -> Value {
        self.app.call(
            "ed_doc_open",
            json!({ "context_id": self.context, "doc_id": doc, "pane_id": PANE_ID,
                    "is_main_pane": true, "workspace_key": WORKSPACE_KEY }),
        )
    }

    fn save(&self, doc: &Value, expected_rev: &Value, text: &str) -> Value {
        self.app.call(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": self.context, "doc_id": doc, "pane_id": PANE_ID,
                    "expected_rev": expected_rev, "save_kind": "auto",
                    "content": text_content(text) }),
        )
    }

    fn place(&self, doc: &Value) -> Value {
        self.app.call(
            "lib_doc_place_get",
            json!({ "context_id": self.context, "doc_id": doc }),
        )
    }
}

#[test]
fn renames_story_volume_and_chapter_through_ipc() {
    let root = tempfile::tempdir().unwrap();
    let opened = Opened::new(root.path());
    let app = &opened.app;

    // MHT-06: gửi lại cùng op_id trả cùng bản ghi. Tên trả về đã bỏ khoảng trắng hai đầu.
    let rename = json!({ "op_id": op(), "story_id": opened.story, "title": "  Mùa gió chướng  " });
    let story = app.call("lib_story_update", rename.clone());
    assert_eq!(story["title"], json!("Mùa gió chướng"));
    assert_eq!(app.call("lib_story_update", rename), story);

    let volume = app.call(
        "lib_volume_update",
        json!({ "op_id": op(), "story_id": opened.story, "volume_id": opened.volume,
                "title": "Mùa nước nổi" }),
    );
    assert_eq!(volume["title"], json!("Mùa nước nổi"));
    let chapter = app.call(
        "lib_chapter_update",
        json!({ "op_id": op(), "story_id": opened.story, "chapter_id": opened.chapter,
                "title": "Cầu Bến Gió" }),
    );
    assert_eq!(chapter["title"], json!("Cầu Bến Gió"));

    let place = opened.place(&opened.doc);
    assert_eq!(place["kind"], json!("chapter"));
    assert_eq!(place["story_title"], json!("Mùa gió chướng"));
    assert_eq!(place["volume_title"], json!("Mùa nước nổi"));
    assert_eq!(place["chapter_id"], opened.chapter);
    assert_eq!(place["title"], json!("Cầu Bến Gió"));
}

#[test]
fn renaming_an_open_draft_keeps_edit_rights_and_revision() {
    let root = tempfile::tempdir().unwrap();
    let opened = Opened::new(root.path());
    let draft = opened.draft("Cảnh đoàn tụ");
    let doc = opened.open_doc(&draft);
    let first = opened.save(&draft, &doc["revision_id"], "Trước khi đổi tên.");

    let renamed = opened.app.call(
        "ed_doc_rename",
        json!({ "op_id": op(), "context_id": opened.context, "doc_id": draft, "title": "Đêm lũ" }),
    );
    assert_eq!(renamed, json!({ "title": "Đêm lũ" }));
    let place = opened.place(&draft);
    assert_eq!(place["kind"], json!("draft"));
    assert_eq!(place["title"], json!("Đêm lũ"));

    // Quyền sửa và revision trước khi đổi tên vẫn dùng được: không có revision nào chen vào.
    let second = opened.save(&draft, &first["revision_id"], "Sau khi đổi tên.");
    assert_ne!(second["revision_id"], first["revision_id"]);
}

#[test]
fn chapter_docs_are_renamed_only_through_the_chapter() {
    let root = tempfile::tempdir().unwrap();
    let opened = Opened::new(root.path());
    let error = opened
        .app
        .invoke(
            "ed_doc_rename",
            json!({ "op_id": op(), "context_id": opened.context, "doc_id": opened.doc,
                    "title": "Cầu Bến Gió" }),
        )
        .unwrap_err();
    assert_eq!(error["code"], json!("input.invalid"));
    assert_eq!(error["fields"][0]["field"], json!("doc_id"));

    // Đổi tên Chương đang mở không làm mất quyền sửa của khung chính.
    let doc = opened.open_doc(&opened.doc);
    opened.app.call(
        "lib_chapter_update",
        json!({ "op_id": op(), "story_id": opened.story, "chapter_id": opened.chapter,
                "title": "Cầu Bến Gió" }),
    );
    opened.save(&opened.doc, &doc["revision_id"], "Chữ sau khi đổi tên.");
}
