//! Nghiệm thu P-B45 qua IPC và registry thật của adapter.
use super::*;
use lilikan_core::{
    common::id::{ContextId, DocId, OpId, StoryId},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::DbFile,
        },
        n3_editor::{DocKind, EdDocCreateReq},
        n4_versions::{VerCreateReq, VerListReq, ver_create, ver_list},
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m10_tr::{self, SetSourceReq, SourceReference},
};

mod terms;

struct Pair {
    app: Harness,
    vault: Vault,
    story: StoryId,
    context: ContextId,
    vi: DocId,
    en: DocId,
    version: Uuid,
    revision: Uuid,
}

impl Pair {
    fn new(root: &Path) -> Self {
        let folder = root.join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.join("data"), Some(folder));
        app.open_vault();
        let story = serde_json::from_value(
            app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone(),
        )
        .unwrap();
        let context = serde_json::from_value(
            app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone(),
        )
        .unwrap();
        let vi = serde_json::from_value(
            app.call(
                "lib_chapter_create",
                json!({"op_id":op(),"story_id":story,"context_id":null,"volume_id":null}),
            )["doc_id"]
                .clone(),
        )
        .unwrap();
        let session = app._app.state::<AppState>().session().unwrap();
        let vault = session.vault.clone();
        let en = session
            .editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: context,
                volume_id: None,
                title: "Translation".into(),
                doc_kind: DocKind::Prose,
                language_tag: "en".into(),
            })
            .unwrap()
            .doc_id;
        let revision = ver_list(
            &vault,
            VerListReq {
                context_id: context,
                doc_id: vi,
            },
        )
        .unwrap()
        .working_revision_id;
        let version = second(&vault, context, en).version_id;
        let pair = Self {
            app,
            vault,
            story,
            context,
            vi,
            en,
            version,
            revision,
        };
        pair.level(ModuleLevel::Basic);
        pair
    }
    fn level(&self, level: ModuleLevel) {
        cfg_module_set(
            &self.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(self.story),
                change: ModuleChange::Module {
                    module_code: "m10_tr".into(),
                    level: level.into(),
                },
            },
            10,
        )
        .unwrap();
    }
    fn request(&self) -> Value {
        json!({"op_id":op(),"context_id":self.context,"translated_doc_id":self.en,"translated_version_id":self.version,"source":{"revision":{"doc_id":self.vi,"revision_id":self.revision}},"confirmed":false})
    }
    fn list(&self) -> Value {
        json!({"context_id":self.context,"doc_id":self.en})
    }
    fn seed(&self) -> Uuid {
        m10_tr::set_source(
            &self.vault,
            &SetSourceReq {
                context_id: self.context,
                translated_doc_id: self.en,
                translated_version_id: self.version,
                source: SourceReference::Revision {
                    doc_id: self.vi,
                    revision_id: self.revision,
                },
                confirmed: false,
            },
            11,
        )
        .unwrap()
    }
}

fn second(
    vault: &Vault,
    context_id: ContextId,
    doc_id: DocId,
) -> lilikan_core::foundation::n4_versions::VerCreateRes {
    let expected_rev = ver_list(vault, VerListReq { context_id, doc_id })
        .unwrap()
        .working_revision_id;
    ver_create(
        vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            expected_rev,
            source_revision_id: None,
            label: None,
        },
        12,
    )
    .unwrap()
}

#[test]
fn switches_only_after_confirmation_and_tracks_the_selected_tip() {
    // Nghiệm thu P-B45: EN v2 lần lượt gắn VI v1, VI v2 rồi đổi đầu VI v2.
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let mut req = p.request();
    let first = p.app.call("tr_source_set", req.clone());
    assert!(first["source_binding_id"].is_string());
    assert_eq!(p.app.call("tr_source_set", req.clone()), first);
    let next = second(&p.vault, p.context, p.vi);
    let list = || p.app.call("tr_source_list", p.list())["versions"].clone();
    let rows = list();
    assert_eq!(rows.as_array().unwrap().len(), 2);
    assert_eq!(rows[0]["source"], Value::Null);
    assert_eq!(rows[1]["translated_version_id"], json!(p.version));
    assert_eq!(rows[1]["source"]["version"]["version_no"], 1);
    assert_eq!(rows[1]["source"]["status"], "current");
    req["op_id"] = json!(op());
    req["source"]["revision"]["revision_id"] = json!(next.revision_id);
    assert_eq!(
        p.app.invoke("tr_source_set", req.clone()).unwrap_err()["code"],
        "input.invalid"
    );
    assert_eq!(list(), rows);
    req["confirmed"] = json!(true);
    req["op_id"] = json!(op());
    let changed = p.app.call("tr_source_set", req.clone());
    assert_ne!(changed, first);
    let active = &list()[1]["source"];
    assert_eq!(active["reference"], req["source"]);
    assert_eq!(active["version"]["version_no"], 2);
    assert_eq!(active["status"], "current");
    let doc=p.app.call("ed_doc_open",json!({"context_id":p.context,"doc_id":p.vi,"pane_id":PANE_ID,"is_main_pane":true,"workspace_key":null}));
    assert_eq!(doc["revision_id"], json!(next.revision_id));
    p.app.call("ed_doc_save",json!({"op_id":op(),"context_id":p.context,"doc_id":p.vi,"pane_id":PANE_ID,"expected_rev":next.revision_id,"save_kind":"session_end","content":text_content("Bản mới")}));
    assert_eq!(list()[1]["source"]["status"], "needs_review");
    p.vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: p.vi.0,
                    reason: None,
                    now: 14,
                },
                &[],
            )
        })
        .unwrap();
    assert_eq!(list()[1]["source"]["status"], "source_missing");
    let mut query = p.list();
    query["doc_id"] = json!(p.vi);
    assert_eq!(
        p.app.invoke("tr_source_list", query.clone()).unwrap_err()["code"],
        "notfound.archived"
    );
    query["doc_id"] = json!(op());
    assert_eq!(
        p.app.invoke("tr_source_list", query).unwrap_err()["code"],
        "notfound.object"
    );
}

#[test]
fn disabled_pair_still_lists_the_binding() {
    // Nghiệm thu P-B45: tắt lang.pair chỉ chặn ghi.
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let id = p.seed();
    p.level(ModuleLevel::Off);
    let err = p.app.invoke("tr_source_set", p.request()).unwrap_err();
    assert_eq!(err["code"], "module.off", "{err}");
    assert_eq!(err["detail"], "lang.pair");
    assert_eq!(
        p.app.call("tr_source_list", p.list())["versions"][1]["source"]["source_binding_id"],
        json!(id)
    );
}

#[test]
fn external_url_is_optional_but_not_nullable() {
    // Nghiệm thu P-B45: lỗi giải mã phải giữ hình dạng AppError.
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let mut req = p.request();
    req["source"] = json!({"external":{"label":"Book","url":null}});
    let err = p.app.invoke("tr_source_set", req.clone()).unwrap_err();
    assert_eq!(err["code"], "input.invalid", "{err}");
    assert_eq!(err["fields"][0]["field"], "url");
    req["source"] = json!({"external":{"label":"Book"}});
    p.app.call("tr_source_set", req.clone());
    let row = &p.app.call("tr_source_list", p.list())["versions"][1]["source"];
    assert_eq!(row["reference"], req["source"]);
    assert_eq!(row["status"], Value::Null);
    req.as_object_mut().unwrap().remove("confirmed");
    req["source"]["external"]["url"] = json!("https://example.org");
    assert_eq!(
        p.app.invoke("tr_source_set", req).unwrap_err()["code"],
        "input.invalid"
    );
}

#[test]
fn backup_restores_the_same_translation_binding() {
    // Nghiệm thu P-B45: gieo qua lõi để thử registry độc lập với lệnh gắn.
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let binding = p.seed();
    let destination = root.path().join("backup");
    let folder = root.path().join("restored");
    std::fs::create_dir(&destination).unwrap();
    std::fs::create_dir(&folder).unwrap();
    let job = Uuid::new_v4();
    p.app.call("vault_backup_now",json!({"op_id":job,"destination":destination,"scope":{"kind":"story","id":p.story},"policy_version":1,"config_version":1}));
    let done = finish(&p.app, job);
    assert_eq!(done["phase"], "done", "{done}");
    let package = Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package");
    let target = Harness::with_picker(&root.path().join("target"), Some(folder.clone()));
    let restore = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({"op_id":restore,"package_directory":package,"vault_folder":folder}),
    );
    let result = finish(&target, restore);
    assert_eq!(result["phase"], "done", "{result}");
    target.call("vault_open", json!({"op_id":op(),"vault_folder":folder}));
    let session = target._app.state::<AppState>().session().unwrap();
    let rows = m10_tr::list_sources(&session.vault, p.context, p.en).unwrap();
    assert_eq!(rows[1].source.as_ref().unwrap().source_binding_id, binding);
}

#[test]
fn missing_confirmation_leaves_the_current_source_in_place() {
    // Nghiệm thu P-B45: bỏ hẳn trường xác nhận khi đổi sang nguồn ngoài.
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let id = p.seed();
    let mut req = p.request();
    req.as_object_mut().unwrap().remove("confirmed");
    req["source"] = json!({"external":{"label":"Book"}});
    let error = p.app.invoke("tr_source_set", req).unwrap_err();
    assert_eq!(error["code"], "input.invalid", "{error}");
    assert_eq!(error["fields"][0]["field"], "confirmed");
    let rows = m10_tr::list_sources(&p.vault, p.context, p.en).unwrap();
    assert_eq!(rows[1].source.as_ref().unwrap().source_binding_id, id);
}

#[test]
fn lists_the_original_revision_while_disabled() {
    // Nghiệm thu P-B45: kiểm lệnh đọc độc lập với lệnh ghi khi tắt.
    let root = tempfile::tempdir().unwrap();
    let p = Pair::new(root.path());
    let id = p.seed();
    p.level(ModuleLevel::Off);
    let rows = p.app.call("tr_source_list", p.list());
    let source = &rows["versions"][1]["source"];
    assert_eq!(source["source_binding_id"], json!(id));
    assert_eq!(source["reference"], p.request()["source"]);
}
