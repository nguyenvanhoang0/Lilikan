//! Nghiệm thu P-G30 qua IPC: đọc chữ của mục ở Lưu trữ, dòng đầu của mục chưa tên, và Arc trong danh sách.
use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::storage::DbFile,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Harness, PANE_ID, WORKSPACE_KEY, journal, op};

struct Fixture {
    _root: tempfile::TempDir,
    app: Harness,
    story: Value,
    context: Value,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let (app, _) = journal::start(root.path());
        let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
        let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let f = Self {
            _root: root,
            app,
            story,
            context,
        };
        f.level("m01_idea", ModuleLevel::Adv);
        f.level("m04_tl", ModuleLevel::Basic);
        f
    }
    fn level(&self, module: &str, level: ModuleLevel) {
        let story: StoryId = serde_json::from_value(self.story.clone()).unwrap();
        cfg_module_set(
            &self.app.state().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Module {
                    module_code: module.into(),
                    level: level.into(),
                },
            },
            100,
        )
        .unwrap();
    }
    fn change(&self, cmd: &str, mut req: Value) -> Value {
        req["op_id"] = json!(op());
        self.app.call(cmd, req)
    }
    fn chapter(&self, title: &str) -> (Value, Value) {
        let made = self.change("lib_chapter_create", json!({"story_id":self.story}));
        // Chương trống cuối nhóm được mở lại, nên luôn đổi tên rồi mới bỏ tên.
        for title in ["Tạm", title] {
            self.change(
                "lib_chapter_update",
                json!({"story_id":self.story,"chapter_id":made["chapter_id"],"title":title}),
            );
        }
        (made["chapter_id"].clone(), made["doc_id"].clone())
    }
    fn draft(&self, title: &str) -> Value {
        self.change(
            "ed_doc_create",
            json!({"context_id":self.context,"title":title,"doc_kind":"prose","language_tag":"vi"}),
        )["doc_id"]
            .clone()
    }
    fn write(&self, doc: &Value, lines: &[&str]) -> Value {
        let opened = self.app.call(
            "ed_doc_open",
            json!({"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID,"is_main_pane":true,
                   "workspace_key":WORKSPACE_KEY}),
        );
        self.save(doc, &opened["revision_id"], lines)
    }
    fn save(&self, doc: &Value, expected: &Value, lines: &[&str]) -> Value {
        self.change(
            "ed_doc_save",
            json!({"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID,
                   "expected_rev":expected,"save_kind":"manual","content":content(lines)}),
        )["revision_id"]
            .clone()
    }
    fn archive(&self, object: &Value) {
        self.change("vault_archive", json!({"object_id":object}));
    }
    fn read(&self, req: Value) -> Value {
        self.app.call("vault_archive_doc_get", req)
    }
    fn fail(&self, req: Value) -> Value {
        self.app.invoke("vault_archive_doc_get", req).unwrap_err()["code"].clone()
    }
    fn list(&self, req: Value) -> Value {
        self.app.call("vault_archive_list", req)
    }
    fn row(&self, object: &Value) -> Value {
        self.list(json!({"limit":200}))["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["object_id"] == *object)
            .cloned()
            .unwrap_or_default()
    }
}

fn content(lines: &[&str]) -> Value {
    let blocks: Vec<_> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            json!({"type":"paragraph","attrs":{"id":format!("p{index}")},
                   "content":[{"type":"text","text":line}]})
        })
        .collect();
    json!({"type":"doc","content":blocks})
}

// Ca 1 và Bất biến 1.
#[test]
fn reads_archived_chapter_and_draft_without_restoring() {
    let f = Fixture::new();
    let (chapter, doc) = f.chapter("Bến sông");
    let draft = f.draft("Ghi chép");
    let lines = ["Bến sông lúc 5 giờ,", "nước đã rút."];
    for doc in [&doc, &draft] {
        f.write(doc, &lines);
    }
    for (object, doc, title) in [(&chapter, &doc, "Bến sông"), (&draft, &draft, "Ghi chép")] {
        f.archive(object);
        let before = f.list(json!({"limit":200}));
        let read = f.read(json!({"object_id":object}));
        assert_eq!(read["doc_id"], *doc);
        assert_eq!(read["title"], title);
        assert_eq!(read["word_count"], 7);
        assert_eq!(read["content"], content(&lines));
        assert_eq!(read["docs"].as_array().unwrap().len(), 1);
        assert_eq!(f.list(json!({"limit":200})), before);
    }
    // Đường đọc thường vẫn chặn bản thảo ở Lưu trữ như trước.
    let target = json!({"context_id":f.context,"doc_id":draft});
    assert_eq!(
        f.app.invoke("ver_list", target).unwrap_err()["code"],
        "notfound.archived"
    );
}

// Ca 2.
#[test]
fn reads_the_main_version_and_each_other_version() {
    let f = Fixture::new();
    let (chapter, doc) = f.chapter("Hai bản");
    let first = f.write(&doc, &["Bản một"]);
    let made = f.change(
        "ver_create",
        json!({"context_id":f.context,"doc_id":doc,"expected_rev":first,
               "source_revision_id":null,"label":null}),
    );
    f.save(&doc, &made["revision_id"], &["Bản hai dài hơn"]);
    let versions = f
        .app
        .call("ver_list", json!({"context_id":f.context,"doc_id":doc}));
    let one = versions["versions"][0]["version_id"].clone();
    f.change(
        "ver_set_main",
        json!({"context_id":f.context,"doc_id":doc,
               "expected_rev":versions["working_revision_id"],"version_id":one}),
    );
    f.archive(&chapter);
    let read = f.read(json!({"object_id":chapter}));
    assert_eq!(read["main_version_id"], one);
    assert_eq!(read["content"], content(&["Bản một"]));
    let listed = read["versions"].as_array().unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1]["version_id"], made["version_id"]);
    let texts: Vec<_> = listed
        .iter()
        .map(|version| {
            f.read(
                json!({"object_id":chapter,"doc_id":doc,"revision_id":version["tip_revision_id"]}),
            )["content"]["content"][0]["content"][0]["text"]
                .clone()
        })
        .collect();
    assert_eq!(texts, ["Bản một", "Bản hai dài hơn"]);
}

// Ca 3.
#[test]
fn rejects_items_that_are_not_in_the_archive() {
    let f = Fixture::new();
    let (chapter, doc) = f.chapter("Đang dùng");
    let other = f.draft("Khác");
    for object in [&chapter, &doc, &json!(op())] {
        assert_eq!(f.fail(json!({"object_id":object})), "notfound.object");
    }
    f.archive(&chapter);
    // Doc, mốc của mục khác không đọc được qua mục này.
    let foreign = f.write(&other, &["Chữ khác"]);
    for req in [
        json!({"object_id":chapter,"doc_id":other}),
        json!({"object_id":chapter,"revision_id":foreign}),
    ] {
        assert_eq!(f.fail(req), "notfound.object");
    }
    let idea = f.change("idea_create", json!({"scope_id":f.story,"body":"Mưa"}))["idea_id"].clone();
    f.change("idea_archive", json!({"idea_id":idea}));
    assert_eq!(f.fail(json!({"object_id":idea})), "input.invalid");
    // Đã xóa hẳn: chưa có lệnh xóa vĩnh viễn nên đổi thẳng trạng thái.
    f.read(json!({"object_id":chapter}));
    let id: Uuid = serde_json::from_value(chapter.clone()).unwrap();
    f.app
        .state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle='purged_stub',archive_op_id=NULL WHERE object_id=?1",
                [id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(f.fail(json!({"object_id":chapter})), "notfound.object");
}

// Ca 4 và Bất biến 3.
#[test]
fn untitled_items_carry_the_line_the_draft_list_shows() {
    let f = Fixture::new();
    let (chapter, doc) = f.chapter("");
    let draft = f.draft("");
    let named = f.draft("Có tên");
    let long = "Lan ra bến sông. ".repeat(9);
    f.write(&doc, &["Chương mở ở bến", "Dòng sau"]);
    f.write(&draft, &[&long, "Dòng sau"]);
    f.write(&named, &["Không cần dòng đầu"]);
    // Tạo sau cùng: nháp trống chưa tên được mở lại thay vì tạo thêm.
    let empty = f.draft("");
    let idea = f.change(
        "idea_create",
        json!({"scope_id":f.story,"body":"Lan giữ lá thư"}),
    )["idea_id"]
        .clone();
    let shown = f.app.call(
        "lib_draft_list",
        json!({"context_id":f.context,"volume_id":null,"offset":0,"limit":null}),
    )["drafts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["doc_id"] == draft)
        .unwrap()["first_line"]
        .clone();
    for object in [&chapter, &draft, &empty, &named] {
        f.archive(object);
    }
    f.change("idea_archive", json!({"idea_id":idea}));
    assert_eq!(f.row(&chapter)["first_line"], "Chương mở ở bến");
    assert_eq!(f.row(&draft)["first_line"], shown);
    assert_eq!(f.row(&idea)["first_line"], "Lan giữ lá thư");
    for object in [&chapter, &draft, &idea] {
        assert_eq!(f.row(object)["title"], "");
    }
    for object in [&empty, &named] {
        let row = f.row(object);
        assert_eq!(row["object_id"], *object);
        assert!(row.get("first_line").is_none());
    }
}

// Ca 6, 7 và 8.
#[test]
fn archived_arc_is_listed_with_its_members() {
    let f = Fixture::new();
    let mut add: Vec<_> = (1..=14)
        .map(|number| json!({"chapter":f.chapter(&format!("Chương {number}")).0}))
        .collect();
    let scene = f.change(
        "tl_scene_create",
        json!({"context_id":f.context,"timeline_name":"Timeline chính","fields":{"title":"Trả thư"},
               "position":{"volume_id":null,"before_scene_id":null}}),
    )["scene_id"]
        .clone();
    add.push(json!({"scene":scene}));
    let arc = f.change(
        "tl_arc_save",
        json!({"context_id":f.context,"arc_id":null,"title":"Chờ con nước lớn","color":null,
               "add":add,"remove":[]}),
    )["arc_id"]
        .clone();
    let target = json!({"context_id":f.context,"arc_id":arc});
    let timeline = f
        .app
        .call("tl_timeline_list", json!({"context_id":f.context}))["timelines"][0]["timeline_id"]
        .clone();
    let arcs = || {
        f.app.call(
            "tl_view_get",
            json!({"context_id":f.context,"timeline_id":timeline}),
        )
    };
    let live = arcs();
    assert_eq!(live["arcs"].as_array().unwrap().len(), 1);
    f.change("tl_arc_archive", target.clone());
    f.archive(&f.draft("Bản thảo"));
    f.level("m04_tl", ModuleLevel::Off);
    let row = f.row(&arc);
    assert_eq!(row["item_kind"], "tl_arc");
    assert_eq!(row["title"], "Chờ con nước lớn");
    assert_eq!(row["story_id"], f.story);
    assert_eq!(row["members"], json!({"chapters":14,"scenes":1}));
    let page = f.list(json!({"scope_id":f.story,"item_kinds":["tl_arc"],"limit":1}));
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["items"][0]["object_id"], arc);
    assert!(page["next"].is_null());
    assert_eq!(
        page["counts"],
        json!([{"item_kind":"doc","count":1},{"item_kind":"tl_arc","count":1}])
    );
    // Trang đầu một mục, trang sau đúng mục còn lại.
    let first = f.list(json!({"limit":1}));
    let second = f.list(json!({"limit":1,"after":first["next"]}));
    let kinds = [&first, &second].map(|page| page["items"][0]["item_kind"].clone());
    assert!(kinds.contains(&json!("tl_arc")) && kinds.contains(&json!("doc")));
    let mut restore = target;
    restore["op_id"] = json!(op());
    assert_eq!(
        f.app.invoke("tl_arc_restore", restore.clone()).unwrap_err()["code"],
        "module.off"
    );
    f.level("m04_tl", ModuleLevel::Basic);
    f.app.call("tl_arc_restore", restore);
    assert_eq!(arcs(), live);
    assert!(f.row(&arc).is_null());
}
