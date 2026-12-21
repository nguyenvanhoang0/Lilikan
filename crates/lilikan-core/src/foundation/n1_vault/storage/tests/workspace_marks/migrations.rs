use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{
    Connection,
    hooks::{AuthAction, AuthContext, Authorization},
};

use super::{DbFile, TempDir, Vault, insert_test_row, mark, publication};
use crate::foundation::n1_vault::storage::{configure_connection, migration, workspace_commit_seq};

fn legacy(directory: &TempDir) -> Connection {
    let mut conn = Connection::open(directory.0.join(DbFile::Workspace.name())).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    configure_connection(&conn, DbFile::Workspace).unwrap();
    migration::apply_workspace_0008(&mut conn).unwrap();
    conn
}

fn legacy_with_sample(
    directory: &TempDir,
    scope_mark: Option<i64>,
    published_mark: Option<i64>,
) -> Connection {
    let mut conn = legacy(directory);
    conn.execute_batch(super::super::WORKSPACE_SAMPLE).unwrap();
    let tx = conn.transaction().unwrap();
    if let Some(mark) = scope_mark {
        tx.execute(
            "INSERT INTO scope_heads SELECT story_id, ?1 FROM stories",
            [mark],
        )
        .unwrap();
    }
    if let Some(mark) = published_mark {
        publication(&tx, mark).unwrap();
    }
    tx.commit().unwrap();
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
    let conn = legacy_with_sample(&directory, Some(41), Some(43));
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    create_test_table(&conn);
    drop(conn);

    let reopened = Vault::open(&directory.0).unwrap();
    let seeded = recorded_mark(&reopened);
    reopened.write(DbFile::Workspace, insert_test_row).unwrap();
    assert_eq!((seeded, recorded_mark(&reopened)), (Some(43), Some(44)));
}

// P-A22, B2: kho 0008 chỉ đọc dùng đúng hai nguồn gieo trong giao dịch đọc.
#[test]
fn read_only_legacy_workspace_uses_seed_without_writing() {
    for (scope_mark, published_mark, expected) in [
        (Some(41), Some(43), 43),
        (Some(45), Some(43), 45),
        (Some(41), None, 41),
        (None, Some(43), 43),
        (None, None, 0),
    ] {
        let directory = TempDir::new();
        let conn = legacy_with_sample(&directory, scope_mark, published_mark);
        let old_ledger = ledger(&conn);
        let old_schema = schema(&conn);
        drop(conn);
        let path = directory.0.join(DbFile::Workspace.name());
        let old_bytes = std::fs::read(&path).unwrap();

        let reopened = Vault::open(&directory.0).unwrap();
        let read_mark = reopened
            .read_transaction(DbFile::Workspace, |tx| {
                let stories: i64 =
                    tx.query_row("SELECT count(*) FROM stories", [], |row| row.get(0))?;
                assert_eq!(stories, 1);
                assert_eq!(ledger(tx), old_ledger);
                assert_eq!(schema(tx), old_schema);
                Ok(workspace_commit_seq(tx))
            })
            .unwrap();
        let error = reopened
            .write::<()>(DbFile::Workspace, |_| {
                panic!("Read-only vault ran the writer")
            })
            .unwrap_err();
        assert_eq!(error.code, "vault.read_only");
        drop(reopened);
        assert_eq!(std::fs::read(path).unwrap(), old_bytes);
        assert_eq!(read_mark, Ok(expected));
    }
}

// P-A22, B2: kho đã ghi sổ 0009 phải có bảng và đúng hàng mốc.
#[test]
fn migrated_workspace_with_missing_mark_reports_integrity_error() {
    for damage in ["DELETE FROM workspace_marks", "DROP TABLE workspace_marks"] {
        let directory = TempDir::new();
        let mut conn = legacy_with_sample(&directory, Some(41), Some(43));
        migration::apply(&mut conn, DbFile::Workspace).unwrap();
        conn.execute(damage, []).unwrap();
        drop(conn);

        let reopened = Vault::open(&directory.0).unwrap();
        let error = reopened
            .read_transaction(DbFile::Workspace, workspace_commit_seq)
            .unwrap_err();
        assert_eq!(error.code, "db.integrity", "{damage}");
    }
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

// Nghiệm thu P-A38 ca 9: gieo khóa từ rowid của kho cũ, rồi ghi tiếp và thử sửa revision.
#[test]
fn p_a38_migrates_legacy_write_order_and_keeps_revision_immutable() {
    use crate::{
        common::id::{ContextId, DocId},
        foundation::{
            n3_editor::DocTarget,
            n4_versions::{VerListReq, ver_list, write_fixture_revisions},
        },
    };
    use uuid::Uuid;

    let directory = TempDir::new();
    let connection = legacy_with_sample(&directory, None, None);
    let second = Uuid::from_u128(1);
    connection
        .execute(
            "INSERT INTO doc_revisions (rowid, revision_id, doc_id, version_id, context_id,
                                    content_key, parent_revision_id, save_kind, saved_utc_ms)
         SELECT 50, ?1, doc_id, version_id, context_id, content_key, revision_id, 'manual', 1
         FROM doc_revisions",
            [second.as_bytes()],
        )
        .unwrap();
    let target = connection
        .query_row("SELECT context_id, doc_id FROM doc_heads", [], |row| {
            Ok(DocTarget {
                context_id: ContextId::from_bytes(row.get(0)?),
                doc_id: DocId::from_bytes(row.get(1)?),
            })
        })
        .unwrap();
    drop(connection);

    let read_only = Vault::open(&directory.0).unwrap();
    assert!(read_only.is_read_only());
    let prior_order: Vec<_> = ver_list(
        &read_only,
        VerListReq {
            context_id: target.context_id,
            doc_id: target.doc_id,
        },
    )
    .unwrap()
    .revisions
    .into_iter()
    .map(|revision| revision.revision_id)
    .collect();
    assert_eq!(prior_order, [Uuid::from_u128(0x16), second]);
    drop(read_only);
    Connection::open(directory.0.join(DbFile::Workspace.name()))
        .unwrap()
        .execute(
            "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
            [],
        )
        .unwrap();

    let reopened = Vault::open(&directory.0).unwrap();
    let sequence = |db: &Connection, id: Uuid| -> rusqlite::Result<i64> {
        db.query_row(
            "SELECT write_seq FROM doc_revisions WHERE revision_id = ?1",
            [id.as_bytes()],
            |row| row.get(0),
        )
    };
    let old = reopened
        .read(DbFile::Workspace, |db| {
            let first = Uuid::from_u128(0x16);
            assert!(sequence(db, first)? < sequence(db, second)?);
            Ok(sequence(db, second)?)
        })
        .unwrap();
    let next = Uuid::from_u128(2);
    write_fixture_revisions(&reopened, target, &[(next, "manual", 1)], false);
    reopened
        .write(DbFile::Workspace, |tx| {
            assert!(sequence(tx, next)? > old);
            let failure = tx
                .execute(
                    "UPDATE doc_revisions SET write_seq = write_seq + 1 WHERE revision_id = ?1",
                    [next.as_bytes()],
                )
                .unwrap_err();
            assert!(failure.to_string().contains("revision bất biến"));
            Ok(())
        })
        .unwrap();
}
