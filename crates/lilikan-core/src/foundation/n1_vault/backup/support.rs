//! Kiểm đích và dung lượng trước ghi, chụp nhật ký bằng giao dịch SQLite riêng.

use std::{
    fs::{self, File},
    io,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use uuid::Uuid;

use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::{
            package::{PackageScope, StagingIo},
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::{CfgLocalGetReq, cfg_local_get},
    },
};

use super::publications::{JOURNAL, Source, hash_file};

pub(super) fn source(vault: &Vault, scope: PackageScope) -> Result<Source, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let vault_id: [u8; 16] = conn.query_row(
            "SELECT vault_id FROM vault_info WHERE singleton=1",
            [],
            |row| row.get(0),
        )?;
        let scope_id: Option<[u8; 16]> = match scope {
            PackageScope::Story(id) => conn
                .query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind='story' AND scope_id=?1",
                    [id.as_bytes()],
                    |row| row.get(0),
                )
                .optional()?,
            PackageScope::Library => conn
                .query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind='library'",
                    [],
                    |row| row.get(0),
                )
                .optional()?,
            PackageScope::LibraryItem(id) => conn
                .query_row(
                    "SELECT s.scope_id FROM scopes s JOIN objects o ON o.owner_scope_id=s.scope_id
                 JOIN docs d ON d.doc_id=o.object_id
                 WHERE s.scope_kind='library' AND d.doc_id=?1 AND o.lifecycle <> 'purged_stub'",
                    [id.as_bytes()],
                    |row| row.get(0),
                )
                .optional()?,
        };
        Ok(Source {
            vault_id: Uuid::from_bytes(vault_id),
            scope_id: Uuid::from_bytes(scope_id.ok_or_else(|| AppError::new("notfound.object"))?),
            scope,
        })
    })
}

pub(super) fn destination(io: StagingIo<'_>, path: &Path) -> Result<PathBuf, AppError> {
    validate_location(path)?;
    let resolved = io.run(|| path.canonicalize())?;
    validate_location(&resolved)?;
    if !resolved.is_dir() {
        return Err(
            AppError::new("io.unreadable").with_detail("Backup destination is not a directory")
        );
    }
    Ok(resolved)
}

fn validate_location(path: &Path) -> Result<(), AppError> {
    let synced_component = path.components().any(|part| {
        let Component::Normal(name) = part else {
            return false;
        };
        let name = name.to_string_lossy().to_ascii_lowercase();
        name == "onedrive"
            || name.starts_with("onedrive - ")
            || name == "dropbox"
            || name.starts_with("dropbox (")
    });
    let known_sync_root = ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .any(|root| {
            path.starts_with(&root) || root.canonicalize().is_ok_and(|root| path.starts_with(root))
        });
    if synced_component || known_sync_root {
        return Err(AppError::new("io.unreadable")
            .with_detail("Known OneDrive or Dropbox destination; choose a local NTFS directory"));
    }
    #[cfg(windows)]
    if let Some(Component::Prefix(prefix)) = path.components().next() {
        use std::path::Prefix;
        if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) {
            return Err(AppError::new("io.unreadable")
                .with_detail("Backup destination is not a local drive"));
        }
    }
    Ok(())
}

pub(super) fn root(base: &Path, source: Source) -> Result<PathBuf, AppError> {
    let kind = match source.scope {
        PackageScope::Story(_) => "story",
        PackageScope::LibraryItem(_) => "library_item",
        PackageScope::Library => "library",
    };
    let id = match source.scope {
        PackageScope::Story(id) | PackageScope::LibraryItem(id) => id,
        PackageScope::Library => source.scope_id,
    };
    let mut path = base.to_path_buf();
    for part in [
        "backup",
        &source.vault_id.to_string(),
        kind,
        &id.to_string(),
    ] {
        path.push(part);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_dir() => {
                if !path.canonicalize()?.starts_with(base) {
                    return Err(AppError::new("io.unreadable")
                        .with_detail("Backup directory resolves outside the destination"));
                }
            }
            Ok(_) => {
                return Err(AppError::new("io.unreadable").with_detail("Invalid backup directory"));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(path)
}

pub(super) fn retention() -> Result<usize, AppError> {
    #[derive(serde::Deserialize)]
    struct Defaults {
        goi: PackageDefaults,
    }
    #[derive(serde::Deserialize)]
    struct PackageDefaults {
        #[serde(rename = "the_he_sao_luu")]
        retention: Value,
    }
    #[derive(serde::Deserialize)]
    struct Value {
        #[serde(rename = "gia_tri")]
        value: usize,
    }
    static RETAIN: LazyLock<Result<usize, AppError>> = LazyLock::new(|| {
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
        ));
        let retain = toml::from_str::<Defaults>(source)
            .map_err(|err| AppError::new("internal.bug").with_detail(err.to_string()))?
            .goi
            .retention
            .value;
        Ok(retain.max(2))
    });
    RETAIN.clone()
}

pub(super) fn include_journal(vault: &Vault, scope: PackageScope) -> Result<bool, AppError> {
    if scope != PackageScope::Library {
        return Ok(false);
    }
    let setting = cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: "journal.in_backup".into(),
            target: None,
        },
    )?;
    setting
        .value
        .as_bool()
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid journal.in_backup"))
}

pub(super) fn copy_journal(
    vault: &Vault,
    io: StagingIo<'_>,
    stage: &Path,
) -> Result<String, AppError> {
    let path = stage.join(JOURNAL);
    let path_str = path.to_str().ok_or_else(|| {
        AppError::new("io.unreadable").with_detail("Journal destination has no Unicode path")
    })?;
    // VACUUM INTO đọc một ảnh chụp kể cả WAL và tạo tệp SQLite độc lập.
    let reader = Connection::open_with_flags(
        vault.directory().join(JOURNAL),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    reader
        .execute("VACUUM INTO ?1", [path_str])
        .map_err(|error| {
            if error.sqlite_error_code() == Some(rusqlite::ErrorCode::DiskFull) {
                AppError::new("io.disk_full")
            } else {
                error.into()
            }
        })?;
    let file = io.run(|| File::options().write(true).open(&path))?;
    io.sync("backup.sync_journal", &file)?;
    drop(file);
    let copy = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let checked: String = copy.pragma_query_value(None, "quick_check", |row| row.get(0))?;
    if checked != "ok" {
        return Err(AppError::new("io.unreadable").with_detail("Invalid journal snapshot"));
    }
    io.run(|| hash_file(&path))
}

pub(super) fn check_space(
    workspace: &Path,
    destination: &Path,
    payload_bytes: u64,
    journal: bool,
    available: impl Fn(&Path) -> io::Result<u64>,
) -> Result<(), AppError> {
    let workspace_bytes = bytes(workspace, "workspace.sqlite3")?;
    let workspace_wal = bytes(workspace, "workspace.sqlite3-wal")?;
    let journal_bytes = if journal {
        bytes(workspace, JOURNAL)?.saturating_add(bytes(workspace, "journal.sqlite3-wal")?)
    } else {
        0
    };
    let workspace_required = workspace_bytes.max(workspace_wal);
    // Dung lượng trống đã trừ các thế hệ giữ lại. Metadata, lô và nhật ký
    // được ghi trong cùng thư mục tạm, đổi tên cả thư mục không nhân đôi byte.
    let target_required = payload_bytes.saturating_add(journal_bytes);
    if available(workspace)? < workspace_required {
        return Err(AppError::new("db.disk_full"));
    }
    let target_required = if same_volume(workspace, destination)? {
        target_required.saturating_add(workspace_required)
    } else {
        target_required
    };
    if available(destination)
        .map_err(|error| AppError::new("io.unreadable").with_detail(error.to_string()))?
        < target_required
    {
        return Err(AppError::new("io.disk_full"));
    }
    Ok(())
}

fn bytes(directory: &Path, name: &str) -> io::Result<u64> {
    match directory.join(name).metadata() {
        Ok(metadata) => Ok(metadata.len()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(error),
    }
}

fn same_volume(left: &Path, right: &Path) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(left.metadata()?.dev() == right.metadata()?.dev())
    }
    #[cfg(windows)]
    {
        let left = left.canonicalize()?;
        Ok(left.components().next() == right.components().next())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (left, right);
        Ok(false)
    }
}
