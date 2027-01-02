//! Nghiệm thu P-U06 qua IPC trên kho thật: chữ do lõi và vỏ sinh ra theo ngôn ngữ của Truyện hoặc giao diện.

use std::path::Path;

use lilikan_core::{
    common::{
        core_text::TextLanguage,
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::definition::rename_definition,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Harness, finish, op};
use crate::vault::fill_wiki_defaults;

fn start(root: &Path, name: &str) -> Harness {
    let folder = root.join(name);
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.join(format!("{name}-data")), Some(folder));
    app.open_vault();
    app
}

fn vault(app: &Harness) -> Vault {
    app.state().session().unwrap().vault.clone()
}

fn speak(app: &Harness, language: &str) {
    app.call(
        "cfg_local_set",
        json!({"op_id": op(), "key": "ui.lang", "target": null, "value": language}),
    );
}

/// Truyện mới, chưa có tên.
fn create(app: &Harness) -> Uuid {
    let created = app.call("lib_story_create", json!({"op_id": op()}));
    assert_eq!(created["reused"], false);
    serde_json::from_value(created["story_id"].clone()).unwrap()
}

fn name(app: &Harness, story: Uuid, title: &str) {
    app.call(
        "lib_story_update",
        json!({"op_id": op(), "story_id": story, "title": title}),
    );
}

/// Bật Wiki, Quan hệ rồi gieo loại quan hệ, như lúc mở hộp thêm quan hệ.
fn seed_relations(app: &Harness, story: Uuid) {
    for change in [
        ModuleChange::Module {
            module_code: "m02_wiki".into(),
            level: ModuleLevel::Basic.into(),
        },
        ModuleChange::Feature {
            feature_key: "wiki.rel".into(),
            enabled: true.into(),
        },
    ] {
        let req = CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(story)),
            change,
        };
        cfg_module_set(&vault(app), req, 2).unwrap();
    }
    app.call("rel_type_seed", json!({"op_id": op(), "story_id": story}));
}

fn relation_type(app: &Harness, story: Uuid, code: &str) -> Value {
    let list = app.call(
        "rel_type_list",
        json!({"story_id": story, "include_removed": false}),
    );
    let types = list["types"].as_array().unwrap();
    let mut found = types.iter().filter(|kind| kind["code"] == code);
    let kind = found.next().unwrap().clone();
    assert!(found.next().is_none(), "{code} is seeded once");
    kind
}

fn field(app: &Harness, story: Uuid, code: &str) -> Value {
    let list = app.call("wiki_definition_list", json!({"scope_id": story}));
    let mut rows = ["items", "suggestions"]
        .iter()
        .flat_map(|key| list[key].as_array().unwrap());
    rows.find(|row| row["code"] == code).unwrap()["name"].clone()
}

/// Một cột chữ của mọi hàng thuộc Truyện.
fn column(app: &Harness, story: Uuid, sql: &str) -> Vec<String> {
    vault(app)
        .read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare(sql)?;
            let rows = stmt.query_map([story.as_bytes()], |row| row.get(0))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
        .unwrap()
}

const GENDERS: &str = "SELECT name FROM wiki_attribute_options
    WHERE scope_id = ?1 AND attribute_code = 'gender' ORDER BY sort";
const SECTIONS: &str =
    "SELECT name FROM wiki_section_catalog WHERE scope_id = ?1 ORDER BY sort LIMIT 2";

fn profile(app: &Harness, story: Uuid, title: &str) -> String {
    let id = op();
    app.call(
        "wiki_profile_create",
        json!({"op_id": id, "scope_id": story, "title": title, "type_codes": ["character"]}),
    );
    id
}

fn character_label(app: &Harness, story: Uuid) -> Value {
    let list = app.call("wiki_profile_list", json!({"scope_id": story, "limit": 10}));
    let types = list["types"].as_array().unwrap();
    types
        .iter()
        .find(|kind| kind["code"] == "character")
        .unwrap()["name"]
        .clone()
}

fn language(app: &Harness, story: Uuid) -> Value {
    let scope = app.call(
        "cfg_scope_get",
        json!({"target": {"kind": "story", "id": story}}),
    );
    scope["settings"]["lang.default"]["value"].clone()
}

// Ca 1, 4: Truyện tạo lúc giao diện là tiếng Anh viết bằng tiếng Anh và có mẫu tiếng Anh.
#[test]
fn u06_1_an_english_interface_starts_an_english_story() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    speak(&app, "en");
    let story = create(&app);
    assert_eq!(language(&app, story), "en");
    seed_relations(&app, story);

    let parent = relation_type(&app, story, "parent");
    assert_eq!(
        [&parent["name"], &parent["inverse_name"]],
        ["parent of", "child of"]
    );
    assert_eq!(parent["variants"], json!(["biological", "adoptive"]));
    let mentor = relation_type(&app, story, "mentor");
    assert_eq!(mentor["name"], "master of");
    assert_eq!(field(&app, story, "gender"), "Gender");
    assert_eq!(field(&app, story, "birth_date"), "Date of birth");
    assert_eq!(column(&app, story, GENDERS), ["Male", "Female", "Other"]);
    assert_eq!(column(&app, story, SECTIONS), ["Overview", "Relationships"]);
    profile(&app, story, "Hannah");
    assert_eq!(character_label(&app, story), "Character");

    // Trường tạo từ gợi ý giữ tên đã gợi ý.
    app.call(
        "wiki_definition_create",
        json!({"op_id": op(), "scope_id": story, "unit": null, "suggestion": "birth_date"}),
    );
    assert_eq!(field(&app, story, "birth_date"), "Date of birth");
}

// Ca 2, 3: đổi ngôn ngữ giao diện không đổi chữ trong Truyện đã có, kể cả mẫu đã đổi tên.
#[test]
fn u06_2_existing_stories_keep_their_words() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    let old = create(&app);
    assert_eq!(language(&app, old), "vi");
    name(&app, old, "Mùa gió chướng");
    rename_definition(&vault(&app), old, "role", "Vai diễn").unwrap();
    let words = || {
        (
            relation_type(&app, old, "parent"),
            field(&app, old, "role"),
            field(&app, old, "birth_date"),
            column(&app, old, GENDERS),
            column(&app, old, SECTIONS),
        )
    };
    seed_relations(&app, old);
    let before = words();
    assert_eq!(before.0["name"], "cha/mẹ của");
    assert_eq!(before.1, "Vai diễn");
    assert_eq!(before.3, ["Nam", "Nữ", "Khác"]);

    speak(&app, "en");
    let new = create(&app);
    name(&app, new, "Monsoon");
    seed_relations(&app, old);
    seed_relations(&app, new);
    fill_wiki_defaults(&vault(&app));
    assert_eq!(words(), before);
    assert_eq!(language(&app, old), "vi");

    speak(&app, "vi");
    seed_relations(&app, new);
    fill_wiki_defaults(&vault(&app));
    assert_eq!(relation_type(&app, new, "parent")["name"], "parent of");
    assert_eq!(field(&app, new, "gender"), "Gender");
}

// Ca 1, 2: bấm Thêm mở lại Truyện còn trống thì Truyện đó theo giao diện lúc này, trừ tên tác giả đã đổi.
#[test]
fn u06_1_an_empty_story_follows_the_interface_it_is_reopened_in() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    let story = create(&app);
    rename_definition(&vault(&app), story, "role", "Vai diễn").unwrap();
    for (tag, gender, sections) in [
        ("en", "Gender", ["Overview", "Relationships"]),
        ("vi", "Giới tính", ["Tổng quan", "Quan hệ"]),
    ] {
        speak(&app, tag);
        let again = app.call("lib_story_create", json!({"op_id": op()}));
        assert_eq!(again, json!({"story_id": story, "reused": true}));
        assert_eq!(language(&app, story), tag);
        assert_eq!(field(&app, story, "gender"), gender);
        assert_eq!(field(&app, story, "role"), "Vai diễn");
        assert_eq!(column(&app, story, SECTIONS), sections);
    }
}

// Ca 5: theo giao diện; chưa mở kho hoặc phiên đang bị giữ thì theo Windows.
#[test]
fn u06_5_windows_dialogs_follow_the_interface() {
    let root = tempfile::tempdir().unwrap();
    let closed = Harness::with_picker(&root.path().join("closed"), None);
    assert_eq!(
        closed.state().shell_language("vi-VN"),
        TextLanguage::Vietnamese
    );
    assert_eq!(
        closed.state().shell_language("en-US"),
        TextLanguage::English
    );

    let app = start(root.path(), "vault");
    // Chưa chọn thì giao diện vẫn là tiếng Việt, dù Windows là tiếng Anh.
    assert_eq!(
        app.state().shell_language("en-US"),
        TextLanguage::Vietnamese
    );
    speak(&app, "en");
    assert_eq!(app.state().shell_language("vi-VN"), TextLanguage::English);
    let held = app
        .state()
        .hold_session(|| app.state().shell_language("vi-VN"));
    assert_eq!(held.unwrap(), TextLanguage::Vietnamese);
}

// Ca 8: gói từ máy tiếng Việt giữ nguyên chữ ở máy tiếng Anh, mẫu và cha mẹ nuôi vẫn được nhận ra.
#[test]
fn u06_8_a_vietnamese_package_reads_the_same_on_an_english_machine() {
    let root = tempfile::tempdir().unwrap();
    let source = start(root.path(), "source");
    let story = create(&source);
    name(&source, story, "Mùa gió chướng");
    seed_relations(&source, story);
    let parent = relation_type(&source, story, "parent");
    let [father, child] = ["Hải", "Hạnh"].map(|title| profile(&source, story, title));
    let context = source.call("lib_story_get", json!({"story_id": story}))["context_id"].clone();
    source.call(
        "rel_create",
        json!({"context_id": context, "op_id": op(), "type_id": parent["type_id"],
               "source_id": father, "target_id": child, "variant": "nuôi", "note": null,
               "important": null, "spans": []}),
    );
    let path = root.path().join("story.lilikan");
    let job = Uuid::new_v4();
    source.call(
        "vault_package_export",
        json!({"op_id": job, "story_id": story, "path": path}),
    );
    assert_eq!(finish(&source, job)["phase"], "done");

    let target = start(root.path(), "target");
    speak(&target, "en");
    let job = Uuid::new_v4();
    let preview = target.call(
        "vault_import_preview",
        json!({"op_id": job, "package_path": path}),
    );
    assert_eq!(preview["status"], "ready", "{preview}");
    target.call(
        "vault_import",
        json!({"op_id": job, "package_path": path, "decisions": {}, "allow_partial": false}),
    );
    let status = finish(&target, job);
    assert_eq!(status["phase"], "done", "{status}");

    seed_relations(&target, story);
    assert_eq!(relation_type(&target, story, "parent"), parent);
    assert_eq!(field(&target, story, "gender"), "Giới tính");
    assert_eq!(column(&target, story, GENDERS), ["Nam", "Nữ", "Khác"]);
    let family = target.call(
        "rel_family_get",
        json!({"context_id": context, "profile_id": child, "chapter_id": null}),
    );
    assert_eq!(family["edges"][0]["adopted"], true, "{family}");
}
