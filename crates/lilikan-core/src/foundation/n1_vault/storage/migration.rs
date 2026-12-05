//! Chạy các dãy migration và ghi sổ của từng tệp SQLite.

use include_dir::{Dir, include_dir};
use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use super::{DbFile, validate_file};
use crate::common::error::AppError;

static WORKSPACE: Dir<'_> =
    include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/workspace");
static JOURNAL: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/journal");
static INDEX: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/index");
static USAGE: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/usage");
static DIAGNOSTICS: Dir<'_> =
    include_dir!("$CARGO_MANIFEST_DIR/../../docs/phat-trien/sqlite/diagnostics");

fn directories(file: DbFile) -> Result<Vec<&'static Dir<'static>>, AppError> {
    let directory = |root: &'static Dir<'static>, name: &str| {
        root.get_dir(name).ok_or_else(|| {
            AppError::new("internal.bug").with_detail(format!(
                "{}: missing migration directory {name}",
                file.name()
            ))
        })
    };
    // Thứ tự giống kiem_tra.py::TEP.
    Ok(match file {
        DbFile::Workspace => {
            let mut modules: Vec<_> = WORKSPACE
                .dirs()
                .filter(|dir| {
                    dir.path()
                        .to_str()
                        .is_some_and(|name| name.starts_with('m'))
                })
                .collect();
            modules.sort_unstable_by_key(|dir| dir.path());
            let mut directories = vec![directory(&WORKSPACE, "nen")?];
            directories.extend(modules);
            directories
        }
        DbFile::Journal => vec![
            directory(&JOURNAL, "nen")?,
            directory(&JOURNAL, "m08_journey")?,
        ],
        DbFile::Index => vec![&INDEX],
        DbFile::Usage => vec![&USAGE],
        DbFile::Diagnostics => vec![&DIAGNOSTICS],
    })
}

pub(super) fn apply(conn: &mut Connection, file: DbFile) -> Result<(), AppError> {
    // Khóa ghi trước khi đọc sổ để hai lần mở kho đồng thời không chạy trùng.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    validate_file(&tx, file)?;
    let mut has_ledger: bool = tx.query_row(
        "SELECT EXISTS (
                SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'schema_migrations'
            )",
        [],
        |row| row.get(0),
    )?;

    for directory in directories(file)? {
        let owner = directory
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("nen");
        let mut files: Vec<_> = directory
            .files()
            .filter(|file| {
                file.path()
                    .extension()
                    .is_some_and(|extension| extension == "sql")
            })
            .collect();
        files.sort_unstable_by_key(|file| file.path());

        for migration_file in files {
            let path = migration_file.path();
            let invalid_migration = || {
                AppError::new("internal.bug")
                    .with_detail(format!("Invalid migration: {}", path.display()))
            };
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(invalid_migration)?;
            let seq: i64 = name
                .split_once('_')
                .and_then(|(number, _)| number.parse().ok())
                .ok_or_else(invalid_migration)?;

            if has_ledger
                && tx.query_row(
                    "SELECT EXISTS (SELECT 1 FROM schema_migrations WHERE owner = ?1 AND seq = ?2)",
                    params![owner, seq],
                    |row| row.get(0),
                )?
            {
                continue;
            }

            let sql = migration_file
                .contents_utf8()
                .ok_or_else(invalid_migration)?;
            // Python đọc SQL ở chế độ văn bản. Cùng migration phải có cùng SHA-256
            // khi checkout dùng CRLF hoặc LF.
            let checksum = format!("{:x}", Sha256::digest(sql.replace("\r\n", "\n")));
            tx.execute_batch(sql).map_err(|error| {
                let mut error = AppError::from(error);
                error.detail = Some(format!(
                    "{}: {}",
                    path.display(),
                    error.detail.as_deref().unwrap_or_default()
                ));
                error
            })?;
            tx.execute(
                "INSERT INTO schema_migrations (owner, seq, name, checksum, app_version, applied_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, CAST(ROUND(unixepoch('subsec') * 1000) AS INTEGER))",
                params![owner, seq, name, checksum, env!("CARGO_PKG_VERSION")],
            )
            ?;
            has_ledger = true;
        }
    }
    tx.commit().map_err(AppError::from)
}
