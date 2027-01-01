//! Đưa nhật ký viết của bản sao lưu vào vùng dựng (P-G65). Nhật ký hỏng không làm hỏng lượt phục hồi truyện.

use std::{
    fs::{self, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;
use uuid::Uuid;

use super::super::{
    backup::{BackupJournal, JOURNAL, backup_journal, sync_directory},
    file_errors::{with_file_retry, write_chunk_at},
    package::StagingIo,
    storage::{Vault, adopt_journal},
};
use crate::{
    common::{breakpoint::breakpoint, clock::Clock, error::AppError},
    foundation::n6_framework::session_recorder::keep_recording_off,
};

const INCOMING: &str = ".tmp-restore-journal.sqlite3";

/// Nhật ký viết của lượt phục hồi: đã về, bản sao lưu không kèm, hoặc lý do chưa về.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum JournalRestore {
    Restored,
    NotIncluded,
    /// Bản sao lưu ghi có nhật ký nhưng tệp không còn.
    Missing,
    /// Sai băm, cắt cụt hoặc không phải nhật ký.
    Damaged,
    /// Chưa đọc được tệp lúc phục hồi (ổ bị rút, tệp đang bị khóa). Chưa biết nhật ký còn tốt hay không.
    Unreadable,
    /// Do bản app mới hơn tạo.
    FormatNewer,
}

/// Chép, kiểm, đổi mã kho trên tệp tạm rồi mới đổi tên thành nhật ký của kho đang dựng.
/// Chỉ lỗi ở phía đích (hết đĩa, không ghi được) mới là lỗi của cả lượt, để gửi lại cùng việc.
pub(super) fn restore_journal(
    package: &Path,
    manifest_sha256: [u8; 32],
    stage: &Path,
    vault_id: Uuid,
    clock: &dyn Clock,
) -> Result<JournalRestore, AppError> {
    let io = StagingIo(Some(clock));
    let (source, hash) = match backup_journal(package, manifest_sha256, io) {
        BackupJournal::NotIncluded => return Ok(JournalRestore::NotIncluded),
        BackupJournal::Missing => return Ok(JournalRestore::Missing),
        BackupJournal::Damaged => return Ok(JournalRestore::Damaged),
        BackupJournal::Unreadable => return Ok(JournalRestore::Unreadable),
        BackupJournal::Present { path, sha256 } => (path, sha256),
    };
    let incoming = Incoming(stage.join(INCOMING));
    match copy(&source, &incoming.0, clock)? {
        None => return Ok(JournalRestore::Unreadable),
        Some(copied) if copied != hash => return Ok(JournalRestore::Damaged),
        Some(_) => {}
    }
    if let Err(error) = adopt_journal(&incoming.0, vault_id) {
        return match error.code.as_str() {
            "vault.format_newer" => Ok(JournalRestore::FormatNewer),
            "db.disk_full" | "io.disk_full" | "db.busy" | "io.permission" => Err(error),
            _ => Ok(JournalRestore::Damaged),
        };
    }
    breakpoint!("rebuild.before_journal_rename");
    let journal = stage.join(JOURNAL);
    // Tệp phụ của nhật ký trống mà lượt dựng vừa tạo không được đi cùng tệp mới.
    for name in sidecars(&journal) {
        remove(&name, clock)?;
    }
    io.rename("rebuild.rename_journal", &incoming.0, &journal)?;
    sync_directory(io, stage)?;
    breakpoint!("rebuild.after_journal_rename");
    let vault = Vault::open(stage)?;
    keep_recording_off(&vault, vault.utc_now_ms()?)?;
    Ok(JournalRestore::Restored)
}

/// Trả băm của phần đã chép, hoặc `None` khi nguồn không đọc được.
fn copy(source: &Path, target: &Path, clock: &dyn Clock) -> Result<Option<String>, AppError> {
    let io = StagingIo(Some(clock));
    let Ok(mut source) = io.open("rebuild.open_journal", source) else {
        return Ok(None);
    };
    let mut output = with_file_retry(clock, || {
        OpenOptions::new().write(true).create_new(true).open(target)
    })?;
    let mut digest = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    let mut offset = 0;
    loop {
        let Ok(len) = io.run(|| source.read(&mut buffer)) else {
            return Ok(None);
        };
        if len == 0 {
            break;
        }
        let bytes = &buffer[..len];
        write_chunk_at(clock, &mut output, offset, bytes, "rebuild.copy_journal")?;
        digest.update(bytes);
        offset += len as u64;
    }
    with_file_retry(clock, || output.sync_all())?;
    Ok(Some(format!("{:x}", digest.finalize())))
}

fn sidecars(path: &Path) -> [PathBuf; 2] {
    ["-wal", "-shm"].map(|suffix| {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        name.into()
    })
}

fn remove(path: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    with_file_retry(clock, || match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    })
}

/// Bản đang nhận trong vùng dựng. Không được đưa vào kho thì bỏ, không để lại nhật ký dở.
struct Incoming(PathBuf);

impl Drop for Incoming {
    fn drop(&mut self) {
        for path in sidecars(&self.0).iter().chain([&self.0]) {
            let _ = fs::remove_file(path);
        }
    }
}
