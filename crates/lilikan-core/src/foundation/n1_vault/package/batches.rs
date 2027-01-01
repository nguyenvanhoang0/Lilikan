//! Ghi byte JSON Lines ổn định, kết thúc lô trước khi kiểm hủy.

use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{
    Observer, Phase, StagingIo,
    archive_output::ArchiveOutput,
    manifest::{Limits, PackageFile, PackageFileKind},
};
use crate::common::error::AppError;

/// Nơi nhận byte của lô: chỉ đo, thư mục tạm hoặc tệp nén.
enum Sink<'a, 'io> {
    Measure,
    Directory(&'a Path),
    Archive(&'a mut ArchiveOutput<'io>),
}

pub(super) fn write_batches(
    root: &Path,
    directory: &str,
    codec: Option<&str>,
    kind: PackageFileKind,
    records: impl IntoIterator<Item = Result<Value, AppError>>,
    limits: Limits,
    (io, observe): (StagingIo<'_>, &mut Observer<'_>),
) -> Result<Vec<PackageFile>, AppError> {
    encode_batches(
        Sink::Directory(root),
        directory,
        codec,
        kind,
        records,
        limits,
        (io, observe),
    )
}

pub(super) fn measure_batches(
    directory: &str,
    codec: Option<&str>,
    kind: PackageFileKind,
    records: impl IntoIterator<Item = Result<Value, AppError>>,
    limits: Limits,
    observe: &mut Observer<'_>,
) -> Result<Vec<PackageFile>, AppError> {
    encode_batches(
        Sink::Measure,
        directory,
        codec,
        kind,
        records,
        limits,
        (StagingIo(None), observe),
    )
}

/// Cùng bộ cắt lô và mã hóa với gói thư mục, ghi thẳng vào tệp nén.
pub(super) fn archive_batches(
    archive: &mut ArchiveOutput<'_>,
    directory: &str,
    codec: Option<&str>,
    kind: PackageFileKind,
    records: impl IntoIterator<Item = Result<Value, AppError>>,
    limits: Limits,
    observe: &mut Observer<'_>,
) -> Result<Vec<PackageFile>, AppError> {
    encode_batches(
        Sink::Archive(archive),
        directory,
        codec,
        kind,
        records,
        limits,
        (StagingIo(None), observe),
    )
}

fn encode_batches(
    mut sink: Sink<'_, '_>,
    directory: &str,
    codec: Option<&str>,
    kind: PackageFileKind,
    records: impl IntoIterator<Item = Result<Value, AppError>>,
    limits: Limits,
    (io, observe): (StagingIo<'_>, &mut Observer<'_>),
) -> Result<Vec<PackageFile>, AppError> {
    let mut batch: Option<Batch> = None;
    let mut files = Vec::new();
    for record in records {
        let mut line = canonical_json(record?)?;
        let line_len = line
            .len()
            .checked_add(1)
            .ok_or_else(|| AppError::new("input.too_large"))?;
        if let Some(current) = &batch
            && (current.lines == limits.records
                || line_len > limits.bytes.saturating_sub(current.bytes))
        {
            finish(batch.take(), &mut files, kind, codec, io, observe)?;
        }
        let current = match &mut batch {
            Some(current) => current,
            slot => slot.insert(Batch::open(&mut sink, directory, files.len() + 1, io)?),
        };
        line.push(b'\n');
        current.write(&mut sink, &line, io)?;
    }
    finish(batch, &mut files, kind, codec, io, observe)?;
    Ok(files)
}

pub(super) fn canonical_json(mut value: Value) -> Result<Vec<u8>, AppError> {
    // Cùng quy tắc N4: khóa sắp theo thứ tự, chuỗi giữ nguyên từng dạng Unicode.
    value.sort_all_objects();
    serde_json::to_vec(&value)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

fn finish(
    batch: Option<Batch>,
    files: &mut Vec<PackageFile>,
    kind: PackageFileKind,
    codec: Option<&str>,
    io: StagingIo<'_>,
    observe: &mut Observer<'_>,
) -> Result<(), AppError> {
    if let Some(batch) = batch {
        let path = batch.path.clone();
        files.push(batch.finish(kind, codec, io)?);
        match path {
            Some(path) => observe(Phase::AfterBatch(&path))?,
            None => observe(Phase::AfterMeasuredBatch)?,
        }
    }
    Ok(())
}

struct Batch {
    path: Option<PathBuf>,
    relative: String,
    output: Output,
    digest: Sha256,
    bytes: usize,
    lines: usize,
}

enum Output {
    /// Chỉ băm và đếm tại đây; tệp nén nhận byte qua `Sink`.
    Streamed,
    Buffered(BufWriter<File>),
    Direct(File),
}

impl Batch {
    fn open(
        sink: &mut Sink<'_, '_>,
        directory: &str,
        sequence: usize,
        io: StagingIo<'_>,
    ) -> Result<Self, AppError> {
        let relative = format!("{directory}/{sequence:06}.jsonl");
        let mut path = None;
        let output = match sink {
            Sink::Measure => Output::Streamed,
            Sink::Archive(archive) => {
                archive.start(&relative, None)?;
                Output::Streamed
            }
            Sink::Directory(root) => {
                let target = root.join(&relative);
                io.run(|| fs::create_dir_all(root.join(directory)))?;
                let file = io.create("package.open_batch", &target)?;
                path = Some(target);
                if io.0.is_some() {
                    Output::Direct(file)
                } else {
                    Output::Buffered(BufWriter::new(file))
                }
            }
        };
        Ok(Self {
            path,
            relative,
            output,
            digest: Sha256::new(),
            bytes: 0,
            lines: 0,
        })
    }

    fn write(
        &mut self,
        sink: &mut Sink<'_, '_>,
        line: &[u8],
        io: StagingIo<'_>,
    ) -> Result<(), AppError> {
        if let Sink::Archive(archive) = sink {
            archive.write(line)?;
        }
        match &mut self.output {
            Output::Streamed => {}
            Output::Buffered(file) => file.write_all(line)?,
            Output::Direct(file) => io.write("package.write_batch", file, line)?,
        }
        self.digest.update(line);
        self.bytes += line.len();
        self.lines += 1;
        Ok(())
    }

    fn finish(
        self,
        kind: PackageFileKind,
        codec: Option<&str>,
        io: StagingIo<'_>,
    ) -> Result<PackageFile, AppError> {
        match self.output {
            Output::Streamed => {}
            Output::Buffered(mut file) => {
                file.flush()?;
                file.get_ref().sync_all()?;
            }
            Output::Direct(file) => io.sync("package.sync_batch", &file)?,
        }
        Ok(PackageFile {
            path: self.relative,
            kind,
            bytes: self.bytes as u64,
            sha256: format!("{:x}", self.digest.finalize()),
            codec: codec.map(str::to_owned),
        })
    }
}
