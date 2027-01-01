//! Ảnh chụp giữ sẵn để ghi ra tệp nén, ghi lại được từ cùng một mốc (P-A90).

use std::fs::File;

use super::{
    CaptureRequest, CodecRegistry, Observer, PackageFile, PackageFileKind, PackageManifest,
    StagingIo,
    archive_output::ArchiveOutput,
    asset_description,
    batches::archive_batches,
    content_record, describe, encode_manifest,
    holds::CaptureHold,
    manifest::{Limits, limits},
    open_asset,
    snapshot::{self, Snapshot},
    stream_asset,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        import::limits::Limits as ArchiveLimits,
        storage::{DbFile, Vault},
    },
};

/// Bản ghi đã đọc ở một mốc; blob và ảnh được giữ khỏi lượt dọn tới khi bỏ đối tượng này.
pub(in crate::foundation::n1_vault) struct HeldSnapshot {
    snapshot: Snapshot,
    manifest: PackageManifest,
    limits: Limits,
    _hold: CaptureHold,
}

impl HeldSnapshot {
    /// Chỉ đọc kho. `destination` và `job_id` của yêu cầu không dùng ở bước này.
    pub fn capture(
        vault: &Vault,
        request: &CaptureRequest<'_>,
        codecs: &CodecRegistry<'_>,
    ) -> Result<Self, AppError> {
        let limits = limits()?;
        let created_utc_ms = vault.utc_now_ms()?;
        let hold = CaptureHold::begin(vault);
        let mut snapshot = vault.read_transaction(DbFile::Workspace, |tx| {
            let mut snapshot =
                snapshot::collect(tx, request.scope, request.history, codecs, &mut |_| Ok(()))?;
            hold.protect(
                snapshot.assets.keys().cloned(),
                snapshot.content_keys.iter().cloned(),
            );
            snapshot.require_vault_id(tx)?;
            Ok(snapshot)
        })?;
        let manifest = describe(&mut snapshot, request, limits, created_utc_ms);
        Ok(Self {
            snapshot,
            manifest,
            limits,
            _hold: hold,
        })
    }

    /// Ghi cả gói vào `file` rỗng. Trả cỡ tệp nén và tổng byte trước khi nén.
    /// Vượt trần của bộ nhập trả `input.too_large` ngay khi biết.
    pub fn write_archive(
        &self,
        vault: &Vault,
        file: File,
        compress: bool,
        ceiling: ArchiveLimits,
        (io, observe): (StagingIo<'_>, &mut Observer<'_>),
    ) -> Result<(u64, u64), AppError> {
        let mut archive = ArchiveOutput::new(file, io, compress);
        // Ảnh biết cỡ trước nên tính trần từ đầu, không đợi chép xong mới báo.
        let mut tally = Tally {
            bytes: self.snapshot.assets.values().sum(),
            // Kê khai cũng là một mục của gói.
            files: self.snapshot.assets.len() as u64 + 1,
            ceiling,
        };
        tally.check()?;
        let mut files = Vec::new();
        for (directory, values) in &self.snapshot.groups {
            let written = archive_batches(
                &mut archive,
                directory,
                directory.strip_prefix("records/modules/"),
                PackageFileKind::Records,
                values.iter().cloned().map(Ok),
                self.limits,
                &mut *observe,
            )?;
            tally.add(&written)?;
            files.extend(written);
        }
        let written = archive_batches(
            &mut archive,
            "content",
            None,
            PackageFileKind::Content,
            self.snapshot
                .content_keys
                .iter()
                .map(|key| content_record(vault, key)),
            self.limits,
            &mut *observe,
        )?;
        tally.add(&written)?;
        files.extend(written);
        for (hash, size) in &self.snapshot.assets {
            let asset = asset_description(hash, *size)?;
            let source = open_asset(vault, &asset)?;
            archive.start(&asset.path, Some(*size))?;
            stream_asset(source, &asset, &mut |chunk| {
                archive.write(chunk)?;
                observe(super::Phase::AssetChunk(hash))
            })?;
            files.push(asset);
        }
        files.sort_unstable_by(|left, right| left.path.cmp(&right.path));
        let mut manifest = self.manifest.clone();
        manifest.files = files;
        let bytes = encode_manifest(&manifest)?;
        tally.bytes = tally.bytes.saturating_add(bytes.len() as u64);
        tally.check()?;
        archive.start("manifest.json", None)?;
        archive.write(&bytes)?;
        Ok((archive.finish()?, tally.bytes))
    }
}

struct Tally {
    bytes: u64,
    files: u64,
    ceiling: ArchiveLimits,
}

impl Tally {
    fn add(&mut self, files: &[PackageFile]) -> Result<(), AppError> {
        self.files = self.files.saturating_add(files.len() as u64);
        for file in files {
            self.bytes = self.bytes.saturating_add(file.bytes);
        }
        self.check()
    }

    fn check(&self) -> Result<(), AppError> {
        if self.bytes > self.ceiling.bytes || self.files > self.ceiling.files {
            return Err(AppError::new("input.too_large").with_detail(format!(
                "Package of {} files and {} bytes exceeds the import limits",
                self.files, self.bytes
            )));
        }
        Ok(())
    }
}
