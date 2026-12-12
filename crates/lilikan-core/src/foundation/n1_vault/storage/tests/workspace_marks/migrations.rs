use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{
    Connection,
    hooks::{AuthAction, AuthContext, Authorization},
};

use super::{DbFile, TempDir, Vault, insert_test_row, mark, publication};
use crate::foundation::n1_vault::storage::{configure_connection, migration};

fn legacy(directory: &TempDir) -> Connection {
    let mut conn = Connection::open(directory.0.join(DbFile::Workspace.name())).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    configure_connection(&conn, DbFile::Workspace).unwrap();
    migration::apply_workspace_0008(&mut conn).unwrap();
    conn
}

fn schema(conn: &Connection) -> Vec<String> {
    strings(
        conn,
        "SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name",
    )
}

fn ledger(conn: &Connection) -> Vec<String> {
    strings(
        conn,
        "SELECT json_array(owner, seq, name, checksum, app_version, applied_utc_ms)
                   FROM schema_migrations ORDER BY owner, seq",
    )
}

fn strings(conn: &Connection, sql: &str) -> Vec<String> {
    conn.prepare(sql)
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn create_test_table(conn: &Connection) {
    conn.execute_batch("CREATE TABLE test_writes (value INTEGER NOT NULL)")
        .unwrap();
}

fn recorded_mark(vault: &Vault) -> Option<i64> {
    let installed = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'workspace_marks')",
                [],
                |row| row.get::<_, bool>(0),
            )?)
        })
        .unwrap();
    installed.then(|| mark(vault))
}

// Nghiệm thu P-A22, ca 10: kho cũ kế thừa mốc lớn nhất đã công bố.
#[test]
fn migrates_from_the_largest_legacy_mark() {
    let directory = TempDir::new();
    let mut conn = legacy(&directory);
    conn.execute_batch(super::super::WORKSPACE_SAMPLE).unwrap();
    let tx = conn.transaction().unwrap();
    tx.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    tx.execute(
        "INSERT INTO scope_heads SELECT story_id, 41 FROM stories",
        [],
    )
    .unwrap();
    publication(&tx, 43).unwrap();
    tx.commit().unwrap();
    create_test_table(&conn);
    drop(conn);

    let reopened = Vault::open(&directory.0).unwrap();
    let seeded = recorded_mark(&reopened);
    reopened.write(DbFile::Workspace, insert_test_row).unwrap();
    assert_eq!((seeded, recorded_mark(&reopened)), (Some(43), Some(44)));
}

// Nghiệm thu P-A22, ca 11: nâng kho rỗng và tạo mới có cùng lược đồ và mốc đầu.
#[test]
fn upgrades_an_empty_workspace_to_the_same_schema_as_a_fresh_one() {
    let old_directory = TempDir::new();
    let fresh_directory = TempDir::new();
    drop(legacy(&old_directory));
    let upgraded = Vault::open(&old_directory.0).unwrap();
    let fresh = Vault::open(&fresh_directory.0).unwrap();
    let tables = |vault: &Vault| {
        vault
            .read(DbFile::Workspace, |conn| Ok(schema(conn)))
            .unwrap()
    };
    assert_eq!(tables(&upgraded), tables(&fresh));

    for vault in [&upgraded, &fresh] {
        let seeded = recorded_mark(vault);
        super::create_test_write_table(vault);
        vault.write(DbFile::Workspace, insert_test_row).unwrap();
        assert_eq!((seeded, recorded_mark(vault)), (Some(0), Some(1)));
    }
}

// Nghiệm thu P-A22, ca 18: hồi quy, xanh trên mã cũ khi gặp sổ mới.
#[test]
fn migration_0008_runner_rejects_newer_workspace_without_writing() {
    let directory = TempDir::new();
    let mut conn = legacy(&directory);
    migration::apply(&mut conn, DbFile::Workspace).unwrap();
    let old_schema = schema(&conn);
    let old_ledger = ledger(&conn);
    let result = migration::apply_workspace_0008(&mut conn);
    assert_eq!(result.unwrap_err().code, "vault.format_newer");
    assert_eq!(schema(&conn), old_schema);
    assert_eq!(ledger(&conn), old_ledger);
}

// Nghiệm thu P-A22, ca 19: từ chối INSERT của chính migration sau CREATE.
#[test]
fn migration_failure_between_create_and_seed_leaves_legacy_schema() {
    let directory = TempDir::new();
    let mut conn = legacy(&directory);
    let legacy_schema = schema(&conn);
    let legacy_ledger = ledger(&conn);
    let reached_seed = Arc::new(AtomicBool::new(false));
    let checkpoint = Arc::clone(&reached_seed);
    conn.authorizer(Some(move |context: AuthContext<'_>| {
        if matches!(
            context.action,
            AuthAction::Insert {
                table_name: "workspace_marks"
            }
        ) {
            checkpoint.store(true, Ordering::Relaxed);
            Authorization::Deny
        } else {
            Authorization::Allow
        }
    }))
    .unwrap();
    let result = migration::apply(&mut conn, DbFile::Workspace);
    conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
        .unwrap();
    assert_eq!(schema(&conn), legacy_schema);
    assert_eq!(ledger(&conn), legacy_ledger);
    assert!(
        reached_seed.load(Ordering::Relaxed),
        "0009 must reach the seed statement"
    );
    let failure = result.unwrap_err();
    assert!(
        failure
            .detail
            .unwrap()
            .contains("0009_n1_moc_workspace.sql")
    );
    drop(conn);
    let retried = Vault::open(&directory.0).unwrap();
    assert_eq!(recorded_mark(&retried), Some(0));
}
