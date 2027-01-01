//! Ánh xạ lỗi và ngân sách thử lại của thao tác tệp bộ tệp.

#![allow(dead_code, reason = "P-A16, P-A17 và P-A18 sẽ nối điểm gọi")]

use std::{
    fs::File,
    io::{self, Seek, SeekFrom},
    sync::LazyLock,
    time::Duration,
};

use serde::Deserialize;
use serde_json::json;

use crate::common::{
    clock::Clock,
    error::{AppError, FieldError},
};

#[derive(Clone, Copy)]
enum FileError {
    Permission,
    DiskFull,
    SharingViolation,
    PathRejected,
    TargetLost,
    Unclassified,
}

impl FileError {
    fn from_io(error: &io::Error) -> Self {
        // Mã do hệ điều hành trả và mã Win32 tiêm trong bộ thử có nguồn riêng.
        let code = if cfg!(windows) {
            error.raw_os_error()
        } else {
            None
        };
        #[cfg(test)]
        let code = code.or_else(|| crate::common::file_ops::injected_win32_code(error));
        if let Some(code) = code {
            return match code {
                5 | 19 => Self::Permission,
                39 | 112 => Self::DiskFull,
                32 | 33 => Self::SharingViolation,
                111 | 123 | 161 | 206 => Self::PathRejected,
                2 | 3 | 21 | 53 | 64 | 67 | 1167 => Self::TargetLost,
                _ => Self::Unclassified,
            };
        }

        match error.kind() {
            io::ErrorKind::PermissionDenied => Self::Permission,
            io::ErrorKind::StorageFull => Self::DiskFull,
            _ => Self::Unclassified,
        }
    }

    fn into_app_error(self) -> AppError {
        let (code, reason) = match self {
            Self::Permission => return AppError::new("io.permission"),
            Self::DiskFull => return AppError::new("io.disk_full"),
            Self::SharingViolation => ("op.timeout", "share_violation"),
            Self::PathRejected => ("input.invalid", "path_rejected"),
            Self::TargetLost => ("io.unreadable", "target_lost"),
            Self::Unclassified => ("io.unreadable", "unclassified"),
        };
        let mut error = AppError::new(code).with_detail(json!({ "reason": reason }).to_string());
        if matches!(self, Self::PathRejected) {
            error.fields = Some(vec![FieldError {
                field: "destination".into(),
                reason_key: reason.into(),
            }]);
        }
        error
    }
}

/// Lỗi của thư mục đích đã mất hay đường dẫn hệ điều hành không nhận (P-G29, ca 9).
/// Trả `None` với mọi lỗi khác để bên gọi giữ cách ánh xạ của mình.
pub(super) fn destination_error(error: &io::Error) -> Option<AppError> {
    let failure = match FileError::from_io(error) {
        // Ngoài Windows không có mã Win32, chỉ có loại lỗi.
        FileError::Unclassified => match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => FileError::TargetLost,
            io::ErrorKind::InvalidInput | io::ErrorKind::InvalidFilename => FileError::PathRejected,
            _ => return None,
        },
        failure => failure,
    };
    matches!(failure, FileError::TargetLost | FileError::PathRejected)
        .then(|| failure.into_app_error())
}

#[derive(Clone, Copy)]
struct RetryPolicy {
    retries: usize,
    initial_delay: Duration,
    time_limit: Duration,
}

impl RetryPolicy {
    fn catalog() -> Result<Self, AppError> {
        #[derive(Deserialize)]
        struct Defaults {
            goi: PackageDefaults,
        }

        #[derive(Deserialize)]
        struct PackageDefaults {
            #[serde(rename = "thu_lai_khoa_chia_se_so_lan")]
            retries: Parameter<usize>,
            #[serde(rename = "thu_lai_khoa_chia_se_cach")]
            initial_delay_ms: Parameter<u64>,
            #[serde(rename = "thu_lai_khoa_chia_se_tran")]
            time_limit_ms: Parameter<u64>,
        }

        #[derive(Deserialize)]
        struct Parameter<T> {
            #[serde(rename = "gia_tri")]
            value: T,
        }

        static POLICY: LazyLock<Result<RetryPolicy, AppError>> = LazyLock::new(|| {
            let defaults: Defaults = toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
            )))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            Ok(RetryPolicy {
                retries: defaults.goi.retries.value,
                initial_delay: Duration::from_millis(defaults.goi.initial_delay_ms.value),
                time_limit: Duration::from_millis(defaults.goi.time_limit_ms.value),
            })
        });
        POLICY.clone()
    }
}

/// Bọc một thao tác tệp bộ tệp có thể gọi lại an toàn khi gặp khóa chia sẻ.
/// Trả lỗi theo danh mục. Khóa kéo dài đến trần lượt hoặc thời gian trả `op.timeout`.
/// Bên gọi phân nhánh qua `code` và `fields`, rồi xác nhận thay đổi trạng thái sau thành công.
/// `detail` chứa chi tiết để chẩn đoán.
pub(super) fn with_file_retry<T>(
    clock: &dyn Clock,
    operation: impl FnMut() -> io::Result<T>,
) -> Result<T, AppError> {
    retry_file_operation(clock, RetryPolicy::catalog()?, operation)
}

/// Hỏi lại `is_busy` theo cùng ngân sách thử lại. Trả sai khi hết lượt mà vẫn bận.
pub(super) fn wait_while_busy(
    clock: &dyn Clock,
    mut is_busy: impl FnMut() -> Result<bool, AppError>,
) -> Result<bool, AppError> {
    let policy = RetryPolicy::catalog()?;
    let started = clock.monotonic_elapsed();
    let mut delay = policy.initial_delay;
    for _ in 0..policy.retries {
        if !is_busy()? {
            return Ok(true);
        }
        let elapsed = clock.monotonic_elapsed().saturating_sub(started);
        let remaining = policy.time_limit.saturating_sub(elapsed);
        if remaining.is_zero() {
            return Ok(false);
        }
        clock.wait(delay.min(remaining));
        delay = delay.saturating_mul(2);
    }
    Ok(!is_busy()?)
}

/// Lỗi của tệp bị chương trình khác giữ quá ngân sách thử lại.
pub(super) fn sharing_violation() -> AppError {
    FileError::SharingViolation.into_app_error()
}

/// Ghi một khối tại đúng độ lệch, kể cả khi lần ghi trước chỉ ghi được một phần.
pub(super) fn write_chunk_at(
    clock: &dyn Clock,
    file: &mut File,
    offset: u64,
    bytes: &[u8],
    fault_point: &'static str,
) -> Result<(), AppError> {
    with_file_retry(clock, || {
        file.seek(SeekFrom::Start(offset))?;
        #[cfg(test)]
        return crate::common::file_ops::write_all(fault_point, file, bytes);
        #[cfg(not(test))]
        {
            let _ = fault_point;
            io::Write::write_all(file, bytes)
        }
    })
}

fn retry_file_operation<T>(
    clock: &dyn Clock,
    policy: RetryPolicy,
    mut operation: impl FnMut() -> io::Result<T>,
) -> Result<T, AppError> {
    let started = clock.monotonic_elapsed();
    let elapsed = || clock.monotonic_elapsed().saturating_sub(started);
    let mut retries_left = policy.retries;
    let mut delay = policy.initial_delay;

    loop {
        #[cfg(test)]
        let result = crate::common::file_ops::with_win32_fault_source(&mut operation);
        #[cfg(not(test))]
        let result = operation();

        let failure = match result {
            Ok(value) => return Ok(value),
            Err(error) => FileError::from_io(&error),
        };
        let remaining = policy.time_limit.saturating_sub(elapsed());
        if !matches!(failure, FileError::SharingViolation)
            || retries_left == 0
            || remaining.is_zero()
        {
            return Err(failure.into_app_error());
        }

        clock.wait(delay.min(remaining));
        // Cắt lần chờ cuối và không bắt đầu lượt I/O mới tại đúng trần.
        if elapsed() >= policy.time_limit {
            return Err(failure.into_app_error());
        }
        delay = delay.saturating_mul(2);
        retries_left -= 1;
    }
}

#[cfg(test)]
mod tests;
