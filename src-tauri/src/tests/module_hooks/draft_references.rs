//! Nghiệm thu P-G44 qua IPC: mọi mô-đun trả lời «đang trỏ tới tài liệu, tới Chương này bằng gì», trên dữ liệu thật.
use super::*;
use crate::tests::{package_jobs::finish, publishing::merged};

/// Truyện của [`Case`] có đủ mô-đun, thêm một bản thảo `draft` đã viết ở ngoài Quyển.
struct Desk {
    case: Case,
    draft: Value,
}

/// Việc một mô-đun làm trên tài liệu hay Chương được giao.
type Act = fn(&Desk, &Value);

impl Desk {
    fn new() -> Self {
        let case = Case::new();
        for (module, level) in [
            ("m01_idea", "adv"),
            ("m02_wiki", "adv"),
            ("m03_rel", "adv"),
            ("m04_tl", "adv"),
            ("m09_pub", "adv"),
            ("m10_tr", "adv"),
        ] {
            let request = json!({"op_id":op(),"target":{"kind":"story","id":case.story},
                "change":{"kind":"module","module_code":module,"level":level}});
            cfg_module_set(&case.vault(), serde_json::from_value(request).unwrap(), 1).unwrap();
        }
        let draft = new_draft(&case, "Ghi chép");
        let desk = Self { case, draft };
        desk.write(&desk.draft, "Lão Lục qua đò.");
        desk
    }
    fn made(&self, cmd: &str, mut req: Value) -> Value {
        req["op_id"] = json!(op());
        self.case.app.call(cmd, req)
    }
    fn write(&self, doc: &Value, text: &str) -> Value {
        let revision = self.case.revision(doc);
        self.made(
            "ed_doc_save",
            json!({"context_id":self.case.context,"doc_id":doc,"pane_id":PANE_ID,
                "expected_rev":revision,"save_kind":"manual","content":text_content(text)}),
        )["revision_id"]
            .clone()
    }
    fn profile(&self, title: &str) -> Value {
        self.made(
            "wiki_profile_create",
            json!({"scope_id":self.case.story,"title":title,"type_codes":["character"]}),
        )["profile_id"]
            .clone()
    }
    /// Nối hai chỗ trong đoạn `p-viet`, một chỗ nữa thì từ chối.
    fn link_names(&self, doc: &Value) {
        let profile = self.profile("Lão Lục");
        let revision = self.case.revision(doc);
        for (start, decision) in [
            (0, json!({"kind":"confirm","profile_id":profile})),
            (4, json!({"kind":"confirm","profile_id":profile})),
            (8, json!({"kind":"reject"})),
        ] {
            let at = |offset: i32| json!({"paragraph_id":"p-viet","offset":offset});
            self.made(
                "wiki_text_link_decide",
                json!({"context_id":self.case.context,"doc_id":doc,"expected_rev":revision,
                    "place":{"kind":"span","span":{"start":at(start),"end":at(start + 3)}},
                    "decision":decision}),
            );
        }
    }
    fn attach_idea(&self, target: &Value) -> Value {
        let idea = self.made(
            "idea_create",
            json!({"scope_id":self.case.story,"body":format!("Mưa đêm {}", op())}),
        )["idea_id"]
            .clone();
        self.made(
            "idea_use_attach",
            json!({"idea_id":idea,"target_id":target}),
        );
        idea
    }
    fn copy(&self, doc: &Value) -> Value {
        self.made(
            "lib_draft_copy",
            json!({"doc_id":doc,"title":"Bản sao","to":{"story_id":self.case.story}}),
        )
    }
    fn promote(&self, doc: &Value) -> Value {
        self.made(
            "lib_draft_to_chapter",
            json!({"context_id":self.case.context,"doc_id":doc,"volume_id":null,"after_chapter_id":null}),
        )["chapter_id"]
            .clone()
    }
    /// Mã lượt tạo là ID của thứ vừa tạo.
    fn undo(&self, cmd: &str, created: &Value) -> Result<Value, Value> {
        self.case
            .app
            .invoke(cmd, json!({"op_id":op(),"target_op_id":created}))
    }
    fn demote(&self, chapter: &Value) -> Result<Value, Value> {
        self.undo("lib_draft_to_chapter_undo", chapter)
    }
    fn place(&self, doc: &Value) -> Value {
        self.case.app.call(
            "lib_doc_place_get",
            json!({"context_id":self.case.context,"doc_id":doc}),
        )
    }
    /// Sao lưu Truyện, trả thư mục gói.
    fn backup(&self) -> PathBuf {
        let (job, folder) = (Uuid::new_v4(), self.case.root.path().join(op()));
        std::fs::create_dir(&folder).unwrap();
        self.case.app.call(
            "vault_backup_now",
            json!({"op_id":job,"destination":folder,"scope":{"kind":"story","id":self.case.story},
                "policy_version":1,"config_version":1}),
        );
        let done = finish(&self.case.app, job);
        assert_eq!(done["phase"], "done", "{done}");
        Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package")
    }
    /// Máy thứ hai, dựng lại từ bản sao lưu của Truyện.
    fn twin(&self) -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("data"), Some(folder.clone()));
        let job = Uuid::new_v4();
        app.call(
            "vault_backup_restore",
            json!({"op_id":job,"package_directory":self.backup(),"vault_folder":folder}),
        );
        let done = finish(&app, job);
        assert_eq!(done["phase"], "done", "{done}");
        app.call("vault_open", json!({"op_id":op(),"vault_folder":folder}));
        Self {
            case: Case {
                app,
                root,
                chapters: self.case.chapters.clone(),
                scenes: self.case.scenes.clone(),
                ..self.case
            },
            draft: self.draft.clone(),
        }
    }
    /// Máy thứ ba, kho còn trống nhập gói của Truyện.
    fn newcomer(&self) -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("data"), Some(folder));
        app.open_vault();
        let (job, package) = (Uuid::new_v4(), self.backup());
        app.call(
            "vault_import_preview",
            json!({"op_id":job,"package_path":package}),
        );
        app.call(
            "vault_import",
            json!({"op_id":job,"package_path":package,"decisions":{},"allow_partial":true}),
        );
        let done = finish(&app, job);
        assert_eq!(done["phase"], "done", "{done}");
        Self {
            case: Case {
                app,
                root,
                chapters: self.case.chapters.clone(),
                scenes: self.case.scenes.clone(),
                ..self.case
            },
            draft: self.draft.clone(),
        }
    }
    /// Mọi hàng của mọi bảng trong kho.
    fn everything(&self) -> Vec<(String, Vec<Vec<Stored>>)> {
        let names = self
            .case
            .rows("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name");
        names
            .into_iter()
            .map(|row| {
                let [Stored::Text(name)] = &row[..] else {
                    panic!("{row:?}")
                };
                let rows = self.case.rows(&format!("SELECT * FROM \"{name}\""));
                (name.clone(), rows)
            })
            .collect()
    }
}

fn new_draft(case: &Case, title: &str) -> Value {
    case.app.call(
        "ed_doc_create",
        json!({"op_id":op(),"context_id":case.context,"title":title,"doc_kind":"prose","language_tag":"vi"}),
    )["doc_id"]
        .clone()
}

fn reasons(error: &Value) -> Vec<&str> {
    let fields = error["fields"].as_array().unwrap();
    fields
        .iter()
        .map(|field| field["reason_key"].as_str().unwrap())
        .collect()
}

// Ca 3, 5: bản sao không mang theo gì, và nói đúng số mục từng loại; mục gắn vào bài gốc và Chương còn nguyên.
#[test]
fn a_copy_leaves_every_link_behind_and_counts_it() {
    let d = Desk::new();
    let chapter = d.promote(&d.draft);
    d.link_names(&d.draft);
    for _ in 0..3 {
        d.case.scene_at(&d.draft, &d.case.revision(&d.draft));
    }
    // Ý gắn vào Chương cũng là ý của bài.
    d.attach_idea(&chapter);
    let detached = d.attach_idea(&d.draft);
    let uses = d
        .case
        .app
        .call("idea_use_list", json!({"idea_id":detached}));
    d.made(
        "idea_use_detach",
        json!({"use_id":uses["uses"][0]["use_id"]}),
    );
    let holders = || {
        [
            "text_anchors",
            "wiki_text_links",
            "tl_scene_parts",
            "idea_uses",
            "chapter_docs",
        ]
        .map(|table| d.case.rows(&format!("SELECT * FROM {table}")))
    };
    let before = holders();
    let copied = d.copy(&d.draft);
    assert_eq!(
        copied["left_behind"],
        json!({"wiki_links":2,"scenes":3,"ideas":1,"notes":0})
    );
    assert_eq!(holders(), before);
    let place = d.place(&copied["doc_id"]);
    assert_eq!(
        (&place["kind"], &place["title"]),
        (&json!("draft"), &json!("Bản sao"))
    );
    let origin = d
        .case
        .app
        .call("lib_doc_origin_get", json!({"doc_id":copied["doc_id"]}))["origin"]
        .clone();
    assert_eq!(origin["doc_title"], "Ghi chép");
    assert_eq!(
        origin["target"],
        json!({"context_id":d.case.context,"doc_id":d.draft})
    );
    assert_eq!(
        d.case
            .app
            .call("lib_doc_origin_get", json!({"doc_id":d.draft})),
        json!({"origin":null})
    );
}

// Ca 8: bản sao còn nguyên thì bỏ được dù đang mở ở khung chính; có cảnh, tên đã nối, ý hay bản dịch thì giữ lại.
#[test]
fn undoing_a_copy_asks_every_module() {
    let d = Desk::new();
    let copied = d.copy(&d.draft)["doc_id"].clone();
    d.case.revision(&copied);
    d.undo("lib_draft_copy_undo", &copied).unwrap();
    assert_eq!(
        d.case
            .app
            .invoke(
                "lib_doc_place_get",
                json!({"context_id":d.case.context,"doc_id":copied})
            )
            .unwrap_err()["code"],
        "notfound.object"
    );

    let attach: [(&str, Act); 4] = [
        ("tên đã nối", |d, doc| {
            // Đoạn của bản sao có ID mới.
            let opened = d.case.app.call(
                "ed_doc_open",
                json!({"context_id":d.case.context,"doc_id":doc,"pane_id":PANE_ID,
                    "is_main_pane":false,"workspace_key":null}),
            );
            let paragraph = &opened["content"]["content"][0]["attrs"]["id"];
            let at = |offset: i32| json!({"paragraph_id":paragraph,"offset":offset});
            d.made(
                "wiki_text_link_decide",
                json!({"context_id":d.case.context,"doc_id":doc,"expected_rev":opened["revision_id"],
                    "place":{"kind":"span","span":{"start":at(0),"end":at(3)}},
                    "decision":{"kind":"confirm","profile_id":d.profile("Lão Lục")}}),
            );
        }),
        ("ý", |d, doc| {
            d.attach_idea(doc);
        }),
        ("ý đã gỡ", |d, doc| {
            let idea = d.attach_idea(doc);
            let uses = d.case.app.call("idea_use_list", json!({"idea_id":idea}));
            d.made(
                "idea_use_detach",
                json!({"use_id":uses["uses"][0]["use_id"]}),
            );
        }),
        ("bản dịch", |d, doc| {
            translate(d, doc);
        }),
    ];
    for (name, attach) in attach {
        let copied = d.copy(&d.draft)["doc_id"].clone();
        attach(&d, &copied);
        let before = d.everything();
        let error = d.undo("lib_draft_copy_undo", &copied).unwrap_err();
        assert_eq!(error["code"], "conflict.state", "{name}: {error}");
        assert_eq!(reasons(&error), ["referenced"], "{name}");
        assert_eq!(d.everything(), before, "{name}");
    }
}

fn translate(d: &Desk, source: &Value) -> Value {
    d.made(
        "tr_translation_create",
        json!({"context_id":d.case.context,"source_doc_id":source,
            "source_revision_id":d.case.revision(source),"language_tag":"en","title":"Notes"}),
    )["doc_id"]
        .clone()
}

// Ca 6: bản dịch thì không sao, hỏi đúng mô-đun giữ liên kết.
#[test]
fn a_translation_is_not_copied() {
    let d = Desk::new();
    let translated = translate(&d, &d.draft);
    let error = d
        .case
        .app
        .invoke(
            "lib_draft_copy",
            json!({"op_id":op(),"doc_id":translated,"to":{}}),
        )
        .unwrap_err();
    assert_eq!(
        (&error["code"], reasons(&error)),
        (&json!("conflict.state"), vec!["translation"])
    );
}

fn relation(d: &Desk, chapter: &Value) {
    d.made("rel_type_seed", json!({"story_id":d.case.story}));
    let types = d.case.app.call(
        "rel_type_list",
        json!({"story_id":d.case.story,"include_removed":false}),
    );
    let types = types["types"].as_array().unwrap();
    let friend = types.iter().find(|row| row["name"] == "bạn của").unwrap();
    d.made(
        "rel_create",
        json!({"context_id":d.case.context,"type_id":friend["type_id"],"source_id":d.profile("Hạnh"),
            "target_id":d.profile("Cô Ba"),"variant":null,"note":null,"important":null,
            "spans":[{"span_id":op(),"before_story":false,"start":{"mode":"chapter","chapter_id":chapter},
                      "end":{"mode":"ongoing"},"note":null}]}),
    );
}

fn publication_scope(d: &Desk, chapter: &Value) -> Value {
    let target = d.made(
        "pub_target_create",
        json!({"story_id":d.case.story,"name":"Wattpad"}),
    )["target_id"]
        .clone();
    json!({"context_id":d.case.context,"chapter_id":chapter,"language_tag":"vi","target_id":target})
}

/// Mỗi mô-đun một mục gắn theo chính Chương, kèm lý do phải nêu. Ghi lần đăng cũng đặt nhãn «Đã đăng».
const PINS: [(&str, &[&str], Act); 7] = [
    ("m01_idea", &["referenced"], |d, chapter| {
        d.attach_idea(chapter);
    }),
    ("m02_wiki", &["referenced"], |d, chapter| {
        d.case.write(|tx| {
            Ok(tx.execute(
                "INSERT INTO wiki_chapter_reviews
                     SELECT context_id,chapter_id,doc_id,working_revision_id,5
                     FROM chapter_docs JOIN doc_heads USING(context_id,doc_id) WHERE chapter_id=?1",
                [id(chapter).as_bytes()],
            )?)
        });
    }),
    ("m03_rel", &["referenced"], relation),
    ("m04_tl", &["referenced"], |d, chapter| {
        let context = json!({"context_id":d.case.context});
        let arc = d.made(
            "tl_arc_create",
            merged(&context, json!({"title":"Trả kiếm","color":null})),
        )["arc_id"]
            .clone();
        d.made(
            "tl_arc_member_add",
            merged(&context, json!({"arc_id":arc,"target":{"chapter":chapter}})),
        );
    }),
    ("m06_prop", &["referenced"], |d, chapter| {
        d.case.proposition(id(chapter), None);
    }),
    ("m07_moc", &["referenced"], |d, chapter| {
        let mut chapters = d.case.chapters.clone();
        chapters.push(id(chapter));
        let bound = Bound::Chapter(ChapterId(id(chapter)));
        let profile = id(&d.profile("Lão Tư"));
        d.case.write(|tx| {
            let facts = Facts {
                tx,
                timeline: &TimelineReadProvider,
                wiki: &WikiReadProvider,
                context_id: d.case.context,
                profile_id: profile,
                attribute_code: "home",
            };
            facts
                .record_span(OpId::new(), "\"Bến đò\"", bound, Bound::Ongoing, 5)
                .map(|_| ())
        });
    }),
    ("m09_pub", &["stage_set", "published"], |d, chapter| {
        let scope = publication_scope(d, chapter);
        d.made(
            "pub_record_add",
            merged(
                &scope,
                json!({"revisions":[{"doc_id":d.draft,"revision_id":d.case.revision(&d.draft)}],
                        "published_utc_ms":1,"tz_offset_min":420,"published_link":null}),
            ),
        );
    }),
];

// Ca 11, 12: mỗi mô-đun có một mục gắn theo chính Chương thì Chương ở lại, không đổi hàng nào. Mô-đun tắt vẫn trả lời.
#[test]
fn anything_pinned_to_the_chapter_keeps_it() {
    for (module, expected, pin) in PINS {
        let d = Desk::new();
        let chapter = d.promote(&d.draft);
        pin(&d, &chapter);
        let request = json!({"op_id":op(),"target":{"kind":"story","id":d.case.story},
            "change":{"kind":"module","module_code":module,"level":"off"}});
        cfg_module_set(&d.case.vault(), serde_json::from_value(request).unwrap(), 1).unwrap();
        let before = d.everything();
        calls();
        let error = d.demote(&chapter).unwrap_err();
        assert_eq!(error["code"], "conflict.state", "{module}: {error}");
        assert_eq!(reasons(&error), expected, "{module}");
        assert_eq!(d.everything(), before, "{module}");
        assert_eq!(calls(), Vec::<String>::new());
    }
}

// Ca 9, 10, 12, 14: cảnh, tên đã nối, ý gắn theo bài thì theo bài về; nhãn «Sẵn sàng» đã rút lại không giữ Chương. Mạch kể
// được báo một lần, và gói của kho sau đó phục hồi được, không có Chương trống.
#[test]
fn what_follows_the_text_returns_with_it() {
    let d = Desk::new();
    let place = d.place(&d.draft);
    let order = || {
        d.case.app.call(
            "lib_chapter_list",
            json!({"story_id":d.case.story,"context_id":null,"scope":"story","volume_id":null}),
        )["chapters"]
            .clone()
    };
    let before = order();
    let chapter = d.promote(&d.draft);
    d.link_names(&d.draft);
    let scene = d.case.scene_at(&d.draft, &d.case.revision(&d.draft));
    d.attach_idea(&d.draft);
    let ready = merged(
        &publication_scope(&d, &chapter),
        json!({"doc_id":d.draft,"revision_id":d.case.revision(&d.draft)}),
    );
    let progress = d.made("pub_readiness_confirm", ready)["progress_id"].clone();
    let error = d.demote(&chapter).unwrap_err();
    assert_eq!(reasons(&error), ["stage_set"]);
    d.made("pub_readiness_revoke", json!({"progress_id":progress}));

    let holders = || {
        [
            "text_anchors",
            "anchor_revisions",
            "wiki_text_links",
            "tl_scene_parts",
            "tl_scenes",
            "idea_uses",
        ]
        .map(|table| d.case.rows(&format!("SELECT * FROM {table}")))
    };
    let kept = holders();
    calls();
    d.demote(&chapter).unwrap();
    assert_eq!(calls(), [narrative("archived", &[id(&chapter)])]);
    assert_eq!(holders(), kept);
    assert_eq!(d.place(&d.draft), place);
    assert_eq!(order(), before);
    // Khung đang mở bài vẫn lưu tiếp được, và cảnh vẫn dời được sau khi Chương đã mất.
    d.write(&d.draft, "Viết tiếp.");
    d.case.app.call("tl_scene_archive", d.case.on_scene(scene));
    assert_eq!(
        d.case
            .number("SELECT count(*) FROM pragma_foreign_key_check"),
        0
    );

    let copied = d.copy(&d.draft);
    let restored = d.twin().case;
    for (cmd, req) in [
        (
            "lib_chapter_list",
            json!({"story_id":d.case.story,"context_id":null,"scope":"story","volume_id":null}),
        ),
        (
            "lib_draft_list",
            json!({"context_id":d.case.context,"volume_id":null,"sort":"manual"}),
        ),
        ("lib_doc_origin_get", json!({"doc_id":copied["doc_id"]})),
    ] {
        assert_eq!(
            restored.app.call(cmd, req.clone()),
            d.case.app.call(cmd, req),
            "{cmd}"
        );
    }
}

// Ca 11c: bản tiếng Anh theo vào Chương thì cũng theo về đúng chỗ; bản dịch thêm sau đó mới giữ Chương lại.
#[test]
fn translations_that_joined_return_too() {
    let d = Desk::new();
    let translated = translate(&d, &d.draft);
    let list = || {
        d.case.app.call(
            "lib_draft_list",
            json!({"context_id":d.case.context,"volume_id":null,"sort":"manual"}),
        )
    };
    let before = list();
    assert_eq!(before["total"], 2);
    let chapter = d.promote(&d.draft);
    assert_eq!(d.place(&translated)["chapter_id"], chapter);
    d.demote(&chapter).unwrap();
    assert_eq!(list(), before);

    let chapter = d.promote(&d.draft);
    d.made(
        "tr_translation_create",
        json!({"context_id":d.case.context,"source_doc_id":d.draft,
            "source_revision_id":d.case.revision(&d.draft),"language_tag":"fr","title":"Notes"}),
    );
    let error = d.demote(&chapter).unwrap_err();
    assert_eq!(reasons(&error), ["extra_docs"]);
}

// Lỗi ở mô-đun nghe mạch kể làm quay lui cả lượt: Chương, bản thảo và việc đang mở như cũ.
#[test]
fn a_failing_listener_keeps_the_chapter() {
    let d = Desk::new();
    let chapter = d.promote(&d.draft);
    let before = d.everything();
    FAILS.set(true);
    let error = d.demote(&chapter).unwrap_err();
    FAILS.set(false);
    assert_eq!(error["code"], "db.busy");
    assert_eq!(d.everything(), before);
    d.demote(&chapter).unwrap();
}

// Ca 14: máy kia nhận Chương rồi gắn mục của từng mô-đun vào nó; máy này đã bỏ Chương. Nhập gói của máy kia vẫn xong dù tác
// giả giữ bài nào, Chương không sống lại và bản thảo ở nguyên chỗ.
#[test]
fn a_package_with_pins_arrives_after_the_undo() {
    std::thread::scope(|scope| {
        for (module, _, pin) in PINS {
            scope.spawn(move || {
                let d = Desk::new();
                let chapter = d.promote(&d.draft);
                let there = d.twin();
                pin(&there, &chapter);
                let package = there.backup();
                d.demote(&chapter).unwrap();
                let place = d.place(&d.draft);
                for decision in ["keep_local", "take_incoming"] {
                    let job = Uuid::new_v4();
                    let preview = d.case.app.call(
                        "vault_import_preview",
                        json!({"op_id":job,"package_path":package}),
                    );
                    assert_eq!(preview["status"], "ready", "{module}: {preview}");
                    let mut decisions = serde_json::Map::new();
                    for id in [&d.draft, &json!(d.case.story)] {
                        decisions.insert(id.as_str().unwrap().into(), json!(decision));
                    }
                    d.case.app.call(
                        "vault_import",
                        json!({"op_id":job,"package_path":package,"decisions":decisions,"allow_partial":true}),
                    );
                    let done = finish(&d.case.app, job);
                    assert_eq!(done["phase"], "done", "{module} {decision}: {done}");
                    assert_eq!(d.place(&d.draft), place, "{module}");
                    // Kho có mục trỏ tới Chương đã bỏ vẫn sao lưu và phục hồi được.
                    assert_eq!(d.twin().place(&d.draft), place, "{module}");
                    assert_eq!(d.newcomer().place(&d.draft), place, "{module}");
                    assert_eq!(
                        d.case.number(
                            "SELECT count(*) FROM chapters JOIN objects ON object_id=chapter_id
                             WHERE lifecycle='active'"
                        ),
                        i64::try_from(d.case.chapters.len()).unwrap(),
                        "{module}"
                    );
                }
            });
        }
    });
}
