//! Tệp chép mọi thiết lập của máy cho từng kho, đặt cạnh sổ kho (P-G11, ca 10b): kho hỏng nặng thì vẫn biết
//! tác giả đang dùng chủ đề nào, sao lưu vào đâu.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use lilikan_core::{
    common::error::AppError,
    foundation::{
        n1_vault::storage::Vault,
        n6_framework::configuration::{
            MachineSettings, cfg_machine_settings, cfg_machine_settings_closed,
        },
    },
};
use uuid::Uuid;

use super::VAULTS_DIRECTORY;

/// Đọc kho rồi thay tệp phải đi liền nhau, để hai lượt đổi thiết lập cùng lúc không để lại bản cũ hơn.
static COPYING: Mutex<()> = Mutex::new(());

fn copy_path(data: &Path, vault_id: Uuid) -> PathBuf {
    data.join(VAULTS_DIRECTORY)
        .with_extension("settings")
        .join(format!("{vault_id}.json"))
}

/// Chép lại sau khi thiết lập đổi hoặc kho vừa mở. Bản chính nằm trong kho nên chép lỗi không làm hỏng
/// việc đang chạy: lần đổi hay lần mở sau chép lại.
pub(crate) fn keep_copy(data: &Path, vault_id: Option<Uuid>, vault: &Vault) {
    if let Some(vault_id) = vault_id {
        let _ = write_copy(&copy_path(data, vault_id), vault);
    }
}

fn write_copy(path: &Path, vault: &Vault) -> Result<(), AppError> {
    let _turn = COPYING.lock().unwrap_or_else(PoisonError::into_inner);
    let bytes = serde_json::to_vec_pretty(&cfg_machine_settings(vault)?)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    if fs::read(path).is_ok_and(|saved| saved == bytes) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let staging = path.with_extension("json.tmp");
    fs::write(&staging, bytes)?;
    fs::rename(&staging, path)?;
    Ok(())
}

/// Thiết lập của một kho không mở được: đọc thẳng trong bản làm việc nếu nó còn mang mã kho này, không được thì
/// lấy tệp chép. Kho trống dựng thay chỗ kho đã mất chỉ có mặc định, không phải lựa chọn của tác giả.
/// Rỗng khi cả hai đều không đọc được.
pub(super) fn rescue(data: &Path, workspace: &Path, vault_id: Uuid) -> Option<MachineSettings> {
    if let Ok(settings) = cfg_machine_settings_closed(workspace, vault_id) {
        return Some(settings);
    }
    serde_json::from_slice(&fs::read(copy_path(data, vault_id)).ok()?).ok()
}
