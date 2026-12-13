//! Ánh xạ lỗi và ngân sách thử lại của thao tác tệp bộ tệp.

#![allow(dead_code, reason = "P-A16, P-A17 và P-A18 sẽ nối điểm gọi")]

use std::{io, sync::LazyLock, thread, time::Duration};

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
    fn from_io(error: &io::Error, win32: bool) -> Self {
        // Mã Win32 và errno có thể cùng số nhưng khác nghĩa, kể cả khi tiêm lỗi trên Linux.
        if let (true, Some(code)) = (win32, error.raw_os_error()) {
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
/// Bên gọi giữ bản đã công bố và chỉ xác nhận thay đổi trạng thái sau khi thao tác thành công.
pub(super) fn with_file_retry<T>(
    clock: &dyn Clock,
    operation: impl FnMut() -> io::Result<T>,
) -> Result<T, AppError> {
    retry_file_operation(
        clock,
        thread::sleep,
        RetryPolicy::catalog()?,
        cfg!(windows),
        operation,
    )
}

fn retry_file_operation<T>(
    clock: &dyn Clock,
    mut wait: impl FnMut(Duration),
    policy: RetryPolicy,
    win32: bool,
    mut operation: impl FnMut() -> io::Result<T>,
) -> Result<T, AppError> {
    let started = clock.monotonic_elapsed();
    let elapsed = || clock.monotonic_elapsed().saturating_sub(started);
    let mut retries_left = policy.retries;
    let mut delay = policy.initial_delay;

    loop {
        let failure = match operation() {
            Ok(value) => return Ok(value),
            Err(error) => FileError::from_io(&error, win32),
        };
        let remaining = policy.time_limit.saturating_sub(elapsed());
        if !matches!(failure, FileError::SharingViolation)
            || retries_left == 0
            || remaining.is_zero()
        {
            return Err(failure.into_app_error());
        }

        wait(delay.min(remaining));
        // Cắt lần chờ cuối và không bắt đầu lượt I/O mới tại đúng trần.
        if elapsed() >= policy.time_limit {
            return Err(failure.into_app_error());
        }
        delay = delay.saturating_mul(2);
        retries_left -= 1;
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::RefCell,
        fs::{self, OpenOptions},
        io,
        num::NonZeroUsize,
        path::PathBuf,
        time::Duration,
    };

    use serde_json::{Value, json};
    use uuid::Uuid;

    use super::{RetryPolicy, retry_file_operation, with_file_retry};
    use crate::common::{
        clock::{Clock, TestClock},
        error::AppError,
        file_ops::{self, Fault},
    };

    const RENAME: &str = "package.rename_tmp";
    const OPEN: &str = "package.open_destination";
    const WRITE: &str = "package.write_tmp";

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("lilikan-package-{}", Uuid::new_v4()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct Trace {
        clock: TestClock,
        visits: RefCell<Vec<(&'static str, Duration)>>,
        waits: RefCell<Vec<Duration>>,
    }

    impl Trace {
        fn new() -> Self {
            Self {
                clock: TestClock::new(0),
                visits: RefCell::new(Vec::new()),
                waits: RefCell::new(Vec::new()),
            }
        }

        fn run<T>(
            &self,
            point: &'static str,
            win32: bool,
            policy: RetryPolicy,
            mut operation: impl FnMut(usize) -> io::Result<T>,
        ) -> Result<T, AppError> {
            retry_file_operation(
                &self.clock,
                |delay| {
                    self.waits.borrow_mut().push(delay);
                    self.clock.advance_ms(delay.as_millis().try_into().unwrap());
                },
                policy,
                win32,
                || {
                    let mut visits = self.visits.borrow_mut();
                    visits.push((point, self.clock.monotonic_elapsed()));
                    let attempt = visits.len();
                    drop(visits);
                    operation(attempt)
                },
            )
        }

        fn assert_timing(&self, point: &'static str, visits_ms: &[u64], waits_ms: &[u64]) {
            let visits: Vec<_> = visits_ms
                .iter()
                .map(|ms| (point, Duration::from_millis(*ms)))
                .collect();
            let waits: Vec<_> = waits_ms
                .iter()
                .copied()
                .map(Duration::from_millis)
                .collect();
            assert_eq!(*self.visits.borrow(), visits);
            assert_eq!(*self.waits.borrow(), waits);
        }
    }

    fn at(point: &'static str, visit: usize, fault: Fault) -> (&'static str, NonZeroUsize, Fault) {
        (point, NonZeroUsize::new(visit).unwrap(), fault)
    }

    fn assert_reason(error: &AppError, code: &str, reason: &str) {
        assert_eq!(error.code, code, "{error:?}");
        let detail: Value = serde_json::from_str(error.detail.as_deref().unwrap()).unwrap();
        assert_eq!(detail, json!({ "reason": reason }));
    }

    fn assert_timeout(error: &AppError) {
        assert_reason(error, "op.timeout", "share_violation");
        assert!(error.retry);
    }

    struct Publication {
        directory: TempDir,
        successes: usize,
    }

    impl Publication {
        fn staged() -> Self {
            let directory = TempDir::new();
            for (file, bytes) in [("40", b"old"), ("41.tmp", b"new")] {
                fs::write(directory.0.join(file), bytes).unwrap();
            }
            for marker in ["current", "coverage"] {
                fs::write(directory.0.join(marker), b"40").unwrap();
            }
            Self {
                directory,
                successes: 0,
            }
        }

        fn publish(
            &mut self,
            trace: &Trace,
            policy: RetryPolicy,
            schedule: &[(&'static str, NonZeroUsize, Fault)],
            before_rename: impl Fn(usize),
        ) -> (Result<(), AppError>, Result<usize, AppError>) {
            let root = &self.directory.0;
            let mut observed = None;
            let registry = file_ops::with_faults(schedule, || {
                let result = trace.run(RENAME, true, policy, |attempt| {
                    before_rename(attempt);
                    file_ops::rename(RENAME, &root.join("41.tmp"), &root.join("41"))?;
                    self.successes += 1;
                    Ok(())
                });
                observed = Some(result);
            });
            let result = observed.unwrap();
            if result.is_ok() {
                for marker in ["current", "coverage"] {
                    fs::write(root.join(marker), b"41").unwrap();
                }
            }
            (result, registry.map(|(_, visits)| visits[RENAME]))
        }

        fn assert_state(&self, published: bool) {
            let root = &self.directory.0;
            assert_eq!(fs::read(root.join("40")).unwrap(), b"old");
            assert_eq!(self.successes, usize::from(published));
            let generation = if published { b"41" } else { b"40" };
            for marker in ["current", "coverage"] {
                assert_eq!(fs::read(root.join(marker)).unwrap(), generation);
            }
            if published {
                assert_eq!(fs::read(root.join("41")).unwrap(), b"new");
                assert!(!root.join("41.tmp").exists());
            } else {
                assert_eq!(fs::read(root.join("41.tmp")).unwrap(), b"new");
                assert!(!root.join("41").exists());
            }
        }
    }

    #[test]
    fn round_one_package_api_replays_sharing_faults() {
        // Nghiệm thu P-A23, B1: A16–A18 gọi đúng hàm công bố dùng trong sản phẩm.
        let clock = TestClock::new(0);
        let publication = Publication::staged();
        let root = &publication.directory.0;
        let mut result = None;
        let mut times = Vec::new();
        let schedule = [
            at(RENAME, 1, Fault::SharingViolation),
            at(RENAME, 2, Fault::SharingViolation),
        ];
        let registry = file_ops::with_faults(&schedule, || {
            result = Some(with_file_retry(&clock, || {
                times.push(clock.monotonic_elapsed());
                file_ops::rename(RENAME, &root.join("41.tmp"), &root.join("41"))
            }));
        });
        assert_eq!(result, Some(Ok(())), "{registry:?}; {times:?}");
        assert_eq!(registry.unwrap().1[RENAME], 3);
        assert_eq!(times, [0, 100, 300].map(Duration::from_millis));
        assert_eq!(fs::read(root.join("41")).unwrap(), b"new");
        assert!(!root.join("41.tmp").exists());
    }

    #[test]
    fn round_one_package_api_exhausts_at_virtual_deadline() {
        // Nghiệm thu P-A23, B1: chỉ năm lượt I/O trong ngân sách mặc định.
        let clock = TestClock::new(0);
        let publication = Publication::staged();
        let root = &publication.directory.0;
        let mut result = None;
        let mut times = Vec::new();
        let schedule: Vec<_> = (1..=5)
            .map(|visit| at(RENAME, visit, Fault::SharingViolation))
            .collect();
        let registry = file_ops::with_faults(&schedule, || {
            result = Some(with_file_retry(&clock, || {
                times.push(clock.monotonic_elapsed());
                file_ops::rename(RENAME, &root.join("41.tmp"), &root.join("41"))
            }));
        });
        let error = result.unwrap().unwrap_err();
        assert_eq!(
            error.code, "op.timeout",
            "{error:?}; {registry:?}; {times:?}"
        );
        assert_timeout(&error);
        assert_eq!(registry.unwrap().1[RENAME], 5);
        assert_eq!(times, [0, 100, 300, 700, 1500].map(Duration::from_millis));
        assert_eq!(clock.monotonic_elapsed(), Duration::from_millis(3000));
        publication.assert_state(false);
    }

    #[test]
    fn round_one_probe_windows_wait_uses_clock() {
        // Tái hiện riêng đường chờ trước khi nối đồng hồ, kể cả trên Linux.
        let clock = TestClock::new(0);
        let mut calls = 0;
        let result = retry_file_operation(
            &clock,
            std::thread::sleep,
            RetryPolicy::catalog().unwrap(),
            true,
            || {
                calls += 1;
                Err::<(), _>(io::Error::from_raw_os_error(32))
            },
        );
        assert_timeout(&result.unwrap_err());
        assert_eq!(
            (calls, clock.monotonic_elapsed()),
            (5, Duration::from_millis(3000))
        );
    }

    #[test]
    fn publishes_once_after_two_sharing_violations() {
        // Nghiệm thu P-A23: ô 1, chạm đổi tên ba lượt và công bố một lần.
        let trace = Trace::new();
        let mut publication = Publication::staged();
        let (result, registry) = publication.publish(
            &trace,
            RetryPolicy::catalog().unwrap(),
            &[
                at(RENAME, 1, Fault::SharingViolation),
                at(RENAME, 2, Fault::SharingViolation),
            ],
            |_| {},
        );
        assert!(
            result.is_ok(),
            "{result:?}; {registry:?}; {:?}",
            trace.visits
        );
        assert_eq!(registry.unwrap(), 3);
        trace.assert_timing(RENAME, &[0, 100, 300], &[100, 200]);
        publication.assert_state(true);
    }

    #[test]
    fn persistent_lock_stops_at_retry_limit_or_time_limit() {
        // Nghiệm thu P-A23: ô 2, kiểm độc lập trần lượt và trần thời gian.
        let defaults = RetryPolicy::catalog().unwrap();
        for (policy, visits, waits) in [
            (
                RetryPolicy {
                    time_limit: Duration::from_millis(3200),
                    ..defaults
                },
                &[0, 100, 300, 700, 1500, 3100][..],
                &[100, 200, 400, 800, 1600][..],
            ),
            (
                defaults,
                &[0, 100, 300, 700, 1500][..],
                &[100, 200, 400, 800, 1500][..],
            ),
        ] {
            let trace = Trace::new();
            let mut publication = Publication::staged();
            let schedule: Vec<_> = (1..=visits.len())
                .map(|visit| at(RENAME, visit, Fault::SharingViolation))
                .collect();
            let (result, registry) = publication.publish(&trace, policy, &schedule, |_| {});
            let error = result.unwrap_err();
            assert_eq!(
                error.code, "op.timeout",
                "{error:?}; {registry:?}; {:?}",
                trace.visits
            );
            assert_timeout(&error);
            assert_eq!(registry.unwrap(), visits.len());
            trace.assert_timing(RENAME, visits, waits);
            assert_eq!(
                trace.clock.monotonic_elapsed(),
                Duration::from_millis(waits.iter().sum())
            );
            publication.assert_state(false);
        }
    }

    #[test]
    fn stops_if_third_retry_crosses_the_deadline() {
        // Nghiệm thu P-A23: ô 3, lượt đầu và ba lượt thử lại.
        let trace = Trace::new();
        let mut publication = Publication::staged();
        let schedule: Vec<_> = (1..=4)
            .map(|visit| at(RENAME, visit, Fault::SharingViolation))
            .collect();
        let (result, registry) = publication.publish(
            &trace,
            RetryPolicy::catalog().unwrap(),
            &schedule,
            |attempt| {
                if attempt == 4 {
                    trace.clock.advance_ms(2301);
                }
            },
        );
        let error = result.unwrap_err();
        assert_eq!(
            error.code, "op.timeout",
            "{error:?}; {registry:?}; {:?}",
            trace.visits
        );
        assert_timeout(&error);
        assert_eq!(registry.unwrap(), 4);
        trace.assert_timing(RENAME, &[0, 100, 300, 700], &[100, 200, 400]);
        assert_eq!(trace.clock.monotonic_elapsed(), Duration::from_millis(3001));
        publication.assert_state(false);
    }

    #[test]
    fn denied_rename_stops_on_first_visit() {
        // Nghiệm thu P-A23: ô 4, mã Win32 5 tại đổi tên.
        let trace = Trace::new();
        let mut publication = Publication::staged();
        let (result, registry) = publication.publish(
            &trace,
            RetryPolicy::catalog().unwrap(),
            &[at(RENAME, 1, Fault::AccessDenied)],
            |_| {},
        );
        assert_eq!(registry.unwrap(), 1);
        trace.assert_timing(RENAME, &[0], &[]);
        publication.assert_state(false);
        assert_eq!(result.unwrap_err().code, "io.permission");
    }

    #[test]
    fn maps_read_only_to_permission() {
        // Nghiệm thu P-A23: ô 5, mã Win32 19 ở biên mở tệp.
        let trace = Trace::new();
        let result = trace.run(OPEN, true, RetryPolicy::catalog().unwrap(), |_| {
            Err::<(), _>(io::Error::from_raw_os_error(19))
        });
        trace.assert_timing(OPEN, &[0], &[]);
        assert_eq!(result.unwrap_err().code, "io.permission");
    }

    #[test]
    fn full_disk_leaves_exact_prefix_for_cleanup() {
        // Nghiệm thu P-A23: ô 6, ghi đúng tiền tố rồi dừng ở mã 112.
        let temp = TempDir::new();
        let path = temp.0.join("staging");
        let mut file = fs::File::create(&path).unwrap();
        let bytes: Vec<_> = (0_u8..=254).cycle().take(1000).collect();
        let trace = Trace::new();
        let (result, registry) = file_ops::with_faults(
            &[at(WRITE, 1, Fault::DiskFull { bytes_written: 400 })],
            || {
                trace.run(WRITE, true, RetryPolicy::catalog().unwrap(), |_| {
                    file_ops::write_all(WRITE, &mut file, &bytes)
                })
            },
        )
        .unwrap();
        assert_eq!(registry[WRITE], 1);
        trace.assert_timing(WRITE, &[0], &[]);
        assert_eq!(fs::read(path).unwrap(), &bytes[..400]);
        assert_eq!(result.unwrap_err().code, "io.disk_full");
    }

    #[test]
    fn path_error_identifies_destination_without_retry() {
        // Nghiệm thu P-A23: ô 7, từ chối đích trước khi mở tệp.
        let temp = TempDir::new();
        let path = temp.0.join("destination");
        fs::write(&path, b"old").unwrap();
        let trace = Trace::new();
        let (result, registry) = file_ops::with_faults(&[at(OPEN, 1, Fault::PathTooLong)], || {
            trace.run(OPEN, true, RetryPolicy::catalog().unwrap(), |_| {
                file_ops::open(OPEN, OpenOptions::new().write(true).truncate(true), &path)
            })
        })
        .unwrap();
        assert_eq!(registry[OPEN], 1);
        trace.assert_timing(OPEN, &[0], &[]);
        assert_eq!(fs::read(path).unwrap(), b"old");
        let error = result.unwrap_err();
        assert_reason(&error, "input.invalid", "path_rejected");
        let fields = error.fields.unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].field, "destination");
        assert_eq!(fields[0].reason_key, "path_rejected");
    }

    #[test]
    fn disappearing_target_stops_after_staging() {
        // Nghiệm thu P-A23: ô 8, mất đích tại biên đổi tên sau khi đã dựng tệp tạm.
        for code in [3, 21] {
            let publication = Publication::staged();
            let trace = Trace::new();
            let result = trace.run(RENAME, true, RetryPolicy::catalog().unwrap(), |_| {
                assert_eq!(
                    fs::read(publication.directory.0.join("41.tmp")).unwrap(),
                    b"new"
                );
                Err::<(), _>(io::Error::from_raw_os_error(code))
            });
            trace.assert_timing(RENAME, &[0], &[]);
            publication.assert_state(false);
            assert_reason(&result.unwrap_err(), "io.unreadable", "target_lost");
        }
    }

    #[test]
    fn unknown_win32_code_is_unclassified() {
        // Nghiệm thu P-A23: ô 9, mã Win32 1 không mang nghĩa errno 1 của Linux.
        let trace = Trace::new();
        let result = trace.run(OPEN, true, RetryPolicy::catalog().unwrap(), |_| {
            Err::<(), _>(io::Error::from_raw_os_error(1))
        });
        trace.assert_timing(OPEN, &[0], &[]);
        assert_reason(&result.unwrap_err(), "io.unreadable", "unclassified");
    }

    #[test]
    fn honors_configured_retry_count() {
        // Nghiệm thu P-A23: ô 10, hai lần thử lại nghĩa là ba lượt I/O.
        let trace = Trace::new();
        let mut publication = Publication::staged();
        let (result, registry) = publication.publish(
            &trace,
            RetryPolicy {
                retries: 2,
                ..RetryPolicy::catalog().unwrap()
            },
            &[
                at(RENAME, 1, Fault::SharingViolation),
                at(RENAME, 2, Fault::SharingViolation),
                at(RENAME, 3, Fault::SharingViolation),
            ],
            |_| {},
        );
        let error = result.unwrap_err();
        assert_eq!(
            error.code, "op.timeout",
            "{error:?}; {registry:?}; {:?}",
            trace.visits
        );
        assert_timeout(&error);
        assert_eq!(registry.unwrap(), 3);
        trace.assert_timing(RENAME, &[0, 100, 300], &[100, 200]);
        publication.assert_state(false);
    }

    #[test]
    fn nonretryable_error_after_sharing_violation_stops() {
        // Nghiệm thu P-A23: ô 11, lượt 2 trả lỗi quyền.
        let trace = Trace::new();
        let mut publication = Publication::staged();
        let (result, registry) = publication.publish(
            &trace,
            RetryPolicy::catalog().unwrap(),
            &[
                at(RENAME, 1, Fault::SharingViolation),
                at(RENAME, 2, Fault::AccessDenied),
            ],
            |_| {},
        );
        let error = result.unwrap_err();
        assert_eq!(
            error.code, "io.permission",
            "{error:?}; {registry:?}; {:?}",
            trace.visits
        );
        assert_eq!(registry.unwrap(), 2);
        trace.assert_timing(RENAME, &[0, 100], &[100]);
        publication.assert_state(false);
    }

    #[test]
    fn maps_semantic_permission_denied_through_package_path() {
        // Nghiệm thu P-A23: ô 12, hồi quy xanh trên mã cũ.
        let trace = Trace::new();
        let result = trace.run(OPEN, false, RetryPolicy::catalog().unwrap(), |_| {
            Err::<(), _>(io::ErrorKind::PermissionDenied.into())
        });
        trace.assert_timing(OPEN, &[0], &[]);
        assert_eq!(result.unwrap_err().code, "io.permission");
    }

    #[test]
    fn reports_unvisited_fault_separately_from_success() {
        // Nghiệm thu P-A23: ô 13, hồi quy xanh trên mã cũ.
        let trace = Trace::new();
        let mut publication = Publication::staged();
        let (result, registry) = publication.publish(
            &trace,
            RetryPolicy::catalog().unwrap(),
            &[at(RENAME, 2, Fault::SharingViolation)],
            |_| {},
        );
        result.unwrap();
        trace.assert_timing(RENAME, &[0], &[]);
        let error = registry.unwrap_err();
        assert_eq!(error.code, "internal.bug");
        assert_eq!(
            error.detail.as_deref(),
            Some("File fault not reached: package.rename_tmp expected 2, observed 1")
        );
    }

    #[test]
    fn retries_lock_violation_even_when_wall_clock_moves_back() {
        // Ca kề P-A23: mã 33 và giờ lịch lùi trong lượt thử lại.
        let trace = Trace::new();
        let result = trace.run(OPEN, true, RetryPolicy::catalog().unwrap(), |attempt| {
            if attempt == 1 {
                trace.clock.set_utc_ms(-1000);
                return Err(io::Error::from_raw_os_error(33));
            }
            Ok(41)
        });
        assert_eq!(result.unwrap(), 41);
        trace.assert_timing(OPEN, &[0, 100], &[100]);
    }

    #[test]
    fn groups_other_win32_errors_and_native_storage_full() {
        // Ca kề P-A23: các mã cùng nhóm, lỗi đầy theo ngữ nghĩa và mã 1224 ngoài nhóm thử lại.
        for (win32, input, code, reason) in [
            (true, Some(39), "io.disk_full", None),
            (false, None, "io.disk_full", None),
            (true, Some(1224), "io.unreadable", Some("unclassified")),
            (false, Some(32), "io.unreadable", Some("unclassified")),
        ]
        .into_iter()
        .chain([123, 111, 161].map(|raw| (true, Some(raw), "input.invalid", Some("path_rejected"))))
        .chain(
            [2, 53, 64, 67, 1167]
                .map(|raw| (true, Some(raw), "io.unreadable", Some("target_lost"))),
        ) {
            if cfg!(windows) && !win32 && input.is_some() {
                continue;
            }
            let trace = Trace::new();
            let result = trace.run(OPEN, win32, RetryPolicy::catalog().unwrap(), |_| {
                Err::<(), io::Error>(match input {
                    Some(raw) => io::Error::from_raw_os_error(raw),
                    None => io::ErrorKind::StorageFull.into(),
                })
            });
            let error = result.unwrap_err();
            assert_eq!(error.code, code, "{input:?}: {error:?}");
            if let Some(reason) = reason {
                assert_reason(&error, code, reason);
            }
            trace.assert_timing(OPEN, &[0], &[]);
        }
    }

    #[test]
    fn preserves_sqlite_io_conversion() {
        // Nghiệm thu P-A23: ô 14, hồi quy xanh trên mã cũ.
        for (kind, code) in [
            (io::ErrorKind::PermissionDenied, "io.permission"),
            (io::ErrorKind::StorageFull, "db.disk_full"),
            (io::ErrorKind::Other, "io.unreadable"),
        ] {
            let error = io::Error::new(kind, "SQLite file operation failed");
            assert_eq!(
                AppError::from(error),
                AppError::new(code).with_detail("SQLite file operation failed")
            );
        }
    }
}
