//! Chạy các dãy migration và ghi sổ của từng tệp SQLite.

use std::path::Path;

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

#[cfg(test)]
thread_local! {
    static WORKSPACE_MIGRATION_LIMIT: std::cell::Cell<Option<(&'static str, i64)>> =
        const { std::cell::Cell::new(None) };
}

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

struct Migration {
    owner: &'static str,
    seq: i64,
    name: &'static str,
    path: &'static Path,
    sql: &'static str,
    applied: bool,
}

fn embedded_migrations(file: DbFile) -> Result<Vec<Migration>, AppError> {
    let mut migrations = Vec::new();
    for directory in directories(file)? {
        let owner = directory
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(match file {
                // Giữ khóa sổ của tệp theo máy do bộ ghi P-C05 đã tạo.
                DbFile::Diagnostics => "diagnostics",
                _ => "nen",
            });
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

            let sql = migration_file
                .contents_utf8()
                .ok_or_else(invalid_migration)?;
            migrations.push(Migration {
                owner,
                seq,
                name,
                path,
                sql,
                applied: false,
            });
        }
    }
    #[cfg(test)]
    if file == DbFile::Workspace
        && let Some((owner, last_seq)) = WORKSPACE_MIGRATION_LIMIT.get()
    {
        migrations.retain(|migration| migration.owner != owner || migration.seq <= last_seq);
    }
    Ok(migrations)
}

/// Mở kho bằng đường N1 với các tệp SQL nhúng của một chủ Workspace tới mốc đã chọn.
/// Chỉ ảnh hưởng lượt mở trên luồng thử. Bên gọi đóng mọi handle kho trước khi đổi mốc.
/// Trả cùng mã lỗi như `Vault::open`, gồm `vault.format_newer` khi sổ có mốc lạ.
#[cfg(test)]
pub(crate) fn open_with_workspace_migrations_through(
    directory: &Path,
    owner: &'static str,
    last_seq: i64,
) -> Result<super::Vault, AppError> {
    struct RestoreLimit(Option<(&'static str, i64)>);

    impl Drop for RestoreLimit {
        fn drop(&mut self) {
            WORKSPACE_MIGRATION_LIMIT.set(self.0);
        }
    }

    let _restore = RestoreLimit(WORKSPACE_MIGRATION_LIMIT.replace(Some((owner, last_seq))));
    super::Vault::open(directory)
}

fn checksum(sql: &str) -> String {
    // Python đọc SQL ở chế độ văn bản. Cùng migration phải có cùng SHA-256
    // khi checkout dùng CRLF hoặc LF.
    format!("{:x}", Sha256::digest(sql.replace("\r\n", "\n")))
}

fn verify_ledger(
    conn: &Connection,
    file: DbFile,
    migrations: &mut [Migration],
) -> Result<(), AppError> {
    let mut statement = conn.prepare("SELECT owner, seq, checksum FROM schema_migrations")?;
    let mut rows = statement.query([])?;
    let mut unknown = None;
    while let Some(row) = rows.next()? {
        let owner: String = row.get(0)?;
        let seq: i64 = row.get(1)?;
        let Some(migration) = migrations
            .iter_mut()
            .find(|migration| migration.owner == owner && migration.seq == seq)
        else {
            // Thiết kế SQLite §3 ưu tiên checksum sai dù gặp dòng lạ trước.
            unknown.get_or_insert((owner, seq));
            continue;
        };
        let recorded_checksum: String = row.get(2)?;
        if checksum(migration.sql) != recorded_checksum {
            return Err(AppError::new("internal.bug").with_detail(format!(
                "{}: migration checksum mismatch: {}",
                file.name(),
                migration.path.display()
            )));
        }
        migration.applied = true;
    }
    if let Some((owner, seq)) = unknown {
        return Err(AppError::new("vault.format_newer")
            .with_detail(format!("{}: unknown migration {owner}/{seq}", file.name())));
    }
    Ok(())
}

pub(super) fn check(conn: &mut Connection, file: DbFile) -> Result<(), AppError> {
    let tx = conn.transaction()?;
    if has_ledger(&tx)? {
        verify_ledger(&tx, file, &mut embedded_migrations(file)?)?;
    }
    tx.commit()?;
    Ok(())
}

fn has_ledger(conn: &Connection) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (
            SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'schema_migrations'
        )",
        [],
        |row| row.get(0),
    )?)
}

pub(super) fn apply(conn: &mut Connection, file: DbFile) -> Result<(), AppError> {
    apply_migrations(conn, file, embedded_migrations(file)?)
}

#[cfg(test)]
pub(super) fn apply_workspace_0008(conn: &mut Connection) -> Result<(), AppError> {
    let file = DbFile::Workspace;
    let mut migrations = embedded_migrations(file)?;
    migrations.retain(|migration| migration.owner != "nen" || migration.seq <= 8);
    apply_migrations(conn, file, migrations)
}

fn apply_migrations(
    conn: &mut Connection,
    file: DbFile,
    mut migrations: Vec<Migration>,
) -> Result<(), AppError> {
    // Kiểm cả sổ trước khi chạy migration mới, trong cùng giao dịch để hai lần mở không chạy trùng.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    validate_file(&tx, file)?;
    if has_ledger(&tx)? {
        verify_ledger(&tx, file, &mut migrations)?;
    }

    for migration in migrations
        .into_iter()
        .filter(|migration| !migration.applied)
    {
        tx.execute_batch(migration.sql).map_err(|error| {
            let mut error = AppError::from(error);
            error.detail = Some(format!(
                "{}: {}",
                migration.path.display(),
                error.detail.as_deref().unwrap_or_default()
            ));
            error
        })?;
        tx.execute(
            "INSERT INTO schema_migrations (owner, seq, name, checksum, app_version, applied_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, CAST(ROUND(unixepoch('subsec') * 1000) AS INTEGER))",
            params![
                migration.owner,
                migration.seq,
                migration.name,
                checksum(migration.sql),
                env!("CARGO_PKG_VERSION")
            ],
        )?;
    }
    tx.commit().map_err(AppError::from)
}

#[cfg(test)]
pub(super) fn template_inputs() -> Vec<(&'static Path, &'static str)> {
    super::template::FILES
        .into_iter()
        .flat_map(|file| embedded_migrations(file).unwrap())
        .map(|item| (item.path, item.sql))
        .collect()
}

#[cfg(test)]
pub(super) fn limited() -> bool {
    WORKSPACE_MIGRATION_LIMIT.get().is_some()
}
