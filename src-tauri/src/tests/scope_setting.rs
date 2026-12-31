//! Nghiệm thu P-C40 qua IPC trên kho thật: đặt ngôn ngữ mặc định cho Truyện, Quyển rồi tạo tài liệu.
use super::{
    journal::start,
    wiki::{create as create_profile, reopen_read_only},
    *,
};
use lilikan_core::foundation::n1_vault::storage::DbFile;

struct Story {
    id: Value,
    context: Value,
    volume: Value,
}

fn story(app: &Harness) -> Story {
    let id = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    let volume = app.call(
        "lib_volume_create",
        json!({ "op_id": op(), "story_id": id }),
    );
    Story {
        context: app.call("lib_story_get", json!({ "story_id": id }))["context_id"].clone(),
        volume: volume["volume_id"].clone(),
        id,
    }
}

fn set(app: &Harness, kind: &str, id: &Value, value: Value) -> Value {
    app.call("cfg_scope_set", request(kind, id, value))
}

fn request(kind: &str, id: &Value, value: Value) -> Value {
    json!({ "op_id": op(), "target": { "kind": kind, "id": id }, "key": "lang.default", "value": value })
}

fn read(app: &Harness, kind: &str, id: &Value) -> Value {
    app.call(
        "cfg_scope_get",
        json!({ "target": { "kind": kind, "id": id } }),
    )["settings"]["lang.default"]
        .clone()
}

/// Chương mới có tên, để lượt tạo kế không mở lại chính nó như một Chương còn trống.
fn chapter(app: &Harness, story: &Story, volume: &Value) -> Value {
    let created = app.call(
        "lib_chapter_create",
        json!({ "op_id": op(), "story_id": story.id, "context_id": null, "volume_id": volume }),
    );
    assert_eq!(created["reused"], json!(false));
    app.call(
        "lib_chapter_update",
        json!({ "op_id": op(), "story_id": story.id, "chapter_id": created["chapter_id"], "title": "Nước lớn" }),
    );
    created["doc_id"].clone()
}

fn draft(app: &Harness, story: &Story, volume: &Value) -> Value {
    app.call(
        "ed_doc_create",
        json!({ "op_id": op(), "context_id": story.context, "volume_id": volume,
                "title": "Bến Gió", "doc_kind": "prose", "language_tag": "" }),
    )["doc_id"]
        .clone()
}

fn language(app: &Harness, doc: &Value) -> String {
    let id: Uuid = serde_json::from_value(doc.clone()).unwrap();
    let vault = app.state().session().unwrap().vault.clone();
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT language_tag FROM docs WHERE doc_id = ?1",
                [id.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Ca 1, 2, 3: tài liệu tạo sau theo ngôn ngữ đã đặt, tài liệu cũ giữ nguyên, bỏ thì về cấp trên.
#[test]
fn new_documents_follow_the_language_of_their_scope() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let s = story(&app);
    let none = Value::Null;
    let old = [chapter(&app, &s, &none), draft(&app, &s, &none)];
    let inherited = read(&app, "story", &s.id);
    assert_eq!(inherited["value"], "vi");
    assert_eq!(inherited["source"]["kind"], "received");

    let done = set(&app, "story", &s.id, json!("en"));
    assert_eq!(
        done,
        json!({ "value": "en", "source": { "kind": "scope", "target": { "kind": "story", "id": s.id } } })
    );
    assert_eq!(read(&app, "story", &s.id), done);
    // Quyển chưa đặt gì thì theo Truyện.
    for volume in [&none, &s.volume] {
        assert_eq!(language(&app, &chapter(&app, &s, volume)), "en");
        assert_eq!(language(&app, &draft(&app, &s, volume)), "en");
    }

    set(&app, "volume", &s.volume, json!("fr"));
    assert_eq!(language(&app, &chapter(&app, &s, &s.volume)), "fr");
    assert_eq!(language(&app, &draft(&app, &s, &s.volume)), "fr");
    assert_eq!(language(&app, &chapter(&app, &s, &none)), "en");

    assert_eq!(set(&app, "volume", &s.volume, none.clone()), done);
    assert_eq!(set(&app, "story", &s.id, none.clone()), inherited);
    assert_eq!(language(&app, &chapter(&app, &s, &s.volume)), "vi");
    for doc in &old {
        assert_eq!(language(&app, doc), "vi");
    }
}

// Hợp đồng: ý tưởng và bài hồ sơ tạo sau cũng theo ngôn ngữ này.
#[test]
fn ideas_and_profile_bodies_follow_the_story_language() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let s = story(&app);
    let scope: Uuid = serde_json::from_value(s.id.clone()).unwrap();
    set(&app, "story", &s.id, json!("en"));

    let idea = app.call(
        "idea_create",
        json!({ "scope_id": scope, "op_id": op(), "title": "Hải đăng", "body": "Mưa" }),
    )["idea_id"]
        .clone();
    let idea: Uuid = serde_json::from_value(idea).unwrap();
    let vault = app.state().session().unwrap().vault.clone();
    let doc = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT body_doc_id FROM ideas WHERE idea_id = ?1",
                [idea.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    assert_eq!(language(&app, &json!(doc)), "en");

    let profile = create_profile(&app, scope, "Ông Sáu");
    app.call(
        "wiki_section_add",
        json!({ "op_id": op(), "profile_id": profile, "section_code": "overview" }),
    );
    let body = app.call(
        "wiki_section_body_create",
        json!({ "op_id": op(), "profile_id": profile, "section_code": "overview" }),
    );
    assert_eq!(language(&app, &body["body"]["doc_id"]), "en");
}

// Ca 4, 6 ở vỏ: mã lỗi của lõi đi nguyên, thiếu `value` không bị hiểu là bỏ giá trị.
#[test]
fn errors_keep_the_core_code_and_change_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let s = story(&app);
    let done = set(&app, "story", &s.id, json!("en"));
    let error = app
        .invoke("cfg_scope_set", request("story", &s.id, json!("tiếng Anh")))
        .unwrap_err();
    assert_eq!(error["code"], "input.invalid");
    assert_eq!(error["fields"][0]["field"], "value");
    let mut missing = request("story", &s.id, Value::Null);
    missing.as_object_mut().unwrap().remove("value");
    app.invoke("cfg_scope_set", missing).unwrap_err();
    assert_eq!(read(&app, "story", &s.id), done);

    reopen_read_only(&app);
    let error = app
        .invoke("cfg_scope_set", request("story", &s.id, json!("fr")))
        .unwrap_err();
    assert_eq!(error["code"], "vault.read_only");
    assert_eq!(read(&app, "story", &s.id), done);
}
