//! Ghi byte JSON Lines ổn định, kết thúc lô trước khi kiểm hủy.

use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{
    Observer, Phase,
    manifest::{Limits, PackageFile, PackageFileKind},
};
use crate::common::error::AppError;

pub(super) fn write_batches(
    root: &Path,
    directory: &str,
    codec: Option<&str>,
    kind: PackageFileKind,
    records: impl IntoIterator<Item = Result<Value, AppError>>,
    limits: Limits,
    observe: &mut Observer<'_>,
) -> Result<Vec<PackageFile>, AppError> {
    let mut batch: Option<Batch> = None;
    let mut files = Vec::new();
    for record in records {
        let line = canonical_json(record?)?;
        let line_len = line
            .len()
            .checked_add(1)
            .ok_or_else(|| AppError::new("input.too_large"))?;
        if let Some(current) = &batch
            && (current.lines == limits.records
                || line_len > limits.bytes.saturating_sub(current.bytes))
        {
            finish(batch.take(), &mut files, kind, codec, observe)?;
        }
        let current = match &mut batch {
            Some(current) => current,
            slot => slot.insert(Batch::open(root, directory, files.len() + 1)?),
        };
        current.write(&line)?;
    }
    finish(batch, &mut files, kind, codec, observe)?;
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
    observe: &mut Observer<'_>,
) -> Result<(), AppError> {
    if let Some(batch) = batch {
        let path = batch.path.clone();
        files.push(batch.finish(kind, codec)?);
        observe(Phase::AfterBatch(&path))?;
    }
    Ok(())
}

struct Batch {
    path: PathBuf,
    relative: String,
    output: BufWriter<File>,
    digest: Sha256,
    bytes: usize,
    lines: usize,
}

impl Batch {
    fn open(root: &Path, directory: &str, sequence: usize) -> Result<Self, AppError> {
        let relative = format!("{directory}/{sequence:06}.jsonl");
        let path = root.join(&relative);
        fs::create_dir_all(root.join(directory))?;
        let output = BufWriter::new(File::create_new(&path)?);
        Ok(Self {
            path,
            relative,
            output,
            digest: Sha256::new(),
            bytes: 0,
            lines: 0,
        })
    }

    fn write(&mut self, line: &[u8]) -> Result<(), AppError> {
        self.output.write_all(line)?;
        self.output.write_all(b"\n")?;
        self.digest.update(line);
        self.digest.update(b"\n");
        self.bytes += line.len() + 1;
        self.lines += 1;
        Ok(())
    }

    fn finish(
        mut self,
        kind: PackageFileKind,
        codec: Option<&str>,
    ) -> Result<PackageFile, AppError> {
        self.output.flush()?;
        self.output.get_ref().sync_all()?;
        Ok(PackageFile {
            path: self.relative,
            kind,
            bytes: self.bytes as u64,
            sha256: format!("{:x}", self.digest.finalize()),
            codec: codec.map(str::to_owned),
        })
    }
}
