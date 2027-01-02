//! Nghiệm thu P-G75 qua IPC trên kho thật: ý đi theo bản thảo vào Truyện, về Thư viện và khi thành Chương.
use super::{uses::Uses, *};
use lilikan_core::common::id::LibraryId;
use rusqlite::params;

struct Desk {
    f: Uses,
    /// Ngữ cảnh của Thư viện và của Truyện.
    shelf: Value,
    context: Value,
}

impl Desk {
    fn new() -> Self {
        let f = Uses::new();
        let shelf = f.app.call(
            "lib_shelf_list",
            json!({"offset":0,"limit":null,"sort":"title_asc","title_filter":null}),
        )["library_context_id"]
            .clone();
        let context =
            f.app.call("lib_story_get", json!({"story_id":f.story}))["context_id"].clone();
        Self { f, shelf, context }
    }

    fn draft(&self, context: &Value, title: &str) -> Value {
        self.f.app.call(
            "ed_doc_create",
            json!({"op_id":op(),"context_id":context,"title":title,"doc_kind":"prose","language_tag":""}),
        )["doc_id"]
            .clone()
    }

    fn idea(&self, scope: Uuid, title: &str) -> Value {
        create(&self.f.app, scope, title)
    }

    /// Ý mới của Thư viện, đã gắn vào `target`.
    fn linked(&self, target: &Value, title: &str) -> Value {
        let idea = self.idea(self.f.library, title);
        self.f.attach(&idea, target);
        idea
    }

    fn move_all(&self, docs: &[&Value]) -> (Value, Result<Value, Value>) {
        let moves: Vec<_> = docs
            .iter()
            .map(|doc| json!({"doc_id":doc,"before_doc_id":null}))
            .collect();
        let req = json!({"op_id":op(),"from_context_id":self.shelf,"story_id":self.f.story,
            "volume_id":null,"moves":moves});
        (
            req["op_id"].clone(),
            self.f.app.invoke("lib_drafts_move", req),
        )
    }

    fn bring(&self, docs: &[&Value]) -> Value {
        let (id, moved) = self.move_all(docs);
        moved.unwrap();
        id
    }

    fn undo(&self, move_op: &Value) -> Result<Value, Value> {
        self.f.app.invoke(
            "lib_drafts_move_undo",
            json!({"op_id":op(),"move_op_id":move_op}),
        )
    }

    fn list(&self, filters: Value) -> Vec<Value> {
        let mut req = json!({"archived":false,"limit":50});
        for (name, value) in filters.as_object().unwrap() {
            req[name] = value.clone();
        }
        let found = self.f.app.call("idea_list", req);
        assert_eq!(found["total"], found["items"].as_array().unwrap().len());
        found["items"].as_array().unwrap().clone()
    }

    /// ID các ý khớp bộ lọc, xếp theo ID để so tập.
    fn ids(&self, filters: Value) -> Vec<Value> {
        sorted(self.list(filters).into_iter().map(|i| i["id"].clone()))
    }

    fn shared(&self) -> Vec<Value> {
        let story = json!(self.f.story);
        sorted(
            self.list(json!({"scope_id":story}))
                .into_iter()
                .filter(|i| i["source"] == "shared")
                .map(|i| i["id"].clone()),
        )
    }

    fn detach(&self, use_id: &Value) {
        self.f
            .app
            .call("idea_use_detach", json!({"op_id":op(),"use_id":use_id}));
    }

    /// Mọi lượt dùng ở một ngữ cảnh, kể cả đã gỡ.
    fn use_rows(&self, context: &Value) -> i64 {
        let context: ContextId = serde_json::from_value(context.clone()).unwrap();
        self.f
            .app
            .state()
            .session()
            .unwrap()
            .vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT count(*) FROM idea_uses WHERE context_id = ?1",
                    params![context.to_bytes()],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    }

    fn to_chapter(&self, doc: &Value) -> Value {
        self.f.app.call(
            "lib_draft_to_chapter",
            json!({"op_id":op(),"context_id":self.context,"doc_id":doc,
                "volume_id":null,"after_chapter_id":null}),
        )["chapter_id"]
            .clone()
    }

    fn scene(&self, title: &str) -> Value {
        self.f.app.call(
            "tl_scene_create",
            json!({"op_id":op(),"context_id":self.context,"timeline_name":"Timeline chính",
                "fields":{"title":title},"position":{"volume_id":null,"before_scene_id":null}}),
        )["scene_id"]
            .clone()
    }
}

fn sorted(ids: impl IntoIterator<Item = Value>) -> Vec<Value> {
    let mut ids: Vec<_> = ids.into_iter().collect();
    ids.sort_by_key(ToString::to_string);
    ids
}

// Ca 1: mười ý gắn trong nháp rời; đưa vào Truyện, mở cột Ý tưởng thấy đủ mười, không sửa ý nào.
#[test]
fn case_01_ten_ideas_follow_the_draft_into_the_story() {
    let d = Desk::new();
    let doc = d.draft(&d.shelf, "Ba tháng");
    let ideas: Vec<_> = (0..10).map(|n| d.linked(&doc, &format!("Ý {n}"))).collect();
    let before = d.list(json!({"target_id":doc}));
    d.f.app.call(
        "lib_draft_move",
        json!({"op_id":op(),"doc_id":doc,"from_context_id":d.shelf,"story_id":d.f.story,"volume_id":null}),
    );
    assert_eq!(d.ids(json!({"target_id":doc})), sorted(ideas.clone()));
    assert_eq!(d.shared(), sorted(ideas.clone()));
    // Ngày giờ, vòng đời và số lượt dùng của ý giữ nguyên.
    assert_eq!(d.list(json!({"target_id":doc})), before);
    let used = d.f.uses(&ideas[0]);
    assert_eq!(used.len(), 1);
    assert_eq!(used[0]["story_id"], json!(d.f.story));
    assert_eq!(used[0]["open_doc_id"], doc);
    assert_eq!(d.use_rows(&d.shelf), 0);
}

// Ca 2: ý đã gỡ không chặn, lịch sử đi theo; ý ở Lưu trữ lấy ra thì Truyện thấy.
#[test]
fn case_02_detached_and_archived_ideas_do_not_block() {
    let d = Desk::new();
    let doc = d.draft(&d.shelf, "Nháp");
    let gone = d.linked(&doc, "Đã gỡ");
    let use_id = d.f.uses(&gone)[0]["use_id"].clone();
    d.detach(&use_id);
    let kept = d.linked(&doc, "Ở Lưu trữ");
    d.f.app
        .call("idea_archive", json!({"op_id":op(),"idea_id":kept}));
    d.bring(&[&doc]);
    assert_eq!(d.use_rows(&d.context), 2);
    // Ý chỉ còn lượt đã gỡ thì Truyện không nhận dùng chung.
    assert_eq!(d.shared(), Vec::<Value>::new());
    d.f.app
        .call("idea_restore", json!({"op_id":op(),"idea_id":kept}));
    assert_eq!(d.shared(), [kept]);
    d.f.app
        .call("idea_use_restore", json!({"op_id":op(),"use_id":use_id}));
    assert_eq!(d.f.uses(&gone)[0]["story_id"], json!(d.f.story));
}

// Ca 3: 35 nháp một lượt, ba nháp có ý.
#[test]
fn case_03_thirty_five_drafts_move_together() {
    let d = Desk::new();
    // Có tên để bản trống trước không được mở lại.
    let docs: Vec<_> = (0..35)
        .map(|n| d.draft(&d.shelf, &format!("Nháp {n}")))
        .collect();
    let ideas: Vec<_> = [3, 17, 34].map(|n| (n, d.linked(&docs[n], "Ý"))).into();
    d.bring(&docs.iter().collect::<Vec<_>>());
    for (n, idea) in &ideas {
        assert_eq!(
            d.ids(json!({"target_id":docs[*n]})),
            std::slice::from_ref(idea)
        );
    }
    assert_eq!(d.shared(), sorted(ideas.into_iter().map(|(_, idea)| idea)));
}

// Ca 4: hoàn tác trả lại như trước; ý Thư viện gắn thêm sau khi dời đi theo bài.
#[test]
fn case_04_undo_returns_uses_and_sharing() {
    let d = Desk::new();
    let [one, two] = ["Một", "Hai"].map(|title| d.draft(&d.shelf, title));
    let first = d.linked(&one, "Lá thư");
    // Hai bản cùng gắn một ý: bản về trước không được làm Truyện giữ lại ý này.
    d.f.attach(&first, &two);
    let id = d.bring(&[&one, &two]);
    assert_eq!(d.shared(), std::slice::from_ref(&first));
    let extra = d.linked(&one, "Mái chèo");
    d.undo(&id).unwrap();
    assert_eq!(
        d.ids(json!({"target_id":one})),
        sorted([first.clone(), extra.clone()])
    );
    assert_eq!(
        d.ids(json!({"target_id":two})),
        std::slice::from_ref(&first)
    );
    assert_eq!(d.use_rows(&d.context), 0);
    assert!(d.f.uses(&first).iter().all(|u| u["story_id"].is_null()));
    // `extra` được dùng chung lúc gắn tay, không phải vì lượt dời.
    assert_eq!(d.shared(), [extra]);
}

// Ca 4b: ý của Truyện chặn hoàn tác, nêu mỗi ý một dòng; đã gỡ thì về được, lịch sử ở lại Truyện.
#[test]
fn case_04b_a_story_idea_blocks_the_undo_until_detached() {
    let d = Desk::new();
    let [one, two] = ["Một", "Hai"].map(|title| d.draft(&d.shelf, title));
    let id = d.bring(&[&one, &two]);
    let idea = d.idea(d.f.story, "lá thư");
    d.f.attach(&idea, &one);
    d.f.attach(&idea, &two);
    let error = d.undo(&id).unwrap_err();
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(
        error["fields"],
        json!([{"field":idea,"reason_key":"story_idea"}])
    );
    assert_eq!(d.ids(json!({"target_id":one})), std::slice::from_ref(&idea));
    for used in d.f.uses(&idea) {
        d.detach(&used["use_id"]);
    }
    d.undo(&id).unwrap();
    assert_eq!(d.use_rows(&d.context), 2);
    assert_eq!(d.use_rows(&d.shelf), 0);
}

// Ca 4c, 5: Truyện còn dùng ý ở Chương khác, hoặc đã dùng chung sẵn, thì hoàn tác không thôi dùng chung.
#[test]
fn case_04c_05_undo_keeps_sharing_the_story_still_needs() {
    let d = Desk::new();
    let doc = d.draft(&d.shelf, "Nháp");
    let [reused, known, dropped] = ["Dùng lại", "Có sẵn", "Chỉ ở nháp"].map(|t| d.linked(&doc, t));
    d.f.app.call(
        "idea_share",
        json!({"op_id":op(),"idea_id":known,"story_id":d.f.story}),
    );
    let id = d.bring(&[&doc]);
    assert_eq!(
        d.shared(),
        sorted([reused.clone(), known.clone(), dropped.clone()])
    );
    let other = d.draft(&d.context, "Chương 3");
    let chapter = d.to_chapter(&other);
    d.f.attach(&reused, &chapter);
    d.undo(&id).unwrap();
    assert_eq!(d.shared(), sorted([reused, known]));
    assert_eq!(d.ids(json!({"target_id":doc})).len(), 3);
}

// Bất biến 2: tác giả thôi dùng chung rồi tự dùng chung lại thì tham chiếu đó là của họ.
#[test]
fn undo_keeps_a_share_the_author_made_again() {
    let d = Desk::new();
    let doc = d.draft(&d.shelf, "Nháp");
    let idea = d.linked(&doc, "Ý");
    let id = d.bring(&[&doc]);
    let req = |idea: &Value| json!({"op_id":op(),"idea_id":idea,"story_id":d.f.story});
    d.f.app.call("idea_unshare", req(&idea));
    std::thread::sleep(std::time::Duration::from_millis(5));
    d.f.app.call("idea_share", req(&idea));
    d.undo(&id).unwrap();
    assert_eq!(d.shared(), [idea]);
}

// Ca 8: Ý tưởng tắt ở Truyện nhận và ở Thư viện vẫn dời, hoàn tác được; bật lại thì thấy đủ.
#[test]
fn case_08_moves_while_ideas_are_off() {
    let d = Desk::new();
    let doc = d.draft(&d.shelf, "Nháp");
    let idea = d.linked(&doc, "Ý");
    let library = ScopeTarget::Library(LibraryId(d.f.library));
    let story = ScopeTarget::Story(StoryId(d.f.story));
    let set = |level| {
        for target in [library, story] {
            d.f.module(target, "m01_idea", level);
        }
    };
    set(ModuleLevel::Off);
    let id = d.bring(&[&doc]);
    set(ModuleLevel::Adv);
    assert_eq!(d.shared(), std::slice::from_ref(&idea));
    assert_eq!(d.ids(json!({"target_id":doc})), std::slice::from_ref(&idea));
    set(ModuleLevel::Off);
    d.undo(&id).unwrap();
    set(ModuleLevel::Adv);
    assert_eq!(d.shared(), Vec::<Value>::new());
    assert_eq!(d.ids(json!({"target_id":doc})), [idea]);
}

// Ca 10: bản thảo có sáu ý thành Chương; cột của Chương thấy đủ, nơi dùng ghi đúng Chương.
#[test]
fn case_10_ideas_show_in_the_chapter_made_from_the_draft() {
    let d = Desk::new();
    let before = d.draft(&d.context, "Mở đầu");
    d.to_chapter(&before);
    let doc = d.draft(&d.context, "Bến đợi");
    let ideas: Vec<_> = (0..6).map(|n| d.linked(&doc, &format!("Ý {n}"))).collect();
    let chapter = d.to_chapter(&doc);
    for target in [&chapter, &doc] {
        assert_eq!(d.ids(json!({"target_id":target})), sorted(ideas.clone()));
    }
    assert!(
        d.list(json!({"target_id":chapter}))
            .iter()
            .all(|i| i.get("via_scene_title").is_none())
    );
    let used = d.f.uses(&ideas[0]);
    assert_eq!(used.len(), 1);
    for (field, expected) in [
        ("target_id", &chapter),
        ("target_kind", &json!("chapter")),
        ("target_state", &json!("available")),
        ("target_title", &json!("Bến đợi")),
        ("chapter_no", &json!(2)),
        ("open_doc_id", &doc),
    ] {
        assert_eq!(&used[0][field], expected, "{field}");
    }
    // «Chưa sử dụng» (P-G02) cũng xét trên đích chung này.
    d.f.app.call(
        "idea_use_set",
        json!({"op_id":op(),"use_id":used[0]["use_id"],"use_code":"used"}),
    );
    assert_eq!(
        d.ids(json!({"target_id":chapter,"use_code":"unused"})),
        sorted(ideas[1..].to_vec())
    );
}

// Ca 11: gắn lại vào Chương nhận lượt đang có; lượt cũ đã gỡ không lấy lại được khi đã có lượt thay.
#[test]
fn case_11_the_chapter_and_its_main_doc_are_one_target() {
    let d = Desk::new();
    let doc = d.draft(&d.context, "Bến đợi");
    let idea = d.linked(&doc, "Lá thư");
    let use_id = d.f.uses(&idea)[0]["use_id"].clone();
    let chapter = d.to_chapter(&doc);
    assert_eq!(
        d.f.attach(&idea, &chapter),
        json!({"use_id":use_id,"created":false})
    );
    assert_eq!(d.f.uses(&idea).len(), 1);

    d.detach(&use_id);
    let made = d.f.attach(&idea, &chapter);
    assert_eq!(made["created"], json!(true));
    // Chiều ngược lại: đã gắn vào Chương thì gắn vào Doc chính cũng là lượt đó.
    assert_eq!(
        d.f.attach(&idea, &doc),
        json!({"use_id":made["use_id"],"created":false})
    );
    assert_eq!(
        d.f.fail("idea_use_restore", json!({"use_id":use_id})),
        "conflict.state"
    );
}

/// Gắn phần văn đầu của cảnh vào đoạn `paragraph` của Doc.
fn write_scene(d: &Desk, scene: &Value, doc: &Value, revision: &Value, paragraph: &str) {
    let id = |value: &Value| serde_json::from_value::<Uuid>(value.clone()).unwrap();
    let target = DocTarget {
        context_id: ContextId(id(&d.context)),
        doc_id: DocId(id(doc)),
    };
    let edge = |offset| Boundary {
        paragraph_id: paragraph.into(),
        offset,
    };
    let vault = &d.f.app.state().session().unwrap().vault;
    vault
        .write(DbFile::Workspace, |tx| {
            let range = AnchorRange {
                revision_id: id(revision),
                start: edge(0),
                end: edge(2),
            };
            let anchor = anchor::create(
                tx,
                target,
                "scene_prose",
                "m04_tl",
                &range,
                utc_now_ms().unwrap(),
            )?;
            tx.execute(
                "INSERT INTO tl_scene_parts
                    (context_id, scene_id, scene_part_id, part_order, prose_anchor_id, prose_binding_no)
                 VALUES (?1, ?2, ?3, 1, ?4, 1)",
                params![
                    target.context_id.to_bytes(),
                    id(scene).as_bytes(),
                    Uuid::new_v4().as_bytes(),
                    anchor.as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
}

// Ca 12: ý gắn vào cảnh của Chương hiện ở cột của Chương, kèm tên cảnh kể trước.
#[test]
fn case_12_ideas_of_the_chapters_scenes_are_listed_with_the_scene() {
    let d = Desk::new();
    d.f.story_module("m04_tl", ModuleLevel::Basic);
    let doc = d.draft(&d.context, "Chương 1");
    let target = json!({"context_id":d.context,"doc_id":doc});
    let opened = d.f.app.open_main(&target);
    let revision = d.f.app.call(
        "ed_doc_save",
        json!({"op_id":op(),"context_id":d.context,"doc_id":doc,"pane_id":super::super::PANE_ID,
            "expected_rev":opened["revision_id"],"save_kind":"session_end",
            "content":super::super::text_content("Hạnh tìm thấy lá thư.")}),
    )["revision_id"]
        .clone();
    let chapter = d.to_chapter(&doc);
    let (later, sooner, elsewhere) = (
        d.scene("Đọc thư"),
        d.scene("Hạnh tìm thấy lá thư"),
        d.scene("Cảnh chưa viết"),
    );
    write_scene(&d, &later, &doc, &revision, "p-viet");
    write_scene(&d, &sooner, &doc, &revision, "p-mo-dau");

    let one = d.linked(&later, "Một cảnh");
    let many = d.linked(&later, "Hai cảnh");
    d.f.attach(&many, &sooner);
    let both = d.linked(&sooner, "Cả Chương lẫn cảnh");
    d.f.attach(&both, &doc);
    d.linked(&elsewhere, "Cảnh ở nơi khác");

    let title = |idea: &Value| {
        let found = d.list(json!({"target_id":chapter}));
        let row = found.iter().find(|i| &i["id"] == idea).unwrap();
        row.get("via_scene_title").cloned()
    };
    assert_eq!(title(&one), Some(json!("Đọc thư")));
    assert_eq!(title(&many), Some(json!("Hạnh tìm thấy lá thư")));
    assert_eq!(title(&both), None);
    assert_eq!(
        d.ids(json!({"target_id":chapter})),
        sorted([one, many, both.clone()])
    );
    // Lọc theo chính cảnh thì không có dòng phụ; Timeline tắt thì chỉ còn ý gắn thẳng.
    let own = d.list(json!({"target_id":later}));
    assert_eq!(own.len(), 2);
    assert!(own.iter().all(|i| i.get("via_scene_title").is_none()));
    d.f.story_module("m04_tl", ModuleLevel::Off);
    assert_eq!(d.ids(json!({"target_id":chapter})), [both]);
}

/// Thay tên `@…` của tệp mẫu bằng ID thật; tên lạ là một `op_id` mới.
pub(crate) fn real(value: &Value, ids: &mut std::collections::HashMap<String, Value>) -> Value {
    match value {
        Value::String(name) if name.starts_with('@') && name != "@absent" => ids
            .entry(name.clone())
            .or_insert_with(|| json!(op()))
            .clone(),
        Value::Array(items) => items.iter().map(|item| real(item, ids)).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, item)| (name.clone(), real(item, ids)))
            .collect(),
        other => other.clone(),
    }
}

/// Chỉ so các trường tệp mẫu nêu; `@absent` là trường không được có.
pub(crate) fn assert_matches(actual: Option<&Value>, expected: &Value, place: &str) {
    match expected {
        Value::String(text) if text == "@absent" => assert_eq!(actual, None, "{place}"),
        Value::Array(items) => {
            let found = actual.unwrap().as_array().unwrap();
            assert_eq!(found.len(), items.len(), "{place}");
            for (index, item) in items.iter().enumerate() {
                assert_matches(found.get(index), item, &format!("{place}[{index}]"));
            }
        }
        Value::Object(fields) => {
            for (name, item) in fields {
                assert_matches(
                    actual.and_then(|value| value.get(name)),
                    item,
                    &format!("{place}.{name}"),
                );
            }
        }
        other => assert_eq!(actual, Some(other), "{place}"),
    }
}

/// Chạy chuỗi lệnh của tệp mẫu và so từng kết quả, mã lỗi.
pub(super) fn run_steps(file: &str) {
    let d = Desk::new();
    d.f.story_module("m04_tl", ModuleLevel::Basic);
    let file: Value = serde_json::from_str(file).unwrap();
    let mut ids = std::collections::HashMap::from([
        ("@story".to_owned(), json!(d.f.story)),
        ("@context".to_owned(), d.context.clone()),
        ("@library".to_owned(), json!(d.f.library)),
        ("@library_context".to_owned(), d.shelf.clone()),
        ("@pane".to_owned(), json!(super::super::PANE_ID)),
    ]);
    for (index, step) in file["steps"].as_array().unwrap().iter().enumerate() {
        let command = step["command"].as_str().unwrap();
        let place = format!("step {index}: {command}");
        // Hai ý sửa cùng mili giây thì thứ tự danh sách theo ID ngẫu nhiên.
        std::thread::sleep(std::time::Duration::from_millis(3));
        let answer = d.f.app.invoke(command, real(&step["req"], &mut ids));
        let error = answer.as_ref().err().map(|error| &error["code"]);
        assert_eq!(error, step.get("error"), "{place}: {answer:?}");
        for (name, field) in step["save"].as_object().into_iter().flatten() {
            let saved = answer.as_ref().unwrap()[field.as_str().unwrap()].clone();
            ids.insert(name.clone(), saved);
        }
        if let Some(expected) = step.get("expect") {
            assert_matches(answer.as_ref().ok(), &real(expected, &mut ids), &place);
        }
    }
}

// Cùng tệp mẫu với cầu mẫu (`sample-idea-moves.test.js`), để màn chạy đúng trên cầu mẫu cũng đúng trên kho thật.
#[test]
fn the_sample_bridge_steps_answer_the_same_here() {
    run_steps(include_str!(
        "../../../../app/tests/fixtures/p-g75/idea-steps.json"
    ));
}

// Nghiệm thu P-K46 ca 1, 6, 8: cột cạnh bài, trang Timeline, lượt tách và Hoàn tác trả như cầu mẫu.
#[test]
fn a_scene_carried_into_the_next_chapter_answers_like_the_sample_bridge() {
    run_steps(include_str!(
        "../../../../app/tests/fixtures/p-k46/part-steps.json"
    ));
}
