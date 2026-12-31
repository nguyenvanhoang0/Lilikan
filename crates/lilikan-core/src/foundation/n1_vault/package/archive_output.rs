//! Ghi gói thẳng vào một tệp ZIP tạm, không dựng thư mục trung gian (P-A90).

use std::{
    cell::RefCell,
    fs::File,
    io::{self, BufWriter, Seek, SeekFrom, Write},
    rc::Rc,
};

use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::StagingIo;
use crate::{
    common::error::AppError,
    foundation::n1_vault::import::archive::{archive_error, io_error},
};

/// Mục từ cỡ này phải khai ZIP64 trước khi ghi; để dư chỗ cho phần nén nở ra.
const LARGE_ENTRY: u64 = 1 << 31;

/// Tệp đích của bộ nén. Thử lại khóa chia sẻ và ánh xạ lỗi theo P-A23.
struct RetryFile<'a> {
    file: File,
    io: StagingIo<'a>,
    failure: Failure,
}

/// Lỗi ghi đầu tiên. Bộ nén có thể gói lại hay thay lỗi gốc, nên mã như `io.disk_full` giữ riêng.
type Failure = Rc<RefCell<Option<AppError>>>;

impl Write for RetryFile<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.io
            .write("package_export.write", &mut self.file, bytes)
            .map_err(|error| {
                self.failure.borrow_mut().get_or_insert(error);
                io::Error::other("Package write failed")
            })?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Seek for RetryFile<'_> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.file.seek(position)
    }
}

pub(super) struct ArchiveOutput<'a> {
    writer: ZipWriter<BufWriter<RetryFile<'a>>>,
    method: CompressionMethod,
    current: String,
    failure: Failure,
}

impl<'a> ArchiveOutput<'a> {
    pub(super) fn new(file: File, io: StagingIo<'a>, compress: bool) -> Self {
        let failure = Failure::default();
        Self {
            writer: ZipWriter::new(BufWriter::with_capacity(
                256 * 1024,
                RetryFile {
                    file,
                    io,
                    failure: Rc::clone(&failure),
                },
            )),
            method: if compress {
                CompressionMethod::Deflated
            } else {
                CompressionMethod::Stored
            },
            current: String::new(),
            failure,
        }
    }

    /// Mở mục kế; mục trước tự khép. `size` là cỡ biết trước của ảnh.
    pub(super) fn start(&mut self, name: &str, size: Option<u64>) -> Result<(), AppError> {
        name.clone_into(&mut self.current);
        let options = SimpleFileOptions::default()
            .compression_method(self.method)
            .large_file(size.is_some_and(|size| size >= LARGE_ENTRY));
        let result = self.writer.start_file(name, options);
        settle(
            &self.failure,
            result.map_err(|error| archive_error(name, error)),
        )
    }

    pub(super) fn write(&mut self, bytes: &[u8]) -> Result<(), AppError> {
        let result = self.writer.write_all(bytes);
        settle(
            &self.failure,
            result.map_err(|error| io_error(&self.current, error)),
        )
    }

    /// Ghi thư mục trung tâm và đồng bộ. Trả cỡ tệp nén.
    pub(super) fn finish(self) -> Result<u64, AppError> {
        let Self {
            writer,
            current,
            failure,
            ..
        } = self;
        let finished = writer
            .finish()
            .map_err(|error| archive_error(&current, error));
        let mut output = settle(&failure, finished)?;
        let flushed = output.flush().map_err(|error| io_error(&current, error));
        settle(&failure, flushed)?;
        let RetryFile { file, io, .. } = output.get_ref();
        io.sync("package_export.sync", file)?;
        Ok(io.run(|| file.metadata())?.len())
    }
}

/// Lỗi ghi đã gặp luôn thắng, kể cả khi bộ nén báo thành công: nó thử lại phần đệm nên có thể nuốt lỗi.
fn settle<T>(failure: &Failure, result: Result<T, AppError>) -> Result<T, AppError> {
    match failure.take() {
        Some(error) => Err(error),
        None => result,
    }
}
