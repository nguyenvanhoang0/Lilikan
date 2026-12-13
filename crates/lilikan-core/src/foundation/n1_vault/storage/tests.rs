use std::fs;
use std::path::PathBuf;

use rusqlite::Transaction;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::*;

mod assets;
mod breakpoint_build;
mod concurrency;
mod core_events;
mod injected_clock;
mod interruption;
mod jobs;
mod machine;
mod migrations;
mod object_lifecycle;
mod opening;
mod workspace_marks;

pub(super) use workspace_marks::durability::{after_workspace_commit, before_workspace_commit};

const WORKSPACE_SAMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
));

fn load_workspace_sample(vault: &Vault) -> Result<(), AppError> {
    // Dữ liệu mẫu có giao dịch riêng.
    vault.with_connection(DbFile::Workspace, false, |conn| {
        conn.execute_batch(WORKSPACE_SAMPLE).map_err(AppError::from)
    })
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4()));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const INSERT_TEST_ROW: &str = "INSERT INTO test_writes (value) VALUES (1)";

fn create_test_write_table(vault: &Vault) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch("CREATE TABLE test_writes (value INTEGER NOT NULL)")?;
            Ok(())
        })
        .unwrap();
}

fn insert_test_row(tx: &Transaction<'_>) -> Result<(), AppError> {
    tx.execute(INSERT_TEST_ROW, [])?;
    Ok(())
}

fn test_row_count(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Workspace, |conn| {
            conn.query_row("SELECT COUNT(*) FROM test_writes", [], |row| row.get(0))
                .map_err(AppError::from)
        })
        .unwrap()
}

// Nghiệm thu P-A01: giao dịch rollback khi trả lỗi hoặc panic.
#[test]
fn commits_only_when_write_succeeds() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    create_test_write_table(&vault);

    let error = AppError::new("input.invalid");
    let result: Result<(), _> = vault.write(DbFile::Workspace, |tx| {
        insert_test_row(tx)?;
        Err(error.clone())
    });
    assert_eq!(result, Err(error));
    assert_eq!(test_row_count(&vault), 0);

    let panic = catch_unwind(AssertUnwindSafe(|| {
        let _: Result<(), _> = vault.write(DbFile::Workspace, |tx| {
            insert_test_row(tx)?;
            panic!("test rollback");
        });
    }));
    assert!(panic.is_err());
    assert_eq!(test_row_count(&vault), 0);

    vault.write(DbFile::Workspace, insert_test_row).unwrap();
    assert_eq!(test_row_count(&vault), 1);
}

// Nghiệm thu P-A01: kết nối đọc chặn ghi và báo lỗi gọi sai API.
#[test]
fn read_rejects_writes() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    create_test_write_table(&vault);

    let error = vault
        .read(DbFile::Workspace, |conn| {
            conn.execute(INSERT_TEST_ROW, []).map_err(AppError::from)
        })
        .unwrap_err();
    assert_eq!(error.code, "internal.bug");
    assert_eq!(test_row_count(&vault), 0);
    vault.write(DbFile::Workspace, insert_test_row).unwrap();
}

// Nghiệm thu P-A01: lỗi nghiệp vụ trả từ closure đọc giữ nguyên mã và chi tiết.
#[test]
fn read_preserves_business_read_only_error() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let error = AppError::new("vault.read_only").with_detail("Vault opened for review");

    let result: Result<(), _> = vault.read(DbFile::Workspace, |_| Err(error.clone()));

    assert_eq!(result, Err(error));
}

// Nghiệm thu P-A01: tệp SQLite có sẵn, ID 0 và chưa có schema được dựng như tệp mới.
#[test]
fn accepts_existing_empty_database() {
    let directory = TempDir::new();
    let path = directory.0.join(DbFile::Workspace.name());
    let conn = Connection::open(&path).unwrap();
    // Tạo sẵn header SQLite để kiểm tệp rỗng có schema trống, kể cả khi tệp có byte.
    conn.execute_batch("VACUUM").unwrap();
    drop(conn);

    let vault = Vault::open(&directory.0).unwrap();
    let (application_id, migration_count): (i32, i64) = vault
        .read(DbFile::Workspace, |conn| {
            let application_id =
                conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
            let migration_count =
                conn.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                    row.get(0)
                })?;
            Ok((application_id, migration_count))
        })
        .unwrap();

    assert_eq!(application_id, DbFile::Workspace.application_id());
    assert_eq!(migration_count, 18);
}

// Nghiệm thu P-A01: tệp ID 0 có schema lạ bị từ chối và giữ nguyên byte.
#[test]
fn rejects_zero_application_id_without_changing_foreign_database() {
    let directory = TempDir::new();
    let path = directory.0.join(DbFile::Workspace.name());
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch("CREATE TABLE unrelated (id INTEGER)")
        .unwrap();
    drop(conn);
    let before = Sha256::digest(fs::read(&path).unwrap());

    let error = Vault::open(&directory.0).err().unwrap();

    assert_eq!(error.code, "io.unreadable");
    assert_eq!(
        error.detail.as_deref(),
        Some("workspace.sqlite3: application_id=0")
    );
    assert_eq!(Sha256::digest(fs::read(path).unwrap()), before);
}

// Nghiệm thu P-A01: tệp có application_id của loại khác bị từ chối.
#[test]
fn rejects_wrong_application_id() {
    let directory = TempDir::new();
    let path = directory.0.join(DbFile::Workspace.name());
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "application_id", DbFile::Journal.application_id())
        .unwrap();
    drop(conn);

    let error = Vault::open(&directory.0).err().unwrap();
    assert_eq!(error.code, "io.unreadable");
    let detail = format!(
        "workspace.sqlite3: application_id={}",
        DbFile::Journal.application_id()
    );
    assert_eq!(error.detail.as_deref(), Some(detail.as_str()));
    let conn = Connection::open(path).unwrap();
    let mode: String = conn
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
}

fn assert_database_schema(
    conn: &Connection,
    file: DbFile,
    table_count: i64,
    migration_count: i64,
) -> Result<(), AppError> {
    let tables: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema
         WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
         AND sql NOT LIKE 'CREATE VIRTUAL%' AND name NOT LIKE 'search_postings_%'",
        [],
        |row| row.get(0),
    )?;
    assert_eq!(tables, table_count, "{file:?}");
    let migrations: (i64, i64) = conn.query_row(
        "SELECT COUNT(*), COUNT(*) FILTER (
             WHERE length(checksum) = 64 AND checksum NOT GLOB '*[^0-9a-f]*'
             AND applied_utc_ms > 0 AND app_version <> ''
         ) FROM schema_migrations",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    assert_eq!(migrations, (migration_count, migration_count), "{file:?}");
    Ok(())
}

// Nghiệm thu P-A01: mở các tệp bản làm việc, kiểm PRAGMA và nạp dữ liệu mẫu.
#[test]
fn creates_workspace_files_and_loads_sample_data() {
    let temp_dir = TempDir::new();
    let directory = temp_dir.0.join("missing").join("workspace");
    let vault = Vault::open(&directory).unwrap();

    for (file, application_id, synchronous, table_count, migration_count) in [
        (DbFile::Workspace, b"LLKW", 2, 170, 18),
        (DbFile::Journal, b"LLKJ", 1, 15, 4),
        (DbFile::Index, b"LLKI", 1, 3, 1),
    ] {
        assert!(directory.join(file.name()).is_file());
        vault
            .read(file, |conn| {
                let integer_pragma = |name| {
                    conn.pragma_query_value(None, name, |row| row.get::<_, i32>(0))
                        .map_err(AppError::from)
                };
                assert_eq!(
                    integer_pragma("application_id")?,
                    i32::from_be_bytes(*application_id)
                );
                assert_eq!(integer_pragma("user_version")?, 1);
                assert_eq!(integer_pragma("foreign_keys")?, 1);
                // Giá trị PRAGMA của SQLite là 2 cho FULL và 1 cho NORMAL.
                assert_eq!(integer_pragma("synchronous")?, synchronous);
                if matches!(file, DbFile::Workspace | DbFile::Journal) {
                    assert_eq!(integer_pragma("trusted_schema")?, 0);
                    assert_eq!(integer_pragma("busy_timeout")?, 5000);
                }
                let wal: String =
                    conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
                assert_eq!(wal, "wal");
                assert_database_schema(conn, file, table_count, migration_count)
            })
            .unwrap();
    }

    for (file, sample) in [
        (DbFile::Workspace, WORKSPACE_SAMPLE),
        (
            DbFile::Journal,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/du_lieu_mau/journal.sql"
            )),
        ),
    ] {
        // Dữ liệu mẫu có BEGIN và COMMIT riêng.
        vault
            .with_connection(file, false, |conn| {
                conn.execute_batch(sample).map_err(AppError::from)
            })
            .unwrap();
        vault
            .read(file, |conn| {
                let has_violation: bool = conn.query_row(
                    "SELECT EXISTS (SELECT 1 FROM pragma_foreign_key_check)",
                    [],
                    |row| row.get(0),
                )?;
                assert!(!has_violation, "{file:?}");
                Ok(())
            })
            .unwrap();
    }

    vault
        .write(DbFile::Index, |tx| {
            tx.execute(
                "INSERT INTO search_postings VALUES ('Résumé writing', 'Resume writing')",
                [],
            )
            .map_err(AppError::from)
        })
        .unwrap();
    let result: String = vault
        .read(DbFile::Index, |conn| {
            conn.query_row(
                "SELECT body FROM search_postings WHERE search_postings MATCH 'resume'",
                [],
                |row| row.get(0),
            )
            .map_err(AppError::from)
        })
        .unwrap();
    assert_eq!(result, "Résumé writing");
}

// Nghiệm thu P-A01: mở lại giữ tên migration, checksum và thời điểm chạy.
#[test]
fn keeps_migration_ledger_on_reopen() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE schema_migrations SET applied_utc_ms = 0 WHERE owner = 'nen' AND seq = 1",
                [],
            )
            .map_err(AppError::from)
        })
        .unwrap();
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let (name, checksum, applied_at): (String, String, i64) = vault
        .read(DbFile::Workspace, |conn| {
            conn.query_row(
                "SELECT name, checksum, applied_utc_ms FROM schema_migrations
                 WHERE owner = 'nen' AND seq = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(AppError::from)
        })
        .unwrap();
    assert_eq!(name, "0001_n1_kho.sql");
    let sql = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql"
    ));
    assert_eq!(
        checksum,
        format!("{:x}", Sha256::digest(sql.replace("\r\n", "\n")))
    );
    assert_eq!(applied_at, 0);
}

// Nghiệm thu P-A01: lỗi migration ở tệp thứ ba chỉ rollback tệp đó.
#[test]
fn resumes_after_third_file_migration_fails() {
    let directory = TempDir::new();
    let index_path = directory.0.join(DbFile::Index.name());
    let index = Connection::open(&index_path).unwrap();
    index.pragma_update(None, "journal_mode", "WAL").unwrap();
    index
        .pragma_update(None, "application_id", DbFile::Index.application_id())
        .unwrap();
    // Bảng có sẵn gây lỗi sau khi migration đã đặt user_version và tạo sổ.
    index
        .execute_batch("CREATE TABLE search_meta (id INTEGER)")
        .unwrap();
    drop(index);

    let error = Vault::open(&directory.0).err().unwrap();
    assert_eq!(error.code, "db.integrity");
    assert!(error.detail.unwrap().contains("0001_n5_tim_kiem.sql"));

    for (file, expected_count) in [(DbFile::Workspace, 18), (DbFile::Journal, 4)] {
        let conn = Connection::open(directory.0.join(file.name())).unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, expected_count, "{file:?}");
        // Đánh dấu các mục đã ghi để kiểm lần mở sau giữ nguyên sổ.
        conn.execute("UPDATE schema_migrations SET applied_utc_ms = 0", [])
            .unwrap();
    }
    assert!(!directory.0.join(DbFile::Usage.name()).exists());
    assert!(!directory.0.join(DbFile::Diagnostics.name()).exists());

    let index = Connection::open(index_path).unwrap();
    let user_version: i64 = index
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(user_version, 0);
    let has_ledger: bool = index
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE name = 'schema_migrations')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!has_ledger);
    index.execute_batch("DROP TABLE search_meta").unwrap();
    drop(index);

    let vault = Vault::open(&directory.0).unwrap();
    for (file, expected_count, previous_count) in [
        (DbFile::Workspace, 18, 18),
        (DbFile::Journal, 4, 4),
        (DbFile::Index, 1, 0),
    ] {
        let counts: (i64, i64) = vault
            .read(file, |conn| {
                Ok(conn.query_row(
                    "SELECT COUNT(*), SUM(applied_utc_ms = 0) FROM schema_migrations",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?)
            })
            .unwrap();
        assert_eq!(counts, (expected_count, previous_count), "{file:?}");
    }
}
