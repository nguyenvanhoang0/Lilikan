use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use rusqlite::Transaction;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::*;

mod assets;
mod breakpoint_build;
mod concurrency;
mod core_events;
pub(in crate::foundation) mod index_check;
mod injected_clock;
mod interruption;
mod jobs;
mod machine;
mod migrations;
mod object_lifecycle;
mod opening;
pub(super) mod reopen;
mod workspace_marks;

pub(super) use workspace_marks::durability::{after_workspace_commit, before_workspace_commit};

const WORKSPACE_SAMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
));

// Đếm mọi tệp migration của journal: sáu của dãy nen (P-C31 thêm 0006), năm của M8.
const JOURNAL_MIGRATION_COUNT: i64 = 12;

// P-B87 thêm index/0002, P-G16 thêm index/0003.
const INDEX_MIGRATION_COUNT: i64 = 3;

// Đối chiếu sổ với tệp SQL trên đĩa thay vì lấy số đếm từ bộ chạy migration.
static WORKSPACE_MIGRATIONS: LazyLock<Vec<(String, i64, String)>> = LazyLock::new(|| {
    let root = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/workspace"
    ));
    let mut migrations = Vec::new();
    for directory in fs::read_dir(root).unwrap() {
        let directory = directory.unwrap();
        if !directory.file_type().unwrap().is_dir() {
            continue;
        }
        let owner = directory.file_name().into_string().unwrap();
        for file in fs::read_dir(directory.path()).unwrap() {
            let file = file.unwrap();
            if file
                .path()
                .extension()
                .is_some_and(|extension| extension == "sql")
            {
                let name = file.file_name().into_string().unwrap();
                let seq = name.split_once('_').unwrap().0.parse().unwrap();
                migrations.push((owner.clone(), seq, name));
            }
        }
    }
    migrations.sort_unstable();
    migrations
});

fn assert_workspace_migrations(conn: &Connection) -> Result<(), AppError> {
    let mut statement =
        conn.prepare("SELECT owner, seq, name FROM schema_migrations ORDER BY owner, seq, name")?;
    let applied: Vec<(String, i64, String)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(
        applied, *WORKSPACE_MIGRATIONS,
        "Workspace schema_migrations"
    );
    Ok(())
}

fn load_workspace_sample(vault: &Vault) -> Result<(), AppError> {
    // Dữ liệu mẫu có giao dịch riêng.
    vault.with_connection(DbFile::Workspace, false, |conn| {
        conn.execute_batch(WORKSPACE_SAMPLE).map_err(AppError::from)
    })
}

struct TempDir(PathBuf, #[allow(dead_code)] template::RealOpen);

impl TempDir {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4()));
        fs::create_dir(&directory).unwrap();
        Self(directory, template::RealOpen::enter())
    }

    /// Thư mục có sẵn kho chép từ khuôn (P-C52), cho ca không kiểm lượt dựng, sổ hay migration.
    fn with_vault() -> Self {
        let directory = Self::new();
        template::copy_into(&directory.0);
        directory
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

// Nghiệm thu P-C06: bản SQLite mà lõi liên kết có bản vá đặt lại WAL (17 §5.2).
#[test]
fn bundled_sqlite_includes_the_wal_reset_fix() {
    let version = rusqlite::version();
    let components: Vec<u32> = version
        .split('.')
        .map(|part| part.parse().unwrap())
        .collect();
    assert!(
        components.len() == 3 && components.as_slice() >= &[3, 51, 3],
        "Expected SQLite 3.51.3 or newer, got {version}"
    );
}

// Nghiệm thu P-C55 ca 1, 2: SQLite đang chạy được dựng bằng đúng cờ ở `.cargo/config.toml`. Đỏ khi
// `LIBSQLITE3_FLAGS` đặt sẵn ở máy đè mất cờ đó.
#[test]
fn bundled_sqlite_skips_shared_memory_accounting() {
    let conn = Connection::open_in_memory().unwrap();
    let options: Vec<String> = conn
        .prepare("PRAGMA compile_options")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let has = |option: &str| options.iter().any(|found| found == option);
    assert!(has("DEFAULT_MEMSTATUS=0"), "{options:?}");
    assert!(!has("ENABLE_MEMORY_MANAGEMENT"), "{options:?}");
    // Các cờ lõi đang dựa vào vẫn còn.
    for kept in [
        "DEFAULT_FOREIGN_KEYS",
        "ENABLE_API_ARMOR",
        "ENABLE_FTS5",
        "ENABLE_STAT4",
        "THREADSAFE=1",
    ] {
        assert!(has(kept), "missing {kept} in {options:?}");
    }
}

// Nghiệm thu P-C55 ca 5, 6: hết lượt thử khóa WAL là kho bận, thử lại được, không phải kho hỏng; các lỗi
// SQLite khác giữ mã cũ.
#[test]
fn sqlite_failures_map_to_their_codes() {
    for (sqlite, code, retry, corrupt) in [
        (ffi::SQLITE_PROTOCOL, "db.busy", true, false),
        (ffi::SQLITE_BUSY, "db.busy", true, false),
        (ffi::SQLITE_LOCKED, "db.busy", true, false),
        (ffi::SQLITE_FULL, "db.disk_full", true, false),
        (ffi::SQLITE_PERM, "io.permission", false, false),
        (ffi::SQLITE_READONLY, "vault.read_only", false, false),
        (ffi::SQLITE_CANTOPEN, "io.unreadable", false, false),
        (ffi::SQLITE_CORRUPT, "io.unreadable", false, true),
        (ffi::SQLITE_NOTADB, "io.unreadable", false, true),
        (ffi::SQLITE_CONSTRAINT, "db.integrity", false, false),
        (ffi::SQLITE_IOERR, "db.integrity", false, false),
    ] {
        SQLITE_CORRUPTION.set(None);
        let failure = rusqlite::Error::SqliteFailure(ffi::Error::new(sqlite), None);
        let error = AppError::from(failure);
        assert_eq!(
            (error.code.as_str(), error.retry),
            (code, retry),
            "SQLite {sqlite}"
        );
        assert_eq!(
            SQLITE_CORRUPTION.take().is_some(),
            corrupt,
            "SQLite {sqlite}"
        );
    }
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
    vault
        .read(DbFile::Workspace, |conn| {
            let application_id: i32 =
                conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
            assert_eq!(application_id, DbFile::Workspace.application_id());
            assert_workspace_migrations(conn)
        })
        .unwrap();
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

fn database_tables(conn: &Connection) -> Result<Vec<String>, AppError> {
    let mut statement = conn.prepare(
        "SELECT name FROM sqlite_schema
         WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
         AND sql NOT LIKE 'CREATE VIRTUAL%' AND name NOT LIKE 'search_postings_%'
         ORDER BY name",
    )?;
    let tables = statement
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(tables)
}

fn assert_database_schema(
    conn: &Connection,
    file: DbFile,
    table_count: i64,
    migration_count: i64,
) -> Result<(), AppError> {
    assert_eq!(database_tables(conn)?.len() as i64, table_count, "{file:?}");
    assert_migration_metadata(conn, file, migration_count)
}

fn assert_workspace_schema(conn: &Connection) -> Result<(), AppError> {
    let catalog: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/so_chu_so_huu.toml"
    )))
    .unwrap();
    let mut expected_tables: Vec<_> = catalog["workspace"]
        .as_table()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    expected_tables.sort_unstable();
    assert_eq!(database_tables(conn)?, expected_tables, "Workspace tables");
    assert_workspace_migrations(conn)?;
    assert_migration_metadata(conn, DbFile::Workspace, WORKSPACE_MIGRATIONS.len() as i64)
}

fn assert_migration_metadata(
    conn: &Connection,
    file: DbFile,
    migration_count: i64,
) -> Result<(), AppError> {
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

    for (file, application_id, synchronous) in [
        (DbFile::Workspace, b"LLKW", 2),
        (DbFile::Journal, b"LLKJ", 1),
        (DbFile::Index, b"LLKI", 1),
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
                match file {
                    DbFile::Workspace => assert_workspace_schema(conn),
                    DbFile::Journal => {
                        // P-C20 thêm bảng tổng phiên theo phạm vi, P-C32 thêm hai bảng của hồ sơ Wiki.
                        assert_database_schema(conn, file, 19 + 1, JOURNAL_MIGRATION_COUNT)
                    }
                    DbFile::Index => assert_database_schema(conn, file, 3, INDEX_MIGRATION_COUNT),
                    _ => unreachable!("Only the vault databases are checked here"),
                }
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

    for file in [DbFile::Workspace, DbFile::Journal] {
        let conn = Connection::open(directory.0.join(file.name())).unwrap();
        if file == DbFile::Workspace {
            assert_workspace_migrations(&conn).unwrap();
        } else {
            let count: i64 = conn
                .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(count, JOURNAL_MIGRATION_COUNT, "{file:?}");
        }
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
    let workspace_count = WORKSPACE_MIGRATIONS.len() as i64;
    for (file, expected_count, previous_count) in [
        (DbFile::Workspace, workspace_count, workspace_count),
        (
            DbFile::Journal,
            JOURNAL_MIGRATION_COUNT,
            JOURNAL_MIGRATION_COUNT,
        ),
        (DbFile::Index, INDEX_MIGRATION_COUNT, 0),
    ] {
        let counts: (i64, i64) = vault
            .read(file, |conn| {
                if file == DbFile::Workspace {
                    assert_workspace_migrations(conn)?;
                }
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
