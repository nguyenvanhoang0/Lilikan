use include_dir::{Dir, include_dir};
use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use super::{Tep, kiem_tep};
use crate::chung::loi::AppError;

static WORKSPACE: Dir<'_> =
    include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/workspace");
static JOURNAL: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/journal");
static INDEX: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/index");
static USAGE: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/usage");
static DIAGNOSTICS: Dir<'_> =
    include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/diagnostics");

fn day(tep: Tep) -> Result<Vec<&'static Dir<'static>>, AppError> {
    let thu_muc = |goc: &'static Dir<'static>, ten: &str| {
        goc.get_dir(ten).ok_or_else(|| {
            AppError::new("internal.bug")
                .voi_chi_tiet(format!("{}: thiếu dãy migration {ten}", tep.ten()))
        })
    };
    // Thứ tự giống kiem_tra.py::TEP.
    Ok(match tep {
        Tep::Workspace => {
            let mut mo_dun: Vec<_> = WORKSPACE
                .dirs()
                .filter(|dir| dir.path().to_str().is_some_and(|ten| ten.starts_with('m')))
                .collect();
            mo_dun.sort_unstable_by_key(|dir| dir.path());
            let mut day = vec![thu_muc(&WORKSPACE, "nen")?];
            day.extend(mo_dun);
            day
        }
        Tep::Journal => vec![thu_muc(&JOURNAL, "nen")?, thu_muc(&JOURNAL, "m08_journey")?],
        Tep::Index => vec![&INDEX],
        Tep::Usage => vec![&USAGE],
        Tep::Diagnostics => vec![&DIAGNOSTICS],
    })
}

pub(super) fn chay(conn: &mut Connection, tep: Tep) -> Result<(), AppError> {
    // Khóa ghi trước khi đọc sổ để hai lần mở kho đồng thời không chạy trùng.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    kiem_tep(&tx, tep)?;
    let mut co_so: bool = tx.query_row(
        "SELECT EXISTS (
                SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'schema_migrations'
            )",
        [],
        |row| row.get(0),
    )?;

    for thu_muc in day(tep)? {
        let chu = thu_muc
            .path()
            .file_name()
            .and_then(|ten| ten.to_str())
            .unwrap_or("nen");
        let mut ds_tep: Vec<_> = thu_muc
            .files()
            .filter(|tep| tep.path().extension().is_some_and(|duoi| duoi == "sql"))
            .collect();
        ds_tep.sort_unstable_by_key(|tep| tep.path());

        for tep_sql in ds_tep {
            let duong_dan = tep_sql.path();
            let loi_ddl = || {
                AppError::new("internal.bug")
                    .voi_chi_tiet(format!("Migration không hợp lệ: {}", duong_dan.display()))
            };
            let ten = duong_dan
                .file_name()
                .and_then(|ten| ten.to_str())
                .ok_or_else(loi_ddl)?;
            let seq: i64 = ten
                .split_once('_')
                .and_then(|(so, _)| so.parse().ok())
                .ok_or_else(loi_ddl)?;

            if co_so
                && tx.query_row(
                    "SELECT EXISTS (SELECT 1 FROM schema_migrations WHERE owner = ?1 AND seq = ?2)",
                    params![chu, seq],
                    |row| row.get(0),
                )?
            {
                continue;
            }

            let sql = tep_sql.contents_utf8().ok_or_else(loi_ddl)?;
            // Python đọc SQL ở chế độ văn bản. Cùng migration phải có cùng SHA-256
            // khi checkout dùng CRLF hoặc LF.
            let checksum = format!("{:x}", Sha256::digest(sql.replace("\r\n", "\n")));
            tx.execute_batch(sql).map_err(|loi| {
                let mut loi = AppError::from(loi);
                loi.detail = Some(format!(
                    "{}: {}",
                    duong_dan.display(),
                    loi.detail.as_deref().unwrap_or_default()
                ));
                loi
            })?;
            tx.execute(
                "INSERT INTO schema_migrations (owner, seq, name, checksum, app_version, applied_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, CAST(ROUND(unixepoch('subsec') * 1000) AS INTEGER))",
                params![chu, seq, ten, checksum, env!("CARGO_PKG_VERSION")],
            )
            ?;
            co_so = true;
        }
    }
    tx.commit().map_err(AppError::from)
}
