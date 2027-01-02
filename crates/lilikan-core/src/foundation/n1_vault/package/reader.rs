//! Kiểm đường dẫn, byte và tham chiếu của bộ tệp trước khi đưa cho bên đọc.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, BufRead, BufReader, Read},
    path::Path,
};

use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{
    CodecRegistry, PackageFile, PackageFileKind, PackageManifest, RestoreCodecRegistry, StagingIo,
    manifest::{asset_path, codec_directory, limits, valid_codec_name},
};
use crate::common::{clock::Clock, error::AppError};

mod bindings;
pub(in crate::foundation::n1_vault) mod identity;
mod references;

type DecodedContent<'a> = BTreeMap<String, (Value, &'a str)>;

/// Gói đã xác thực. Tệp của codec chưa hỗ trợ vẫn có trong kê khai gốc.
#[derive(Debug)]
pub struct VerifiedPackage {
    // Giữ vị trí trong danh sách phẳng để đối chiếu UUID không mất bản ghi mô-đun.
    pub(in crate::foundation::n1_vault) module_ranges:
        BTreeMap<String, Vec<std::ops::Range<usize>>>,
    pub manifest: PackageManifest,
    pub records: Vec<Value>,
    pub content: BTreeMap<String, Value>,
    pub unsupported_codecs: Vec<String>,
}

/// Mở gói v2 và kiểm toàn vẹn. Trả `io.unreadable` kèm tên tệp hoặc đích thiếu.
/// Gói có codec lạ vẫn đọc được phần đã biết khi mọi tệp kê khai có byte hợp lệ.
pub fn open_package(root: &Path, codecs: &CodecRegistry<'_>) -> Result<VerifiedPackage, AppError> {
    open_package_with_digest(root, codecs).map(|(package, _)| package)
}

/// Mở gói thư mục và giữ SHA-256 của đúng byte kê khai đã dùng để kiểm.
pub(in crate::foundation::n1_vault) fn open_package_with_digest(
    root: &Path,
    codecs: &CodecRegistry<'_>,
) -> Result<(VerifiedPackage, [u8; 32]), AppError> {
    read_package(
        Source::Directory(root),
        Readers::Capture(codecs),
        StagingIo(None),
    )
    .map(|verified| (verified.package, verified.manifest_sha256))
    .map_err(ReadError::into_app_error)
}

/// Nguồn gói không phải thư mục (gói ZIP của N9). Nguồn đã tự kiểm tên mục,
/// số mục và trần đọc; bộ đọc chung kiểm kê khai, byte, hash và tham chiếu.
pub(in crate::foundation::n1_vault) trait EntrySource {
    /// Tên mọi tệp thường trong nguồn, không gồm mục thư mục.
    fn file_names(&self) -> Vec<String>;
    /// Mở nội dung một tệp. Lỗi mang `AppError` (ví dụ vượt trần) được giữ nguyên.
    fn open(&mut self, relative: &str) -> io::Result<Box<dyn Read + '_>>;
}

/// Mở và kiểm gói từ một nguồn mục, cùng quy tắc với `open_package`.
pub(in crate::foundation::n1_vault) fn open_package_entries(
    source: &mut dyn EntrySource,
    codecs: &CodecRegistry<'_>,
) -> Result<(VerifiedPackage, [u8; 32]), AppError> {
    read_package(
        Source::Entries(source),
        Readers::Capture(codecs),
        StagingIo(None),
    )
    .map(|verified| (verified.package, verified.manifest_sha256))
    .map_err(ReadError::into_app_error)
}

enum Source<'a> {
    Directory(&'a Path),
    Entries(&'a mut dyn EntrySource),
}

impl Source<'_> {
    fn open<'s>(
        &'s mut self,
        relative: &str,
        io: StagingIo<'s>,
    ) -> Result<Box<dyn Read + 's>, ReadError> {
        match self {
            Self::Directory(root) => Ok(Box::new(open_file(root, relative, io)?)),
            Self::Entries(source) => source
                .open(relative)
                .map_err(|error| ReadError::io(relative, error)),
        }
    }

    fn verify_file_set(
        &self,
        declared: &mut BTreeSet<&str>,
        io: StagingIo<'_>,
    ) -> Result<(), ReadError> {
        match self {
            Self::Directory(root) => verify_file_set(root, Path::new(""), declared, io),
            Self::Entries(source) => {
                for name in source.file_names() {
                    if !declared.remove(name.as_str()) {
                        return Err(ReadError::invalid(
                            &name,
                            "File is not declared in manifest",
                        ));
                    }
                }
                Ok(())
            }
        }
    }
}

pub(in crate::foundation::n1_vault) struct RestorePackage {
    pub package: VerifiedPackage,
    pub manifest_sha256: [u8; 32],
    pub module_records: BTreeMap<String, Vec<Value>>,
    pub revision_order: super::revision_order::RevisionOrder,
}

pub(in crate::foundation::n1_vault) fn open_package_for_restore(
    root: &Path,
    codecs: &RestoreCodecRegistry<'_>,
    clock: &dyn Clock,
) -> Result<RestorePackage, AppError> {
    read_package(
        Source::Directory(root),
        Readers::Restore(codecs),
        StagingIo(Some(clock)),
    )
    .map_err(ReadError::into_app_error)
}

enum Readers<'a, 'b> {
    Capture(&'a CodecRegistry<'b>),
    Restore(&'a RestoreCodecRegistry<'b>),
}

impl Readers<'_, '_> {
    fn has(&self, name: &str) -> bool {
        match self {
            Self::Capture(codecs) => codecs.get(name).is_some(),
            Self::Restore(codecs) => codecs.get(name).is_some(),
        }
    }

    fn anchor_bindings(
        &self,
        name: &str,
        record: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        match self {
            Self::Capture(codecs) => codecs.get(name).map(|codec| codec.anchor_bindings(record)),
            Self::Restore(codecs) => codecs.get(name).map(|codec| codec.anchor_bindings(record)),
        }
        .unwrap_or_default()
    }

    fn reference_targets(
        &self,
        name: &str,
        record: &Value,
    ) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Capture(codecs) => codecs
                .get(name)
                .map(|codec| codec.reference_targets(record)),
            Self::Restore(codecs) => codecs
                .get(name)
                .map(|codec| codec.reference_targets(record)),
        }
        .unwrap_or_default()
    }

    fn validate(&self, name: &str, record: &Value) -> Result<(), AppError> {
        match self {
            Self::Capture(codecs) => codecs.get(name).map(|codec| codec.validate(record)),
            Self::Restore(codecs) => codecs.get(name).map(|codec| codec.validate(record)),
        }
        .unwrap_or(Ok(()))
    }
}

#[derive(Deserialize)]
struct ManifestVersion {
    format_version: u32,
    min_reader_format_version: u32,
}

fn needs_newer_reader(header: &ManifestVersion, version: u32) -> bool {
    header.format_version >= version
        && header.min_reader_format_version > 0
        && (header.format_version > version || header.min_reader_format_version > version)
}

fn newer_format() -> AppError {
    AppError::new("vault.format_newer").with_detail("manifest.json")
}

/// Chỉ xét phiên bản ghi ở kê khai, cho bên chưa cần kiểm nội dung gói (P-E71).
pub(in crate::foundation::n1_vault) fn check_reader_version(
    manifest: &[u8],
) -> Result<(), AppError> {
    let header: ManifestVersion =
        serde_json::from_slice(manifest).map_err(|error| invalid("manifest.json", error))?;
    if needs_newer_reader(&header, limits()?.version) {
        return Err(newer_format());
    }
    Ok(())
}

// Chỉ xác nhận hỏng khi có bằng chứng từ dữ liệu hoặc danh sách tệp đã đọc.
pub(in crate::foundation::n1_vault) fn verify_backup_package(
    root: &Path,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
) -> Result<Option<VerifiedPackage>, AppError> {
    match read_package(Source::Directory(root), Readers::Capture(codecs), io) {
        Ok(verified) => Ok(Some(verified.package)),
        Err(ReadError::Invalid(_)) => Ok(None),
        Err(ReadError::Unverified(error)) => Err(error),
    }
}

#[derive(Debug)]
enum ReadError {
    Invalid(AppError),
    Unverified(AppError),
}

impl ReadError {
    fn into_app_error(self) -> AppError {
        match self {
            Self::Invalid(error) | Self::Unverified(error) => error,
        }
    }

    fn invalid(relative: &str, detail: impl std::fmt::Display) -> Self {
        Self::Invalid(invalid(relative, detail))
    }

    fn io(relative: &str, error: io::Error) -> Self {
        let mapped = error
            .get_ref()
            .and_then(|source| source.downcast_ref::<AppError>())
            .cloned();
        Self::Unverified(mapped.unwrap_or_else(|| invalid(relative, error)))
    }
}

fn filesystem<T>(
    io: StagingIo<'_>,
    relative: &str,
    mut operation: impl FnMut() -> io::Result<T>,
) -> Result<T, ReadError> {
    if io.0.is_some() {
        io.run(operation).map_err(ReadError::Unverified)
    } else {
        operation().map_err(|error| ReadError::io(relative, error))
    }
}

struct RetryingReader<'a, R> {
    inner: R,
    io: StagingIo<'a>,
}

impl<R: Read> Read for RetryingReader<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.io.0.is_none() {
            return self.inner.read(buffer);
        }
        // Theo hợp đồng Read, lỗi chưa tiêu thụ byte. Chỉ chuyển khối đã đọc
        // thành công cho BufReader và bộ tính hash.
        self.io
            .run(|| self.inner.read(buffer))
            .map_err(io::Error::other)
    }
}

/// Kê khai của gói thư mục và mã băm của nó, chưa đọc hay kiểm tệp nào khác trong gói (P-G43).
pub(in crate::foundation::n1_vault) fn peek_manifest(
    root: &Path,
    codecs: &RestoreCodecRegistry<'_>,
    clock: &dyn Clock,
) -> Result<(PackageManifest, [u8; 32]), AppError> {
    read_manifest(
        &mut Source::Directory(root),
        &Readers::Restore(codecs),
        StagingIo(Some(clock)),
    )
    .map_err(ReadError::into_app_error)
}

const MANIFEST: &str = "manifest.json";

fn read_manifest(
    root: &mut Source<'_>,
    readers: &Readers<'_, '_>,
    io: StagingIo<'_>,
) -> Result<(PackageManifest, [u8; 32]), ReadError> {
    let version = limits().map_err(ReadError::Unverified)?.version;
    let mut bytes = Vec::new();
    root.open(MANIFEST, io)?
        .read_to_end(&mut bytes)
        .map_err(|error| ReadError::io(MANIFEST, error))?;
    if matches!(readers, Readers::Restore(_)) {
        let header: ManifestVersion =
            serde_json::from_slice(&bytes).map_err(|error| ReadError::invalid(MANIFEST, error))?;
        if needs_newer_reader(&header, version) {
            return Err(ReadError::Invalid(newer_format()));
        }
    }
    let manifest_sha256 = Sha256::digest(&bytes).into();
    let manifest: PackageManifest =
        serde_json::from_slice(&bytes).map_err(|error| ReadError::invalid(MANIFEST, error))?;
    if manifest.format_version != version
        || manifest.min_reader_format_version == 0
        || manifest.min_reader_format_version > version
        || manifest.kind != manifest.scope.kind()
        || manifest.snapshot_commit_seq < 0
        || (manifest.scope == super::PackageScope::Library && manifest.vault_id.is_none())
    {
        return Err(ReadError::invalid(
            MANIFEST,
            "Invalid package version, scope or snapshot",
        ));
    }
    Ok((manifest, manifest_sha256))
}

fn read_package(
    mut root: Source<'_>,
    readers: Readers<'_, '_>,
    io: StagingIo<'_>,
) -> Result<RestorePackage, ReadError> {
    let (manifest, manifest_sha256) = read_manifest(&mut root, &readers, io)?;

    let mut unsupported_codecs = Vec::new();
    for (name, directory) in &manifest.module_codecs {
        if !valid_codec_name(name) || *directory != codec_directory(name) {
            return Err(ReadError::invalid(
                MANIFEST,
                format!("Invalid codec directory: {name}"),
            ));
        }
        if !readers.has(name) {
            unsupported_codecs.push(name.clone());
        }
    }

    let mut paths = BTreeSet::from([MANIFEST]);
    for entry in &manifest.files {
        let relative = entry.path.as_str();
        if !paths.insert(relative) {
            return Err(ReadError::invalid(relative, "Duplicate file"));
        }
        validate_path(entry, &manifest).map_err(ReadError::Invalid)?;
    }
    root.verify_file_set(&mut paths, io)?;
    if let Some(missing) = paths.first() {
        return Err(ReadError::invalid(missing, "Required file missing"));
    }

    let mut assets = BTreeSet::new();
    let mut records = Vec::new();
    let mut content = BTreeMap::new();
    let mut used_codecs = BTreeSet::new();
    let mut record_codecs = Vec::new();
    let mut module_ranges = BTreeMap::<String, Vec<_>>::new();
    for entry in &manifest.files {
        let relative = entry.path.as_str();
        if let Some(name) = &entry.codec {
            used_codecs.insert(name);
        }
        let file = root.open(relative, io)?;
        let codec = entry.codec.as_deref();
        let known_batch = matches!(
            entry.kind,
            PackageFileKind::Content | PackageFileKind::Records
        ) && codec.is_none_or(|name| readers.has(name));
        if known_batch {
            let start = records.len();
            verify_batch(file, entry, &readers, &mut records, &mut content)?;
            record_codecs.resize(records.len(), codec);
            if matches!(readers, Readers::Capture(_))
                && let Some(name) = codec
                && start < records.len()
            {
                module_ranges
                    .entry(name.to_owned())
                    .or_default()
                    .push(start..records.len());
            }
        } else {
            let mut digest = Sha256::new();
            let size = io::copy(&mut BufReader::new(file), &mut digest)
                .map_err(|error| ReadError::io(relative, error))?;
            verify_digest(entry, size, digest).map_err(ReadError::Invalid)?;
        }
        if entry.kind == PackageFileKind::Asset {
            assets.insert(entry.sha256.as_str());
        }
    }
    for codec in manifest.module_codecs.keys() {
        if !used_codecs.contains(codec) {
            return Err(ReadError::invalid(
                MANIFEST,
                format!("No batch declared for codec: {codec}"),
            ));
        }
    }
    verify_records(
        &manifest,
        &readers,
        &records,
        &record_codecs,
        &content,
        &assets,
    )?;
    let mut module_records = BTreeMap::<String, Vec<Value>>::new();
    if matches!(readers, Readers::Restore(_)) {
        for (record, codec) in std::mem::take(&mut records).into_iter().zip(record_codecs) {
            if let Some(name) = codec {
                module_records
                    .entry(name.to_owned())
                    .or_default()
                    .push(record);
            } else {
                records.push(record);
            }
        }
    }
    let revision_order =
        super::revision_order::RevisionOrder::read(&records).map_err(ReadError::Invalid)?;
    Ok(RestorePackage {
        package: VerifiedPackage {
            module_ranges,
            records,
            content: content
                .into_iter()
                .map(|(key, (tree, _))| (key, tree))
                .collect(),
            manifest,
            unsupported_codecs,
        },
        manifest_sha256,
        module_records,
        revision_order,
    })
}

/// Kiểm ID trùng, neo, tham chiếu và nhóm Lưu trữ trên cả bộ bản ghi, không đọc tệp.
fn verify_records(
    manifest: &PackageManifest,
    readers: &Readers<'_, '_>,
    records: &[Value],
    record_codecs: &[Option<&str>],
    content: &DecodedContent<'_>,
    assets: &BTreeSet<&str>,
) -> Result<(), ReadError> {
    let identities = identity::verify(records).map_err(ReadError::Invalid)?;
    let mut bindings = None;
    for (row, codec) in records.iter().zip(record_codecs) {
        let Some(codec) = codec else { continue };
        for &fields in readers.anchor_bindings(codec, row) {
            let index = bindings.get_or_insert_with(|| {
                bindings::Bindings::collect(
                    records
                        .iter()
                        .zip(record_codecs)
                        .filter_map(|(row, name)| name.is_none().then_some(row)),
                )
            });
            index.check(codec, row, fields)?;
        }
        for &(path, kind) in readers.reference_targets(codec, row) {
            super::super::import::reference_path::visit(row, path, &mut |value| {
                let found = value
                    .as_str()
                    .and_then(|id| uuid::Uuid::parse_str(id).ok())
                    .is_some_and(|id| identities.contains(&(kind, id)));
                if value.is_null() || found {
                    Ok(())
                } else {
                    Err(ReadError::invalid(
                        codec,
                        format!("Missing reference {path} to {kind}: {value}"),
                    ))
                }
            })?;
        }
    }
    references::verify(manifest, records, content, assets).map_err(ReadError::Invalid)
}

/// Bộ bản ghi ghép từ nhiều gói phải qua đúng phép kiểm của một gói đọc từ đĩa (P-G72).
/// Sai trả `io.unreadable`; đúng thì trả lại bộ đó kèm thứ tự mốc đã tính.
pub(in crate::foundation::n1_vault) fn verify_merged_package(
    mut merged: RestorePackage,
    codecs: &RestoreCodecRegistry<'_>,
) -> Result<RestorePackage, AppError> {
    let mut records = std::mem::take(&mut merged.package.records);
    let mut record_codecs = vec![None; records.len()];
    for (name, group) in &mut merged.module_records {
        records.append(group);
        record_codecs.resize(records.len(), Some(name.as_str()));
    }
    let content: DecodedContent<'_> = std::mem::take(&mut merged.package.content)
        .into_iter()
        .map(|(key, tree)| (key, (tree, "content/")))
        .collect();
    let assets = merged
        .package
        .manifest
        .files
        .iter()
        .filter(|entry| entry.kind == PackageFileKind::Asset)
        .map(|entry| entry.sha256.as_str())
        .collect();
    verify_records(
        &merged.package.manifest,
        &Readers::Restore(codecs),
        &records,
        &record_codecs,
        &content,
        &assets,
    )
    .map_err(ReadError::into_app_error)?;
    let mut core = Vec::new();
    let mut modules = BTreeMap::<String, Vec<Value>>::new();
    for (record, codec) in records.into_iter().zip(record_codecs) {
        match codec {
            Some(name) => modules.entry(name.to_owned()).or_default().push(record),
            None => core.push(record),
        }
    }
    merged.revision_order = super::revision_order::RevisionOrder::read(&core)?;
    merged.package.records = core;
    merged.module_records = modules;
    merged.package.content = content
        .into_iter()
        .map(|(key, (tree, _))| (key, tree))
        .collect();
    Ok(merged)
}

fn verify_batch<'a>(
    file: impl Read,
    entry: &'a PackageFile,
    readers: &Readers<'_, '_>,
    records: &mut Vec<Value>,
    content: &mut DecodedContent<'a>,
) -> Result<(), ReadError> {
    let limits = limits().map_err(ReadError::Unverified)?;
    let relative = entry.path.as_str();
    let mut reader = BufReader::new(file);
    let mut digest = Sha256::new();
    let mut raw = Vec::new();
    let (mut bytes, mut lines) = (0, 0);
    loop {
        raw.clear();
        let size = reader
            .read_until(b'\n', &mut raw)
            .map_err(|error| ReadError::io(relative, error))?;
        if size == 0 {
            break;
        }
        let line =
            std::str::from_utf8(&raw).map_err(|error| ReadError::invalid(relative, error))?;
        lines += 1;
        bytes += size;
        digest.update(line.as_bytes());
        if !line.ends_with('\n') || lines > limits.records || (lines > 1 && bytes > limits.bytes) {
            return Err(ReadError::invalid(
                relative,
                "Invalid JSON Lines batch boundary",
            ));
        }
        if entry.kind == PackageFileKind::Content {
            let (key, tree) =
                super::content::read_line(line, relative).map_err(ReadError::Invalid)?;
            if content.insert(key, (tree, relative)).is_some() {
                return Err(ReadError::invalid(relative, "Duplicate content key"));
            }
        } else {
            let record: Value =
                serde_json::from_str(line).map_err(|error| ReadError::invalid(relative, error))?;
            if record.get("kind").and_then(Value::as_str).is_none()
                || record
                    .get("codec_version")
                    .and_then(Value::as_u64)
                    .is_none_or(|v| v == 0)
            {
                return Err(ReadError::invalid(
                    relative,
                    "Invalid record kind or codec version",
                ));
            }
            if let Some(codec) = entry.codec.as_deref() {
                readers.validate(codec, &record).map_err(|error| {
                    ReadError::invalid(relative, error.detail.as_deref().unwrap_or(&error.code))
                })?;
            }
            records.push(record);
        }
    }
    if lines == 0 {
        return Err(ReadError::invalid(relative, "Empty JSON Lines batch"));
    }
    verify_digest(entry, bytes as u64, digest).map_err(ReadError::Invalid)
}

fn verify_digest(entry: &PackageFile, bytes: u64, digest: Sha256) -> Result<(), AppError> {
    if bytes != entry.bytes || format!("{:x}", digest.finalize()) != entry.sha256 {
        return Err(invalid(&entry.path, "File size or SHA-256 mismatch"));
    }
    Ok(())
}

fn open_file<'a>(
    root: &Path,
    relative: &str,
    io: StagingIo<'a>,
) -> Result<RetryingReader<'a, File>, ReadError> {
    let mut path = root.to_path_buf();
    let mut regular_file = false;
    for piece in relative.split('/') {
        path.push(piece);
        let metadata = filesystem(io, relative, || fs::symlink_metadata(&path))?;
        if metadata.is_symlink() {
            return Err(ReadError::invalid(relative, "Unexpected symbolic link"));
        }
        regular_file = metadata.is_file();
    }
    if !regular_file {
        return Err(ReadError::invalid(relative, "Expected a regular file"));
    }
    let inner = filesystem(io, relative, || {
        #[cfg(test)]
        return crate::common::file_ops::open(
            "package.read_file",
            fs::OpenOptions::new().read(true),
            &path,
        );
        #[cfg(not(test))]
        File::open(&path)
    })?;
    Ok(RetryingReader { inner, io })
}

fn validate_path(file: &PackageFile, manifest: &PackageManifest) -> Result<(), AppError> {
    let relative = &file.path;
    let valid = match file.kind {
        PackageFileKind::Asset => {
            file.codec.is_none() && asset_path(&file.sha256).as_ref() == Some(relative)
        }
        PackageFileKind::Readable => {
            file.codec.is_none()
                && relative
                    .strip_prefix("readable/")
                    .and_then(|value| value.strip_suffix(".md"))
                    .is_some_and(|id| uuid::Uuid::parse_str(id).is_ok())
        }
        PackageFileKind::Content => file.codec.is_none() && batch_in(relative, "content"),
        PackageFileKind::Records => match &file.codec {
            Some(codec) => manifest
                .module_codecs
                .get(codec)
                .is_some_and(|dir| batch_in(relative, dir)),
            None => [
                super::snapshot::CORE,
                super::snapshot::DOCUMENTS,
                super::snapshot::ASSETS,
                super::snapshot::REFERENCES,
            ]
            .iter()
            .any(|dir| batch_in(relative, dir)),
        },
    };
    if !valid {
        return Err(invalid(relative, "Invalid package path or file kind"));
    }
    Ok(())
}

fn batch_in(relative: &str, directory: &str) -> bool {
    relative
        .strip_prefix(directory)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|name| name.strip_suffix(".jsonl"))
        .is_some_and(|number| {
            number.len() >= 6
                && number.bytes().all(|byte| byte.is_ascii_digit())
                && number.bytes().any(|byte| byte != b'0')
        })
}

fn verify_file_set(
    root: &Path,
    subdirectory: &Path,
    declared: &mut BTreeSet<&str>,
    io: StagingIo<'_>,
) -> Result<(), ReadError> {
    let path = root.join(subdirectory);
    let directory = subdirectory.display().to_string();
    let mut opened = Some(filesystem(io, &directory, || fs::read_dir(&path))?);
    // Nếu lỗi giữa danh sách, đọc lại từ đầu thư mục trước khi dùng tên đã thấy.
    let entries = filesystem(io, &directory, || {
        let entries = match opened.take() {
            Some(entries) => entries,
            None => fs::read_dir(&path)?,
        };
        entries.collect::<io::Result<Vec<_>>>()
    })?;
    for entry in entries {
        let relative = subdirectory.join(entry.file_name());
        let name = relative.to_string_lossy().replace('\\', "/");
        let kind = filesystem(io, &name, || entry.file_type())?;
        if kind.is_dir() {
            verify_file_set(root, &relative, declared, io)?;
        } else if !kind.is_file() || !declared.remove(name.as_str()) {
            return Err(ReadError::invalid(
                &name,
                "File is not declared in manifest",
            ));
        }
    }
    Ok(())
}

pub(super) fn invalid(relative: &str, detail: impl std::fmt::Display) -> AppError {
    AppError::new("io.unreadable").with_detail(format!("{relative}: {detail}"))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::common::{
        clock::{Clock, TestClock},
        file_ops::win32_test_error,
    };

    // Nghiệm thu P-A16 ca 20: lỗi giữa hai khối không làm lệch số byte hay hash.
    #[test]
    fn retry_between_blocks_keeps_batch_bytes_and_hash() {
        struct LockedSecondBlock {
            bytes: &'static [u8],
            attempts: usize,
        }

        impl Read for LockedSecondBlock {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                self.attempts += 1;
                match self.attempts {
                    1 => (&mut &self.bytes[..12]).read(buffer),
                    2 => Err(win32_test_error(32)),
                    3 => (&mut &self.bytes[12..]).read(buffer),
                    _ => Ok(0),
                }
            }
        }

        let bytes = b"{\"kind\":\"story\",\"codec_version\":1}\n";
        let entry = PackageFile {
            path: "records/library/000001.jsonl".into(),
            kind: PackageFileKind::Records,
            bytes: bytes.len() as u64,
            sha256: format!("{:x}", Sha256::digest(bytes)),
            codec: None,
        };
        let clock = TestClock::new(100);
        let file = RetryingReader {
            inner: LockedSecondBlock { bytes, attempts: 0 },
            io: StagingIo(Some(&clock)),
        };
        let mut records = Vec::new();
        verify_batch(
            file,
            &entry,
            &Readers::Capture(&CodecRegistry::default()),
            &mut records,
            &mut BTreeMap::new(),
        )
        .unwrap();
        assert_eq!(
            records,
            [serde_json::json!({"kind": "story", "codec_version": 1})]
        );
        assert_eq!(clock.monotonic_elapsed(), Duration::from_millis(100));
    }
}
