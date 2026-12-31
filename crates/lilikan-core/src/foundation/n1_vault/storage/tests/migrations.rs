use rusqlite::params;
use sha2::{Digest, Sha256};

use super::{DbFile, TempDir, Vault};

// Nghiệm thu P-C13 ca 8 kề: SQLite tự trả FULL khi đã chạm giới hạn trang.
#[test]
fn p_c13_sqlite_full_in_candidate_keeps_published_file() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let path = directory.0.join(DbFile::Index.name());
    let original = std::fs::read(&path).unwrap();
    let result = vault.stage_index(|candidate| {
        candidate.execute("CREATE TABLE fixture_full (data BLOB)", [])?;
        let pages: i64 = candidate.pragma_query_value(None, "page_count", |row| row.get(0))?;
        candidate.pragma_update(None, "max_page_count", pages)?;
        let failure = candidate
            .execute("INSERT INTO fixture_full VALUES (zeroblob(65536))", [])
            .unwrap_err();
        assert_eq!(
            failure.sqlite_error_code(),
            Some(rusqlite::ErrorCode::DiskFull)
        );
        Err::<(), _>(failure.into())
    });
    assert_eq!(result.err().unwrap().code, "db.disk_full");
    assert_eq!(std::fs::read(path).unwrap(), original);
    assert!(directory.0.read_dir().unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".index-rebuild-")
    }));
}

// Nghiệm thu P-A07, MHT-05: mở lỗi giữa chừng không để lại kho dùng chung dở dang.
#[test]
fn retries_open_after_a_later_file_fails_migration_check() {
    let directory = TempDir::new();
    drop(Vault::open(&directory.0).unwrap());

    let path = directory.0.join(DbFile::Index.name());
    let connection = rusqlite::Connection::open(&path).unwrap();
    let checksum: String = connection
        .query_row(
            "SELECT checksum FROM schema_migrations WHERE seq = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    connection
        .execute(
            "UPDATE schema_migrations SET checksum = '' WHERE seq = 1",
            [],
        )
        .unwrap();
    drop(connection);

    let error = Vault::open(&directory.0).err().unwrap();
    assert_eq!(error.code, "internal.bug");
    assert!(error.detail.unwrap().contains("index.sqlite3"));
    let key = directory.0.canonicalize().unwrap();
    let live_slot = super::super::OPEN_VAULTS
        .lock()
        .unwrap()
        .get(&key)
        .and_then(std::sync::Weak::upgrade);
    assert!(live_slot.is_none());

    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute(
            "UPDATE schema_migrations SET checksum = ?1 WHERE seq = 1",
            [&checksum],
        )
        .unwrap();
    drop(connection);

    let reopened = Vault::open(&directory.0).unwrap();
    let updated = reopened
        .write(DbFile::Index, |tx| {
            Ok(tx.execute("UPDATE schema_migrations SET applied_utc_ms = 0", [])?)
        })
        .unwrap();
    assert_eq!(updated as i64, super::INDEX_MIGRATION_COUNT);
}

// Nghiệm thu P-A07: checksum từ bản dựng có migration bị sửa khiến lần mở sau thất bại.
#[test]
fn rejects_checksum_from_modified_migration() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let sql = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql"
    ));
    // Giả lập sổ của bản dựng từng chạy cùng migration với nội dung khác.
    let modified_sql = format!("{sql}\n-- Kiểm checksum.");
    let checksum = format!("{:x}", Sha256::digest(modified_sql.replace("\r\n", "\n")));
    vault
        .write(DbFile::Workspace, |tx| {
            let changed = tx.execute(
                "UPDATE schema_migrations SET checksum = ?1 WHERE owner = 'nen' AND seq = 1",
                params![checksum],
            )?;
            assert_eq!(changed, 1);
            Ok(())
        })
        .unwrap();
    drop(vault);

    let error = Vault::open(&directory.0).err().unwrap();
    assert_eq!(error.code, "internal.bug");
    assert!(error.detail.unwrap().contains("0001_n1_kho.sql"));
}

// Nghiệm thu P-A07: từ chối migration lạ trước khi chạy tệp còn thiếu trong sổ.
#[test]
fn rejects_unknown_migration_before_applying_pending_migrations() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    vault
        .write(DbFile::Index, |tx| {
            let changed = tx.execute(
                "INSERT INTO schema_migrations
                    (owner, seq, name, checksum, app_version, applied_utc_ms)
                 SELECT owner, seq + 100, 'future.sql', checksum, app_version, applied_utc_ms
                 FROM schema_migrations WHERE seq = 1",
                [],
            )?;
            assert_eq!(changed, 1);
            tx.execute(
                "DELETE FROM schema_migrations WHERE name <> 'future.sql'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    drop(vault);

    let error = Vault::open(&directory.0).err().unwrap();
    assert_eq!(error.code, "vault.format_newer");
    assert!(error.detail.unwrap().contains("index.sqlite3"));
}

// Nghiệm thu P-A07, Q4: checksum sai có ưu tiên cao hơn migration lạ.
#[test]
fn prefers_checksum_mismatch_to_unknown_migration() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    vault
        .write(DbFile::Index, |tx| {
            // Đặt dòng lạ trước để ca này bắt được cách trả lỗi theo dòng gặp đầu tiên.
            let changed = tx.execute(
                "INSERT INTO schema_migrations
                    (rowid, owner, seq, name, checksum, app_version, applied_utc_ms)
                 SELECT -1, owner, seq + 100, 'future.sql', checksum, app_version, applied_utc_ms
                 FROM schema_migrations WHERE seq = 1",
                [],
            )?;
            assert_eq!(changed, 1);
            tx.execute(
                "UPDATE schema_migrations SET checksum = '' WHERE rowid > 0",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    drop(vault);

    let error = Vault::open(&directory.0).err().unwrap();
    assert_eq!(error.code, "internal.bug");
    assert!(error.detail.unwrap().contains("0001_n5_tim_kiem.sql"));
}
