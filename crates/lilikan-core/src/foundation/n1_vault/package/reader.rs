//! Kiểm đường dẫn, byte và tham chiếu của bộ tệp trước khi đưa cho bên đọc.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, BufRead, BufReader, Read},
    path::Path,
};

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{
    CodecRegistry, PackageCodec, PackageFile, PackageFileKind, PackageManifest, StagingIo,
    manifest::{asset_path, codec_directory, limits, valid_codec_name},
};
use crate::common::error::AppError;

mod references;

type DecodedContent<'a> = BTreeMap<String, (Value, &'a str)>;

/// Gói đã xác thực. Tệp của codec chưa hỗ trợ vẫn có trong kê khai gốc.
#[derive(Debug)]
pub struct VerifiedPackage {
    pub manifest: PackageManifest,
    pub records: Vec<Value>,
    pub content: BTreeMap<String, Value>,
    pub unsupported_codecs: Vec<String>,
}

/// Mở gói v2 và kiểm toàn vẹn. Trả `io.unreadable` kèm tên tệp hoặc đích thiếu.
/// Gói có codec lạ vẫn đọc được phần đã biết khi mọi tệp kê khai có byte hợp lệ.
pub fn open_package(root: &Path, codecs: &CodecRegistry<'_>) -> Result<VerifiedPackage, AppError> {
    read_package(root, codecs).map_err(|error| match error {
        ReadError::Invalid(error) | ReadError::Setup(error) => error,
        ReadError::Io { relative, error } => invalid(&relative, error),
    })
}

// Chỉ xác nhận hỏng khi có bằng chứng từ dữ liệu hoặc danh sách tệp đã đọc.
pub(in crate::foundation::n1_vault) fn verify_backup_package(
    root: &Path,
    codecs: &CodecRegistry<'_>,
    io: StagingIo<'_>,
) -> Result<Option<VerifiedPackage>, AppError> {
    // Có thể đọc lại trọn lượt xác thực vì lượt này chỉ đọc và dùng dữ liệu cục bộ.
    io.run(|| match read_package(root, codecs) {
        Ok(verified) => Ok(Ok(Some(verified))),
        Err(ReadError::Invalid(_)) => Ok(Ok(None)),
        Err(ReadError::Setup(error)) => Ok(Err(error)),
        Err(ReadError::Io { error, .. }) => Err(error),
    })?
}

enum ReadError {
    Invalid(AppError),
    Io { relative: String, error: io::Error },
    Setup(AppError),
}

impl ReadError {
    fn invalid(relative: &str, detail: impl std::fmt::Display) -> Self {
        Self::Invalid(invalid(relative, detail))
    }

    fn io(relative: &str, error: io::Error) -> Self {
        Self::Io {
            relative: relative.into(),
            error,
        }
    }
}

fn read_package(root: &Path, codecs: &CodecRegistry<'_>) -> Result<VerifiedPackage, ReadError> {
    let version = limits().map_err(ReadError::Setup)?.version;
    let manifest_name = "manifest.json";
    let mut bytes = Vec::new();
    open_file(root, manifest_name)?
        .read_to_end(&mut bytes)
        .map_err(|error| ReadError::io(manifest_name, error))?;
    let manifest: PackageManifest =
        serde_json::from_slice(&bytes).map_err(|error| ReadError::invalid(manifest_name, error))?;
    drop(bytes);
    if manifest.format_version != version
        || manifest.min_reader_format_version == 0
        || manifest.min_reader_format_version > version
        || manifest.kind != manifest.scope.kind()
        || manifest.snapshot_commit_seq < 0
        || (manifest.scope == super::PackageScope::Library && manifest.vault_id.is_none())
    {
        return Err(ReadError::invalid(
            manifest_name,
            "Invalid package version, scope or snapshot",
        ));
    }

    let mut unsupported_codecs = Vec::new();
    for (name, directory) in &manifest.module_codecs {
        if !valid_codec_name(name) || *directory != codec_directory(name) {
            return Err(ReadError::invalid(
                manifest_name,
                format!("Invalid codec directory: {name}"),
            ));
        }
        if codecs.get(name).is_none() {
            unsupported_codecs.push(name.clone());
        }
    }

    let mut paths = BTreeSet::from([manifest_name]);
    for entry in &manifest.files {
        let relative = entry.path.as_str();
        if !paths.insert(relative) {
            return Err(ReadError::invalid(relative, "Duplicate file"));
        }
        validate_path(entry, &manifest).map_err(ReadError::Invalid)?;
    }
    verify_file_set(root, Path::new(""), &mut paths)?;
    if let Some(missing) = paths.first() {
        return Err(ReadError::invalid(missing, "Required file missing"));
    }

    let mut assets = BTreeSet::new();
    let mut records = Vec::new();
    let mut content = BTreeMap::new();
    let mut used_codecs = BTreeSet::new();
    for entry in &manifest.files {
        let relative = entry.path.as_str();
        if let Some(name) = &entry.codec {
            used_codecs.insert(name);
        }
        let file = open_file(root, relative)?;
        let codec = entry.codec.as_deref().and_then(|name| codecs.get(name));
        let known_batch = matches!(
            entry.kind,
            PackageFileKind::Content | PackageFileKind::Records
        ) && (entry.codec.is_none() || codec.is_some());
        if known_batch {
            verify_batch(file, entry, codec, &mut records, &mut content)?;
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
                manifest_name,
                format!("No batch declared for codec: {codec}"),
            ));
        }
    }
    references::verify(&manifest, &records, &content, &assets).map_err(ReadError::Invalid)?;
    Ok(VerifiedPackage {
        records,
        content: content
            .into_iter()
            .map(|(key, (tree, _))| (key, tree))
            .collect(),
        manifest,
        unsupported_codecs,
    })
}

fn verify_batch<'a>(
    file: File,
    entry: &'a PackageFile,
    codec: Option<&dyn PackageCodec>,
    records: &mut Vec<Value>,
    content: &mut DecodedContent<'a>,
) -> Result<(), ReadError> {
    let limits = limits().map_err(ReadError::Setup)?;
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
            if let Some(codec) = codec {
                codec.validate(&record).map_err(|error| {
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

fn open_file(root: &Path, relative: &str) -> Result<File, ReadError> {
    let mut path = root.to_path_buf();
    let mut regular_file = false;
    for piece in relative.split('/') {
        path.push(piece);
        let metadata =
            fs::symlink_metadata(&path).map_err(|error| ReadError::io(relative, error))?;
        if metadata.is_symlink() {
            return Err(ReadError::invalid(relative, "Unexpected symbolic link"));
        }
        regular_file = metadata.is_file();
    }
    if !regular_file {
        return Err(ReadError::invalid(relative, "Expected a regular file"));
    }
    #[cfg(test)]
    let file = crate::common::file_ops::open(
        "package.read_file",
        fs::OpenOptions::new().read(true),
        &path,
    );
    #[cfg(not(test))]
    let file = File::open(path);
    file.map_err(|error| ReadError::io(relative, error))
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
) -> Result<(), ReadError> {
    let path = root.join(subdirectory);
    let entries = fs::read_dir(path)
        .map_err(|error| ReadError::io(&subdirectory.display().to_string(), error))?;
    for entry in entries {
        let entry = entry.map_err(|error| ReadError::io("manifest.json", error))?;
        let relative = subdirectory.join(entry.file_name());
        let name = relative.to_string_lossy().replace('\\', "/");
        let kind = entry
            .file_type()
            .map_err(|error| ReadError::io(&name, error))?;
        if kind.is_dir() {
            verify_file_set(root, &relative, declared)?;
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
