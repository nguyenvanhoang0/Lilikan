use std::fs;
use std::path::PathBuf;

use rusqlite::Transaction;
use uuid::Uuid;

use super::*;

struct ThuMucThu(PathBuf);

impl ThuMucThu {
    fn moi() -> Self {
        let thu_muc = std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4()));
        fs::create_dir(&thu_muc).unwrap();
        Self(thu_muc)
    }
}

impl Drop for ThuMucThu {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const THEM_DONG: &str = "INSERT INTO usage_feature_daily
    (day, feature_key, entry_key, opened, used_ok) VALUES ('2026-12-03', 'lib.core', 'cmd', 1, 0)";

fn them_dong(tx: &Transaction<'_>) -> Result<(), AppError> {
    tx.execute(THEM_DONG, [])?;
    Ok(())
}

fn dem_dong_usage(kho: &Kho) -> i64 {
    kho.doc(Tep::Usage, |conn| {
        conn.query_row("SELECT COUNT(*) FROM usage_feature_daily", [], |row| {
            row.get(0)
        })
        .map_err(AppError::from)
    })
    .unwrap()
}

#[test]
fn ghi_commit_chi_khi_ok() {
    let thu_muc = ThuMucThu::moi();
    let kho = Kho::mo(&thu_muc.0).unwrap();

    let loi = AppError::new("input.invalid");
    let ket_qua: Result<(), _> = kho.ghi(Tep::Usage, |tx| {
        them_dong(tx)?;
        Err(loi.clone())
    });
    assert_eq!(ket_qua, Err(loi));
    assert_eq!(dem_dong_usage(&kho), 0);

    let panic = catch_unwind(AssertUnwindSafe(|| {
        let _: Result<(), _> = kho.ghi(Tep::Usage, |tx| {
            them_dong(tx)?;
            panic!("thử rollback");
        });
    }));
    assert!(panic.is_err());
    assert_eq!(dem_dong_usage(&kho), 0);

    kho.ghi(Tep::Usage, them_dong).unwrap();
    assert_eq!(dem_dong_usage(&kho), 1);
}

#[test]
fn doc_chan_ghi() {
    let thu_muc = ThuMucThu::moi();
    let kho = Kho::mo(&thu_muc.0).unwrap();

    let loi = kho
        .doc(Tep::Usage, |conn| {
            conn.execute(THEM_DONG, []).map_err(AppError::from)
        })
        .unwrap_err();
    assert_eq!(loi.code, "vault.read_only");
    assert_eq!(dem_dong_usage(&kho), 0);
    kho.ghi(Tep::Usage, them_dong).unwrap();
}

#[test]
fn tu_choi_tep_co_application_id_khac() {
    let thu_muc = ThuMucThu::moi();
    let duong_dan = thu_muc.0.join(Tep::Workspace.ten());
    let conn = Connection::open(&duong_dan).unwrap();
    conn.pragma_update(None, "application_id", Tep::Journal.application_id())
        .unwrap();
    drop(conn);

    let loi = Kho::mo(&thu_muc.0).err().unwrap();
    assert_eq!(loi.code, "io.unreadable");
    let conn = Connection::open(duong_dan).unwrap();
    let che_do: String = conn
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    assert_eq!(che_do, "delete");
}

#[test]
fn dung_nam_tep_va_nap_du_lieu_mau() {
    let thu_muc = ThuMucThu::moi();
    let kho = Kho::mo(&thu_muc.0).unwrap();

    for (tep, application_id, so_bang, so_migration) in [
        (Tep::Workspace, b"LLKW", 168, 16),
        (Tep::Journal, b"LLKJ", 14, 2),
        (Tep::Index, b"LLKI", 3, 1),
        (Tep::Usage, b"LLKU", 5, 1),
        (Tep::Diagnostics, b"LLKD", 3, 1),
    ] {
        assert!(thu_muc.0.join(tep.ten()).is_file());
        kho.doc(tep, |conn| {
            let so_nguyen = |ten| {
                conn.pragma_query_value(None, ten, |row| row.get::<_, i32>(0))
                    .map_err(AppError::from)
            };
            assert_eq!(
                so_nguyen("application_id")?,
                i32::from_be_bytes(*application_id)
            );
            assert_eq!(so_nguyen("user_version")?, 1);
            assert_eq!(so_nguyen("foreign_keys")?, 1);
            assert_eq!(so_nguyen("synchronous")?, 2); // SQLite: FULL.
            if matches!(tep, Tep::Workspace | Tep::Journal) {
                assert_eq!(so_nguyen("trusted_schema")?, 0);
                assert_eq!(so_nguyen("busy_timeout")?, 5000);
            }
            let wal: String = conn.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
            assert_eq!(wal, "wal");
            let dem = |sql| {
                conn.query_row(sql, [], |row| row.get::<_, i64>(0))
                    .map_err(AppError::from)
            };
            assert_eq!(
                dem("SELECT COUNT(*) FROM sqlite_schema
                     WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
                     AND sql NOT LIKE 'CREATE VIRTUAL%' AND name NOT LIKE 'search_postings_%'")?,
                so_bang,
                "{tep:?}"
            );
            assert_eq!(
                dem("SELECT COUNT(*) FROM schema_migrations
                     WHERE length(checksum) = 64 AND checksum NOT GLOB '*[^0-9a-f]*'
                     AND applied_utc_ms > 0 AND app_version <> ''")?,
                so_migration,
                "{tep:?}"
            );
            Ok(())
        })
        .unwrap();
    }

    for (tep, mau) in [
        (
            Tep::Workspace,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
            )),
        ),
        (
            Tep::Journal,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/du_lieu_mau/journal.sql"
            )),
        ),
    ] {
        // Dữ liệu mẫu có BEGIN và COMMIT riêng.
        kho.voi_ket_noi(tep, |conn| {
            conn.pragma_update(None, "query_only", false)?;
            conn.execute_batch(mau).map_err(AppError::from)
        })
        .unwrap();
        kho.doc(tep, |conn| {
            let co_loi: bool = conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM pragma_foreign_key_check)",
                [],
                |row| row.get(0),
            )?;
            assert!(!co_loi, "{tep:?}");
            Ok(())
        })
        .unwrap();
    }

    kho.ghi(Tep::Index, |tx| {
        tx.execute(
            "INSERT INTO search_postings VALUES ('Viết tiếp', 'Viet tiep')",
            [],
        )
        .map_err(AppError::from)
    })
    .unwrap();
    let ket_qua: String = kho
        .doc(Tep::Index, |conn| {
            conn.query_row(
                "SELECT body FROM search_postings WHERE search_postings MATCH 'viet'",
                [],
                |row| row.get(0),
            )
            .map_err(AppError::from)
        })
        .unwrap();
    assert_eq!(ket_qua, "Viết tiếp");
}

#[test]
fn mo_lai_giu_nguyen_so_migration() {
    use sha2::{Digest, Sha256};

    let thu_muc = ThuMucThu::moi();
    let kho = Kho::mo(&thu_muc.0).unwrap();
    kho.ghi(Tep::Workspace, |tx| {
        tx.execute(
            "UPDATE schema_migrations SET applied_utc_ms = 0 WHERE owner = 'nen' AND seq = 1",
            [],
        )
        .map_err(AppError::from)
    })
    .unwrap();
    drop(kho);

    let kho = Kho::mo(&thu_muc.0).unwrap();
    let (ten, checksum, da_chay): (String, String, i64) = kho
        .doc(Tep::Workspace, |conn| {
            conn.query_row(
                "SELECT name, checksum, applied_utc_ms FROM schema_migrations
                 WHERE owner = 'nen' AND seq = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(AppError::from)
        })
        .unwrap();
    assert_eq!(ten, "0001_n1_kho.sql");
    let sql = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql"
    ));
    assert_eq!(
        checksum,
        format!("{:x}", Sha256::digest(sql.replace("\r\n", "\n")))
    );
    assert_eq!(da_chay, 0);
}
