//! Nghiệm thu P-G91: lấy thuật ngữ từ Truyện khác qua IPC, trên Wiki thật.
use super::*;
use crate::tests::wiki::reopen_read_only;
use rusqlite::params;

struct Shelf {
    p: Pair,
    source: StoryId,
}

impl Shelf {
    /// «Phần hai» là Truyện của `Pair`, đã có cặp VI → EN hay chưa tùy thuật ngữ thêm sau.
    fn new(root: &Path) -> Self {
        let p = Pair::new(root);
        let source = serde_json::from_value(
            p.app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone(),
        )
        .unwrap();
        for (story, title) in [(source, "Phần một"), (p.story, "Phần hai")] {
            p.app.call(
                "lib_story_update",
                json!({"op_id":op(),"story_id":story,"title":title}),
            );
            for (module, level) in [
                ("m10_tr", ModuleLevel::Adv),
                ("m02_wiki", ModuleLevel::Basic),
            ] {
                set_level(&p, story, module, level);
            }
        }
        Self { p, source }
    }

    fn app(&self) -> &Harness {
        &self.p.app
    }

    fn profile(&self, story: StoryId, title: &str) -> Value {
        self.app().call(
            "wiki_profile_create",
            json!({"op_id":op(),"scope_id":story,"title":title,"type_codes":[]}),
        )["profile_id"]
            .clone()
    }

    /// Thêm một mục rồi đặt trạng thái. Mỗi hàng: gốc, đích, trạng thái, ghi chú.
    fn term(&self, story: StoryId, row: [&str; 3], note: Option<&str>, profile: &Value) -> Value {
        let [source, target, status] = row;
        let id = self.app().call(
            "tr_term_save",
            json!({"op_id":op(),"story_id":story,"term_id":null,"source_lang":"vi","target_lang":"en",
                "source_text":source,"target_text":target,"note":note,"profile_id":profile}),
        )["term_id"]
            .clone();
        self.status(story, &id, status);
        id
    }

    fn status(&self, story: StoryId, id: &Value, status: &str) {
        self.app().call(
            "tr_term_status_set",
            json!({"op_id":op(),"story_id":story,"term_id":id,"status":status}),
        );
    }

    fn from(&self) -> Value {
        json!({"story_id":self.source,"pair":{"source_lang":"vi","target_lang":"en"}})
    }

    fn preview(&self) -> Value {
        self.app().call(
            "tr_term_copy_preview",
            json!({"story_id":self.p.story,"from":self.from()}),
        )["preview"]
            .clone()
    }

    fn copy_req(&self, link: bool) -> Value {
        json!({"op_id":op(),"story_id":self.p.story,
            "change":{"kind":"copy","from":self.from(),"link_profiles":link}})
    }

    fn undo_req(&self, target: &Value) -> Value {
        json!({"op_id":op(),"story_id":self.p.story,"change":{"kind":"undo","target_op_id":target}})
    }

    fn code(&self, req: Value) -> String {
        self.app().invoke("tr_term_copy", req).unwrap_err()["code"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn table(&self, story: StoryId) -> Vec<Value> {
        let pair = json!({"source_lang":"vi","target_lang":"en"});
        self.app()
            .call("tr_term_list", json!({"story_id":story,"pair":pair}))["terms"]
            .as_array()
            .unwrap()
            .clone()
    }

    /// Bảng rút còn gốc, đích, trạng thái, ghi chú, tên hồ sơ; cùng tên gốc thì theo đích.
    fn rows(&self, story: StoryId) -> Vec<Value> {
        let mut rows: Vec<_> = self
            .table(story)
            .iter()
            .map(|t| {
                json!([
                    t["source_text"],
                    t["target_text"],
                    t["status"],
                    t["note"],
                    t["profile"]["title"]
                ])
            })
            .collect();
        rows.sort_by_key(|row| (row[0].to_string(), row[1].to_string()));
        rows
    }

    fn missing(&self) -> Value {
        self.app().call(
            "tr_term_missing_list",
            json!({"story_id":self.p.story,"source_lang":"vi","target_lang":"en"}),
        )["total"]
            .clone()
    }

    fn archive_source(&self) {
        let request = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: self.source.0,
            reason: None,
            now: 30,
        };
        self.p
            .vault
            .write(DbFile::Workspace, |tx| archive(tx, &request, &[]))
            .unwrap();
    }
}

fn set_level(p: &Pair, story: StoryId, module: &str, level: ModuleLevel) {
    cfg_module_set(
        &p.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story),
            change: ModuleChange::Module {
                module_code: module.into(),
                level: level.into(),
            },
        },
        10,
    )
    .unwrap();
}

// Ca 1, 2, 3, 4, 7: cùng một chuỗi lệnh, lõi và cầu mẫu trả như nhau. Cầu mẫu chạy tệp này ở
// `app/src/lib/bridge/term-copy.test.js`.
#[test]
fn copying_and_undoing_match_the_sample_bridge() {
    let file: Value = serde_json::from_str(include_str!(
        "../../../../app/tests/fixtures/p-g91/term-copy.json"
    ))
    .unwrap();
    let root = tempfile::tempdir().unwrap();
    let s = Shelf::new(root.path());
    for (story, side) in [(s.source, &file["source"]), (s.p.story, &file["target"])] {
        let profiles: Vec<_> = side["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .map(|title| (title.clone(), s.profile(story, title.as_str().unwrap())))
            .collect();
        for row in side["terms"].as_array().unwrap() {
            let text = |i: usize| row[i].as_str().unwrap();
            let profile = profiles.iter().find(|(title, _)| *title == row[4]);
            s.term(
                story,
                [text(0), text(1), text(2)],
                row[3].as_str(),
                profile.map_or(&Value::Null, |(_, id)| id),
            );
        }
    }
    let expect = &file["expect"];
    let source_before = s.table(s.source);
    let seen = s.app().call(
        "tr_term_copy_preview",
        json!({"story_id":s.p.story,"from":s.from()}),
    );
    let mut stories = seen["stories"].clone();
    for story in stories.as_array_mut().unwrap() {
        let id = story.as_object_mut().unwrap().remove("story_id").unwrap();
        assert_eq!(id, json!(s.source));
    }
    assert_eq!(stories, expect["stories"]);
    assert_eq!(seen["preview"], expect["preview"]);

    let copy = s.copy_req(true);
    // Gửi lại cùng `op_id`: một lượt, cùng kết quả.
    for _ in 0..2 {
        assert_eq!(s.app().call("tr_term_copy", copy.clone()), expect["copy"]);
        assert_eq!(json!(s.rows(s.p.story)), expect["table"]);
    }
    assert_eq!(s.table(s.source), source_before);

    // Một mục vừa lấy được sửa: hoàn tác giữ nó và nêu tên.
    let edit = &file["edit"];
    let edited = s
        .table(s.p.story)
        .into_iter()
        .find(|t| t["source_text"] == edit[0] && t["status"] == "approved")
        .unwrap();
    s.app().call(
        "tr_term_save",
        json!({"op_id":op(),"story_id":s.p.story,"term_id":edited["term_id"],"source_lang":"vi",
            "target_lang":"en","source_text":edit[0],"target_text":edit[1],"note":null,
            "profile_id":null}),
    );
    let errors = &expect["errors"];
    let mut other = copy.clone();
    other["change"]["link_profiles"] = json!(false);
    assert_eq!(s.code(other), errors["copy_op_with_other_request"]);
    let undo = s.undo_req(&copy["op_id"]);
    for _ in 0..2 {
        assert_eq!(s.app().call("tr_term_copy", undo.clone()), expect["undo"]);
        assert_eq!(json!(s.rows(s.p.story)), expect["after_undo"]);
    }
    assert_eq!(s.code(copy.clone()), errors["copy_after_undo"]);
    assert_eq!(s.code(s.undo_req(&copy["op_id"])), errors["undo_again"]);
    assert_eq!(s.code(s.undo_req(&json!(op()))), errors["undo_unknown"]);
    let mut wrong = s.copy_req(false);
    wrong["change"]["from"]["story_id"] = json!(s.p.story);
    assert_eq!(s.code(wrong.clone()), errors["from_itself"]);
    wrong["change"]["from"]["story_id"] = json!(Uuid::new_v4());
    assert_eq!(s.code(wrong), errors["from_nowhere"]);
    assert_eq!(s.table(s.source), source_before);
}

// Ca 1, 4b: 60 mục ở phần một, hai mục đã có; 41 mục có hồ sơ cùng tên, hai tên trùng nhiều hồ sơ.
#[test]
fn sixty_terms_fill_the_second_table_and_name_its_profiles() {
    let root = tempfile::tempdir().unwrap();
    let s = Shelf::new(root.path());
    for i in 0..60 {
        let name = format!("Tên {i:02}");
        let profile = if i < 45 {
            s.profile(s.source, &name)
        } else {
            Value::Null
        };
        s.term(
            s.source,
            [&name, "Name", "approved"],
            Some("ghi chú"),
            &profile,
        );
        // 0–40 có một hồ sơ cùng tên, 41–42 có hai, 43–44 không có.
        for _ in 0..(if i < 41 {
            1
        } else if i < 43 {
            2
        } else {
            0
        }) {
            s.profile(s.p.story, &name);
        }
    }
    for name in ["Tên 50", "Tên 51"] {
        s.term(
            s.p.story,
            [name, "Windward Wharf", "approved"],
            None,
            &Value::Null,
        );
    }
    assert_eq!(s.missing(), 45);
    let preview = s.preview();
    assert_eq!(preview["terms"], 58);
    assert_eq!(preview["existing"], json!(["Tên 50", "Tên 51"]));
    assert_eq!(preview["linkable"].as_array().unwrap().len(), 41);
    assert_eq!(preview["ambiguous"], json!(["Tên 41", "Tên 42"]));

    let copy = s.copy_req(true);
    let done = s.app().call("tr_term_copy", copy.clone());
    assert_eq!(
        done,
        json!({"terms":58,"linked":41,"untouched":["Tên 50","Tên 51"]})
    );
    let table = s.table(s.p.story);
    assert_eq!(table.len(), 60);
    assert!(table.iter().all(|t| t["status"] == "approved"));
    assert_eq!(table.iter().filter(|t| t["note"] == "ghi chú").count(), 58);
    // 41 hồ sơ hết «Chưa có tên đích»; bốn hồ sơ của hai tên trùng còn lại.
    assert_eq!(s.missing(), 4);

    let undone = s.app().call("tr_term_copy", s.undo_req(&copy["op_id"]));
    assert_eq!(undone, json!({"terms":58,"linked":0,"untouched":[]}));
    assert_eq!(s.table(s.p.story).len(), 2);
    assert_eq!(s.missing(), 45);
}

// Ca 2, 4 không gắn, 6: hai bảng riêng nhau sau khi chép; đổi trạng thái cũng là đã sửa.
#[test]
fn the_two_tables_stay_apart_after_copying() {
    let root = tempfile::tempdir().unwrap();
    let s = Shelf::new(root.path());
    let profile = s.profile(s.source, "Lão Lục");
    s.profile(s.p.story, "Lão Lục");
    let original = s.term(s.source, ["Lão Lục", "Old Six", "approved"], None, &profile);
    s.term(s.source, ["ghe", "sampan", "approved"], None, &Value::Null);
    let copy = s.copy_req(false);
    assert_eq!(
        s.app().call("tr_term_copy", copy.clone()),
        json!({"terms":2,"linked":0,"untouched":[]})
    );
    let copied = s.table(s.p.story);
    assert!(copied.iter().all(|t| t["profile_id"].is_null()));

    s.status(s.source, &original, "rejected");
    assert_eq!(s.table(s.p.story), copied);
    let source = s.table(s.source);
    s.status(s.p.story, &copied[0]["term_id"], "rejected");
    assert_eq!(s.table(s.source), source);

    let undone = s.app().call("tr_term_copy", s.undo_req(&copy["op_id"]));
    assert_eq!(
        undone,
        json!({"terms":1,"linked":0,"untouched":[copied[0]["source_text"]]})
    );
}

// Ca 4, 5: Truyện kia ở Lưu trữ, tắt Thuật ngữ hoặc tắt Wiki vẫn lấy được; hồ sơ so theo tên gốc của thuật ngữ.
#[test]
fn an_archived_or_switched_off_story_still_gives_its_terms() {
    let root = tempfile::tempdir().unwrap();
    let s = Shelf::new(root.path());
    let profile = s.profile(s.source, "Lão Lục");
    s.profile(s.p.story, "Lão Lục");
    s.term(s.source, ["Lão Lục", "Old Six", "approved"], None, &profile);
    let expect = json!({"terms":1,"existing":[],"linkable":["Lão Lục"],"ambiguous":[]});
    assert_eq!(s.preview(), expect);
    set_level(&s.p, s.source, "m10_tr", ModuleLevel::Off);
    set_level(&s.p, s.source, "m02_wiki", ModuleLevel::Off);
    assert_eq!(s.preview(), expect);
    s.archive_source();
    assert_eq!(s.preview(), expect);
    let seen = s.app().call(
        "tr_term_copy_preview",
        json!({"story_id":s.p.story,"from":null}),
    );
    assert_eq!(seen["preview"], Value::Null);
    assert_eq!(seen["stories"][0]["title"], "Phần một");
    assert_eq!(seen["stories"][0]["archived"], true);
    assert_eq!(s.app().call("tr_term_copy", s.copy_req(true))["linked"], 1);

    // Wiki của Truyện nhận tắt thì không có hồ sơ nào để gắn.
    set_level(&s.p, s.p.story, "m02_wiki", ModuleLevel::Off);
    s.term(s.p.story, ["khác", "other", "approved"], None, &Value::Null);
    assert_eq!(s.preview()["linkable"], json!([]));
}

// Ca 7: Thuật ngữ tắt ở Truyện nhận, kho chỉ đọc.
#[test]
fn a_switched_off_table_or_a_read_only_vault_writes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let s = Shelf::new(root.path());
    s.term(s.source, ["ghe", "sampan", "approved"], None, &Value::Null);
    s.p.level(ModuleLevel::Off);
    assert_eq!(s.code(s.copy_req(true)), "module.off");
    s.p.level(ModuleLevel::Adv);
    let (copy, list) = (s.copy_req(true), json!({"story_id":s.p.story,"pair":null}));
    let preview = json!({"story_id":s.p.story,"from":s.from()});
    // Đối tượng kho cũ còn giữ thì mở lại trả đúng nó, chưa thành chỉ đọc (MHT-05).
    let Pair { app, vault, .. } = s.p;
    drop(vault);
    reopen_read_only(&app);
    let seen = app.call("tr_term_copy_preview", preview);
    assert_eq!(seen["preview"]["terms"], 1);
    let error = app.invoke("tr_term_copy", copy).unwrap_err();
    assert_eq!(error["code"], "vault.read_only");
    assert_eq!(app.call("tr_term_list", list)["terms"], json!([]));
}

// Ca 8: 2.000 mục trong một giao dịch. Hỏng ở mục cuối thì không mục nào vào bảng.
#[test]
fn two_thousand_terms_are_one_transaction() {
    let root = tempfile::tempdir().unwrap();
    let s = Shelf::new(root.path());
    s.p.vault
        .write(DbFile::Workspace, |tx| {
            for i in 0..2000 {
                tx.execute(
                    "INSERT INTO tr_terms(term_id, scope_id, source_lang, source_text, target_lang,
                        target_text, status) VALUES(?1, ?2, 'vi', ?3, 'en', 'Name', 'approved')",
                    params![
                        Uuid::new_v4().as_bytes(),
                        s.source.to_bytes(),
                        format!("Tên {i:04}")
                    ],
                )?;
            }
            // «Tên 1999» là mục cuối của lượt lấy.
            tx.execute_batch(
                "CREATE TRIGGER test_last_term BEFORE INSERT ON tr_terms
                 WHEN NEW.source_text = 'Tên 1999' BEGIN SELECT RAISE(ABORT, 'test'); END",
            )?;
            Ok(())
        })
        .unwrap();
    let copy = s.copy_req(true);
    s.app().invoke("tr_term_copy", copy.clone()).unwrap_err();
    assert!(s.table(s.p.story).is_empty());
    s.p.vault
        .write(DbFile::Workspace, |tx| {
            Ok(tx.execute_batch("DROP TRIGGER test_last_term")?)
        })
        .unwrap();
    let start = std::time::Instant::now();
    assert_eq!(s.preview()["terms"], 2000);
    let previewed = start.elapsed();
    assert_eq!(s.app().call("tr_term_copy", copy.clone())["terms"], 2000);
    let copied = start.elapsed();
    assert_eq!(s.table(s.p.story).len(), 2000);
    let listed = start.elapsed();
    let undone = s.app().call("tr_term_copy", s.undo_req(&copy["op_id"]));
    assert_eq!(undone["terms"], 2000);
    eprintln!(
        "preview {previewed:?}, copy {:?}, undo {:?}",
        copied - previewed,
        start.elapsed() - listed
    );
    assert!(s.table(s.p.story).is_empty());
}
