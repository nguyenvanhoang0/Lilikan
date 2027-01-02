//! Nghiệm thu P-G25 qua IPC: các điểm nối của M10 được truyền vào lệnh thật.
use super::*;
use crate::tests::{publishing::merged, search::drained};
use lilikan_core::common::id::LibraryId;

impl Pair {
    fn chapter(&self) -> Value {
        self.app.call(
            "lib_doc_place_get",
            json!({"context_id":self.context,"doc_id":self.vi}),
        )["chapter_id"]
            .clone()
    }
    fn place(&self, doc: &Value) -> Value {
        self.app.call(
            "lib_doc_place_get",
            json!({"context_id":self.context,"doc_id":doc}),
        )
    }
    /// Lưu một câu vào Doc, trả revision mới.
    fn write(&self, doc: &Value, text: &str) -> Value {
        let target = json!({"context_id":self.context,"doc_id":doc,"pane_id":PANE_ID});
        let opened = self.app.call(
            "ed_doc_open",
            merged(
                &target,
                json!({"is_main_pane":true,"workspace_key":WORKSPACE_KEY}),
            ),
        );
        self.app.call(
            "ed_doc_save",
            merged(
                &target,
                json!({"op_id":op(),"expected_rev":opened["revision_id"],"save_kind":"session_end",
                    "content":text_content(text)}),
            ),
        )["revision_id"]
            .clone()
    }
    fn status(&self) -> Value {
        self.app.call(
            "tr_story_status",
            json!({"context_id":self.context,"story_id":self.story}),
        )["chapters"]
            .clone()
    }
}

// Ca 1, 3c, 4, 10c: bản dịch vào Chương, đếm ở phần xem trước Lưu trữ, bỏ đánh dấu rồi Hoàn tác.
#[test]
fn a_translation_belongs_to_its_chapter_through_ipc() {
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let chapter = p.chapter();
    let attached = || {
        p.app
            .call("vault_archive_preview", json!({"object_id":chapter}))["attached"]["docs"]
            .clone()
    };
    assert_eq!(attached(), 1);
    let doc = p.app.call("tr_translation_create", p.creation())["doc_id"].clone();
    assert_eq!(attached(), 2);
    p.app.call(
        "ed_doc_rename",
        json!({"op_id":op(),"context_id":p.context,"doc_id":doc,"title":"Windmill Bridge"}),
    );
    let place = p.place(&doc);
    assert_eq!(place["chapter_id"], chapter);
    assert_eq!(place["role_code"], "translation");
    assert_eq!(place["title"], "Windmill Bridge");
    assert_eq!(
        p.status(),
        json!([{"chapter_id":chapter,"translations":[{
            "doc_id":doc,"language_tag":"en","title":"Windmill Bridge","status":"unreviewed",
            "has_text":false,"source_has_newer_version":false,"translation_changed":false
        }]}])
    );

    let clear = json!({"op_id":op(),"context_id":p.context,"doc_id":doc});
    for _ in 0..2 {
        assert_eq!(
            p.app.call("tr_source_clear", clear.clone()),
            json!({"doc_id":doc})
        );
    }
    assert_eq!(p.place(&doc)["kind"], "draft");
    assert_eq!(attached(), 1);
    let undo = json!({"op_id":op(),"target_op_id":clear["op_id"]});
    for _ in 0..2 {
        assert_eq!(
            p.app.call("tr_source_clear_undo", undo.clone()),
            json!({"doc_id":doc})
        );
    }
    assert_eq!(p.place(&doc)["chapter_id"], chapter);
    assert_eq!(attached(), 2);
}

// Ca 2, 3d, 5: ba lệnh của phần nền truyền đúng điểm nối của M10.
#[test]
fn foundation_commands_carry_translations() {
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let source = p.app.call(
        "ed_doc_create",
        json!({"op_id":op(),"context_id":p.context,"volume_id":null,"title":"Nháp",
            "doc_kind":"prose","language_tag":"vi"}),
    );
    let revision = p.write(&source["doc_id"], "Nháp có chữ.");
    let made = p.app.call(
        "tr_translation_create",
        merged(
            &p.creation(),
            json!({"source_doc_id":source["doc_id"],"source_revision_id":revision}),
        ),
    );
    let doc = &made["doc_id"];
    let to_chapter = |doc: &Value| json!({"op_id":op(),"context_id":p.context,"doc_id":doc,"volume_id":null,"after_chapter_id":null});
    let error = p
        .app
        .invoke("lib_draft_to_chapter", to_chapter(doc))
        .unwrap_err();
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(error["fields"][0]["reason_key"], "translation");
    let chapter = p
        .app
        .call("lib_draft_to_chapter", to_chapter(&source["doc_id"]))["chapter_id"]
        .clone();
    assert_eq!(p.place(doc)["chapter_id"], chapter);

    let tip = p.write(doc, "Draft in English.");
    let created = p.app.call(
        "ver_create",
        json!({"op_id":op(),"context_id":p.context,"doc_id":doc,"expected_rev":tip,
            "source_revision_id":null,"label":null}),
    );
    let versions = || {
        p.app.call(
            "tr_source_list",
            json!({"context_id":p.context,"doc_id":doc}),
        )["versions"]
            .clone()
    };
    assert_eq!(
        versions()[1]["source"]["reference"],
        versions()[0]["source"]["reference"]
    );
    p.app.call(
        "ver_create_undo",
        json!({"op_id":op(),"context_id":p.context,"doc_id":doc,
            "version_id":created["version_id"],"return_revision_id":tip}),
    );
    assert_eq!(versions().as_array().unwrap().len(), 1);
}

// Ca 10b: chữ của bản dịch tìm ra được ở Chương, kèm ngôn ngữ. Kết quả ở bản gốc không mang ngôn ngữ.
#[test]
fn search_finds_the_text_of_a_translation() {
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let doc = p.app.call("tr_translation_create", p.creation())["doc_id"].clone();
    p.write(&doc, "The windmill turned.");
    p.write(&json!(p.vi), "Cối xay gió quay.");
    drained(&p.app.state().session().unwrap());
    let search = |query: &str| {
        p.app.call(
            "search_query",
            json!({"query":query,"scope":{"kind":"context","context_id":p.context},"limit":10,
                "doc_kinds":["chapter","draft"],"source_parts":["n3"]}),
        )
    };
    let found = search("windmill");
    assert_eq!(found["counts"]["chapters_matched"], 1);
    assert_eq!(found["hits"][0]["source_id"], doc);
    assert_eq!(found["hits"][0]["language_tag"], "en");
    assert_eq!(search("cối xay")["hits"][0].get("language_tag"), None);
}

// Ca 4: dời Chương rồi hoàn tác, dời Quyển, Lưu trữ và khôi phục Quyển: bản dịch luôn ở Chương của nó.
#[test]
fn a_translation_follows_every_structure_change() {
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let chapter = p.chapter();
    p.write(&json!(p.vi), "Chương một.");
    let doc = p.app.call("tr_translation_create", p.creation())["doc_id"].clone();
    let volume = p.app.call(
        "lib_volume_create",
        json!({"op_id":op(),"story_id":p.story}),
    )["volume_id"]
        .clone();
    let stamp = p.app.call(
        "lib_chapter_list",
        json!({"story_id":p.story,"context_id":p.context,"scope":"story","volume_id":null}),
    )["stamp"]
        .clone();
    let moved = json!({"op_id":op(),"story_id":p.story,"context_id":p.context,"stamp":stamp,
        "volume":{"kind":"existing","volume_id":volume},
        "moves":[{"chapter_id":chapter,"before_chapter_id":null}]});
    let expect = |volume: &Value| {
        let place = p.place(&doc);
        assert_eq!(place["chapter_id"], chapter);
        assert_eq!(place["role_code"], "translation");
        assert_eq!(&place["volume_id"], volume);
        assert_eq!(p.status()[0]["translations"][0]["doc_id"], doc);
    };
    p.app.call("lib_chapters_move", moved.clone());
    expect(&volume);
    p.app.call(
        "lib_chapters_move_undo",
        json!({"op_id":op(),"move_op_id":moved["op_id"]}),
    );
    expect(&Value::Null);

    p.app.call(
        "lib_chapter_move",
        json!({"op_id":op(),"story_id":p.story,"context_id":null,"chapter_id":chapter,
            "volume_id":volume,"before_chapter_id":null}),
    );
    // Quyển thứ hai để lượt dời Quyển thật sự đổi thứ tự.
    p.app.call(
        "lib_volume_create",
        json!({"op_id":op(),"story_id":p.story}),
    );
    p.app.call(
        "lib_volume_move",
        json!({"op_id":op(),"story_id":p.story,"volume_id":volume,"before_volume_id":null}),
    );
    expect(&volume);
    p.app.call(
        "lib_volume_delete",
        json!({"op_id":op(),"story_id":p.story,"volume_id":volume,"mode":"archive"}),
    );
    assert_eq!(p.status(), json!([]));
    assert_eq!(
        p.app.call(
            "lib_draft_list",
            json!({"context_id":p.context,"volume_id":null,"offset":null,"limit":null}),
        )["total"],
        1
    );
    p.app.call(
        "vault_restore",
        json!({"op_id":op(),"object_id":volume,"outside_volume":false}),
    );
    expect(&volume);
}

// Nghiệm thu P-G90 ca 1, 1d, 2, 5c, 6 qua IPC: bản dịch đang mở ở khung chính, có ý gắn vào, vẫn theo bản gốc.
#[test]
fn a_translation_follows_its_draft_through_every_command() {
    let root = tempfile::tempdir().unwrap();
    let mut p = Pair::new(root.path());
    let story_context = p.context;
    let shelf = p.app.call(
        "lib_shelf_list",
        json!({"offset":0,"limit":null,"sort":"title_asc","title_filter":null}),
    )["library_context_id"]
        .clone();
    let library: [u8; 16] = p
        .vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    let library = LibraryId::from_bytes(library);
    cfg_module_set(
        &p.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Library(library),
            change: ModuleChange::Module {
                module_code: "m10_tr".into(),
                level: ModuleLevel::Basic.into(),
            },
        },
        10,
    )
    .unwrap();
    p.context = serde_json::from_value(shelf.clone()).unwrap();
    let source = p.app.call(
        "ed_doc_create",
        json!({"op_id":op(),"context_id":shelf,"volume_id":null,"title":"Cầu Bến Gió",
            "doc_kind":"prose","language_tag":"vi"}),
    )["doc_id"]
        .clone();
    let revision = p.write(&source, "Cầu cũ.");
    let doc = p.app.call(
        "tr_translation_create",
        json!({"op_id":op(),"context_id":shelf,"source_doc_id":source,
            "source_revision_id":revision,"language_tag":"en","title":"Mill Bridge"}),
    )["doc_id"]
        .clone();
    let idea = p.app.call(
        "idea_create",
        json!({"scope_id":library,"op_id":op(),"title":"Lá thư","body":"Mưa"}),
    )["idea_id"]
        .clone();
    p.app.call(
        "idea_use_attach",
        json!({"op_id":op(),"idea_id":idea,"target_id":doc}),
    );
    // Khung chính vừa viết bản dịch nên còn giữ quyền của nó, không phải của bản gốc.
    p.write(&doc, "Old bridge.");

    let step = |doc: &Value| json!({"doc_id":doc,"before_doc_id":null});
    let request = |from: &Value, docs: &[&Value]| {
        json!({"op_id":op(),"from_context_id":from,"story_id":p.story,"volume_id":null,
            "moves":docs.iter().map(|doc| step(doc)).collect::<Vec<_>>()})
    };
    let error = p
        .app
        .invoke("lib_drafts_move", request(&shelf, &[&doc]))
        .unwrap_err();
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(
        error["fields"],
        json!([{"field":doc,"reason_key":"translation"}])
    );
    let uses = |context: ContextId| -> i64 {
        p.vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT count(*) FROM idea_uses WHERE context_id = ?1",
                    [context.to_bytes()],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    };
    let moving = request(&shelf, &[&source]);
    let moved = p.app.call("lib_drafts_move", moving.clone());
    assert_eq!(moved["translations_moved"], 1);
    assert_eq!((uses(p.context), uses(story_context)), (0, 1));
    p.app.call(
        "lib_drafts_move_undo",
        json!({"op_id":op(),"move_op_id":moving["op_id"]}),
    );
    assert_eq!((uses(p.context), uses(story_context)), (1, 0));
    p.write(&doc, "Old bridge, again.");
    let single = json!({"op_id":op(),"doc_id":source,"from_context_id":shelf,
        "story_id":p.story,"volume_id":null});
    assert_eq!(
        p.app.call("lib_draft_move", single)["translations_moved"],
        1
    );

    p.context = story_context;
    let archive = |object: &Value| json!({"op_id":op(),"object_id":object});
    let restore = |object: &Value| json!({"op_id":op(),"object_id":object,"outside_volume":false});
    p.write(&doc, "Old bridge, in the story.");
    p.app.call("vault_archive", archive(&source));
    let archived = || -> i64 {
        p.vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT count(*) FROM objects WHERE kind = 'doc' AND lifecycle = 'archived'",
                    [],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    };
    assert_eq!(archived(), 2);
    p.app.call("vault_restore", restore(&source));
    assert_eq!(archived(), 0);
    p.app.call("vault_archive", archive(&doc));
    let chapter = p.app.call(
        "lib_draft_to_chapter",
        json!({"op_id":op(),"context_id":p.context,"doc_id":source,"volume_id":null,
            "after_chapter_id":null}),
    )["chapter_id"]
        .clone();
    p.app.call("vault_restore", restore(&doc));
    assert_eq!(p.place(&doc)["chapter_id"], chapter);
}
