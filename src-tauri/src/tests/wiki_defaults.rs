//! Nghiệm thu P-B91 qua IPC trên kho thật: Truyện nào cũng có đủ trường và mục mặc định của Wiki.
use std::{path::Path, sync::mpsc, time::Duration};

use lilikan_core::{
    common::id::OpId,
    foundation::n1_vault::{
        archive::{ArchiveOperation, archive},
        package::{CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package},
        storage::{DbFile, Vault},
    },
    modules::m02_wiki::{catalog::initialize_scope, definition::list_definitions},
};

use super::{Harness, finish, op};
use serde_json::{Value, json};
use uuid::Uuid;

/// Một mục trong danh mục: mã, tên.
type Section = (String, String);

fn start(root: &Path, name: &str) -> Harness {
    let folder = root.join(name);
    std::fs::create_dir_all(&folder).unwrap();
    Harness::with_picker(&root.join(format!("{name}-data")), Some(folder))
}

fn vault(app: &Harness) -> Vault {
    app.state().session().unwrap().vault.clone()
}

fn story(app: &Harness, title: &str) -> Uuid {
    let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    app.call(
        "lib_story_update",
        json!({ "op_id": op(), "story_id": story, "title": title }),
    );
    serde_json::from_value(story).unwrap()
}

fn sql(vault: &Vault, batch: &str) {
    vault
        .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(batch)?))
        .unwrap();
}

fn library(vault: &Vault) -> Uuid {
    let id = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get::<_, [u8; 16]>(0),
            )?)
        })
        .unwrap();
    Uuid::from_bytes(id)
}

fn sections(vault: &Vault, scope: Uuid) -> Vec<Section> {
    vault
        .read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare(
                "SELECT section_code, name FROM wiki_section_catalog WHERE scope_id = ?1 ORDER BY 1",
            )?;
            let rows = stmt.query_map([scope.as_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
        .unwrap()
}

/// Phạm vi đủ mặc định khi có trường và mục, và `initialize_scope` không còn gì để thêm.
fn assert_complete(vault: &Vault, scope: Uuid) {
    let read = || {
        (
            list_definitions(vault, scope, true).unwrap(),
            sections(vault, scope),
        )
    };
    let before = read();
    assert!(before.0.iter().any(|field| field.code == "role"));
    assert!(before.1.iter().any(|(code, _)| code == "overview"));
    initialize_scope(vault, scope, 1).unwrap();
    assert_eq!(read(), before);
}

fn assert_empty(vault: &Vault, scope: Uuid) {
    assert!(list_definitions(vault, scope, true).unwrap().is_empty());
    assert!(sections(vault, scope).is_empty());
}

/// Đưa kho về trạng thái của bản trước P-B91.
fn strip(vault: &Vault) {
    sql(
        vault,
        "DELETE FROM wiki_section_catalog; DELETE FROM wiki_attribute_options;
         DELETE FROM wiki_attribute_defs;",
    );
}

/// Chèn lỗi vào giữa lượt bù, sau khi đã ghi được vài mục.
const REJECT: &str = "CREATE TRIGGER reject_defaults BEFORE INSERT ON wiki_section_catalog
     WHEN NEW.sort = 3 BEGIN SELECT RAISE(ABORT, 'stopped by test'); END;";

fn package(vault: &Vault, story: Uuid, base: &Path) -> std::path::PathBuf {
    std::fs::create_dir_all(base).unwrap();
    capture_package(
        vault,
        &CaptureRequest {
            destination: base,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(serde_json::from_value(json!(story)).unwrap()),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap()
    .directory
}

fn import(app: &Harness, package: &Path) -> Value {
    let job = Uuid::new_v4();
    app.call(
        "vault_import",
        json!({ "op_id": job, "package_path": package, "decisions": {}, "allow_partial": false }),
    );
    finish(app, job)
}

#[test]
fn creating_a_story_fills_its_scope_and_the_library() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    app.open_vault();
    // Phạm vi Thư viện có từ lúc mở kho; xóa mặc định của nó để kiểm lượt tạo Truyện bù cả hai.
    strip(&vault(&app));
    let created = app.call("lib_story_create", json!({ "op_id": op() }));
    let id = serde_json::from_value(created["story_id"].clone()).unwrap();
    let vault = vault(&app);
    let role = list_definitions(&vault, id, false).unwrap();
    assert_eq!(role[0].name, "Vai trong dàn");
    assert_complete(&vault, id);
    assert_complete(&vault, library(&vault));

    // Hồi quy: mặc định vừa bù không làm Truyện trống thành Truyện đã dùng.
    let again = app.call("lib_story_create", json!({ "op_id": op() }));
    assert_eq!(again["story_id"], created["story_id"]);
    assert_eq!(again["reused"], true);
}

#[test]
fn opening_an_old_vault_fills_every_story_and_keeps_edits() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    app.open_vault();
    let stories = ["Mùa gió chướng", "Bến cũ", "Sông Hậu", "Đã cất"].map(|name| story(&app, name));
    let [renamed, hidden, _, archived] = stories;
    {
        let vault = vault(&app);
        strip(&vault);
        for id in stories {
            assert_empty(&vault, id);
        }
        sql(
            &vault,
            &format!(
                "INSERT INTO wiki_section_catalog (scope_id, section_code, name, applies_to, builtin)
                 VALUES (X'{}', 'overview', 'Đại cương', '[\"*\"]', 1);
                 INSERT INTO wiki_attribute_defs
                 (scope_id, attribute_code, name, value_kind, hidden, builtin, created_utc_ms)
                 VALUES (X'{}', 'role', 'Vai chính', 'text', 1, 1, 7);",
                renamed.simple(),
                hidden.simple()
            ),
        );
        vault
            .write(DbFile::Workspace, |tx| {
                archive(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: archived,
                        reason: None,
                        now: 8,
                    },
                    &[],
                )
            })
            .unwrap();
    }
    app.state().close_vault();
    app.open_vault();

    let vault = vault(&app);
    for id in stories.into_iter().chain([library(&vault)]) {
        assert_complete(&vault, id);
    }
    assert!(sections(&vault, renamed).contains(&("overview".into(), "Đại cương".into())));
    let role = &list_definitions(&vault, hidden, true).unwrap()[0];
    assert_eq!(
        (role.name.as_str(), role.hidden, role.created_utc_ms),
        ("Vai chính", true, 7)
    );
}

#[test]
fn filling_a_reopened_complete_vault_does_not_request_a_write() {
    // Lượt ghi rỗng không tăng `commit_seq`, nên giữ hàng ghi ở luồng khác rồi chạy bước bù.
    // Không giữ quanh cả `vault_open`: lõi luôn mở một lượt ghi ở đó, có trước bước này.
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    app.open_vault();
    let id = story(&app, "Mùa gió chướng");
    app.state().close_vault();
    app.open_vault();
    let vault = &vault(&app);
    assert_complete(vault, id);
    let (held, wait_held) = mpsc::channel();
    let (release, wait_release) = mpsc::channel::<()>();
    let (done, wait_done) = mpsc::channel();
    std::thread::scope(|threads| {
        threads.spawn(move || {
            vault
                .write(DbFile::Workspace, |_| {
                    held.send(()).unwrap();
                    let _ = wait_release.recv();
                    Ok(())
                })
                .unwrap();
        });
        wait_held.recv().unwrap();
        threads.spawn(move || {
            crate::vault::fill_wiki_defaults(vault);
            let _ = done.send(());
        });
        let filled = wait_done.recv_timeout(Duration::from_secs(2));
        drop(release);
        assert_eq!(filled, Ok(()));
    });
}

#[test]
fn an_imported_old_story_is_complete_when_the_job_is_done() {
    let root = tempfile::tempdir().unwrap();
    let source = start(root.path(), "source");
    source.open_vault();
    let id = story(&source, "Mùa gió chướng");
    strip(&vault(&source));
    let package = package(&vault(&source), id, &root.path().join("packages"));

    let target = start(root.path(), "target");
    target.open_vault();
    let done = import(&target, &package);
    assert_eq!(done["phase"], "done", "{done}");
    assert_complete(&vault(&target), id);
}

#[test]
fn a_failed_fill_never_fails_the_main_command() {
    let root = tempfile::tempdir().unwrap();
    let source = start(root.path(), "source");
    source.open_vault();
    let imported = story(&source, "Bến cũ");
    strip(&vault(&source));
    let package = package(&vault(&source), imported, &root.path().join("packages"));

    let app = start(root.path(), "vault");
    app.open_vault();
    sql(&vault(&app), REJECT);
    let done = import(&app, &package);
    assert_eq!(done["phase"], "done", "{done}");
    let created = story(&app, "Mùa gió chướng");
    app.state().close_vault();
    assert_eq!(app.open_vault()["status"], "opened");
    for id in [imported, created] {
        assert_empty(&vault(&app), id);
    }

    sql(&vault(&app), "DROP TRIGGER reject_defaults");
    app.state().close_vault();
    app.open_vault();
    let vault = vault(&app);
    for id in [imported, created, library(&vault)] {
        assert_complete(&vault, id);
    }
}

#[test]
fn a_read_only_vault_opens_without_filling() {
    let root = tempfile::tempdir().unwrap();
    let app = start(root.path(), "vault");
    app.open_vault();
    let id = story(&app, "Mùa gió chướng");
    strip(&vault(&app));
    sql(
        &vault(&app),
        "INSERT INTO vault_capabilities
         (capability_key, owner_part, format_version, need_to_write, first_app_version, added_utc_ms)
         VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
    );
    app.state().close_vault();
    assert_eq!(app.open_vault()["status"], "opened");
    let vault = vault(&app);
    assert!(vault.is_read_only());
    assert_empty(&vault, id);
}
