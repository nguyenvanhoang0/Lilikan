//! Thao tác hệ tệp với lịch lỗi theo tên và lượt chạm cho bộ thử Rust.
#![cfg(test)]

use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    num::NonZeroUsize,
    path::Path,
    sync::Arc,
};

use super::{clock::TestClock, error::AppError};

#[derive(Clone)]
pub(crate) enum Fault {
    SharingViolation,
    DiskFull { bytes_written: usize },
    AccessDenied,
    PathTooLong,
    Slow { clock: Arc<TestClock>, millis: u64 },
}

type ScheduleEntry = (&'static str, NonZeroUsize, Fault);
type Visits = BTreeMap<&'static str, usize>;

thread_local! {
    static FILE_FAULT_REGISTRY: RefCell<Option<Visits>> = const { RefCell::new(None) };
}

pub(crate) fn with_faults<T>(
    _schedule: &[ScheduleEntry],
    operation: impl FnOnce() -> T,
) -> Result<(T, Visits), AppError> {
    FILE_FAULT_REGISTRY.with(|active| {
        let previous = active.replace(Some(Visits::new()));
        let result = operation();
        let visits = active.replace(previous).unwrap();
        Ok((result, visits))
    })
}

fn record_visit(point: &'static str) {
    FILE_FAULT_REGISTRY.with_borrow_mut(|active| {
        if let Some(visits) = active {
            *visits.entry(point).or_default() += 1;
        }
    });
}

pub(crate) fn open(point: &'static str, options: &OpenOptions, path: &Path) -> io::Result<File> {
    record_visit(point);
    options.open(path)
}

pub(crate) fn write_all(point: &'static str, file: &mut File, bytes: &[u8]) -> io::Result<()> {
    record_visit(point);
    file.write_all(bytes)
}

pub(crate) fn rename(point: &'static str, from: &Path, to: &Path) -> io::Result<()> {
    record_visit(point);
    fs::rename(from, to)
}

pub(crate) fn sync_all(point: &'static str, file: &File) -> io::Result<()> {
    record_visit(point);
    file.sync_all()
}

pub(crate) fn file_len(point: &'static str, file: &File) -> io::Result<u64> {
    record_visit(point);
    Ok(file.metadata()?.len())
}

mod tests;
