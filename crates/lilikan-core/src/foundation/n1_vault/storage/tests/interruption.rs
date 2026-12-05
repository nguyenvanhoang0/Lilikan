use std::path::PathBuf;
use std::process::{self, Command};
use std::{env, fs};

use rusqlite::{Connection, TransactionBehavior};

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
            assert_eq!(migration_count, 16);
            Ok(())
        })
        .unwrap();
}
