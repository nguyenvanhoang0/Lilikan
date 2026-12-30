//! Thử một bản làm việc còn mở được không (P-G43, ca 5).

use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;

use super::{DbFile, ProcessLock, Vault, lock_workspace, open_checked_connection, vault_slot};
use crate::{common::error::AppError, foundation::n1_vault::opening::read_open_policy};

impl Vault {
    /// Bản làm việc ở `directory` đang mở (ở tiến trình này hay tiến trình khác), hoặc các tệp chính của nó
    /// đọc được và mang đúng `vault_id`. Không tạo thư mục, không chạy migration, không đổi tệp nào của kho.
    pub fn is_usable(directory: &Path, vault_id: Uuid) -> bool {
        stored_id(directory).is_ok_and(|stored| stored.is_none_or(|stored| stored == vault_id))
    }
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
