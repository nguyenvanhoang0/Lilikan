//! Nghiệm thu P-U06 qua IPC trên kho thật: chữ do lõi và vỏ sinh ra theo ngôn ngữ của Truyện hoặc giao diện.

use std::path::Path;

use lilikan_core::{
    common::{
        core_text::TextLanguage,
        id::{ContextId, OpId, StoryId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::{m02_wiki::definition::rename_definition, m04_tl::create_timeline},
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Harness, PANE_ID, finish, op, text_content};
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
    language_of(app, "story", story)
}

fn language_of(app: &Harness, kind: &str, id: Uuid) -> Value {
    let scope = app.call("cfg_scope_get", json!({"target": {"kind": kind, "id": id}}));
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

/// ID phạm vi và ngữ cảnh của Thư viện.
fn library(app: &Harness) -> (Uuid, Value) {
    let shelf = app.call(
        "lib_shelf_list",
        json!({"offset": 0, "limit": 1, "title_filter": null, "sort": null}),
    );
    let id = serde_json::from_value(shelf["library_id"].clone()).unwrap();
    (id, shelf["library_context_id"].clone())
}

/// Nháp rời ở Thư viện, mở lại nháp trống nếu có.
fn draft(app: &Harness) -> Value {
    let (_, context) = library(app);
    let created = app.call(
        "ed_doc_create",
        json!({"op_id": op(), "context_id": context, "title": "", "doc_kind": "prose", "language_tag": ""}),
    );
    json!({"context_id": context, "doc_id": created["doc_id"]})
}

fn write(app: &Harness, target: &Value, text: &str) {
    let opened = app.open_main(target);
    app.call(
        "ed_doc_save",
        json!({"op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
               "pane_id": PANE_ID, "expected_rev": opened["revision_id"], "save_kind": "session_end",
               "content": text_content(text)}),
    );
}

fn doc_language(app: &Harness, doc: &Value) -> String {
    let doc: Uuid = serde_json::from_value(doc.clone()).unwrap();
    vault(app)
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT language_tag FROM docs WHERE doc_id = ?1",
                [doc.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

fn set_story_language(app: &Harness, story: Uuid, tag: &Value) {
    app.call(
        "cfg_scope_set",
        json!({"op_id": op(), "target": {"kind": "story", "id": story}, "key": "lang.default", "value": tag}),
    );
}

const SCENE_TYPES: &str =
    "SELECT name FROM tl_scene_types WHERE scope_id = ?1 ORDER BY type_code LIMIT 2";

/// Ghi loại cảnh, như lúc mở Timeline lần đầu.
fn seed_scene_types(app: &Harness, story: Uuid) {
    let read = app.call("lib_story_get", json!({"story_id": story}));
    let context: ContextId = serde_json::from_value(read["context_id"].clone()).unwrap();
    create_timeline(&vault(app), context, OpId::new(), "Chính").unwrap();
}

// Ca 1b: chọn English khi kho mới chưa có chữ nào thì Thư viện, nháp rời và hồ sơ Dùng chung theo tiếng Anh, kể cả
// khi đã có Truyện còn trống. Đổi lại lúc vẫn chưa viết thì về tiếng Việt.
#[test]
fn u06_1b_a_blank_vault_follows_the_interface() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    let (id, _) = library(&app);
    create(&app);
    for (tag, gender, sections) in [
        ("en", "Gender", ["Overview", "Relationships"]),
        ("vi", "Giới tính", ["Tổng quan", "Quan hệ"]),
        ("en", "Gender", ["Overview", "Relationships"]),
    ] {
        speak(&app, tag);
        assert_eq!(language_of(&app, "library", id), tag);
        assert_eq!(field(&app, id, "gender"), gender);
        assert_eq!(column(&app, id, SECTIONS), sections);
    }
    let target = draft(&app);
    assert_eq!(doc_language(&app, &target["doc_id"]), "en");
    profile(&app, id, "Hannah");
    let names =
        "SELECT n.language_tag FROM wiki_names n JOIN objects o ON o.object_id = n.profile_id
                 WHERE o.owner_scope_id = ?1";
    assert_eq!(column(&app, id, names), ["en"]);
}

// Ca 1c: kho đã có chữ thì Thư viện giữ tiếng Việt; Truyện mới vẫn theo giao diện.
#[test]
fn u06_1c_a_written_vault_keeps_the_library_vietnamese() {
    type Author = fn(&Harness, Uuid);
    let authors: [(&str, Author); 3] = [
        ("draft", |app, _| write(app, &draft(app), "Nước lớn")),
        ("story", |app, _| name(app, create(app), "Mùa gió chướng")),
        ("profile", |app, library| {
            profile(app, library, "Hạnh");
        }),
    ];
    let root = tempfile::tempdir().unwrap();
    for (case, author) in authors {
        let app = start(root.path(), case);
        let (id, _) = library(&app);
        author(&app, id);
        speak(&app, "en");
        assert_eq!(language_of(&app, "library", id), "vi", "{case}");
        assert_eq!(field(&app, id, "gender"), "Giới tính", "{case}");
        assert_eq!(language(&app, create(&app)), "en", "{case}");
    }
}

// Ca 4: Truyện theo giao diện lúc tạo, không theo Thư viện đã sang tiếng Anh từ trước.
#[test]
fn u06_4_a_new_story_follows_the_interface_not_the_library() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    speak(&app, "en");
    write(&app, &draft(&app), "High water");
    speak(&app, "vi");
    assert_eq!(language_of(&app, "library", library(&app).0), "en");
    let story = create(&app);
    assert_eq!(language(&app, story), "vi");
    assert_eq!(field(&app, story, "gender"), "Giới tính");
}

// Ca 4b: Truyện chưa có hồ sơ, quan hệ thì mẫu Wiki, Quan hệ, loại cảnh còn nguyên đổi theo; trường đã đổi tên và
// trường riêng trùng tên giữ nguyên. Bỏ ngôn ngữ riêng thì mẫu về theo.
#[test]
fn u06_4b_templates_follow_a_story_without_profiles() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    let story = create(&app);
    name(&app, story, "Mùa gió chướng");
    seed_relations(&app, story);
    seed_scene_types(&app, story);
    rename_definition(&vault(&app), story, "role", "Vai diễn").unwrap();
    app.call(
        "wiki_definition_create",
        json!({"op_id": op(), "scope_id": story, "unit": null, "suggestion": "birth_date"}),
    );
    let parent = relation_type(&app, story, "parent");

    set_story_language(&app, story, &json!("en"));
    let translated = relation_type(&app, story, "parent");
    assert_eq!(translated["type_id"], parent["type_id"]);
    assert_eq!(
        [&translated["name"], &translated["inverse_name"]],
        ["parent of", "child of"]
    );
    assert_eq!(translated["variants"], json!(["biological", "adoptive"]));
    assert_eq!(relation_type(&app, story, "spouse")["name"], "married to");
    assert_eq!(field(&app, story, "gender"), "Gender");
    assert_eq!(field(&app, story, "birth_date"), "Date of birth");
    assert_eq!(field(&app, story, "role"), "Vai diễn");
    assert_eq!(column(&app, story, GENDERS), ["Male", "Female", "Other"]);
    assert_eq!(column(&app, story, SCENE_TYPES), ["Action", "Dialogue"]);

    set_story_language(&app, story, &Value::Null);
    assert_eq!(relation_type(&app, story, "parent"), parent);
    assert_eq!(field(&app, story, "gender"), "Giới tính");
    assert_eq!(column(&app, story, SCENE_TYPES), ["Hành động", "Đối thoại"]);
}

// Ca 1, 4, 4b: Truyện tạo bằng lượt nhập tệp nhận ngôn ngữ giao diện trước khi ghi mẫu, tên mốc đầu và loại Chương
// không số; ngôn ngữ chọn ở hộp nhập thắng giao diện. Loại Chương đổi theo khi Truyện đổi ngôn ngữ.
#[test]
fn u06_4_an_imported_story_speaks_its_language() {
    const KINDS: &str =
        "SELECT name FROM chapter_kinds WHERE story_id = ?1 AND kind_id = 'unnumbered'";
    const LABELS: &str = "SELECT DISTINCT v.label FROM doc_versions v
        JOIN objects o ON o.object_id = v.doc_id WHERE o.owner_scope_id = ?1";
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("Ben.txt");
    std::fs::write(&file, "Mở đầu\n\nTối.\n\nChương 1: Một\n\nA.\n").unwrap();
    let app = start(root.path(), "vault");
    speak(&app, "en");
    let import = |tag: Value| -> Uuid {
        let to = json!({"kind": "new_story", "title": null, "language_tag": tag});
        let shown = app.call(
            "vault_file_import_preview",
            json!({"op_id": op(), "paths": [file], "split": null, "drop_blank_paragraphs": null,
                "skip_volumes": false, "destination": to}),
        );
        let id = op();
        app.call(
            "vault_file_import",
            json!({"op_id": id, "files": shown["files"], "split": shown["split"],
                "drop_blank_paragraphs": shown["drop_blank_paragraphs"], "skip_volumes": false,
                "edits": [], "destination": to}),
        );
        let status = finish(&app, id.parse().unwrap());
        serde_json::from_value(status["receipt"]["story_id"].clone()).unwrap()
    };

    let story = import(Value::Null);
    assert_eq!(language(&app, story), "en");
    assert_eq!(column(&app, story, KINDS), ["Unnumbered"]);
    assert_eq!(column(&app, story, LABELS), ["Imported from Ben.txt"]);
    assert_eq!(column(&app, story, GENDERS), ["Male", "Female", "Other"]);
    set_story_language(&app, story, &json!("vi"));
    assert_eq!(column(&app, story, KINDS), ["Không số"]);

    let story = import(json!("vi"));
    assert_eq!(column(&app, story, KINDS), ["Không số"]);
    assert_eq!(column(&app, story, LABELS), ["Nhập từ Ben.txt"]);
    assert_eq!(column(&app, story, GENDERS), ["Nam", "Nữ", "Khác"]);
}

// Ca 4b: đã có hồ sơ, kể cả ở Lưu trữ, thì giữ mọi chữ; mẫu gieo và gợi ý sau đó cũng không lẫn tiếng Anh.
#[test]
fn u06_4b_a_story_with_a_profile_keeps_one_language() {
    let root = tempfile::tempdir().unwrap();
    for archived in [false, true] {
        let app = start(root.path(), if archived { "archived" } else { "active" });
        let story = create(&app);
        name(&app, story, "Mùa gió chướng");
        let hero = profile(&app, story, "Hạnh");
        if archived {
            app.call(
                "wiki_profile_archive",
                json!({"op_id": op(), "profile_id": hero}),
            );
        }
        set_story_language(&app, story, &json!("en"));
        assert_eq!(language(&app, story), "en");
        assert_eq!(column(&app, story, SECTIONS), ["Tổng quan", "Quan hệ"]);

        seed_relations(&app, story);
        seed_scene_types(&app, story);
        fill_wiki_defaults(&vault(&app));
        assert_eq!(relation_type(&app, story, "parent")["name"], "cha/mẹ của");
        assert_eq!(column(&app, story, SCENE_TYPES), ["Hành động", "Đối thoại"]);
        assert_eq!(field(&app, story, "gender"), "Giới tính");
        assert_eq!(field(&app, story, "birth_date"), "Ngày sinh");
        assert_eq!(character_label(&app, story), "Nhân vật");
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
