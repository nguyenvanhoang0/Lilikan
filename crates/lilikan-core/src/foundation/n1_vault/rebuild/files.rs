use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

use super::super::{file_errors::with_file_retry, package::CapturedPackage};
use crate::common::{clock::Clock, error::AppError};

// Gói chụp đã kiểm tên và đường dẫn. Chỉ chép các tệp trong kê khai rồi
// ghi manifest cuối để chỉ mở kiểm sau khi đã có đủ tệp.
pub(super) fn copy_package(
    source: &CapturedPackage,
    destination: &Path,
    clock: &dyn Clock,
) -> Result<(), AppError> {
    for relative in source
        .manifest
        .files
        .iter()
        .map(|entry| entry.path.as_str())
        .chain(["manifest.json"])
    {
        let path = destination.join(relative);
        if let Some(parent) = path.parent() {
            with_file_retry(clock, || fs::create_dir_all(parent))?;
        }
        copy_file(&source.directory.join(relative), &path, clock)?;
    }
    Ok(())
}

fn copy_file(source: &Path, destination: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    let mut source = File::open(source)?;
    let mut destination = with_file_retry(clock, || {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)
    })?;
    let mut buffer = [0; 64 * 1024];
    let mut offset = 0;
    loop {
        let len = source.read(&mut buffer)?;
        if len == 0 {
            break;
        }
        with_file_retry(clock, || {
            // Nếu lần ghi trước trả lỗi sau một phần khối, thử lại từ cùng byte.
            destination.seek(SeekFrom::Start(offset))?;
            write_chunk(&mut destination, &buffer[..len])
        })?;
        offset += len as u64;
    }
    with_file_retry(clock, || destination.sync_all())
}

fn write_chunk(file: &mut File, bytes: &[u8]) -> io::Result<()> {
    #[cfg(test)]
    return crate::common::file_ops::write_all("rebuild.copy_chunk", file, bytes);
    #[cfg(not(test))]
    io::Write::write_all(file, bytes)
}
