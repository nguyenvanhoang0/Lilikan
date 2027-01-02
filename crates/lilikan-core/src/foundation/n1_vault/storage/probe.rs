//! Thử một bản làm việc còn mở được không (P-G43, ca 5) và có hỏng thật không (P-G11).

use std::{fs::File, path::Path};

use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;

use super::{
    DbFile, ProcessLock, Vault, has_managed_header, is_corrupt, lock_workspace,
    open_checked_connection, quick_check, vault_slot,
};
use crate::{
    common::{clock::Clock, error::AppError},
    foundation::n1_vault::{file_errors::with_file_retry, opening::read_open_policy},
};

/// Kết quả phép kiểm chỉ đọc một bản làm việc (P-G11). Chỉ `Damaged` mới mở đường phục hồi đè.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceHealth {
    /// Đọc được và SQLite không thấy hỏng, kể cả kho do bản mới hơn tạo.
    Sound,
    /// Mất hẳn, không còn là kho đã đăng ký, hoặc SQLite báo hỏng.
    Damaged,
    /// Chưa đọc được: chương trình khác giữ tệp, thiếu quyền, ổ lỗi. Không chứng minh tệp hỏng.
    Busy,
}

impl Vault {
    /// Kiểm trọn hai tệp chính của bản làm việc ở `directory`, kể cả khi tiến trình này đang mở nó. Tệp bị giữ
    /// thì thử lại như các thao tác tệp khác. Không tạo thư mục, không chạy migration, không đổi dữ liệu.
    /// Tiến trình khác đang giữ kho trả `vault.locked`.
    pub fn check_workspace(
        directory: &Path,
        vault_id: Uuid,
        clock: &dyn Clock,
    ) -> Result<WorkspaceHealth, AppError> {
        match directory.try_exists() {
            Ok(false) => return Ok(WorkspaceHealth::Damaged),
            Err(_) => return Ok(WorkspaceHealth::Busy),
            Ok(true) => {}
        }
        let Some(_closed) = claim_closed(directory)? else {
            return Ok(health(directory, vault_id, clock));
        };
        Ok(health(directory, vault_id, clock))
    }

    /// Bản làm việc ở `directory` còn được mở, ở tiến trình này hay tiến trình khác.
    pub fn is_open(directory: &Path) -> Result<bool, AppError> {
        match claim_closed(directory) {
            Ok(closed) => Ok(closed.is_none()),
            Err(error) if error.code == "vault.locked" => Ok(true),
            Err(error) => Err(error),
        }
    }

    /// Tệp chính của bản làm việc còn ở `directory`. Mở một thư mục thiếu tệp này sẽ dựng kho trống mới.
    pub fn has_workspace(directory: &Path) -> Result<bool, AppError> {
        Ok(directory.join(DbFile::Workspace.name()).try_exists()?)
    }

    /// Nhật ký của một kho đang đóng còn nguyên vẹn và đã ghi điều gì đó. Thiếu tệp, hỏng hoặc trống trả sai.
    pub(in crate::foundation::n1_vault) fn has_sound_journal(
        directory: &Path,
    ) -> Result<bool, AppError> {
        if !directory.join(DbFile::Journal.name()).try_exists()? {
            return Ok(false);
        }
        let Some(_closed) = claim_closed(directory)? else {
            return Err(AppError::new("vault.locked"));
        };
        Ok(probe_file(directory, DbFile::Journal)
            .and_then(|conn| Ok(!quick_check(&conn, None)? && holds_entries(&conn)?))
            .unwrap_or(false))
    }

    /// Đọc Workspace của một kho đang đóng, có thể đã hỏng một phần. Không để lại dấu như lượt thử. Tệp không mang
    /// `vault_id` thì từ chối.
    pub(in crate::foundation) fn read_closed<T>(
        directory: &Path,
        vault_id: Uuid,
        read: impl FnOnce(&Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let Some(_closed) = claim_closed(directory)? else {
            return Err(AppError::new("vault.locked"));
        };
        let conn = probe_file(directory, DbFile::Workspace)?;
        if !has_vault_id(&conn, vault_id)? {
            return Err(AppError::new("vault.id_mismatch"));
        }
        read(&conn)
    }

    /// Bản làm việc ở `directory` đang mở (ở tiến trình này hay tiến trình khác), hoặc các tệp chính của nó
    /// đọc được và mang đúng `vault_id`. Không tạo thư mục, không chạy migration, không đổi tệp nào của kho.
    pub fn is_usable(directory: &Path, vault_id: Uuid) -> bool {
        stored_id(directory).is_ok_and(|stored| stored.is_none_or(|stored| stored == vault_id))
    }
}

/// Khóa tiến trình của một kho đang đóng, hoặc rỗng khi chính tiến trình này đang mở nó. Nhả trước khi dời
/// thư mục: Windows không đổi tên thư mục còn tệp đang mở.
fn claim_closed(directory: &Path) -> Result<Option<ProcessLock>, AppError> {
    let directory = directory.canonicalize()?;
    let slot = vault_slot(&directory)?;
    let opened = slot
        .lock()
        .map_err(|_| AppError::new("internal.bug").with_detail("Vault slot lock poisoned"))?;
    if opened.is_some() {
        return Ok(None);
    }
    lock_workspace(&directory).map(|file| Some(ProcessLock(file)))
}

fn health(directory: &Path, vault_id: Uuid, clock: &dyn Clock) -> WorkspaceHealth {
    for file in [DbFile::Workspace, DbFile::Journal] {
        let path = directory.join(file.name());
        match path.try_exists() {
            Ok(true) => {}
            // Thiếu nhật ký thì lượt mở tự dựng tệp mới; thiếu tệp chính là mất kho.
            Ok(false) if file == DbFile::Journal => continue,
            Ok(false) => return WorkspaceHealth::Damaged,
            Err(_) => return WorkspaceHealth::Busy,
        }
        if with_file_retry(clock, || File::open(&path)).is_err() {
            return WorkspaceHealth::Busy;
        }
        match is_corrupt(|| {
            let conn = probe_file(directory, file)?;
            if quick_check(&conn, None)? {
                return Ok(true);
            }
            Ok(file == DbFile::Workspace && !holds_vault(&conn, vault_id)?)
        }) {
            Ok(false) => {}
            Ok(true) => return WorkspaceHealth::Damaged,
            Err(error) if error.code == "vault.format_newer" => return WorkspaceHealth::Sound,
            // Tệp nằm trong vùng dữ liệu của app mà đầu tệp không còn là của Lilikan thì đã bị ghi đè. Đầu tệp
            // còn đúng thì lỗi là do bận, quyền hay ổ đĩa.
            Err(_) => {
                return match has_managed_header(&path, file) {
                    Ok(false) => WorkspaceHealth::Damaged,
                    Ok(true) | Err(_) => WorkspaceHealth::Busy,
                };
            }
        }
    }
    WorkspaceHealth::Sound
}

/// Nhật ký có ít nhất một hàng ngoài hai bảng nói về chính tệp.
fn holds_entries(conn: &Connection) -> Result<bool, AppError> {
    let tables: Vec<String> = conn
        .prepare(
            "SELECT name FROM sqlite_schema
             WHERE type = 'table' AND rootpage > 0
               AND name NOT IN ('schema_migrations', 'journal_info') AND name NOT LIKE 'sqlite_%'",
        )?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for table in tables {
        let sql = format!("SELECT EXISTS (SELECT 1 FROM \"{table}\")");
        if conn.query_row(&sql, [], |row| row.get(0))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Tệp lành nhưng không mang mã kho này: bản trống tự dựng lại sau khi thư mục bị xóa.
fn holds_vault(conn: &Connection, vault_id: Uuid) -> Result<bool, AppError> {
    let has_info: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'vault_info')",
        [],
        |row| row.get(0),
    )?;
    if !has_info {
        return Ok(false);
    }
    read_open_policy(conn)?;
    has_vault_id(conn, vault_id)
}

fn has_vault_id(conn: &Connection, vault_id: Uuid) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM vault_info WHERE singleton = 1 AND vault_id = ?1)",
        [vault_id.as_bytes()],
        |row| row.get(0),
    )?)
}

/// `vault_id` ghi trong bản làm việc, hoặc rỗng khi kho đang mở nên không cần thử.
fn stored_id(directory: &Path) -> Result<Option<Uuid>, AppError> {
    let directory = directory.canonicalize()?;
    // Giữ hai khóa như lượt mở kho: không lượt mở nào chen vào lúc SQLite dọn tệp phụ của lượt thử.
    let slot = vault_slot(&directory)?;
    let opened = slot
        .lock()
        .map_err(|_| AppError::new("internal.bug").with_detail("Vault slot lock poisoned"))?;
    if opened.is_some() {
        return Ok(None);
    }
    let _process_lock = match lock_workspace(&directory) {
        Ok(file) => ProcessLock(file),
        Err(error) if error.code == "vault.locked" => return Ok(None),
        Err(error) => return Err(error),
    };
    probe_file(&directory, DbFile::Journal)?;
    let conn = probe_file(&directory, DbFile::Workspace)?;
    read_open_policy(&conn)?;
    Ok(Some(conn.query_row(
        "SELECT vault_id FROM vault_info WHERE singleton = 1",
        [],
        |row| row.get(0).map(Uuid::from_bytes),
    )?))
}

/// Mở để đọc mà không để lại dấu. Kết nối chỉ đọc vào tệp WAL đã đóng êm sẽ bỏ lại `-wal`, `-shm` rỗng; kết nối
/// ghi thì tự dọn khi đóng. Còn tệp phụ của lần chạy bị ngắt thì chỉ đọc, để SQLite không gộp chúng vào tệp chính.
fn probe_file(directory: &Path, file: DbFile) -> Result<Connection, AppError> {
    let path = directory.join(file.name());
    let mut leftovers = false;
    for suffix in ["-wal", "-shm", "-journal"] {
        leftovers |= directory
            .join(format!("{}{suffix}", file.name()))
            .try_exists()?;
    }
    let flags = if leftovers {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    };
    open_checked_connection(&path, file, flags)
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeMap, fs};

    use super::*;
    use crate::{
        common::file_ops::TempDir,
        foundation::n1_vault::opening::{VaultOpenReq, vault_open},
    };

    /// Tên mọi tệp, kèm nội dung. Tệp khóa và `-shm` chỉ lấy tên: kho đang mở thì Windows không cho đọc phần tiến
    /// trình đang khóa, mà nội dung của chúng cũng không phải dữ liệu.
    fn files(directory: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
        fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap())
            .filter(|entry| entry.path().is_file())
            .map(|entry| {
                let name = entry.file_name().into_string().unwrap();
                let is_data = !name.ends_with(".lock") && !name.ends_with("-shm");
                (name, is_data.then(|| fs::read(entry.path()).unwrap()))
            })
            .collect()
    }

    // P-G43 ca 5, bất biến 1: thử kho đã đóng, kho có WAL bị bỏ lại, kho hỏng và kho không có.
    #[test]
    fn probing_never_changes_the_workspace() {
        let root = TempDir::new();
        let folder = root.0.join("folder");
        fs::create_dir(&folder).unwrap();
        let directory = root.0.join("workspace");
        let (vault, opened) = vault_open(VaultOpenReq {
            op_id: crate::common::id::OpId::new(),
            workspace_directory: directory.to_str().unwrap().into(),
            vault_folder: Some(folder.to_str().unwrap().into()),
        })
        .unwrap();
        let id = opened.vault_id.unwrap();
        // Kho đang mở: không đụng tệp, kể cả khi mã hỏi khác.
        assert!(Vault::is_usable(&directory, id));

        // Bản chép lúc WAL chưa gộp, như app bị ngắt.
        let interrupted = root.0.join("interrupted");
        fs::create_dir(&interrupted).unwrap();
        for (name, bytes) in files(&directory) {
            if let Some(bytes) = bytes
                && (name.starts_with("workspace") || name.starts_with("journal"))
            {
                fs::write(interrupted.join(name), bytes).unwrap();
            }
        }
        drop(vault);
        assert!(interrupted.join("workspace.sqlite3-wal").is_file());
        let data = |directory: &Path| {
            let mut found = files(directory);
            // `-shm` chỉ là chỉ mục dựng lại được của WAL; tệp khóa rỗng.
            found.retain(|_, bytes| bytes.is_some());
            found
        };
        let before = data(&interrupted);
        // Lượt đầu chưa có `-shm`, lượt sau gặp `-shm` của lượt trước.
        for _ in 0..2 {
            assert!(Vault::is_usable(&interrupted, id));
            assert!(before == data(&interrupted));
        }

        let before = files(&directory);
        assert!(Vault::is_usable(&directory, id));
        assert!(!Vault::is_usable(&directory, Uuid::new_v4()));
        assert!(before == files(&directory));

        let missing = root.0.join("missing");
        assert!(!Vault::is_usable(&missing, id));
        assert!(!missing.exists());
        fs::write(directory.join("workspace.sqlite3"), [7; 4096]).unwrap();
        assert!(!Vault::is_usable(&directory, id));
    }
}
