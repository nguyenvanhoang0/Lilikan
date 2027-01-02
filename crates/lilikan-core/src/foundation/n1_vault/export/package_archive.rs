//! Xuất một Truyện thành một tệp gói `.lilikan` nhập lại được (P-A90).
//!
//! Lượt này không ghi gì vào kho, kể cả hàng việc nền: kho chỉ đọc là lúc tác giả cần mang truyện
//! đi nhất. Tiến độ do bên gọi giữ trong bộ nhớ.

use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use serde_json::json;
use uuid::Uuid;

use super::{
    files::{PUBLICATION, export_io, occupied, output_directory, remove_temporary, safe_name},
    snapshot::require_active_story,
};
use crate::{
    common::{
        breakpoint::breakpoint,
        clock::{Clock, SystemClock},
        error::AppError,
        id::StoryId,
    },
    foundation::n1_vault::{
        import::{limits::Limits, verify_archive},
        jobs::{JobPhase, JobStatus},
        package::{
            CaptureRequest, CodecRegistry, HeldSnapshot, HistoryPolicy, PackageScope, StagingIo,
        },
        storage::{DbFile, Vault},
    },
};

const EXTENSION: &str = "lilikan";

/// Một lượt xuất gói. `job_id` chỉ đặt tên tệp tạm.
pub struct PackageExportRequest {
    pub job_id: Uuid,
    pub story_id: StoryId,
    /// Đường dẫn đủ của tệp gói.
    pub destination: PathBuf,
    /// Chỉ đặt khi tác giả đã đồng ý thay tệp trùng tên.
    pub replace_existing: bool,
    pub policy_version: u32,
    pub config_version: u32,
}

/// Lượt xuất đã chốt mốc kho; gõ tiếp sau đó không vào gói.
pub struct PackageExport {
    vault: Vault,
    snapshot: HeldSnapshot,
    directory: PathBuf,
    name: String,
    job_id: Uuid,
    replace_existing: bool,
    limits: Limits,
}

impl Vault {
    /// Tên tệp gợi ý «Tên Truyện · ngày.lilikan», ngày theo giờ trên máy.
    /// Truyện đã xóa trả `notfound.object`, ở Lưu trữ trả `notfound.archived`.
    pub fn package_file_name(
        &self,
        story_id: StoryId,
        local_utc_ms: i64,
    ) -> Result<String, AppError> {
        let (title, day) = self.read(DbFile::Workspace, |conn| {
            require_active_story(conn, story_id)?;
            Ok(conn.query_row(
                "SELECT title, date(?2, 'unixepoch') FROM stories WHERE story_id = ?1",
                (story_id.to_bytes(), local_utc_ms.div_euclid(1000)),
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )?)
        })?;
        safe_name(
            Path::new(""),
            "",
            &title,
            &format!(" · {day}.{EXTENSION}"),
            "Chưa đặt tên",
        )
    }

    /// Chốt mốc của Truyện trong một giao dịch đọc, chưa ghi gì ra đích.
    /// Dữ liệu của mô-đun chưa có codec trả `io.unreadable` như lượt sao lưu.
    pub fn prepare_package_export(
        &self,
        req: &PackageExportRequest,
        codecs: &CodecRegistry<'_>,
    ) -> Result<PackageExport, AppError> {
        let invalid =
            || AppError::new("input.invalid").with_detail("Expected a destination file path");
        let name = req
            .destination
            .file_name()
            .and_then(OsStr::to_str)
            .ok_or_else(invalid)?
            .to_owned();
        let directory = output_directory(req.destination.parent().ok_or_else(invalid)?)?;
        self.read(DbFile::Workspace, |conn| {
            require_active_story(conn, req.story_id)
        })?;
        let snapshot = HeldSnapshot::capture(
            self,
            &CaptureRequest {
                destination: &directory,
                job_id: req.job_id,
                scope: PackageScope::Story(req.story_id.0),
                history: HistoryPolicy::Full,
                policy_version: req.policy_version,
                config_version: req.config_version,
            },
            codecs,
        )?;
        Ok(PackageExport {
            vault: self.clone(),
            snapshot,
            directory,
            name,
            job_id: req.job_id,
            replace_existing: req.replace_existing,
            limits: Limits::from_catalog()?,
        })
    }
}

impl PackageExport {
    /// Tệp tạm của lượt này, cạnh đích. Bên gọi nhớ nơi đó để dọn khi app tắt giữa lượt (P-C50).
    pub fn temporary_path(&self) -> PathBuf {
        self.directory.join(temporary_name(self.job_id))
    }

    /// Ghi tệp tạm cạnh đích, đọc lại đối chiếu với kê khai rồi mới đổi tên.
    /// Hủy trả `op.cancelled`; tệp trùng tên chưa được thay trả `conflict.state` với `exists`;
    /// lỗi đích theo P-A23. Mọi lỗi đều giữ tệp cũ và dọn tệp tạm.
    pub fn run(self, cancel: &AtomicBool) -> Result<JobStatus, AppError> {
        self.run_with_clock(cancel, &SystemClock::default())
    }

    fn run_with_clock(self, cancel: &AtomicBool, clock: &dyn Clock) -> Result<JobStatus, AppError> {
        let io = StagingIo(Some(clock));
        let target = self.directory.join(&self.name);
        self.check_target(&target)?;
        let temporary = Temporary(self.temporary_path());
        let (mut size, total) = self.write(&temporary.0, true, io, cancel)?;
        if total > size.saturating_mul(self.limits.ratio) {
            // Bộ nhập từ chối gói nén quá chặt. Ghi lại không nén, từ đúng mốc đang giữ.
            size = self.write(&temporary.0, false, io, cancel)?.0;
        }
        breakpoint!("package_export.after_write");
        verify_archive(&temporary.0, self.limits, cancel)?;
        check_cancelled(cancel)?;
        {
            let _guard = PUBLICATION.lock().map_err(|error| {
                AppError::new("internal.bug")
                    .with_detail(format!("Export publication lock: {error}"))
            })?;
            // Tệp có thể vừa xuất hiện sau lúc tác giả chọn nơi lưu (ca 11).
            self.check_target(&target)?;
            io.rename("package_export.rename", &temporary.0, &target)?;
        }
        #[cfg(unix)]
        fs::File::open(&self.directory)
            .and_then(|directory| directory.sync_all())
            .map_err(export_io)?;
        Ok(JobStatus {
            phase: JobPhase::Done,
            item_count: 1,
            receipt: Some(json!({ "file_name": self.name, "size_bytes": size })),
        })
    }

    fn write(
        &self,
        temporary: &Path,
        compress: bool,
        io: StagingIo<'_>,
        cancel: &AtomicBool,
    ) -> Result<(u64, u64), AppError> {
        check_cancelled(cancel)?;
        remove_temporary(temporary)?;
        let file = io.create("package_export.create", temporary)?;
        self.snapshot.write_archive(
            &self.vault,
            file,
            compress,
            self.limits,
            (io, &mut |_| check_cancelled(cancel)),
        )
    }

    fn check_target(&self, target: &Path) -> Result<(), AppError> {
        match fs::symlink_metadata(target) {
            Ok(metadata) if self.replace_existing && metadata.is_file() => Ok(()),
            Ok(_) => Err(occupied([self.name.clone()])),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(export_io(error)),
        }
    }
}

fn check_cancelled(cancel: &AtomicBool) -> Result<(), AppError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(AppError::new("op.cancelled"));
    }
    Ok(())
}

/// Tên tệp tạm của một lượt xuất gói; mã lượt ở trong tên nên không trùng tệp của tác giả.
pub fn temporary_name(job_id: Uuid) -> String {
    format!(".{}.tmp", job_id.simple())
}

/// Dọn tệp tạm ở mọi lối ra; đổi tên xong thì không còn gì để dọn.
struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests;
