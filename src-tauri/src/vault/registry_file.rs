//! Tệp sổ kho trên đĩa: ghi bền, giữ bản liền trước, và dựng lại sổ từ `vaults/` khi cả hai bản đều hỏng (P-C47).

use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{error::AppError, id::OpId},
    foundation::n1_vault::storage::Vault,
};
use uuid::Uuid;

use super::{REGISTRY_FILE, RegistryEntry, RegistryFile, VAULTS_DIRECTORY, open_workspace};

/// Điều cần biết khi sổ vừa đọc không phải bản chính.
pub(super) struct Recovery {
    /// Không còn bản sổ nào: danh sách này dựng từ `vaults/`, chưa ghi xuống đĩa cho tới khi một kho được mở.
    pub(super) rebuilt: bool,
}

/// Sổ vừa đọc dưới khóa sổ.
pub(super) struct Loaded {
    pub(super) file: RegistryFile,
    /// Nội dung bản chính đã đọc được; rỗng khi bản chính hỏng hoặc chưa có.
    pub(super) current: Option<Vec<u8>>,
    pub(super) recovery: Option<Recovery>,
    /// Lỗi của từng bản làm việc chưa có trong sổ mà lúc này không đọc được. Bản đó vẫn nằm nguyên trong `vaults/`.
    pub(super) unreadable: Vec<AppError>,
}

/// Bản liền trước của sổ.
fn previous_path(data: &Path) -> PathBuf {
    data.join(REGISTRY_FILE).with_extension("json.bak")
}

fn read(path: &Path) -> Result<Option<(RegistryFile, Vec<u8>)>, AppError> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)
            .ok()
            .map(|file| (file, bytes))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        // Tệp đang bị giữ không phải tệp hỏng: trả lỗi để lần sau đọc lại đúng bản này.
        Err(error) => Err(error.into()),
    }
}

/// Đọc bản chính, rồi bản liền trước, rồi dựng lại từ `vaults/`. Không ghi gì. Lần đọc nào cũng xét lại các bản
/// làm việc chưa có trong sổ: kho chưa đọc được lúc dựng lại sổ (đang bị giữ) thì vào sổ khi đọc được.
pub(super) fn load(data: &Path) -> Result<Loaded, AppError> {
    if let Some((mut file, bytes)) = read(&data.join(REGISTRY_FILE))? {
        // Sổ còn nguyên thì vẫn đủ dùng khi không đọc được `vaults/`.
        let unreadable = adopt_workspaces(data, &mut file).unwrap_or_default();
        return Ok(Loaded {
            file,
            current: Some(bytes),
            recovery: None,
            unreadable,
        });
    }
    let previous = read(&previous_path(data))?;
    let rebuilt = previous.is_none();
    let mut file = previous.map(|(file, _)| file).unwrap_or_default();
    // Bản liền trước thiếu đúng lần ghi cuối, có thể là lần chốt một kho mới.
    let unreadable = adopt_workspaces(data, &mut file)?;
    let first_run = rebuilt && file.vaults.is_empty() && unreadable.is_empty();
    Ok(Loaded {
        file,
        current: None,
        recovery: (!first_run).then_some(Recovery { rebuilt }),
        unreadable,
    })
}

/// Thêm vào sổ các bản làm việc mà sổ không nhắc tới. Bản không đọc được để yên và trả lỗi của từng bản.
fn adopt_workspaces(data: &Path, file: &mut RegistryFile) -> Result<Vec<AppError>, AppError> {
    let root = data.join(VAULTS_DIRECTORY);
    let entries = match fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        // App luôn đặt tên thư mục theo mã kho; thư mục khác không phải của app.
        if let Some(name) = entry.file_name().to_str()
            && let Ok(vault_id) = Uuid::parse_str(name)
            && entry.path().is_dir()
        {
            names.push((name.to_owned(), vault_id));
        }
    }
    names.sort();
    let mut unreadable = Vec::new();
    for (workspace, vault_id) in names {
        // Lượt dựng hay phục hồi dở tự chốt bản làm việc của nó.
        if file.vaults.iter().any(|entry| entry.workspace == workspace)
            || file
                .pending
                .iter()
                .any(|entry| entry.vault_id == Some(vault_id))
            || file.restores.is_placing(vault_id)
        {
            continue;
        }
        match vault_folder(&root.join(&workspace), vault_id) {
            Ok(folder) => file.vaults.push(RegistryEntry {
                folder,
                vault_id,
                workspace,
                open_seq: 0,
                last_opened_utc_ms: None,
                copy_of: None,
                replaced_by: None,
                last_written_utc_ms: None,
            }),
            Err(error) => unreadable.push(error),
        }
    }
    Ok(unreadable)
}

/// Thư mục kho ghi trong một bản làm việc. Thử trước vì lượt mở thật sẽ dựng kho mới trong thư mục thiếu tệp.
fn vault_folder(workspace: &Path, vault_id: Uuid) -> Result<String, AppError> {
    let unreadable = |detail: &str| AppError::new("io.unreadable").with_detail(detail);
    if !Vault::is_usable(workspace, vault_id) {
        return Err(unreadable("Workspace cannot be read"));
    }
    let (_, opened) = open_workspace(workspace, OpId::new())?;
    if opened.vault_id != Some(vault_id) {
        return Err(unreadable("Workspace has another vault_id"));
    }
    opened
        .status
        .vault_folder
        .ok_or_else(|| unreadable("Workspace has no vault folder"))
}

/// Thay sổ. `current` là nội dung bản chính đọc được trước đó: nó thành bản liền trước, còn bản chính hỏng thì
/// không bao giờ chép đè lên bản liền trước. Ngắt ở bất kỳ bước nào, sổ đọc lại là bản cũ hoặc bản mới.
pub(super) fn replace(data: &Path, current: Option<&[u8]>, bytes: &[u8]) -> Result<(), AppError> {
    let path = data.join(REGISTRY_FILE);
    let staging = path.with_extension("json.tmp");
    write_durably(&staging, bytes)?;
    save_checkpoint(SaveStep::Staged)?;
    if let Some(current) = current {
        let previous = previous_path(data);
        let staging = previous.with_extension("bak.tmp");
        write_durably(&staging, current)?;
        fs::rename(&staging, &previous)?;
        save_checkpoint(SaveStep::PreviousKept)?;
    }
    fs::rename(&staging, &path)?;
    sync_directory(data);
    save_checkpoint(SaveStep::Replaced)
}

/// Nội dung xuống đĩa trước khi đổi tên: mất điện sau khi đổi tên không để lại tệp rỗng.
fn write_durably(path: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    Ok(file.sync_all()?)
}

/// Windows ghi nhật ký cho lần đổi tên và không cho mở thư mục để đồng bộ. Không đồng bộ được thì sau khi mất
/// điện vẫn là bản cũ, không phải bản dở.
fn sync_directory(directory: &Path) {
    if cfg!(unix)
        && let Ok(directory) = File::open(directory)
    {
        let _ = directory.sync_all();
    }
}

/// Bước thay sổ. Bộ thử ngắt ngay sau một bước, như mất điện ở đó.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SaveStep {
    Staged,
    PreviousKept,
    Replaced,
}

#[cfg(test)]
thread_local! {
    pub(super) static CRASH_SAVE: std::cell::Cell<Option<SaveStep>> =
        const { std::cell::Cell::new(None) };
}

fn save_checkpoint(step: SaveStep) -> Result<(), AppError> {
    #[cfg(test)]
    if CRASH_SAVE.with(std::cell::Cell::get) == Some(step) {
        CRASH_SAVE.with(|crash| crash.set(None));
        return Err(super::interruption());
    }
    let _ = step;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(open_seq: u64) -> Vec<u8> {
        serde_json::to_vec(&RegistryFile {
            open_seq,
            ..RegistryFile::default()
        })
        .unwrap()
    }

    // Nghiệm thu P-C47 ca 3: ngắt ở mọi bước thì đọc lại là bản cũ hoặc bản mới, và hỏng nốt bản chính sau đó
    // thì vẫn còn một bản đọc được.
    #[test]
    fn an_interrupted_save_leaves_the_old_or_the_new_registry() {
        for (step, expected, fallback) in [
            (SaveStep::Staged, 2, 1),
            (SaveStep::PreviousKept, 2, 2),
            (SaveStep::Replaced, 3, 2),
        ] {
            let data = tempfile::tempdir().unwrap();
            replace(data.path(), None, &book(1)).unwrap();
            replace(data.path(), Some(&book(1)), &book(2)).unwrap();
            CRASH_SAVE.with(|crash| crash.set(Some(step)));
            replace(data.path(), Some(&book(2)), &book(3)).unwrap_err();
            let loaded = load(data.path()).unwrap();
            assert_eq!(loaded.file.open_seq, expected, "{step:?}");
            assert!(loaded.recovery.is_none(), "{step:?}");

            fs::write(data.path().join(REGISTRY_FILE), b"").unwrap();
            let loaded = load(data.path()).unwrap();
            assert_eq!(loaded.file.open_seq, fallback, "{step:?}");
            assert!(!loaded.recovery.unwrap().rebuilt, "{step:?}");
        }
    }

    // Ca 1: bản chính hỏng không có nội dung để giữ, nên lượt ghi kế không đụng bản liền trước.
    #[test]
    fn saving_over_a_damaged_registry_keeps_the_good_previous_one() {
        let data = tempfile::tempdir().unwrap();
        replace(data.path(), None, &book(1)).unwrap();
        replace(data.path(), Some(&book(1)), &book(2)).unwrap();
        fs::write(data.path().join(REGISTRY_FILE), b"{").unwrap();
        let loaded = load(data.path()).unwrap();
        assert!(loaded.current.is_none());
        replace(data.path(), loaded.current.as_deref(), &book(3)).unwrap();
        assert_eq!(fs::read(previous_path(data.path())).unwrap(), book(1));
    }
}
