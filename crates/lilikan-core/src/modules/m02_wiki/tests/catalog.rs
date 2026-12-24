//! Nghiệm thu P-B91: bù mặc định cho đúng phạm vi còn thiếu, không mở lượt ghi thừa.

use std::{sync::mpsc, time::Duration};

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{HANH, STORY, TestDirectory, migration::prepare_0001, sample_vault};
use crate::{
    foundation::n1_vault::storage::{DbFile, Vault, open_with_workspace_migrations_through},
    modules::m02_wiki::{
        catalog::{initialize_missing_scopes, initialize_scope},
        definition::{
            NewDefinition, ValueKind, change_definition_kind, create_definition, get_definition,
        },
        section::add_catalog_section,
    },
};

const LIBRARY: Uuid = Uuid::from_u128(1);

fn seeded_vault() -> (TestDirectory, Vault) {
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    conn.execute_batch("DELETE FROM wiki_section_catalog")
        .unwrap();
    assert_eq!(initialize_missing_scopes(&vault, 2).unwrap(), 2);
    (directory, vault)
}

fn section_name(conn: &Connection, scope: Uuid, code: &str) -> Option<String> {
    conn.prepare("SELECT name FROM wiki_section_catalog WHERE scope_id = ?1 AND section_code = ?2")
        .unwrap()
        .query_map(params![scope.as_bytes(), code], |row| row.get(0))
        .unwrap()
        .next()
        .transpose()
        .unwrap()
}

/// Gọi bước bù trong lúc luồng khác giữ hàng ghi Workspace. Bước xin lượt ghi, kể cả lượt rỗng,
/// thì không trả về được. `commit_seq` không tăng ở lượt rỗng nên không dùng để kiểm.
fn fill_while_writer_is_held(vault: &Vault) -> Option<usize> {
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
            let _ = done.send(initialize_missing_scopes(vault, 9));
        });
        let filled = wait_done.recv_timeout(Duration::from_secs(2));
        drop(release);
        filled.ok().map(Result::unwrap)
    })
}

#[test]
fn complete_scopes_do_not_request_a_write() {
    let (_directory, vault) = seeded_vault();
    assert_eq!(fill_while_writer_is_held(&vault), Some(0));
}

#[test]
fn missing_defaults_are_found_by_code() {
    // Một mục tự tạo bù đúng số lượng của mục mặc định bị thiếu: so theo số lượng sẽ bỏ sót.
    let (directory, vault) = seeded_vault();
    let conn = directory.workspace();
    conn.execute(
        "UPDATE wiki_section_catalog SET section_code = 'mine', builtin = 0
         WHERE scope_id = ?1 AND section_code = 'overview'",
        [STORY.as_bytes()],
    )
    .unwrap();
    assert_eq!(initialize_missing_scopes(&vault, 3).unwrap(), 1);
    assert!(section_name(&conn, STORY, "overview").is_some());
    assert!(section_name(&conn, STORY, "mine").is_some());

    conn.execute(
        "DELETE FROM wiki_attribute_defs WHERE scope_id = ?1 AND attribute_code = 'role'",
        [LIBRARY.as_bytes()],
    )
    .unwrap();
    assert_eq!(initialize_missing_scopes(&vault, 4).unwrap(), 1);
    assert!(get_definition(&vault, LIBRARY, "role").unwrap().builtin);
    assert_eq!(fill_while_writer_is_held(&vault), Some(0));
}

#[test]
fn author_edits_are_not_missing_defaults() {
    // Trường cùng mã do tác giả tạo và trường có sẵn đã đổi kiểu: không ghi lại ở mỗi lần mở.
    let (directory, vault) = sample_vault();
    create_definition(
        &vault,
        STORY,
        &NewDefinition {
            code: "role",
            name: "Vai của tôi",
            kind: ValueKind::Number,
            unit: None,
            time_varying: false,
            sort: 4,
        },
        &[],
        1,
    )
    .unwrap();
    initialize_missing_scopes(&vault, 2).unwrap();
    let own = get_definition(&vault, STORY, "role").unwrap();
    assert_eq!(
        (own.name.as_str(), own.kind, own.builtin),
        ("Vai của tôi", ValueKind::Number, false)
    );
    change_definition_kind(&vault, LIBRARY, "role", ValueKind::Number).unwrap();
    directory
        .workspace()
        .execute(
            "UPDATE wiki_section_catalog SET name = 'Đại cương' WHERE section_code = 'overview'",
            [],
        )
        .unwrap();

    for _ in 0..2 {
        assert_eq!(fill_while_writer_is_held(&vault), Some(0));
    }
    let builtin = get_definition(&vault, LIBRARY, "role").unwrap();
    assert_eq!((builtin.kind, builtin.builtin), (ValueKind::Number, true));
    assert_eq!(
        section_name(&directory.workspace(), STORY, "overview").as_deref(),
        Some("Đại cương")
    );
}

#[test]
fn all_missing_scopes_share_one_transaction() {
    let (directory, vault) = seeded_vault();
    let conn = directory.workspace();
    conn.execute_batch(&format!(
        "DELETE FROM wiki_section_catalog;
         CREATE TRIGGER reject_story BEFORE INSERT ON wiki_section_catalog
         WHEN NEW.scope_id = X'{}' AND NEW.sort = 3
         BEGIN SELECT RAISE(ABORT, 'stopped by test'); END;",
        STORY.simple()
    ))
    .unwrap();
    initialize_missing_scopes(&vault, 3).unwrap_err();
    let rows = |conn: &Connection| -> i64 {
        conn.query_row("SELECT count(*) FROM wiki_section_catalog", [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    assert_eq!(rows(&conn), 0);

    conn.execute_batch("DROP TRIGGER reject_story").unwrap();
    assert_eq!(initialize_missing_scopes(&vault, 4).unwrap(), 2);
    let filled = rows(&conn);
    for scope in [LIBRARY, STORY] {
        initialize_scope(&vault, scope, 5).unwrap();
    }
    assert_eq!(rows(&conn), filled);
}

#[test]
fn purged_stories_stay_empty() {
    let (directory, vault) = seeded_vault();
    let conn = directory.workspace();
    conn.execute_batch("DELETE FROM wiki_section_catalog")
        .unwrap();
    conn.execute(
        "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
        [STORY.as_bytes()],
    )
    .unwrap();
    assert_eq!(initialize_missing_scopes(&vault, 3).unwrap(), 1);
    assert_eq!(section_name(&conn, STORY, "overview"), None);
    assert_eq!(fill_while_writer_is_held(&vault), Some(0));
}

#[test]
fn read_only_vault_is_left_alone_before_reading() {
    // Kho 0001 mở chỉ đọc không chạy migration nên chưa có bảng định nghĩa trường.
    let directory = TestDirectory::new();
    prepare_0001(&directory);
    directory
        .workspace()
        .execute(
            "INSERT INTO vault_capabilities
             (capability_key, owner_part, format_version, need_to_write, first_app_version, added_utc_ms)
             VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
            [],
        )
        .unwrap();
    let vault = open_with_workspace_migrations_through(&directory.0, "m02_wiki", 1).unwrap();
    assert!(vault.is_read_only());
    assert_eq!(initialize_missing_scopes(&vault, 2).unwrap(), 0);
}

#[test]
fn filled_catalog_accepts_an_author_section_choice() {
    // Danh mục đã bù dùng được ngay: thêm mục mặc định vào hồ sơ mà không gọi initialize_scope.
    let (directory, vault) = sample_vault();
    directory
        .workspace()
        .execute_batch("DELETE FROM wiki_section_catalog")
        .unwrap();
    add_catalog_section(&vault, HANH, "abilities", 1).unwrap_err();
    initialize_missing_scopes(&vault, 2).unwrap();
    add_catalog_section(&vault, HANH, "abilities", 1).unwrap();
}

#[test]
fn missing_gender_options_are_filled_once() {
    // Trường Giới tính mặc định thiếu một lựa chọn có mã thì được bù; lựa chọn đã ẩn thì không.
    let (directory, vault) = seeded_vault();
    let conn = directory.workspace();
    let codes = || -> Vec<String> {
        conn.prepare(
            "SELECT builtin_code FROM wiki_attribute_options
             WHERE scope_id = ?1 AND builtin_code IS NOT NULL ORDER BY sort",
        )
        .unwrap()
        .query_map([STORY.as_bytes()], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
    };
    assert_eq!(codes(), ["male", "female", "other"]);
    conn.execute(
        "DELETE FROM wiki_attribute_options WHERE scope_id = ?1 AND builtin_code = 'female'",
        [STORY.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "UPDATE wiki_attribute_options SET hidden = 1 WHERE scope_id = ?1 AND builtin_code = 'male'",
        [STORY.as_bytes()],
    )
    .unwrap();
    assert_eq!(initialize_missing_scopes(&vault, 3).unwrap(), 1);
    assert_eq!(codes(), ["male", "female", "other"]);
    assert_eq!(fill_while_writer_is_held(&vault), Some(0));
}

#[test]
fn author_gender_fields_are_not_missing_options() {
    // Trường gender tự tạo, và trường gender mặc định đã đổi sang kiểu chữ: không ghi lại khi mở.
    let (_directory, vault) = sample_vault();
    create_definition(
        &vault,
        STORY,
        &NewDefinition {
            code: "gender",
            name: "Giới của tôi",
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 4,
        },
        &[],
        1,
    )
    .unwrap();
    initialize_missing_scopes(&vault, 2).unwrap();
    change_definition_kind(&vault, LIBRARY, "gender", ValueKind::Text).unwrap();
    for _ in 0..2 {
        assert_eq!(fill_while_writer_is_held(&vault), Some(0));
    }
    assert!(!get_definition(&vault, STORY, "gender").unwrap().builtin);
}
