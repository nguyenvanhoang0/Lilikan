//! Nghiệm thu P-K08 qua IPC: tạo bài cho mục, gõ, mở lại.
use super::super::{PANE_ID, text_content};
use super::*;
use lilikan_core::foundation::n1_vault::storage::DbFile;

fn enable_library(a: &Harness) -> Uuid {
    let session = a.state().session().unwrap();
    let library = session.library_id().unwrap();
    cfg_module_set(
        &session.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Library(library),
            change: ModuleChange::Module {
                module_code: "m02_wiki".into(),
                level: ModuleLevel::Basic.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
    library.0
}

/// Hồ sơ có mục Tổng quan chưa viết.
fn profile(a: &Harness, scope: Uuid) -> String {
    let id = create(a, scope, "Ông Sáu");
    a.call(
        "wiki_section_add",
        json!({"op_id":op(),"profile_id":id,"section_code":"overview"}),
    );
    id
}

fn request(profile: &str) -> Value {
    json!({"op_id":op(),"profile_id":profile,"section_code":"overview"})
}

fn overview(a: &Harness, profile: &str) -> Value {
    get(a, profile)["sections"][0].clone()
}

fn open(a: &Harness, body: &Value) -> Value {
    a.call(
        "ed_doc_open",
        json!({"context_id":body["context_id"],"doc_id":body["doc_id"],"pane_id":PANE_ID,
            "is_main_pane":true,"workspace_key":"main"}),
    )
}

fn root_context(a: &Harness, scope: Uuid) -> Value {
    let vault = &a.state().session().unwrap().vault;
    let id = vault.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT context_id FROM contexts WHERE scope_id=?1 AND context_kind IN ('main','library')",
            [scope.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )?)
    });
    json!(id.unwrap())
}

// Ca 1, phần cửa sổ, và ca 10: đích của lệnh và của lượt đọc mở được ngay, đóng app mở lại còn đủ.
#[test]
fn a_written_section_survives_reopening() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let library = enable_library(&a);
    for scope in [s, library] {
        let id = profile(&a, scope);
        // Mục chưa viết thì không có trường `body`.
        assert!(overview(&a, &id).get("body").is_none());
        let req = request(&id);
        let created = a.call("wiki_section_body_create", req.clone());
        assert_eq!(a.call("wiki_section_body_create", req), created);
        // Lượt khác nhận lại bài đã có.
        assert_eq!(a.call("wiki_section_body_create", request(&id)), created);
        let body = overview(&a, &id)["body"].clone();
        assert_eq!(created, json!({"body":body}));
        // Hồ sơ Dùng chung dùng ngữ cảnh Thư viện.
        assert_eq!(body["context_id"], root_context(&a, scope));

        let opened = open(&a, &body);
        a.call(
            "ed_doc_save",
            json!({"op_id":op(),"context_id":body["context_id"],"doc_id":body["doc_id"],
                "pane_id":PANE_ID,"expected_rev":opened["revision_id"],"save_kind":"session_end",
                "content":text_content("Ông Sáu lái đò")}),
        );
        a.state().close_vault();
        a.open_vault();
        assert_eq!(overview(&a, &id)["body"], body);
        assert_eq!(open(&a, &body)["content"], text_content("Ông Sáu lái đò"));
    }
}

// Ca 10, phần kho chỉ đọc.
#[test]
fn a_read_only_vault_refuses_a_new_body() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = profile(&a, s);
    a.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities
                    (capability_key, owner_part, format_version, need_to_write,
                     first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    a.state().close_vault();
    a.open_vault();
    let error = a
        .invoke("wiki_section_body_create", request(&id))
        .unwrap_err();
    assert_eq!(error["code"], "vault.read_only");
    assert!(overview(&a, &id).get("body").is_none());
}
