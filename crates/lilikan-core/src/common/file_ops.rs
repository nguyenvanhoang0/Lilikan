//! Thao tác hệ tệp với lịch lỗi theo tên và lượt chạm cho bộ thử Rust.
#![cfg(test)]

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::Arc,
};

use uuid::Uuid;

use super::{clock::TestClock, error::AppError};

// Mã lỗi Win32, giữ nguyên cả khi bộ thử chạy trên hệ điều hành khác.
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_SHARING_VIOLATION: i32 = 32;
const ERROR_DISK_FULL: i32 = 112;
const ERROR_FILENAME_EXCED_RANGE: i32 = 206;

/// Lỗi hệ tệp hoặc độ trễ điều khiển qua đồng hồ thử của P-A14.
#[derive(Clone)]
pub(crate) enum Fault {
    SharingViolation,
    DiskFull {
        bytes_written: usize,
    },
    /// Giữ mã Win32 5 để bộ thử kiểm giá trị thô trên mọi hệ.
    AccessDenied,
    /// Dùng ngữ nghĩa từ chối quyền của Rust khi kiểm ánh xạ lỗi của bên gọi.
    PermissionDenied,
    PathTooLong,
    Slow {
        clock: Arc<TestClock>,
        millis: u64,
    },
}

type ScheduleEntry = (&'static str, NonZeroUsize, Fault);
type Visits = BTreeMap<&'static str, usize>;

struct Registry {
    pending: BTreeMap<(&'static str, NonZeroUsize), Fault>,
    visits: Visits,
}

thread_local! {
    // Giống điểm ngắt P-A14, lịch theo luồng gọi thao tác đồng bộ.
    static FILE_FAULT_REGISTRY: RefCell<Option<Registry>> = const { RefCell::new(None) };
    static TAG_WIN32_FAULTS: Cell<bool> = const { Cell::new(false) };
}

struct RestoreRegistry<'a> {
    active: &'a RefCell<Option<Registry>>,
    previous: Option<Registry>,
}

impl Drop for RestoreRegistry<'_> {
    fn drop(&mut self) {
        self.active.replace(self.previous.take());
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Injected Win32 file error {0}")]
struct InjectedWin32(i32);

/// Gắn nguồn Win32 cho lỗi do lịch tiêm trong đúng thao tác I/O này.
/// Lỗi từ hệ tệp thật đi qua nguyên trạng, kể cả khi số lỗi trùng mã Win32.
pub(crate) fn with_win32_fault_source<T>(operation: impl FnOnce() -> T) -> T {
    struct RestoreSource<'a>(&'a Cell<bool>, bool);

    impl Drop for RestoreSource<'_> {
        fn drop(&mut self) {
            self.0.set(self.1);
        }
    }

    TAG_WIN32_FAULTS.with(|tag| {
        let _restore = RestoreSource(tag, tag.replace(true));
        operation()
    })
}

/// Tạo lỗi Win32 có đánh dấu nguồn cho mã mà lịch P-A21 chưa có.
pub(crate) fn win32_test_error(code: i32) -> io::Error {
    io::Error::new(
        io::Error::from_raw_os_error(code).kind(),
        InjectedWin32(code),
    )
}

/// Đọc mã của lỗi Win32 đã đánh dấu tại điểm tiêm.
pub(crate) fn injected_win32_code(error: &io::Error) -> Option<i32> {
    error
        .get_ref()?
        .downcast_ref::<InjectedWin32>()
        .map(|error| error.0)
}

fn fault_error(code: i32) -> io::Error {
    if TAG_WIN32_FAULTS.get() {
        win32_test_error(code)
    } else {
        io::Error::from_raw_os_error(code)
    }
}

/// Chạy thao tác với lịch lỗi riêng và trả số lượt chạm theo tên.
/// Lịch trùng điểm và lượt, hoặc còn lượt chưa chạm, trả `internal.bug`.
pub(crate) fn with_faults<T>(
    schedule: &[ScheduleEntry],
    operation: impl FnOnce() -> T,
) -> Result<(T, Visits), AppError> {
    let pending: BTreeMap<_, _> = schedule
        .iter()
        .map(|(point, at, fault)| ((*point, *at), fault.clone()))
        .collect();
    if pending.len() != schedule.len() {
        return Err(AppError::new("internal.bug").with_detail("Duplicate file fault schedule"));
    }

    FILE_FAULT_REGISTRY.with(|active| {
        let _restore = RestoreRegistry {
            active,
            previous: active.replace(Some(Registry {
                pending,
                visits: Visits::new(),
            })),
        };
        let result = operation();
        let registry = active.take().expect("file fault registry missing");
        if let Some(((point, at), _)) = registry.pending.first_key_value() {
            let actual = registry.visits.get(point).copied().unwrap_or_default();
            return Err(AppError::new("internal.bug").with_detail(format!(
                "File fault not reached: {point} expected {at}, observed {actual}"
            )));
        }
        Ok((result, registry.visits))
    })
}

fn take_fault(point: &'static str) -> Option<Fault> {
    FILE_FAULT_REGISTRY.with_borrow_mut(|active| {
        let registry = active.as_mut()?;
        let visits = registry.visits.entry(point).or_default();
        *visits += 1;
        registry
            .pending
            .remove(&(point, NonZeroUsize::new(*visits)?))
    })
}

// Chỉ ghi tệp có tiền tố byte để thực hiện trước khi trả lỗi đầy đĩa.
fn before_io(point: &'static str) -> io::Result<Option<usize>> {
    match take_fault(point) {
        None => Ok(None),
        Some(Fault::Slow { clock, millis }) => {
            clock.advance_ms(millis);
            Ok(None)
        }
        Some(Fault::DiskFull { bytes_written }) => Ok(Some(bytes_written)),
        Some(Fault::SharingViolation) => Err(fault_error(ERROR_SHARING_VIOLATION)),
        Some(Fault::AccessDenied) => Err(fault_error(ERROR_ACCESS_DENIED)),
        Some(Fault::PermissionDenied) => Err(io::ErrorKind::PermissionDenied.into()),
        Some(Fault::PathTooLong) => Err(fault_error(ERROR_FILENAME_EXCED_RANGE)),
    }
}

fn run<T>(point: &'static str, operation: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    if before_io(point)?.is_some() {
        return Err(fault_error(ERROR_DISK_FULL));
    }
    operation()
}

/// Mở tệp với tùy chọn của bên gọi. Lỗi đã hẹn được trả trước khi mở.
pub(crate) fn open(point: &'static str, options: &OpenOptions, path: &Path) -> io::Result<File> {
    run(point, || options.open(path))
}

/// Ghi đủ byte, hoặc ghi đúng tiền tố được hẹn rồi trả lỗi Win32 112.
pub(crate) fn write_all(point: &'static str, file: &mut File, bytes: &[u8]) -> io::Result<()> {
    if let Some(count) = before_io(point)? {
        if count >= bytes.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Disk-full prefix must be shorter than the write",
            ));
        }
        file.write_all(&bytes[..count])?;
        return Err(fault_error(ERROR_DISK_FULL));
    }
    file.write_all(bytes)
}

/// Đổi tên bằng hệ tệp thật sau khi kiểm lỗi đã hẹn.
pub(crate) fn rename(point: &'static str, from: &Path, to: &Path) -> io::Result<()> {
    run(point, || fs::rename(from, to))
}

/// Xóa cả thư mục thật sau khi kiểm lỗi đã hẹn.
pub(crate) fn remove_dir_all(point: &'static str, path: &Path) -> io::Result<()> {
    run(point, || fs::remove_dir_all(path))
}

/// Đồng bộ tệp thật sau khi kiểm lỗi đã hẹn.
pub(crate) fn sync_all(point: &'static str, file: &File) -> io::Result<()> {
    run(point, || file.sync_all())
}

/// Đọc kích thước tệp thật sau khi kiểm lỗi đã hẹn.
pub(crate) fn file_len(point: &'static str, file: &File) -> io::Result<u64> {
    run(point, || Ok(file.metadata()?.len()))
}

/// Thư mục riêng cho một lượt thử lỗi tệp, tự dọn khi lượt thử kết thúc.
pub(crate) struct TempDir(pub(crate) PathBuf);

impl TempDir {
    /// Tạo thư mục tên riêng dưới thư mục tạm của hệ điều hành.
    pub(crate) fn new() -> Self {
        Self::new_in(&std::env::temp_dir())
    }

    fn new_in(base: &Path) -> Self {
        let path = base.join(format!("lilikan-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

mod tests;
