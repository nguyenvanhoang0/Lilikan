//! I/O vùng tạm. Sao lưu bọc các thao tác thật bằng chính sách P-A23.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    path::Path,
};

use crate::common::{clock::Clock, error::AppError};
use crate::foundation::n1_vault::file_errors::with_file_retry;

#[derive(Clone, Copy)]
pub(in crate::foundation::n1_vault) struct StagingIo<'a>(pub Option<&'a dyn Clock>);

impl StagingIo<'_> {
    pub fn run<T>(self, mut operation: impl FnMut() -> io::Result<T>) -> Result<T, AppError> {
        match self.0 {
            Some(clock) => with_file_retry(clock, operation),
            None => Ok(operation()?),
        }
    }

    pub fn open(self, point: &'static str, path: &Path) -> Result<File, AppError> {
        #[cfg(test)]
        if self.0.is_some() {
            return self
                .run(|| crate::common::file_ops::open(point, OpenOptions::new().read(true), path));
        }
        let _ = point;
        self.run(|| File::open(path))
    }

    pub fn create(self, point: &'static str, path: &Path) -> Result<File, AppError> {
        #[cfg(test)]
        if self.0.is_some() {
            return self.run(|| {
                crate::common::file_ops::open(
                    point,
                    OpenOptions::new().write(true).create_new(true),
                    path,
                )
            });
        }
        let _ = point;
        self.run(|| OpenOptions::new().write(true).create_new(true).open(path))
    }

    pub fn write(self, point: &'static str, file: &mut File, bytes: &[u8]) -> Result<(), AppError> {
        if self.0.is_none() {
            return Ok(file.write_all(bytes)?);
        }
        let position = self.run(|| file.stream_position())?;
        self.run(|| {
            // Gọi lại cùng vị trí để lỗi sau một phần lần ghi không lặp tiền tố.
            file.seek(SeekFrom::Start(position))?;
            #[cfg(test)]
            return crate::common::file_ops::write_all(point, file, bytes);
            #[cfg(not(test))]
            {
                let _ = point;
                file.write_all(bytes)
            }
        })
    }

    pub fn sync(self, point: &'static str, file: &File) -> Result<(), AppError> {
        #[cfg(test)]
        if self.0.is_some() {
            return self.run(|| crate::common::file_ops::sync_all(point, file));
        }
        let _ = point;
        self.run(|| file.sync_all())
    }

    pub fn rename(self, point: &'static str, from: &Path, to: &Path) -> Result<(), AppError> {
        #[cfg(test)]
        if self.0.is_some() {
            return self.run(|| crate::common::file_ops::rename(point, from, to));
        }
        let _ = point;
        self.run(|| fs::rename(from, to))
    }
}
