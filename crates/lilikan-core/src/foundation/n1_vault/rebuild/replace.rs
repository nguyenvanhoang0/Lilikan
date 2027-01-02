//! Thao tác tệp khi thay một bản làm việc hỏng (P-G11). Sổ của adapter quyết thứ tự và việc làm nốt.

use std::{fs, path::Path};

use uuid::Uuid;

use super::super::{
    file_errors::{sharing_violation, wait_while_busy, with_file_retry},
    storage::{DbFile, Vault, WorkspaceHealth},
};
use crate::{
    common::{clock::Clock, error::AppError},
    foundation::n6_framework::{
        configuration::{MachineSettings, cfg_machine_settings_restore},
        session_recorder::keep_last_recording_choice,
    },
};

/// Bản làm việc ở `directory` có hỏng hay mất thật không. Chưa đọc được thì trả `op.timeout`, kho đang được
/// tiến trình khác giữ trả `vault.locked`: hai trường hợp đó không được coi là hỏng (P-G11, ca 3, 6b).
pub fn is_damaged(directory: &Path, vault_id: Uuid, clock: &dyn Clock) -> Result<bool, AppError> {
    match Vault::check_workspace(directory, vault_id, clock)? {
        WorkspaceHealth::Damaged => Ok(true),
        WorkspaceHealth::Sound => Ok(false),
        WorkspaceHealth::Busy => Err(sharing_violation()),
    }
}

/// Chờ các luồng cuối của phiên vừa đóng nhả kho, để không dời thư mục dưới chân một kết nối đang mở.
/// Hết hạn chờ trả `vault.locked`. Thư mục đã mất thì không có gì phải chờ.
pub fn wait_closed(directory: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    if !directory.try_exists()? || wait_while_busy(clock, || Vault::is_open(directory))? {
        Ok(())
    } else {
        Err(AppError::new("vault.locked"))
    }
}

/// Đổi tên thư mục bản làm việc trong cùng ổ, thử lại khi chương trình khác đang giữ tệp bên trong.
/// Hết lượt thử thì trả lỗi và thư mục còn nguyên chỗ cũ.
pub fn move_workspace(from: &Path, to: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    if let Some(parent) = to.parent() {
        with_file_retry(clock, || fs::create_dir_all(parent))?;
    }
    with_file_retry(clock, || fs::rename(from, to))
}

/// Chép nhật ký viết của bản cũ vào bản vừa dựng, kèm phần chưa gộp ở `-wal`, `-shm` (17 §6.6). Trả sai khi
/// bản cũ không có nhật ký đọc được, hoặc nhật ký đó chưa ghi gì (kho trống tự dựng vào chỗ kho đã mất): bản mới
/// giữ nhật ký của gói (P-G65). Cả hai kho phải đang đóng.
pub fn carry_journal(from: &Path, to: &Path, clock: &dyn Clock) -> Result<bool, AppError> {
    if !Vault::has_sound_journal(from)? {
        return Ok(false);
    }
    let name = |suffix: &str| format!("{}{suffix}", DbFile::Journal.name());
    let suffixes = ["-wal", "-shm", ""];
    let staged = |suffix: &str| to.join(format!("{}.carried", name(suffix)));
    let mut carried = Vec::new();
    for suffix in suffixes {
        let source = from.join(name(suffix));
        if source.try_exists()? {
            with_file_retry(clock, || fs::copy(&source, staged(suffix)))?;
            carried.push(suffix);
        }
    }
    // Chép đủ rồi mới thay, để hết chỗ giữa chừng không để lại nhật ký lẫn của hai kho.
    for suffix in suffixes {
        let target = to.join(name(suffix));
        if target.try_exists()? {
            with_file_retry(clock, || fs::remove_file(&target))?;
        }
    }
    for suffix in carried {
        with_file_retry(clock, || fs::rename(staged(suffix), to.join(name(suffix))))?;
    }
    Ok(true)
}

/// Kho hỏng mất luôn bản chép thiết lập mà nhật ký của máy còn: «Ghi hoạt động» lấy theo nhật ký đó, bỏ lựa chọn
/// mà lượt dựng đã lấy từ nhật ký của gói (P-C50). Gọi sau `carry_journal`, khi kho ở `directory` đang đóng.
pub fn recording_from_journal(directory: &Path) -> Result<(), AppError> {
    let vault = Vault::open(directory)?;
    let now = vault.utc_now_ms()?;
    cfg_machine_settings_restore(&vault, &MachineSettings::default(), now)?;
    keep_last_recording_choice(&vault, now)
}
