//! Nghiệm thu P-C32 qua adapter: dấu thao tác ở bài của hồ sơ Wiki vào bảng riêng, theo chủ của Doc.
use lilikan_core::{
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::{CfgLocalSetReq, cfg_local_set},
    },
    modules::m02_wiki::section::{add_catalog_section, create_section_body},
};
use uuid::Uuid;

use super::{
    super::journal::{Story, story_id},
    *,
};

/// Bài của một hồ sơ mới trong phạm vi, dạng đích cho `ed_doc_open`.
fn profile_body(app: &Harness, scope: Uuid) -> Value {
    let vault = &app.state().session().unwrap().vault;
    let profile = app.call(
        "wiki_profile_create",
        json!({"op_id":op(),"scope_id":scope,"title":"Ông Sáu","type_codes":[]}),
    )["profile_id"]
        .clone();
    let profile: Uuid = serde_json::from_value(profile).unwrap();
    let now = utc_now_ms().unwrap();
    add_catalog_section(vault, profile, "overview", now).unwrap();
    json!(create_section_body(vault, OpId::new(), profile, "overview", now).unwrap())
}

/// Đích gồm Doc và ngữ cảnh gốc của nó.
fn doc_target(vault: &Vault, doc: Uuid) -> Value {
    let context = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT context_id FROM doc_heads WHERE doc_id = ?1",
                [doc.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    json!({"context_id":context,"doc_id":doc})
}

/// Truyện một Chương, Wiki bật ở Truyện và Thư viện. Trả kèm bài của hồ sơ Truyện và hồ sơ Dùng chung.
fn setup(app: &Harness) -> (Story, Value, Value) {
    let story = app.create_story(1);
    let session = app.state().session().unwrap();
    let library = session.library_id().unwrap();
    for target in [
        ScopeTarget::Library(library),
        ScopeTarget::Story(story_id(&story)),
    ] {
        cfg_module_set(
            &session.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target,
                change: ModuleChange::Module {
                    module_code: "m02_wiki".into(),
                    level: ModuleLevel::Basic.into(),
                },
            },
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }
    let own = profile_body(app, story_id(&story).0);
    let shared = profile_body(app, library.0);
    (story, own, shared)
}

fn wiki_words(conn: &rusqlite::Connection, filter: &str) -> i64 {
    count(
        conn,
        &format!("SELECT ifnull(SUM(added), 0) FROM act_wiki_counts WHERE {filter}"),
    )
}

#[test]
fn recording_follows_the_owner_of_the_profile() {
    // Ca 7 và chiều ngược lại: tắt riêng Truyện, hoặc tắt Thư viện mà Truyện vẫn bật.
    for story_enabled in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let (app, vault_id) = start(root.path());
        let (story, own, shared) = setup(&app);
        let session = app.state().session().unwrap();
        for (target, enabled) in [
            (None, !story_enabled),
            (Some(ScopeTarget::Story(story_id(&story))), story_enabled),
        ] {
            cfg_local_set(
                &session.vault,
                CfgLocalSetReq {
                    op_id: OpId::new(),
                    key: "journal.enabled".into(),
                    target,
                    value: json!(enabled),
                },
                utc_now_ms().unwrap(),
            )
            .unwrap();
        }
        drop(session);
        app.type_twice_in_one_save(&own);
        app.type_twice_in_one_save(&shared);
        app.state().close_vault();

        let conn = journal(&root.path().join("data"), &vault_id);
        let (own, shared) = if story_enabled { (2, 0) } else { (0, 2) };
        assert_eq!(wiki_words(&conn, "length(story_id) = 16"), own);
        assert_eq!(wiki_words(&conn, "length(story_id) = 0"), shared);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM act_counts"), 0);
    }
}

#[test]
fn profile_marks_are_counted_once_and_kept_out_of_the_chapter() {
    // Ca 9, phần `op_id` là hồi quy; Bất biến 2, 4 qua đường của adapter.
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let (story, own, shared) = setup(&app);
    let chapter = &story.docs[0];
    app.type_twice_in_one_save(chapter);

    let opened = app.open_main(&own)["revision_id"].clone();
    thread::sleep(Duration::from_millis(400));
    let revision = app.save_text(&own, &opened, "Ông Sáu giữ bến");
    let op_id = op();
    for _ in 0..2 {
        let marks = json!([
            { "kind": "typing", "age_ms": 300, "added": 3, "removed": 0 },
            { "kind": "typing", "age_ms": 100, "added": 1, "removed": 0 },
        ]);
        assert_eq!(
            app.mark(&op_id, &own, &revision, marks),
            json!({ "accepted": true })
        );
    }
    // Hồ sơ Dùng chung không mở được bằng ngữ cảnh của Truyện, nên không thể tính nhầm cho Truyện.
    let from_story = json!({
        "context_id": chapter["context_id"], "doc_id": shared["doc_id"],
        "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": "writing",
    });
    assert_eq!(
        app.invoke("ed_doc_open", from_story).unwrap_err()["code"],
        "notfound.object"
    );
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    let story = story_id(&story).0.simple();
    assert_eq!(wiki_words(&conn, &format!("story_id = X'{story}'")), 4);
    assert_eq!(wiki_words(&conn, "1"), 4);
    assert_eq!(count(&conn, "SELECT SUM(added) FROM act_counts"), 2);
    assert_eq!(
        count(&conn, "SELECT SUM(active_ms) FROM act_wiki_day_totals"),
        200
    );
    assert_eq!(
        count(&conn, "SELECT SUM(active_ms) FROM act_session_day_totals"),
        200
    );
}

#[test]
fn an_idea_body_is_not_wiki_writing() {
    // Ca 13, hồi quy: nội dung ý tưởng cũng là Doc `body` nhưng không phải bài của hồ sơ.
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let (story, _, _) = setup(&app);
    let idea = app.call(
        "idea_create",
        json!({"scope_id":story_id(&story),"op_id":op(),"body":"Mưa"}),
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
    app.type_twice_in_one_save(&doc_target(&vault, doc));
    drop(vault);
    app.state().close_vault();

    let conn = journal(&root.path().join("data"), &vault_id);
    assert_eq!(wiki_words(&conn, "1"), 0);
    assert_eq!(count(&conn, "SELECT SUM(added) FROM act_counts"), 2);
}

#[test]
fn a_thousand_words_in_profiles_leave_story_output_alone() {
    // Nghiệm thu P-K08 ca 8, hồi quy từ P-C32: bài tạo bằng lệnh, gõ ngay sau khi rời Chương 12.
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = start(root.path());
    let (story, own, shared) = setup(&app);
    app.type_twice_in_one_save(&story.docs[0]);
    for target in [&own, &shared] {
        let opened = app.open_main(target)["revision_id"].clone();
        thread::sleep(Duration::from_millis(400));
        let text = vec!["chữ"; 1000].join(" ");
        let revision = app.save_text(target, &opened, &text);
        let marks = json!([
            { "kind": "typing", "age_ms": 300, "added": 600, "removed": 0 },
            { "kind": "typing", "age_ms": 100, "added": 400, "removed": 0 },
        ]);
        app.mark(&op(), target, &revision, marks);
    }
    app.state().close_vault();
    app.open_vault();

    // Lấy khoảng ngày từ nhật ký để ca vẫn đúng khi chạy qua nửa đêm.
    let (from, to): (String, String) = journal(&root.path().join("data"), &vault_id)
        .query_row(
            "SELECT min(day), max(day) FROM
                (SELECT day FROM act_counts UNION ALL SELECT day FROM act_wiki_counts)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    let total = |scope: Value, include_wiki: bool| {
        let mut req = json!({"scope":scope,"from":from,"to":to,"tz_offset_min":0});
        if include_wiki {
            req["include_wiki"] = json!(true);
        }
        app.call("jour_output_get", req)["total"].clone()
    };
    let of_story = json!({"story":story.id});
    for scope in [json!("all"), of_story.clone()] {
        assert_eq!(total(scope, false)["words"], 2);
    }
    assert_eq!(total(json!("standalone"), false)["words"], 0);
    // Cả Thư viện thấy hai hồ sơ, Truyện chỉ thấy hồ sơ của mình.
    assert_eq!(total(json!("all"), true)["wiki_words"], 2000);
    assert_eq!(total(of_story, true)["wiki_words"], 1000);
}
