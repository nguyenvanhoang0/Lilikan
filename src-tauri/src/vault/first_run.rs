//! Lần đầu mở app trên máy: chọn chỗ đặt kho mà không hỏi tác giả (P-E78).

use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::n1_vault::backup::{FoundBackup, check_location, discover_backup},
};

use super::{Registry, RegistryEntry, VAULTS_DIRECTORY, utf8};
use crate::state::HomeFolders;

/// Tên thư mục kho mặc định. Tên đã bận thì thêm số từ 2.
const FOLDER_NAME: &str = "Lilikan";
/// Thử tới «Lilikan 100» thì thôi (P-E78, ca 4).
const LAST_FOLDER_NUMBER: u32 = 100;

/// Chỗ đặt kho đã chọn cho lần đầu.
#[derive(Debug)]
pub(super) enum Home {
    /// Thư mục trống, ghi được: dựng kho ở đây.
    Ready(String),
    /// Thư mục đang có bản sao lưu Lilikan: hỏi tác giả trước.
    HasBackup(String),
}

impl Registry {
    /// Kho mở lúc khởi động: kho mở thành công gần nhất. Chưa có thì là kho duy nhất trong sổ, vừa dựng
    /// mà lần mở đầu chưa xong (P-E78, ca 7b).
    pub(super) fn startup_entry(&self) -> Option<RegistryEntry> {
        self.most_recent()
            .or_else(|| match self.file.vaults.as_slice() {
                // Còn bản làm việc không đọc được thì kho duy nhất này có thể không phải kho đang viết.
                [only] if self.has_only_vaults() && self.unreadable.is_empty() => {
                    Some(only.clone())
                }
                _ => None,
            })
    }

    /// Máy chưa từng có kho: sổ không có mục nào và không có bản làm việc nào. Bản làm việc mồ côi (tệp sổ
    /// bị mất) vẫn là truyện của tác giả, nên không coi là lần đầu (P-E78, ca 7c).
    pub(super) fn never_used(&self) -> Result<bool, AppError> {
        if !self.file.vaults.is_empty() || !self.has_only_vaults() {
            return Ok(false);
        }
        is_missing_or_empty(&self.data.join(VAULTS_DIRECTORY))
    }

    /// Không có lượt dựng, phục hồi hay nối lại thư mục nào còn ghi trong sổ.
    fn has_only_vaults(&self) -> bool {
        self.file.pending.is_empty() && self.file.restores.is_empty() && self.file.relink.is_none()
    }
}

/// Chọn thư mục cho kho đầu tiên: Documents trước, rồi hồ sơ người dùng. Chỗ đồng bộ hay không ghi được thì
/// sang chỗ kế; hết chỗ thì trả lỗi của chỗ thử sau cùng. Rỗng khi hệ điều hành không cho biết chỗ nào.
/// Chỉ tạo thư mục khi trả `Ready`, không đụng thư mục đã có nội dung.
pub(super) fn choose(homes: &HomeFolders, op_id: OpId) -> Result<Option<Home>, AppError> {
    let mut failure = None;
    for parent in [&homes.documents, &homes.profile].into_iter().flatten() {
        let found = check_location(parent)
            .and_then(|()| free_folder(parent))
            .and_then(|free| prepare(free, op_id));
        match found {
            Ok(Some(home)) => return Ok(Some(home)),
            // Đủ một trăm tên đều bận: không phải lần đầu bình thường, để tác giả tự chọn.
            Ok(None) => {
                return Err(AppError::new("conflict.state")
                    .with_detail("Every default vault folder name is taken"));
            }
            Err(error) => failure = Some(error),
        }
    }
    failure.map_or(Ok(None), Err)
}

/// Thư mục đầu tiên dùng được dưới `parent`, và có bản sao lưu trong đó hay không.
fn free_folder(parent: &Path) -> Result<Option<(PathBuf, bool)>, AppError> {
    for number in 1..=LAST_FOLDER_NUMBER {
        let folder = parent.join(if number == 1 {
            FOLDER_NAME.to_owned()
        } else {
            format!("{FOLDER_NAME} {number}")
        });
        match fs::metadata(&folder) {
            Ok(found) if !found.is_dir() => continue,
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Some((folder, false)));
            }
            Err(error) => return Err(error.into()),
        }
        // Thư mục có sẵn có thể là liên kết trỏ vào nơi đồng bộ.
        check_location(&folder)?;
        if is_missing_or_empty(&folder)? {
            return Ok(Some((folder, false)));
        }
        if !matches!(
            discover_backup(&folder, &SystemClock::default())?,
            FoundBackup::None
        ) {
            return Ok(Some((folder, true)));
        }
    }
    Ok(None)
}

/// Tạo thư mục và thử ghi một tệp: thư mục có sẵn vẫn có thể không cho ghi. Không ghi được thì bỏ thư mục
/// chính lượt này vừa tạo, để không để lại «Lilikan» trống ở nơi không dùng (P-F88, ca 2).
fn prepare(free: Option<(PathBuf, bool)>, op_id: OpId) -> Result<Option<Home>, AppError> {
    let Some((folder, has_backup)) = free else {
        return Ok(None);
    };
    let path = utf8(&folder)?;
    if has_backup {
        return Ok(Some(Home::HasBackup(path)));
    }
    // Documents có thể chưa có trên máy; chỉ «Lilikan» mới là thư mục của lượt này.
    if let Some(parent) = folder.parent() {
        fs::create_dir_all(parent)?;
    }
    let created = match fs::create_dir(&folder) {
        Ok(()) => true,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
        Err(error) => return Err(error.into()),
    };
    let probe = folder.join(format!(".lilikan-{}", op_id.0));
    // Đóng tệp trước khi xóa: Windows còn giữ tên trong thư mục tới khi tệp đóng.
    let written = File::create_new(&probe)
        .map(drop)
        .and_then(|()| fs::remove_file(&probe));
    if let Err(error) = written {
        if created {
            // `remove_dir` chỉ xóa được thư mục còn trống.
            let _ = fs::remove_dir(&folder);
        }
        return Err(error.into());
    }
    Ok(Some(Home::Ready(path)))
}

fn is_missing_or_empty(folder: &Path) -> Result<bool, AppError> {
    match fs::read_dir(folder) {
        Ok(mut entries) => Ok(entries.next().is_none()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error.into()),
    }
}
