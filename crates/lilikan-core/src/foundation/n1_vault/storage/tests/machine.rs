use std::fs;

use rusqlite::{Connection, TransactionBehavior};
use sha2::{Digest, Sha256};

use super::{
    DbFile, TempDir, Vault, create_test_write_table, insert_test_row, open_machine_file,
    test_row_count,
};

// Nghiệm thu P-A10: kho bỏ qua cả hai tệp theo máy, kể cả tệp cũ còn trong thư mục.
#[test]
fn vault_ignores_machine_files() {
    let directory = TempDir::new();
    drop(Vault::open(&directory.0).unwrap());

    let files = [DbFile::Diagnostics, DbFile::Usage];
    for file in files {
        let path = directory.0.join(file.name());
        assert!(!path.exists());
        fs::write(path, b"corrupt").unwrap();
    }

    let vault = Vault::open(&directory.0).unwrap();
    for file in files {
        assert_eq!(
            vault.read(file, |_| Ok(())).unwrap_err().code,
            "internal.bug"
        );
        assert_eq!(
            vault.write(file, |_| Ok(())).unwrap_err().code,
            "internal.bug"
        );
        assert_eq!(fs::read(directory.0.join(file.name())).unwrap(), b"corrupt");
    }
}

// Nghiệm thu P-A10, MHT-02: mở tệp thiếu, rỗng hoặc bị ngắt trước migration đầu.
#[test]
fn machine_files_migrate_with_the_required_pragmas() {
    let directory = TempDir::new();
    for state in ["missing", "empty", "interrupted"] {
        let app_data = directory.0.join(state);
        if state != "missing" {
            fs::create_dir(&app_data).unwrap();
        }
        for file in [DbFile::Diagnostics, DbFile::Usage] {
            let path = app_data.join(file.name());
            if state == "empty" {
                fs::File::create(&path).unwrap();
            }
            if state == "interrupted" {
                let conn = Connection::open(&path).unwrap();
                conn.pragma_update(None, "journal_mode", "WAL").unwrap();
            }

            let conn = open_machine_file(&app_data, file).unwrap();
            let integer_pragma = |name| {
                conn.pragma_query_value(None, name, |row| row.get::<_, i32>(0))
                    .unwrap()
            };
            assert_eq!(integer_pragma("application_id"), file.application_id());
            assert_eq!(integer_pragma("user_version"), 1);
            assert_eq!(integer_pragma("foreign_keys"), 1);
            assert_eq!(integer_pragma("synchronous"), 1);
            assert_eq!(
                conn.pragma_query_value(None, "journal_mode", |row| row.get::<_, String>(0))
                    .unwrap(),
                "wal"
            );
            let count: i64 = conn
                .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(count, 1);
        }
    }
}

// Nghiệm thu P-A10, MHT-02: tệp đã có ID đúng nhưng ngoài WAL bị từ chối nguyên trạng.
#[test]
fn rejects_non_wal_machine_file_without_writing() {
    let directory = TempDir::new();
    let file = DbFile::Diagnostics;
    let path = directory.0.join(file.name());
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "application_id", file.application_id())
        .unwrap();
    drop(conn);
    let before = fs::read(&path).unwrap();

    let error = open_machine_file(&directory.0, file).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(fs::read(path).unwrap(), before);
}

// Nghiệm thu P-A10: khóa tệp chẩn đoán chỉ ảnh hưởng lần mở tệp đó.
#[test]
fn keeps_vault_writable_while_diagnostics_is_locked() {
    let directory = TempDir::new();
    let app_data = directory.0.join("app_data");
    let mut conn = open_machine_file(&app_data, DbFile::Diagnostics).unwrap();
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();

    let error = open_machine_file(&app_data, DbFile::Diagnostics).unwrap_err();
    assert_eq!(error.code, "db.busy");
    let vault = Vault::open(directory.0.join("vault")).unwrap();
    create_test_write_table(&vault);
    vault.write(DbFile::Workspace, insert_test_row).unwrap();
    assert_eq!(test_row_count(&vault), 1);
    tx.rollback().unwrap();
    open_machine_file(&app_data, DbFile::Diagnostics).unwrap();
}

// Nghiệm thu P-A10: mở lại tệp theo máy do P-C05 tạo mà giữ nguyên sổ migration.
#[test]
fn accepts_existing_diagnostics_ledger() {
    let directory = TempDir::new();
    let file = DbFile::Diagnostics;
    let path = directory.0.join(file.name());
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    let sql = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/diagnostics/0001_n6_chan_doan.sql"
    ));
    conn.execute_batch(sql).unwrap();
    let checksum = format!("{:x}", Sha256::digest(sql.replace("\r\n", "\n")));
    conn.execute(
        "INSERT INTO schema_migrations VALUES ('diagnostics', 1, '0001_n6_chan_doan.sql', ?1, ?2, 0)",
        rusqlite::params![checksum, env!("CARGO_PKG_VERSION")],
    )
    .unwrap();
    drop(conn);

    let conn = open_machine_file(&directory.0, file).unwrap();
    let rows: (i64, Option<i64>) = conn
        .query_row(
            "SELECT COUNT(*), MAX(applied_utc_ms) FROM schema_migrations",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(rows, (1, Some(0)));
}
