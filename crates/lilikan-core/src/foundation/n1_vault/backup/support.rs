//! Kiểm đích và dung lượng trước ghi, chụp nhật ký bằng giao dịch SQLite riêng.

use std::{
    fs::{self, File},
    io::{self, BufReader, Read},
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction};
use uuid::Uuid;

use crate::{
    common::error::{AppError, FieldError},
    foundation::{
        n1_vault::{
            package::{PackageScope, StagingIo},
            storage::{DbFile, Vault},
        },
        n6_framework::{
            configuration::{CfgLocalGetReq, cfg_local_get},
            session_recorder::journal_continues,
        },
    },
};

use super::{
    JournalMark, JournalMarkReader,
    publications::{JOURNAL, Source, hash_file},
};

/// Thư mục con của nơi lưu chứa gói của mọi kho.
pub(super) const BACKUP_FOLDER: &str = "backup";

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

/// Số Truyện đang hoạt động, không tính Lưu trữ.
pub(super) fn active_story_count(tx: &Transaction<'_>) -> Result<u32, AppError> {
    Ok(tx.query_row(
        "SELECT count(*) FROM stories s JOIN objects o ON o.object_id=s.story_id
         WHERE o.lifecycle='active'",
        [],
        |row| row.get(0),
    )?)
}

/// Giờ của lượt lưu mới nhất trong phạm vi, đọc trong ảnh chụp của gói. Bài của hồ sơ Dùng chung không
/// tính: đổi Wiki thì bản lấy giờ công bố (P-G15). Toàn Thư viện giữ theo nhịp riêng nên trả rỗng.
pub(super) fn latest_saved_utc_ms(
    tx: &Transaction<'_>,
    scope: PackageScope,
) -> Result<Option<i64>, AppError> {
    let (query, id) = match scope {
        PackageScope::Library => return Ok(None),
        PackageScope::Story(id) => (
            "SELECT MAX(r.saved_utc_ms) FROM objects o JOIN doc_revisions r ON r.doc_id=o.object_id
             WHERE o.owner_scope_id=?1 AND o.lifecycle <> 'purged_stub'",
            id,
        ),
        PackageScope::LibraryItem(id) => (
            "SELECT MAX(saved_utc_ms) FROM doc_revisions WHERE doc_id=?1",
            id,
        ),
    };
    Ok(tx.query_row(query, [id.as_bytes()], |row| row.get(0))?)
}

pub(super) fn scope_title(vault: &Vault, scope: PackageScope) -> Result<String, AppError> {
    // Bản thảo đã dời vào Truyện thì không còn là phạm vi riêng, `source` từ chối.
    source(vault, scope)?;
    let (query, id) = match scope {
        PackageScope::Library => return Ok(String::new()),
        PackageScope::Story(id) => (
            "SELECT s.title FROM stories s JOIN objects o ON o.object_id=s.story_id
             WHERE s.story_id=?1 AND o.lifecycle <> 'purged_stub'",
            id,
        ),
        PackageScope::LibraryItem(id) => ("SELECT title FROM docs WHERE doc_id=?1", id),
    };
    vault.read(DbFile::Workspace, |conn| {
        conn.query_row(query, [id.as_bytes()], |row| row.get(0))
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))
    })
}

pub(super) fn destination(io: StagingIo<'_>, path: &Path) -> Result<PathBuf, AppError> {
    validate_location(path)?;
    let resolved = io.run(|| path.canonicalize())?;
    validate_location(&resolved)?;
    if !io.run(|| resolved.metadata())?.is_dir() {
        return Err(
            AppError::new("io.unreadable").with_detail("Backup destination is not a directory")
        );
    }
    Ok(resolved)
}

/// Thư mục có nằm ở chỗ nhận gói sao lưu không: không ở OneDrive, Dropbox và là ổ cục bộ (MHT-09).
/// Lỗi nơi đồng bộ mang `reason_key` là `synced_destination`. Thư mục đang mất thì chỉ xét theo tên.
pub fn check_location(path: &Path) -> Result<(), AppError> {
    validate_location(path)?;
    match path.canonicalize() {
        Ok(resolved) => validate_location(&resolved),
        Err(_) => Ok(()),
    }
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
        let mut error = AppError::new("io.unreadable")
            .with_detail("Known OneDrive or Dropbox destination; choose a local NTFS directory");
        error.fields = Some(vec![FieldError {
            field: "destination".into(),
            reason_key: "synced_destination".into(),
        }]);
        return Err(error);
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

pub(super) fn root(io: StagingIo<'_>, base: &Path, source: Source) -> Result<PathBuf, AppError> {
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
        BACKUP_FOLDER,
        &source.vault_id.to_string(),
        kind,
        &id.to_string(),
    ] {
        path.push(part);
        match io.run(|| optional_metadata(&path))? {
            Some(metadata) if metadata.file_type().is_dir() => {
                if !io.run(|| path.canonicalize())?.starts_with(base) {
                    return Err(AppError::new("io.unreadable")
                        .with_detail("Backup directory resolves outside the destination"));
                }
            }
            Some(_) => {
                return Err(AppError::new("io.unreadable").with_detail("Invalid backup directory"));
            }
            None => {}
        }
    }
    Ok(path)
}

#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub retain: usize,
    /// Gói Toàn Thư viện do lượt tự động tạo; gói tạo tay vẫn theo `retain`.
    pub retain_automatic_library: usize,
    pub library_interval_ms: i64,
    pub automatic_concurrency: usize,
}

pub(super) fn limits() -> Result<Limits, AppError> {
    #[derive(serde::Deserialize)]
    struct Defaults {
        goi: PackageDefaults,
    }
    #[derive(serde::Deserialize)]
    struct PackageDefaults {
        #[serde(rename = "the_he_sao_luu")]
        retention: Value,
        #[serde(rename = "the_he_toan_thu_vien")]
        automatic_library_retention: Value,
        #[serde(rename = "nhip_sao_luu_toan_thu_vien")]
        library_interval_hours: Value,
        #[serde(rename = "sao_luu_tu_dong_dong_thoi")]
        automatic_concurrency: Value,
    }
    #[derive(serde::Deserialize)]
    struct Value {
        #[serde(rename = "gia_tri")]
        value: usize,
    }
    static LIMITS: LazyLock<Result<Limits, AppError>> = LazyLock::new(|| {
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
        ));
        let config = toml::from_str::<Defaults>(source)
            .map_err(|err| AppError::new("internal.bug").with_detail(err.to_string()))?
            .goi;
        Ok(Limits {
            retain: config.retention.value.max(2),
            retain_automatic_library: config.automatic_library_retention.value.max(2),
            library_interval_ms: i64::try_from(config.library_interval_hours.value)
                .ok()
                .and_then(|hours| hours.checked_mul(60 * 60 * 1_000))
                .ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("Invalid library backup interval")
                })?,
            automatic_concurrency: config.automatic_concurrency.value,
        })
    });
    LIMITS.clone()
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

const JOURNAL_SNAPSHOT: &str = ".tmp-backup-journal.sqlite3";

pub(super) fn discard_journal_snapshot(workspace: &Path) -> Result<(), AppError> {
    let path = workspace.join(JOURNAL_SNAPSHOT);
    match optional_metadata(&path)? {
        Some(metadata) if metadata.file_type().is_file() => Ok(fs::remove_file(path)?),
        Some(_) => {
            Err(AppError::new("io.unreadable").with_detail("Invalid journal temporary file"))
        }
        None => Ok(()),
    }
}

fn optional_metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) struct JournalSnapshot {
    path: PathBuf,
    pub bytes: u64,
    pub hash: String,
    /// Đọc trong chính ảnh chụp.
    pub mark: Option<JournalMark>,
}

impl JournalSnapshot {
    pub fn prepare(
        vault: &Vault,
        read_mark: Option<&JournalMarkReader<'_>>,
    ) -> Result<Self, AppError> {
        let path = vault.directory().join(JOURNAL_SNAPSHOT);
        // Chỉ lượt đã giữ hàng đợi kho mới sở hữu ảnh chụp cục bộ này.
        File::create_new(&path)?;
        let mut snapshot = Self {
            path,
            bytes: 0,
            hash: String::new(),
            mark: None,
        };
        let target = snapshot.path.to_str().ok_or_else(|| {
            AppError::new("io.unreadable").with_detail("Journal snapshot has no Unicode path")
        })?;
        let source = Connection::open_with_flags(
            vault.directory().join(JOURNAL),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        // Chốt đúng ảnh chụp sẽ chép sau khi kiểm dung lượng. Lượt ghi nhật ký
        // tiếp theo không đổi số byte hay hash đã dùng để tính.
        source.execute("VACUUM INTO ?1", [target])?;
        let copy = Connection::open_with_flags(&snapshot.path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let checked: String = copy.pragma_query_value(None, "quick_check", |row| row.get(0))?;
        if checked != "ok" {
            return Err(AppError::new("io.unreadable").with_detail("Invalid journal snapshot"));
        }
        snapshot.mark = read_mark.map(|read| read(&copy)).transpose()?;
        snapshot.bytes = snapshot.path.metadata()?.len();
        snapshot.hash = hash_file(&snapshot.path)?;
        Ok(snapshot)
    }

    /// Nhật ký trong thế hệ `older` có phải phần trước của ảnh chụp này không. Không đọc được thì coi là không.
    pub fn continues(&self, older: &Path) -> bool {
        let open = |path: &Path| {
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(AppError::from)
        };
        open(&older.join(JOURNAL))
            .and_then(|older| journal_continues(&older, &open(&self.path)?))
            .unwrap_or(false)
    }

    pub fn save(&self, io: StagingIo<'_>, stage: &Path) -> Result<(), AppError> {
        let path = stage.join(JOURNAL);
        let mut source = BufReader::new(File::open(&self.path)?);
        let mut output = io.create("backup.open_journal", &path)?;
        let mut buffer = [0; 64 * 1024];
        loop {
            let bytes = source.read(&mut buffer)?;
            if bytes == 0 {
                break;
            }
            io.write("backup.write_journal", &mut output, &buffer[..bytes])?;
        }
        io.sync("backup.sync_journal", &output)?;
        drop(output);
        if io.run(|| hash_file(&path))? != self.hash {
            return Err(AppError::new("io.unreadable")
                .with_detail("Journal snapshot differs from measured bytes"));
        }
        Ok(())
    }
}

impl Drop for JournalSnapshot {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Tạo thư mục của phạm vi trong nơi lưu, không bao giờ tạo lại chính nơi lưu: nơi đó mất giữa lượt thì phải
/// là lỗi, không phải một thư mục rỗng thế chỗ thư mục của tác giả (P-E75).
pub(super) fn create_root(io: StagingIo<'_>, base: &Path, root: &Path) -> Result<(), AppError> {
    let inside = root.strip_prefix(base).map_err(|_| {
        AppError::new("internal.bug").with_detail("Backup root is outside the destination")
    })?;
    let mut path = base.to_path_buf();
    for part in inside.components() {
        path.push(part);
        io.run(|| match fs::create_dir(&path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            result => result,
        })?;
    }
    Ok(())
}

pub(super) fn check_space(
    io: StagingIo<'_>,
    workspace: &Path,
    destination: &Path,
    target_required: u64,
    available: impl Fn(&Path) -> io::Result<u64>,
) -> Result<(), AppError> {
    let workspace_bytes = bytes(workspace, "workspace.sqlite3")?;
    let workspace_wal = bytes(workspace, "workspace.sqlite3-wal")?;
    let workspace_required = workspace_bytes.max(workspace_wal);
    if available(workspace)? < workspace_required {
        return Err(AppError::new("db.disk_full"));
    }
    // Dung lượng trống đã trừ thế hệ cũ và ảnh nhật ký chờ chép, nếu đã tạo.
    let target_required = if io.run(|| same_volume(workspace, destination))? {
        target_required.saturating_add(workspace_required)
    } else {
        target_required
    };
    if io.run(|| available(destination))? < target_required {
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
