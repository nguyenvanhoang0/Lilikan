//! Nghiệm thu P-B55 qua IPC trên kho thật.
use super::{
    Harness, PANE_ID, WORKSPACE_KEY,
    idea::draft_moves::{assert_matches, real},
    op,
    package_jobs::finish,
    text_content,
};
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::OpId,
    foundation::{
        n1_vault::storage::Vault,
        n2_library::{LibProgressConfirmReq, lib_progress_confirm},
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    },
    modules::m09_pub::summarize_progress,
};
use serde_json::{Value, json};
use std::path::Path;
use uuid::Uuid;

const DAY_MS: i64 = 86_400_000;

struct Fixture {
    // Hủy Harness và đóng kho trước khi TempDir xóa dữ liệu.
    app: Harness,
    root: tempfile::TempDir,
    story: Value,
    context: Value,
}

// `scope` mang ngữ cảnh, Chương và ngôn ngữ, thêm đích khi đã có; `revision` là một mục của `revisions`.
struct Chapter {
    scope: Value,
    revision: Value,
}

pub(super) fn merged(base: &Value, extra: Value) -> Value {
    let mut result = base.clone();
    result
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    result
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("data"), Some(folder));
        app.open_vault();
        let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
        let context = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let fixture = Self {
            root,
            app,
            story,
            context,
        };
        fixture.set_enabled(true);
        fixture
    }

    fn vault(&self) -> Vault {
        self.app.state().session().unwrap().vault.clone()
    }

    fn set_enabled(&self, enabled: bool) {
        cfg_module_set(
            &self.vault(),
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(serde_json::from_value(self.story.clone()).unwrap()),
                change: ModuleChange::Feature {
                    feature_key: "lib.pub".into(),
                    enabled: enabled.into(),
                },
            },
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }

    fn target(&self, name: &str) -> String {
        let id = op();
        let created = self.app.call(
            "pub_target_create",
            json!({"op_id":id,"story_id":self.story,"name":name}),
        );
        assert_eq!(created, json!({"target_id":id}));
        id
    }

    fn chapter(&self, target: &str) -> Chapter {
        let chapter = self.app.call(
            "lib_chapter_create",
            json!({"op_id":op(),"story_id":self.story,"context_id":null,"volume_id":null}),
        );
        let doc = json!({"context_id":self.context,"doc_id":chapter["doc_id"],"pane_id":PANE_ID});
        let opened = self.app.call(
            "ed_doc_open",
            merged(
                &doc,
                json!({"is_main_pane":true,"workspace_key":WORKSPACE_KEY}),
            ),
        );
        let saved = self.app.call(
            "ed_doc_save",
            merged(
                &doc,
                json!({
                    "op_id":op(),
                    "expected_rev":opened["revision_id"],
                    "save_kind":"session_end",
                    "content":text_content("Gió lại về bến.")
                }),
            ),
        );
        Chapter {
            scope: json!({
                "context_id":self.context,
                "chapter_id":chapter["chapter_id"],
                "language_tag":"vi",
                "target_id":target
            }),
            revision: json!({"doc_id":chapter["doc_id"],"revision_id":saved["revision_id"]}),
        }
    }

    // Xong nháp và Đã biên tập thuộc lệnh của N2 (P-B88), ở đây gieo thẳng qua ca dùng lõi.
    fn seed_stage(&self, chapter: &Chapter, stage: &str) {
        let request: LibProgressConfirmReq = serde_json::from_value(merged(
            &merged(&chapter.scope, chapter.revision.clone()),
            json!({"op_id":op(),"stage_code":stage}),
        ))
        .unwrap();
        lib_progress_confirm(&self.vault(), request, utc_now_ms().unwrap()).unwrap();
    }

    fn ready_req(&self, chapter: &Chapter) -> Value {
        merged(
            &merged(&chapter.scope, chapter.revision.clone()),
            json!({"op_id":op()}),
        )
    }

    fn record_req(&self, chapter: &Chapter, revisions: Value) -> Value {
        merged(
            &chapter.scope,
            json!({
                "op_id":op(),
                "revisions":revisions,
                "published_utc_ms":utc_now_ms().unwrap() - DAY_MS,
                "tz_offset_min":420,
                "published_link":"https://example.com/1"
            }),
        )
    }

    fn summary(&self, target: &str) -> Value {
        self.app.call(
            "pub_progress_get",
            json!({"context_id":self.context,"language_tag":"vi","target_id":target}),
        )["summary"]
            .clone()
    }

    fn error(&self, cmd: &str, req: Value) -> Value {
        self.app.invoke(cmd, req).unwrap_err()
    }
}

// Nghiệm thu P-B55: đích mặc định, sẵn sàng, lần đăng chưa gắn rồi gắn bản, đọc lại qua mười lệnh.
// Lượt gửi lại của ba lệnh tạo trả đúng ID cũ.
#[test]
fn publishing_flow_through_ipc() {
    let f = Fixture::new();
    let no_target = f
        .app
        .call("pub_target_default_get", json!({"story_id":f.story}));
    assert_eq!(no_target, json!({"target":null}));
    let create = json!({"op_id":op(),"story_id":f.story,"name":"Wattpad"});
    for _ in 0..2 {
        assert_eq!(
            f.app.call("pub_target_create", create.clone()),
            json!({"target_id":create["op_id"]})
        );
    }
    let target = create["op_id"].as_str().unwrap();
    let default = || {
        f.app
            .call("pub_target_default_get", json!({"story_id":f.story}))["target"]
            .clone()
    };
    assert_eq!(default(), json!({"target_id":target,"name":"Wattpad"}));

    let chapter = f.chapter(target);
    let ready = f.ready_req(&chapter);
    for _ in 0..2 {
        assert_eq!(
            f.app.call("pub_readiness_confirm", ready.clone()),
            json!({"progress_id":ready["op_id"]})
        );
    }
    assert_eq!(
        f.summary(target)["backlog"],
        json!([chapter.scope["chapter_id"]])
    );

    let record = f.record_req(&chapter, json!([]));
    for _ in 0..2 {
        assert_eq!(
            f.app.call("pub_record_add", record.clone()),
            json!({"publication_id":record["op_id"]})
        );
    }
    let list = || f.app.call("pub_record_list", chapter.scope.clone())["publications"].clone();
    let recorded = list()[0]["recorded_utc_ms"].as_i64().unwrap();
    let mut expected = json!({
        "publication_id":record["op_id"],
        "published_utc_ms":record["published_utc_ms"],
        "tz_offset_min":420,
        "recorded_utc_ms":recorded,
        "recorded_series":"main",
        "recorded_chapter_no":1,
        "published_link":"https://example.com/1",
        "revisions":null
    });
    assert_eq!(list(), json!([expected]));
    assert_eq!(
        f.summary(target)["unbound_publications"],
        json!([record["op_id"]])
    );
    let bind = json!({
        "op_id":op(),
        "publication_id":record["op_id"],
        "revisions":[chapter.revision]
    });
    assert_eq!(f.app.call("pub_record_bind", bind.clone()), json!({}));
    expected["revisions"] = json!([chapter.revision]);
    assert_eq!(list(), json!([expected]));
    // Trạng thái đã đổi giữa hai lần gửi: so với hàng đang lưu.
    assert_eq!(f.error("pub_record_bind", bind)["code"], "conflict.state");
    assert_eq!(f.error("pub_record_add", record)["code"], "conflict.state");

    let revoke = json!({"op_id":op(),"progress_id":ready["op_id"]});
    assert_eq!(
        f.app.call("pub_readiness_revoke", revoke.clone()),
        json!({})
    );
    assert_eq!(
        f.error("pub_readiness_revoke", revoke)["code"],
        "conflict.state"
    );
    let rename = json!({"op_id":op(),"target_id":target,"name":"Web riêng"});
    assert_eq!(f.app.call("pub_target_rename", rename), json!({}));
    assert_eq!(default()["name"], "Web riêng");
    assert_eq!(
        f.error("pub_target_create", create.clone())["code"],
        "conflict.state"
    );
    let other = f.target("Bản tin");
    assert_eq!(default()["target_id"], target);
    let set = json!({"op_id":op(),"target_id":other});
    assert_eq!(f.app.call("pub_target_default_set", set), json!({}));
    assert_eq!(default()["target_id"], other);
}

// Nghiệm thu P-B55: mã và trường lỗi của lõi đi nguyên qua IPC.
// `pub_target_default_get` không có ca lỗi ở lõi: Truyện lạ trả `null`.
#[test]
fn core_errors_pass_through() {
    let f = Fixture::new();
    let target = f.target("Wattpad");
    let chapter = f.chapter(&target);
    let unknown = op();
    let tomorrow = json!({"published_utc_ms":utc_now_ms().unwrap() + DAY_MS});
    let ready = f.ready_req(&chapter);
    let record = f.record_req(&chapter, json!([chapter.revision]));
    let missing = json!({"target_id":unknown});
    for (cmd, req, code, field) in [
        (
            "pub_target_create",
            json!({"op_id":op(),"story_id":f.story,"name":" "}),
            "input.invalid",
            Some("name"),
        ),
        (
            "pub_target_rename",
            json!({"op_id":op(),"target_id":unknown,"name":"A"}),
            "notfound.object",
            None,
        ),
        (
            "pub_target_default_set",
            json!({"op_id":op(),"target_id":unknown}),
            "notfound.object",
            None,
        ),
        (
            "pub_readiness_confirm",
            merged(&ready, json!({"revision_id":unknown})),
            "input.invalid",
            Some("revision_id"),
        ),
        (
            "pub_readiness_revoke",
            json!({"op_id":op(),"progress_id":unknown}),
            "notfound.object",
            None,
        ),
        (
            "pub_record_add",
            merged(&record, tomorrow),
            "input.invalid",
            Some("published_utc_ms"),
        ),
        (
            "pub_record_bind",
            json!({"op_id":op(),"publication_id":unknown,"revisions":[chapter.revision]}),
            "notfound.object",
            None,
        ),
        (
            "pub_record_list",
            merged(&chapter.scope, missing.clone()),
            "notfound.object",
            None,
        ),
        (
            "pub_progress_get",
            merged(&chapter.scope, missing),
            "notfound.object",
            None,
        ),
    ] {
        let error = f.error(cmd, req);
        assert_eq!(error["code"], code, "{cmd}: {error}");
        if let Some(field) = field {
            assert_eq!(error["fields"][0]["field"], field, "{cmd}: {error}");
        }
    }
    assert_eq!(
        f.app
            .call("pub_target_default_get", json!({"story_id":unknown})),
        json!({"target":null})
    );
}

// Nghiệm thu P-B55: tắt Đăng kỳ thì bảy lệnh ghi trả `module.off`, ba lệnh đọc vẫn có dữ liệu.
#[test]
fn disabled_feature_blocks_only_writes() {
    let f = Fixture::new();
    let target = f.target("Wattpad");
    let chapter = f.chapter(&target);
    let ready = f.ready_req(&chapter);
    f.app.call("pub_readiness_confirm", ready.clone());
    let unbound = f.record_req(&chapter, json!([]));
    f.app.call("pub_record_add", unbound.clone());
    f.set_enabled(false);
    let revisions = json!([chapter.revision]);
    for (cmd, req) in [
        (
            "pub_target_create",
            json!({"op_id":op(),"story_id":f.story,"name":"B"}),
        ),
        (
            "pub_target_rename",
            json!({"op_id":op(),"target_id":target,"name":"B"}),
        ),
        (
            "pub_target_default_set",
            json!({"op_id":op(),"target_id":target}),
        ),
        ("pub_readiness_confirm", f.ready_req(&chapter)),
        (
            "pub_readiness_revoke",
            json!({"op_id":op(),"progress_id":ready["op_id"]}),
        ),
        ("pub_record_add", f.record_req(&chapter, revisions.clone())),
        (
            "pub_record_bind",
            json!({"op_id":op(),"publication_id":unbound["op_id"],"revisions":revisions}),
        ),
    ] {
        assert_eq!(f.error(cmd, req)["code"], "module.off", "{cmd}");
    }
    let default = f
        .app
        .call("pub_target_default_get", json!({"story_id":f.story}));
    assert_eq!(default["target"]["name"], "Wattpad");
    let records = f.app.call("pub_record_list", chapter.scope.clone());
    assert_eq!(records["publications"].as_array().unwrap().len(), 1);
    assert_eq!(f.summary(&target)["published"], 1);
}

// Nghiệm thu P-B55: ca 60/48/32 của P-M24, còn 16 Chương trong kho, bằng tổng hợp gọi thẳng lõi.
#[test]
fn sixty_chapter_summary_matches_core() {
    let f = Fixture::new();
    let target = f.target("Wattpad");
    let mut backlog = Vec::new();
    for index in 0..60 {
        let chapter = f.chapter(&target);
        f.seed_stage(&chapter, "draft_done");
        if index < 48 {
            f.seed_stage(&chapter, "edited");
            f.app.call("pub_readiness_confirm", f.ready_req(&chapter));
            if index < 32 {
                let req = f.record_req(&chapter, json!([chapter.revision]));
                f.app.call("pub_record_add", req);
            } else {
                backlog.push(chapter.scope["chapter_id"].clone());
            }
        }
    }
    assert_eq!(backlog.len(), 16);
    let summary = f.summary(&target);
    assert_eq!(
        summary,
        json!({
            "draft_done":60,
            "edited":48,
            "published":32,
            "backlog":backlog,
            "pending_updates":[],
            "unbound_publications":[]
        })
    );
    let core = summarize_progress(
        &f.vault(),
        serde_json::from_value(f.context.clone()).unwrap(),
        "vi",
        Uuid::parse_str(&target).unwrap(),
    )
    .unwrap();
    assert_eq!((core.draft_done, core.edited, core.published), (60, 48, 32));
    assert_eq!(json!(core.backlog), summary["backlog"]);
}

// Nghiệm thu P-B55: codec `m09_pub` có ở cả đường chụp và đường nạp của adapter.
#[test]
fn backup_restores_publishing_data() {
    let f = Fixture::new();
    let target = f.target("Wattpad");
    let ready_chapter = f.chapter(&target);
    let published_chapter = f.chapter(&target);
    f.app
        .call("pub_readiness_confirm", f.ready_req(&ready_chapter));
    for revisions in [json!([published_chapter.revision]), json!([])] {
        f.app.call(
            "pub_record_add",
            f.record_req(&published_chapter, revisions),
        );
    }
    let read = |app: &Harness| {
        json!([
            app.call("pub_target_default_get", json!({"story_id":f.story})),
            app.call("pub_record_list", published_chapter.scope.clone()),
            app.call(
                "pub_progress_get",
                json!({"context_id":f.context,"language_tag":"vi","target_id":target})
            ),
        ])
    };
    let before = read(&f.app);
    assert_eq!(
        before[2]["summary"]["backlog"],
        json!([ready_chapter.scope["chapter_id"]])
    );
    assert_eq!(before[1]["publications"].as_array().unwrap().len(), 2);

    let destination = f.root.path().join("backup");
    let folder = f.root.path().join("restored");
    std::fs::create_dir(&destination).unwrap();
    std::fs::create_dir(&folder).unwrap();
    let job = Uuid::new_v4();
    f.app.call(
        "vault_backup_now",
        json!({
            "op_id":job,
            "destination":destination,
            "scope":{"kind":"story","id":f.story},
            "policy_version":1,
            "config_version":1
        }),
    );
    let done = finish(&f.app, job);
    assert_eq!(done["phase"], "done", "{done}");
    let package = Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package");
    let restored = Harness::with_picker(&f.root.path().join("target"), Some(folder.clone()));
    let restore = Uuid::new_v4();
    restored.call(
        "vault_backup_restore",
        json!({"op_id":restore,"package_directory":package,"vault_folder":folder}),
    );
    let result = finish(&restored, restore);
    assert_eq!(result["phase"], "done", "{result}");
    restored.call("vault_open", json!({"op_id":op(),"vault_folder":folder}));
    assert_eq!(read(&restored), before);
}

// Nghiệm thu P-E09: đọc qua IPC cả lúc Đăng kỳ tắt.
#[test]
fn story_progress_through_ipc() {
    let f = Fixture::new();
    let target = f.target("Blog");
    let chapter = f.chapter(&target);
    let req = f.record_req(&chapter, json!([chapter.revision]));
    let id = f.app.call("pub_record_add", req)["publication_id"].clone();
    f.set_enabled(false);
    let page = f
        .app
        .call("pub_story_progress_get", json!({"context_id":f.context}));
    assert_eq!(page["enabled"], false);
    assert_eq!(page["records"][0]["publication_id"], id);
    // P-G88: màn Tiến độ nhận dãy, số lúc ghi, giờ ghi và độ lệch ngay trong lượt đọc này.
    assert_eq!(page["records"][0]["recorded_series"], "main");
    assert_eq!(page["records"][0]["recorded_chapter_no"], 1);
    assert_eq!(page["records"][0]["tz_offset_min"], 420);
    assert!(page["records"][0]["recorded_utc_ms"].is_i64());
    assert_eq!(page["chapters"][0]["doc_id"], chapter.revision["doc_id"]);
}

// Nghiệm thu P-G22, ca 3, 4, 6, 11: bốn lệnh sửa lần đăng qua IPC, rồi đóng và mở lại kho.
#[test]
fn corrections_through_ipc() {
    let f = Fixture::new();
    let target = f.target("Blog");
    let chapters = [f.chapter(&target), f.chapter(&target)];
    let read = || {
        f.app
            .call("pub_story_progress_get", json!({"context_id":f.context}))
    };
    let links = || -> Vec<Value> {
        let page = read();
        let records = page["records"].as_array().unwrap();
        records
            .iter()
            .map(|r| r["published_link"].clone())
            .collect()
    };
    let id = f.app.call(
        "pub_record_add",
        f.record_req(&chapters[0], json!([chapters[0].revision])),
    )["publication_id"]
        .clone();
    let update = json!({"op_id":op(),"publication_id":id,"published_link":"https://example.com/2"});
    for _ in 0..2 {
        assert_eq!(f.app.call("pub_record_update", update.clone()), json!({}));
    }
    assert_eq!(links(), [json!("https://example.com/2")]);

    let batch = op();
    let day = utc_now_ms().unwrap() - DAY_MS;
    let items: Vec<_> = chapters
        .iter()
        .map(|chapter| {
            json!({"chapter_id":chapter.scope["chapter_id"],"revisions":[chapter.revision],
                   "date":{"published_utc_ms":day,"tz_offset_min":420}})
        })
        .collect();
    let many = json!({"op_id":batch,"context_id":f.context,"language_tag":"vi",
                      "target_id":target,"items":items});
    let blocked = f.app.call("pub_record_add_many", many.clone());
    assert_eq!(blocked["kind"], "blocked");
    assert_eq!(
        blocked["chapters"][0]["chapter_id"],
        chapters[0].scope["chapter_id"]
    );

    let single = json!({"kind":"publication","id":id});
    let change = |cmd: &str, pick: &Value| {
        let req = json!({"op_id":op(),"context_id":f.context,"pick":pick});
        assert_eq!(f.app.call(cmd, req), json!({}), "{cmd}");
    };
    change("pub_record_void", &single);
    assert!(links().is_empty());
    for _ in 0..2 {
        assert_eq!(
            f.app.call("pub_record_add_many", many.clone()),
            json!({"kind":"recorded","batch_id":batch})
        );
    }
    assert_eq!(f.summary(&target)["published"], 2);
    let whole = json!({"kind":"batch","id":batch});
    change("pub_record_void", &whole);
    assert_eq!(f.summary(&target)["published"], 0);
    change("pub_record_restore", &single);
    assert_eq!(links(), [json!("https://example.com/2")]);
    assert_eq!(read()["chapters"][0]["published"], true);
    assert_eq!(read()["chapters"][1]["published"], false);
    let unknown = json!({"op_id":op(),"context_id":f.context,
                         "pick":{"kind":"publication","id":op()}});
    assert_eq!(
        f.error("pub_record_void", unknown)["code"],
        "notfound.object"
    );
}

// P-F57: cùng tệp mẫu với cầu mẫu (`sample-progress.test.js`), để màn chạy đúng trên cầu mẫu cũng đúng trên kho thật.
#[test]
fn the_sample_bridge_steps_answer_the_same_here() {
    let f = Fixture::new();
    let file: Value = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-f57/progress-steps.json"
    ))
    .unwrap();
    let mut ids = std::collections::HashMap::from([
        ("@story".to_owned(), f.story.clone()),
        ("@context".to_owned(), f.context.clone()),
    ]);
    for (index, step) in file["steps"].as_array().unwrap().iter().enumerate() {
        let command = step["command"].as_str().unwrap();
        let place = format!("step {index}: {command}");
        let answer = f.app.invoke(command, real(&step["req"], &mut ids));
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

// P-F57 ca 1: hai mốc đã lưu, ghi lần đăng ở mốc cũ. Ô «Bản đã lưu» của hộp lấy `saves`, nên mốc cũ phải có ở đó và lần
// đăng phải giữ đúng mốc đã chọn, không phải mốc mới nhất.
#[test]
fn a_record_keeps_the_older_saved_version() {
    let f = Fixture::new();
    let target = f.target("Blog");
    let chapter = f.chapter(&target);
    let older = chapter.revision["revision_id"].clone();
    let doc = json!({
        "context_id":f.context,
        "doc_id":chapter.revision["doc_id"],
        "pane_id":PANE_ID
    });
    let newer = f.app.call(
        "ed_doc_save",
        merged(
            &doc,
            json!({
                "op_id":op(),
                "expected_rev":older,
                "save_kind":"session_end",
                "content":text_content("Gió lại về bến. Câu viết sau ngày đăng.")
            }),
        ),
    )["revision_id"]
        .clone();
    let read = || {
        f.app
            .call("pub_story_progress_get", json!({"context_id":f.context}))
    };
    let before = read();
    let saves: Vec<&Value> = before["chapters"][0]["saves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|save| &save["revision_id"])
        .collect();
    assert_eq!(saves, [&newer, &older], "{before}");

    let record = f.record_req(&chapter, json!([chapter.revision]));
    f.app.call("pub_record_add", record.clone());
    let after = read();
    assert_eq!(after["records"].as_array().unwrap().len(), 1, "{after}");
    assert_eq!(after["records"][0]["publication_id"], record["op_id"]);
    assert_eq!(after["records"][0]["revision_id"], older);
}

// Nghiệm thu P-G25 ca 7: lần đăng của bản dịch ở nơi đăng tiếng Anh, Tiến độ tiếng Việt giữ nguyên.
#[test]
fn records_a_translation_without_touching_the_original_language() {
    let f = Fixture::new();
    cfg_module_set(
        &f.vault(),
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(serde_json::from_value(f.story.clone()).unwrap()),
            change: ModuleChange::Feature {
                feature_key: "lang.pair".into(),
                enabled: true.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
    let vietnamese = f.target("Wattpad");
    let chapter = f.chapter(&vietnamese);
    let made = f.app.call(
        "tr_translation_create",
        json!({"op_id":op(),"context_id":f.context,"source_doc_id":chapter.revision["doc_id"],
            "source_revision_id":chapter.revision["revision_id"],"language_tag":"en","title":"One"}),
    );
    let english = f.target("Royal Road");
    f.app.call(
        "pub_target_default_set",
        json!({"op_id":op(),"story_id":f.story,"target_id":english}),
    );
    let before = f.summary(&vietnamese);
    let rows = f.app.call(
        "tr_translation_list",
        json!({"context_id":f.context,"source_doc_id":chapter.revision["doc_id"]}),
    );
    let record = merged(
        &f.record_req(
            &chapter,
            json!([{"doc_id":made["doc_id"],"revision_id":rows["translations"][0]["revision_id"]}]),
        ),
        json!({"language_tag":"en","target_id":english}),
    );
    f.app.call("pub_record_add", record.clone());
    let listed = |language: &str| {
        f.app.call(
            "pub_record_list",
            merged(
                &chapter.scope,
                json!({"language_tag":language,"target_id":english}),
            ),
        )["publications"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!((listed("en"), listed("vi")), (1, 0));
    assert_eq!(f.summary(&vietnamese), before);
}
