use std::fs;

use rusqlite::{Connection, params, types::Value};
use uuid::Uuid;

use crate::modules::m02_wiki::{
    catalog::initialize_scope,
    definition::{
        ValueKind, get_definition, list_definitions, rename_definition, set_definition_hidden,
    },
    value::{AttributeValue, get_attribute},
};

use super::{HANH, SAMPLE, STORY, TestDirectory, set_wiki_level};
use crate::{
    common::id::StoryId,
    foundation::{
        n1_vault::storage::{DbFile, Vault, open_with_workspace_migrations_through},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
};

/// Số migration mới nhất của `m02_wiki`; phiếu thêm migration tăng ở đây.
const LATEST: i64 = 9;

fn wiki_sequence(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT max(seq) FROM schema_migrations WHERE owner = 'm02_wiki'",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn schema(conn: &Connection) -> Vec<(String, String, Option<String>)> {
    let mut query = conn
        .prepare("SELECT type, name, sql FROM sqlite_schema ORDER BY type, name")
        .unwrap();
    query
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

pub(super) type AttributeRow = (Vec<u8>, Vec<u8>, String, String, String, i64, i64);

fn attributes(conn: &Connection) -> Vec<AttributeRow> {
    let mut query = conn
        .prepare(
            "SELECT attribute_id, profile_id, section_code, attribute_code, value, position, updated_utc_ms
             FROM wiki_attributes ORDER BY attribute_id",
        )
        .unwrap();
    query
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn open_wiki_0001(directory: &TestDirectory) -> Result<Vault, crate::common::error::AppError> {
    open_with_workspace_migrations_through(&directory.0, "m02_wiki", 1)
}

pub(super) fn prepare_0001(directory: &TestDirectory) -> Vec<AttributeRow> {
    drop(open_wiki_0001(directory).unwrap());
    let conn = directory.workspace();
    assert_eq!(wiki_sequence(&conn), 1);
    conn.execute_batch(SAMPLE).unwrap();
    // Mẫu toàn kho có khả năng N4 mà bản v0 chưa ghi được. Ca này cần kho Wiki ghi được.
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO wiki_sections VALUES (?1, 'overview', 0, 1)",
        [HANH.as_bytes()],
    )
    .unwrap();
    attributes(&conn)
}

#[test]
fn upgrades_0001_without_rewriting_existing_wiki_data() {
    // Nghiệm thu P-M02 ca 15: dữ liệu role và mục đã thu gọn có trước migration.
    let directory = TestDirectory::new();
    let before = prepare_0001(&directory);
    let vault = directory.open();
    vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(wiki_sequence(conn), LATEST);
            assert_eq!(attributes(conn), before);
            assert_eq!(before.len(), 1);
            assert_eq!(before[0].0, 0xf4_u128.to_be_bytes());
            assert_eq!(before[0].1, HANH.as_bytes());
            assert_eq!(before[0].3, "role");
            assert_eq!(before[0].4, "\"nhân vật chính\"");
            let section = conn.query_row(
                "SELECT position, collapsed, name, parent_section_code, hidden
             FROM wiki_sections WHERE profile_id = ?1 AND section_code = 'overview'",
                [HANH.as_bytes()],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                },
            )?;
            assert_eq!(section, (0, 1, None, None, 0));
            assert!(!conn.prepare("PRAGMA foreign_key_check")?.exists([])?);
            Ok(())
        })
        .unwrap();

    let value_id = Uuid::from_u128(0xf4);
    initialize_scope(&vault, STORY, 2).unwrap();
    let definition = get_definition(&vault, STORY, "role").unwrap();
    assert_eq!(definition.name, "Vai trong dàn");
    assert_eq!(definition.kind, ValueKind::Text);
    assert_eq!(definition.suggested_section(), Some("overview"));
    assert_eq!(
        get_attribute(&vault, value_id).unwrap().value,
        AttributeValue::Text("nhân vật chính".into())
    );

    set_wiki_level(
        &vault,
        ScopeTarget::Story(StoryId(STORY)),
        ModuleLevel::Basic,
    );
    rename_definition(&vault, STORY, "role", "Vai chính").unwrap();
    set_definition_hidden(&vault, STORY, "role", true).unwrap();
    initialize_scope(&vault, STORY, 3).unwrap();
    let after = get_definition(&vault, STORY, "role").unwrap();
    assert_eq!(after.name, "Vai chính");
    assert!(after.hidden);
    assert_eq!(after.created_utc_ms, 2);
    let gender = get_definition(&vault, STORY, "gender").unwrap();
    assert_eq!(gender.suggested_section(), Some("overview"));
    assert_eq!(
        list_definitions(&vault, STORY, false).unwrap(),
        std::slice::from_ref(&gender)
    );
    assert_eq!(
        list_definitions(&vault, STORY, true).unwrap(),
        [after, gender]
    );
    assert_eq!(attributes(&directory.workspace()), before);
    assert_eq!(
        get_attribute(&vault, value_id).unwrap().value,
        AttributeValue::Text("nhân vật chính".into())
    );
}

#[test]
fn fresh_schema_matches_upgraded_schema() {
    // Nghiệm thu P-M02 ca 16: so mọi đối tượng lược đồ theo tên.
    let fresh = TestDirectory::new();
    let upgraded = TestDirectory::new();
    prepare_0001(&upgraded);
    let open = |directory: &TestDirectory| {
        directory
            .open()
            .read(DbFile::Workspace, |conn| {
                assert_eq!(wiki_sequence(conn), LATEST);
                Ok(schema(conn))
            })
            .unwrap()
    };
    assert_eq!(open(&fresh), open(&upgraded));
}

fn migration_ledger(conn: &Connection) -> Vec<Vec<Value>> {
    let mut stmt = conn
        .prepare(
            "SELECT owner, seq, name, checksum, app_version, applied_utc_ms
         FROM schema_migrations ORDER BY owner, seq",
        )
        .unwrap();
    stmt.query_map([], |row| {
        (0..row.as_ref().column_count())
            .map(|index| row.get(index))
            .collect()
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[test]
fn upgraded_workspace_refuses_m2_0001_opener_without_writing() {
    // Nghiệm thu P-M02 ca 17: mở N1 với catalog 0001 sau khi 0002 đã chạy thật.
    let directory = TestDirectory::new();
    let legacy_attributes = prepare_0001(&directory);
    drop(directory.open());

    let snapshot = |conn: &Connection| (schema(conn), migration_ledger(conn), attributes(conn));
    let before = {
        let conn = directory.workspace();
        let busy: i64 = conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
            .unwrap();
        assert_eq!(busy, 0);
        assert_eq!(wiki_sequence(&conn), LATEST);
        assert_eq!(attributes(&conn), legacy_attributes);
        snapshot(&conn)
    };
    let path = directory.0.join("workspace.sqlite3");
    let bytes = fs::read(&path).unwrap();

    let error = open_wiki_0001(&directory)
        .err()
        .expect("M2 0001 opener accepted a 0002 workspace");
    assert_eq!(error.code, "vault.format_newer");
    assert_eq!(
        error.detail.as_deref(),
        Some("workspace.sqlite3: unknown migration m02_wiki/2")
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(snapshot(&directory.workspace()), before);

    drop(directory.open());
    assert_eq!(snapshot(&directory.workspace()), before);
}

#[test]
fn rejects_unknown_wiki_migration_before_writing() {
    // Hồi quy bộ kiểm sổ khi có dòng lạ. Ca 17 cần kho 0002 thật và danh mục của bản 0001.
    let directory = TestDirectory::new();
    drop(directory.open());
    let conn = directory.workspace();
    let future = wiki_sequence(&conn) + 1;
    conn.execute(
        "INSERT INTO schema_migrations (owner, seq, name, checksum, app_version, applied_utc_ms)
         SELECT owner, ?1, 'future.sql', checksum, app_version, applied_utc_ms
         FROM schema_migrations WHERE owner = 'm02_wiki' AND seq = ?2",
        params![future, future - 1],
    )
    .unwrap();
    let template = schema(&conn);
    let changes = conn
        .query_row("PRAGMA data_version", [], |row| row.get::<_, i64>(0))
        .unwrap();
    let error = Vault::open(&directory.0).err().unwrap();
    assert_eq!(error.code, "vault.format_newer");
    assert!(
        error
            .detail
            .unwrap()
            .contains(&format!("m02_wiki/{future}"))
    );
    assert_eq!(
        changes,
        conn.query_row("PRAGMA data_version", [], |row| row.get::<_, i64>(0))
            .unwrap()
    );
    assert_eq!(schema(&conn), template);
    assert_eq!(wiki_sequence(&conn), future);
}

#[test]
fn gender_upgrade() {
    // Nghiệm thu P-M60 ca 8.
    let d = TestDirectory::new();
    drop(open_with_workspace_migrations_through(&d.0, "m02_wiki", 2).unwrap());
    let c = d.workspace();
    c.execute_batch(SAMPLE).unwrap();
    // Bỏ khả năng N4 để kho mẫu nâng cấp được ở chế độ ghi.
    c.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    c.execute("INSERT INTO wiki_attribute_defs(scope_id,attribute_code,name,value_kind,created_utc_ms) VALUES(?1,'custom','Màu','option',1)",[STORY.as_bytes()]).unwrap();
    let id = Uuid::new_v4();
    c.execute(
        "INSERT INTO wiki_attribute_options VALUES(?1,?2,'custom','Đỏ',7,1,0)",
        params![id.as_bytes(), STORY.as_bytes()],
    )
    .unwrap();
    drop(c);
    let _v = d.open();
    assert_eq!(wiki_sequence(&d.workspace()), LATEST);
    assert!(d.workspace().prepare("SELECT 1 FROM wiki_attribute_options WHERE option_id=?1 AND scope_id=?2 AND attribute_code='custom' AND name='Đỏ' AND sort=7 AND hidden=1 AND builtin=0 AND builtin_code IS NULL").unwrap().exists(params![id.as_bytes(),STORY.as_bytes()]).unwrap());
}

#[test]
fn keeps_existing_adoptions_as_whole_ideas() {
    // Nghiệm thu P-M94 ca 15: bản ghi nguồn có trước migration giữ nguyên, neo trống.
    let directory = TestDirectory::new();
    drop(open_with_workspace_migrations_through(&directory.0, "m02_wiki", 3).unwrap());
    let conn = directory.workspace();
    conn.execute_batch(SAMPLE).unwrap();
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    let rows = |conn: &Connection, columns: &str| -> Vec<Vec<Value>> {
        conn.prepare(&format!("SELECT {columns} FROM wiki_adoptions"))
            .unwrap()
            .query_map([], |row| {
                (0..row.as_ref().column_count())
                    .map(|index| row.get(index))
                    .collect()
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let mut expected = rows(&conn, "*");
    assert_eq!((expected.len(), expected[0].len()), (1, 9));
    drop(conn);

    drop(directory.open());
    let conn = directory.workspace();
    assert_eq!(wiki_sequence(&conn), LATEST);
    // Hai cột thêm sau: neo của phần đã đưa vào (0004) và giờ gỡ (0009), đều trống.
    expected[0].extend([Value::Null, Value::Null]);
    assert_eq!(rows(&conn, "*"), expected);
    assert_eq!(
        rows(&conn, "source_anchor_id, removed_utc_ms"),
        [[Value::Null, Value::Null]]
    );
    assert!(
        !conn
            .prepare("PRAGMA foreign_key_check")
            .unwrap()
            .exists([])
            .unwrap()
    );
}

#[test]
fn section_bodies_start_empty_and_keep_every_section_row() {
    // Nghiệm thu P-K07 ca 9.
    let directory = TestDirectory::new();
    drop(open_with_workspace_migrations_through(&directory.0, "m02_wiki", 3).unwrap());
    let conn = directory.workspace();
    conn.execute_batch(SAMPLE).unwrap();
    // Bỏ khả năng N4 để kho mẫu nâng cấp được ở chế độ ghi.
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO wiki_sections
             (profile_id, section_code, position, collapsed, name, parent_section_code, hidden)
         VALUES (?1, 'overview', 3, 1, NULL, NULL, 0), (?1, 'u_1', 0, 1, 'Bí mật', 'overview', 1),
                (?1, 'personality', 4, 0, NULL, NULL, 1)",
        [HANH.as_bytes()],
    )
    .unwrap();
    let rows = |conn: &Connection| -> Vec<Vec<Value>> {
        conn.prepare(
            "SELECT rowid, profile_id, section_code, position, collapsed, name,
                    parent_section_code, hidden
             FROM wiki_sections ORDER BY rowid",
        )
        .unwrap()
        .query_map([], |row| (0..8).map(|index| row.get(index)).collect())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
    };
    let before = rows(&conn);
    assert_eq!(before.len(), 3);
    drop(conn);
    drop(directory.open());
    let conn = directory.workspace();
    assert_eq!(wiki_sequence(&conn), LATEST);
    assert_eq!(rows(&conn), before);
    let written: i64 = conn
        .query_row("SELECT count(body_doc_id) FROM wiki_sections", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(written, 0);
}
