use std::path::PathBuf;
use std::process::{self, Command};
use std::{env, fs};

use rusqlite::{Connection, TransactionBehavior};
use sha2::{Digest, Sha256};

use super::{DbFile, TempDir, Vault};

// Nghiệm thu P-A01: mở lại sau khi tiến trình dừng giữa migration đầu trong WAL.
#[test]
fn reopens_after_interrupted_first_migration() {
    const CHILD_DIRECTORY: &str = "LILIKAN_TEST_INTERRUPTED_MIGRATION_DIRECTORY";
    const INTERRUPTED_EXIT_CODE: i32 = 73;
    const WAL_HEADER_SIZE: u64 = 32;

    if let Some(directory) = env::var_os(CHILD_DIRECTORY) {
        let mut conn =
            Connection::open(PathBuf::from(directory).join(DbFile::Workspace.name())).unwrap();
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        tx.execute_batch(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql"
        )))
        .unwrap();
        // Đẩy trang chưa commit vào WAL rồi thoát để SQLite không đóng kết nối.
        tx.cache_flush().unwrap();
        process::exit(INTERRUPTED_EXIT_CODE);
    }

    let directory = TempDir::new();
    let (_, test_module) = module_path!().split_once("::").unwrap();
    let test_name = format!("{test_module}::reopens_after_interrupted_first_migration");
    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", &test_name])
        .env(CHILD_DIRECTORY, &directory.0)
        .output()
        .unwrap();
    assert_eq!(
        child.status.code(),
        Some(INTERRUPTED_EXIT_CODE),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
    let wal = directory
        .0
        .join(format!("{}-wal", DbFile::Workspace.name()));
    assert!(fs::metadata(wal).unwrap().len() > WAL_HEADER_SIZE);

    let vault = Vault::open(&directory.0).unwrap();
    vault
        .read(DbFile::Workspace, |conn| {
            let application_id: i32 =
                conn.pragma_query_value(None, "application_id", |row| row.get(0))?;
            let migration_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                    row.get(0)
                })?;
            assert_eq!(application_id, DbFile::Workspace.application_id());
            assert_eq!(migration_count, 17);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A11: từ chối tệp DELETE có giao dịch dở, giữ nguyên cả tệp và journal.
#[test]
fn rejects_delete_database_without_recovering_hot_journal() {
    const CHILD_DIRECTORY: &str = "LILIKAN_TEST_INTERRUPTED_DELETE_DIRECTORY";
    const INTERRUPTED_EXIT_CODE: i32 = 73;
    const JOURNAL_MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
    let file = DbFile::Workspace;

    if let Some(directory) = env::var_os(CHILD_DIRECTORY) {
        let mut conn = Connection::open(PathBuf::from(directory).join(file.name())).unwrap();
        conn.pragma_update(None, "journal_mode", "DELETE").unwrap();
        conn.pragma_update(None, "synchronous", "FULL").unwrap();
        conn.pragma_update(None, "application_id", file.application_id())
            .unwrap();
        conn.execute_batch(
            "CREATE TABLE test_rows (value INTEGER); INSERT INTO test_rows VALUES (1)",
        )
        .unwrap();

        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        tx.execute("UPDATE test_rows SET value = 2", []).unwrap();
        // Ghi trang chưa commit ra tệp để lần mở sau thực sự cần phục hồi journal.
        tx.cache_flush().unwrap();
        process::exit(INTERRUPTED_EXIT_CODE);
    }

    let directory = TempDir::new();
    let (_, test_module) = module_path!().split_once("::").unwrap();
    let test_name =
        format!("{test_module}::rejects_delete_database_without_recovering_hot_journal");
    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", &test_name])
        .env(CHILD_DIRECTORY, &directory.0)
        .output()
        .unwrap();
    assert_eq!(
        child.status.code(),
        Some(INTERRUPTED_EXIT_CODE),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
    let path = directory.0.join(file.name());
    let journal = directory.0.join(format!("{}-journal", file.name()));
    let journal_bytes = fs::read(&journal).unwrap();
    assert!(journal_bytes.starts_with(&JOURNAL_MAGIC));
    let db_hash = Sha256::digest(fs::read(&path).unwrap());
    let journal_hash = Sha256::digest(journal_bytes);

    let result = Vault::open(&directory.0);

    assert_eq!(Sha256::digest(fs::read(path).unwrap()), db_hash);
    assert_eq!(Sha256::digest(fs::read(journal).unwrap()), journal_hash);
    assert_eq!(
        result.err().map(|error| error.code).as_deref(),
        Some("io.unreadable")
    );
}

// Nghiệm thu P-A11: tệp DELETE có ID đúng vẫn bị từ chối dù không cần phục hồi.
#[test]
fn rejects_delete_database_with_matching_application_id() {
    let directory = TempDir::new();
    let file = DbFile::Workspace;
    let path = directory.0.join(file.name());
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "journal_mode", "DELETE").unwrap();
    conn.pragma_update(None, "application_id", file.application_id())
        .unwrap();
    drop(conn);
    let db_hash = Sha256::digest(fs::read(&path).unwrap());

    let result = Vault::open(&directory.0);

    assert_eq!(
        result.err().map(|error| error.code).as_deref(),
        Some("io.unreadable")
    );
    assert_eq!(Sha256::digest(fs::read(path).unwrap()), db_hash);
}
