//! Nghiệm thu P-B87 qua IPC trên kho thật: ý và hồ sơ có trong chỉ mục của app.
use std::path::{Path, PathBuf};

use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::storage::DbFile,
        n5_search::search_status,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::section::{add_catalog_section, create_section_body},
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Harness, PANE_ID, finish, journal, op, search::drained, text_content};
use crate::state::utc_now_ms;

fn enable_modules(app: &Harness, story: &Value) {
    let story: StoryId = serde_json::from_value(story.clone()).unwrap();
    for (code, level) in [
        ("m01_idea", ModuleLevel::Adv),
        ("m02_wiki", ModuleLevel::Basic),
    ] {
        cfg_module_set(
            &app.state().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Module {
                    module_code: code.into(),
                    level: level.into(),
                },
            },
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }
}

pub(super) fn wait_for_index(app: &Harness) {
    drained(&app.state().session().unwrap());
}

/// Ý «Trả kiếm bên cầu» gắn thẻ «Kết truyện»; thân ý không có chữ của tiêu đề hay thẻ.
fn tagged_idea(app: &Harness, story: &Value) -> Value {
    let idea = app.call(
        "idea_create",
        json!({"scope_id":story,"op_id":op(),"title":"Trả kiếm bên cầu",
               "body":"Người lái đò quay mặt đi"}),
    )["idea_id"]
        .clone();
    let tag = app.call(
        "idea_tag_create",
        json!({"scope_id":story,"op_id":op(),"name":"Kết truyện"}),
    )["tag"]["id"]
        .clone();
    app.call(
        "idea_tag_link",
        json!({"op_id":op(),"idea_id":idea,"tag_id":tag,"linked":true}),
    );
    idea
}

/// Hồ sơ «Hạnh» có bí danh «Cô Ba».
fn aliased_profile(app: &Harness, story: &Value) -> Value {
    let profile = create_profile(app, story, "Hạnh");
    app.call(
        "wiki_alias_add",
        json!({"op_id":op(),"profile_id":profile,"text":"Cô Ba"}),
    );
    profile
}

fn create_profile(app: &Harness, story: &Value, title: &str) -> Value {
    app.call(
        "wiki_profile_create",
        json!({"op_id":op(),"scope_id":story,"title":title,"type_codes":[]}),
    )["profile_id"]
        .clone()
}

fn found_ideas(app: &Harness, story: &Value, text: &str) -> Vec<Value> {
    app.call(
        "idea_list",
        json!({"scope_id":story,"archived":false,"text":text,"limit":10}),
    )["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].clone())
        .collect()
}

pub(super) fn search(app: &Harness, context: &Value, text: &str, filters: Value) -> Value {
    let mut req = json!({"query":text,"scope":{"kind":"context","context_id":context},"limit":100});
    req.as_object_mut()
        .unwrap()
        .extend(filters.as_object().unwrap().clone());
    app.call("search_query", req)
}

/// Yêu cầu đúng như màn Tìm kiếm gửi.
fn screen_search(app: &Harness, context: &Value, text: &str) -> Value {
    search(
        app,
        context,
        text,
        json!({"doc_kinds":["chapter","draft"],"source_parts":["n3"]}),
    )
}

pub(super) fn hits_of<'a>(result: &'a Value, kind: &str) -> Vec<&'a Value> {
    result["hits"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| hit["source_kind"] == kind)
        .map(|hit| &hit["source_id"])
        .collect()
}

pub(super) fn context_of(app: &Harness, story: &Value) -> Value {
    app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone()
}

fn index_path(data: &Path, vault_id: &Value) -> PathBuf {
    data.join("vaults")
        .join(vault_id.as_str().unwrap())
        .join("index.sqlite3")
}

/// Sao lưu Truyện rồi trả thư mục gói.
pub(super) fn back_up(app: &Harness, root: &Path, story: &Value) -> PathBuf {
    let destination = root.join("backup");
    std::fs::create_dir(&destination).unwrap();
    let job = Uuid::new_v4();
    app.call(
        "vault_backup_now",
        json!({"op_id":job,"destination":destination,"scope":{"kind":"story","id":story},
               "policy_version":1,"config_version":1}),
    );
    let done = finish(app, job);
    assert_eq!(done["phase"], "done", "{done}");
    Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package")
}

// Ca 0 · Chỉ mục của bản cũ chỉ có bản văn: mở bằng bản mới thì tìm được theo thẻ, chỉ dựng một lần.
#[test]
fn b87_old_index_gains_ideas_after_one_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let (app, vault_id) = journal::start(root.path());
    let story = app.create_story(1).id;
    enable_modules(&app, &story);
    let idea = tagged_idea(&app, &story);
    wait_for_index(&app);
    let generation = |app: &Harness| {
        search_status(&app.state().session().unwrap().vault)
            .unwrap()
            .generation
            .unwrap()
    };
    let before = generation(&app);
    app.state().close_vault();
    rusqlite::Connection::open(index_path(&root.path().join("data"), &vault_id))
        .unwrap()
        .execute_batch(
            "DELETE FROM search_postings WHERE rowid IN
               (SELECT fts_rowid FROM search_sources WHERE source_part <> 'n3');
             DELETE FROM search_sources WHERE source_part <> 'n3';
             ALTER TABLE search_meta DROP COLUMN projected_sources;
             DELETE FROM schema_migrations WHERE seq = 2;",
        )
        .unwrap();

    app.open_vault();
    wait_for_index(&app);
    assert_eq!(
        found_ideas(&app, &story, "kết truyện"),
        std::slice::from_ref(&idea)
    );
    assert_eq!(generation(&app), before + 1);

    app.state().close_vault();
    app.open_vault();
    wait_for_index(&app);
    assert_eq!(found_ideas(&app, &story, "kết truyện"), [idea]);
    assert_eq!(generation(&app), before + 1);
    app.state().close_vault();
}

// Ca 1, 3, 0c · Không lưu Chương nào: tìm theo tiêu đề, thẻ và câu trong thân; lưu trữ rồi khôi phục.
#[test]
fn b87_idea_is_found_by_title_tag_and_body_until_archived() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.create_story(1).id;
    enable_modules(&app, &story);
    let idea = tagged_idea(&app, &story);
    let queries = ["trả kiếm", "kết truyện", "ket truyen", "lái đò quay mặt"];
    let expect = |found: &[Value]| {
        wait_for_index(&app);
        for text in queries {
            assert_eq!(found_ideas(&app, &story, text), found, "{text}");
        }
    };
    expect(std::slice::from_ref(&idea));
    app.call("idea_archive", json!({"op_id":op(),"idea_id":idea}));
    expect(&[]);
    app.call("idea_restore", json!({"op_id":op(),"idea_id":idea}));
    expect(std::slice::from_ref(&idea));
    app.state().close_vault();
}

// Nghiệm thu P-K19 ca 1, 8: qua IPC thật, chữ của tóm tắt và trường ra hồ sơ; màn Tìm kiếm không đổi.
#[test]
fn k19_profiles_are_found_by_their_contents() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.create_story(1).id;
    enable_modules(&app, &story);
    let profile = aliased_profile(&app, &story);
    app.call(
        "wiki_profile_summary_set",
        json!({"op_id":op(),"profile_id":profile,"summary":"Có vết sẹo ở cổ tay","expected_summary":null}),
    );
    wait_for_index(&app);
    let find = |text: &str| {
        app.call(
            "wiki_profile_search",
            json!({"scope_id":story,"text":text,"limit":20}),
        )
    };
    let found = find("sẹo cổ tay");
    assert_eq!(found["total"], 1);
    assert_eq!(found["index_updating"], false);
    let item = &found["items"][0];
    assert_eq!(item["profile_id"], profile);
    assert_eq!(item["place"], json!({"kind":"summary"}));
    assert_eq!(item["excerpt"], "Có vết sẹo ở cổ tay");
    assert_eq!(item["match_utf16"], json!([7, 10]));
    let alias = &find("cô ba")["items"][0];
    assert_eq!(alias["place"], json!({"kind":"other_name"}));
    assert_eq!(alias["match_utf16"], json!([0, 5]));

    let screen = screen_search(&app, &context_of(&app, &story), "sẹo");
    assert_eq!(screen["hits"], json!([]));
    app.state().close_vault();
}

// Ca 2 · Chỉ mục dựng ngay sau phục hồi đã có hồ sơ, chưa cần phiên nào mở kho.
#[test]
fn b87_restored_vault_indexes_wiki_profiles() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.create_story(1).id;
    enable_modules(&app, &story);
    let profile = aliased_profile(&app, &story);
    let package = back_up(&app, root.path(), &story);

    let folder = root.path().join("restored");
    std::fs::create_dir(&folder).unwrap();
    let data = root.path().join("restored-data");
    let target = Harness::with_picker(&data, Some(folder.clone()));
    let job = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({"op_id":job,"package_directory":package,"vault_folder":folder}),
    );
    let restored = finish(&target, job);
    assert_eq!(restored["phase"], "done", "{restored}");
    let search_job: Uuid =
        serde_json::from_value(restored["receipt"]["search_job_id"].clone()).unwrap();
    let indexed = finish(&target, search_job);
    assert_eq!(indexed["phase"], "done", "{indexed}");
    let profiles: i64 = rusqlite::Connection::open_with_flags(
        index_path(&data, &restored["receipt"]["vault_id"]),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .query_row(
        "SELECT count(DISTINCT source_id) FROM search_sources WHERE source_part = 'm02_wiki'",
        [],
        |row| row.get(0),
    )
    .unwrap();
    assert_eq!(profiles, 1);

    // Bản sao lưu mang theo mức mô-đun. Đặt lại đúng mức cũ chỉ ghi sự kiện, không đánh thức worker.
    target.open_vault();
    wait_for_index(&target);
    let result = search(&target, &context_of(&target, &story), "co ba", json!({}));
    assert_eq!(hits_of(&result, "wiki_profile"), [&profile]);
    target.state().close_vault();
    app.state().close_vault();
}

// Ca 5 · Nhập gói vào kho đang mở: phiên bắt kịp thì ý và hồ sơ đều tìm ra.
#[test]
fn b87_import_into_open_vault_indexes_ideas_and_profiles() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.create_story(1).id;
    enable_modules(&app, &story);
    let idea = tagged_idea(&app, &story);
    let profile = aliased_profile(&app, &story);
    let package = back_up(&app, root.path(), &story);

    let other = root.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let (target, _) = journal::start(&other);
    wait_for_index(&target);
    let job = Uuid::new_v4();
    let preview = target.call(
        "vault_import_preview",
        json!({"op_id":job,"package_path":package}),
    );
    assert_eq!(preview["status"], "ready", "{preview}");
    target.call(
        "vault_import",
        json!({"op_id":job,"package_path":package,"decisions":{},"allow_partial":false}),
    );
    let done = finish(&target, job);
    assert_eq!(done["phase"], "done", "{done}");
    // Gói mang theo mức mô-đun, nên cả hai nguồn đi qua chỉ mục, không qua lối đọc thẳng khi tắt.
    wait_for_index(&target);
    assert_eq!(
        found_ideas(&target, &story, "kết truyện"),
        std::slice::from_ref(&idea)
    );
    let context = context_of(&target, &story);
    let result = search(&target, &context, "co ba", json!({}));
    assert_eq!(hits_of(&result, "wiki_profile"), [&profile]);
    let result = search(&target, &context, "ket truyen", json!({}));
    assert_eq!(hits_of(&result, "idea"), [&idea]);
    target.state().close_vault();
    app.state().close_vault();
}

// Ca 4, 6 · 100 đoạn và 10 hồ sơ cùng khớp: yêu cầu của màn trả đủ 100 đoạn; vắng `source_parts` thì
// hồ sơ chiếm chỗ như trước phiếu.
#[test]
fn b87_screen_query_returns_every_paragraph_beside_profiles() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let created = app.create_story(1);
    let (story, doc) = (&created.id, &created.docs[0]);
    enable_modules(&app, story);
    let paragraphs: Vec<_> = (0..100)
        .map(|i| {
            json!({"type":"paragraph","attrs":{"id":format!("p-{i}")},
                   "content":[{"type":"text","text":"Hôm ấy ông Sáu đưa khách qua bến"}]})
        })
        .collect();
    let opened = app.open_main(doc);
    app.call(
        "ed_doc_save",
        json!({"op_id":op(),"context_id":doc["context_id"],"doc_id":doc["doc_id"],
               "pane_id":PANE_ID,"expected_rev":opened["revision_id"],"save_kind":"auto",
               "content":{"type":"doc","content":paragraphs}}),
    );
    for i in 0..10 {
        create_profile(&app, story, &format!("Ông Sáu {i}"));
    }
    wait_for_index(&app);

    let screen = screen_search(&app, &doc["context_id"], "ông Sáu");
    assert_eq!(hits_of(&screen, "doc").len(), 100);
    assert_eq!(screen["hits"].as_array().unwrap().len(), 100);
    assert_eq!(screen["counts"]["segments"], 100);
    assert_eq!(screen["counts"]["chapters_matched"], 1);

    let all = search(&app, &doc["context_id"], "ông Sáu", json!({}));
    assert_eq!(hits_of(&all, "wiki_profile").len(), 10);
    assert_eq!(hits_of(&all, "doc").len(), 90);
    assert_eq!(all["counts"], screen["counts"]);
    app.state().close_vault();
}

// Ca 0b · Hồi quy, xanh trên mã cũ: câu trong bài của hồ sơ không thành hàng ở màn Tìm kiếm.
#[test]
fn b87_wiki_article_stays_out_of_the_search_screen() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let story = app.create_story(1).id;
    enable_modules(&app, &story);
    let profile: Uuid = serde_json::from_value(create_profile(&app, &story, "Bến đò")).unwrap();
    let context = context_of(&app, &story);
    let doc = {
        let vault = &app.state().session().unwrap().vault;
        let now = utc_now_ms().unwrap();
        add_catalog_section(vault, profile, "overview", now).unwrap();
        let doc = create_section_body(vault, OpId::new(), profile, "overview", now)
            .unwrap()
            .doc_id;
        let home: Uuid = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT context_id FROM doc_heads WHERE doc_id = ?1",
                    [doc.to_bytes()],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap();
        assert_eq!(json!(home), context);
        json!({"context_id":context,"doc_id":doc})
    };
    let opened = app.open_main(&doc);
    app.call(
        "ed_doc_save",
        json!({"op_id":op(),"context_id":context,"doc_id":doc["doc_id"],"pane_id":PANE_ID,
               "expected_rev":opened["revision_id"],"save_kind":"auto",
               "content":text_content("Con đò cũ nằm lại bến")}),
    );
    wait_for_index(&app);
    // Bài có trong chỉ mục, nên kết quả rỗng ở màn là do lọc.
    let all = search(&app, &context, "con đò cũ", json!({}));
    assert_eq!(hits_of(&all, "doc"), [&doc["doc_id"]]);
    let screen = screen_search(&app, &context, "con đò cũ");
    assert_eq!(screen["hits"], json!([]));
    assert_eq!(screen["counts"]["segments"], 0);
    app.state().close_vault();
}
