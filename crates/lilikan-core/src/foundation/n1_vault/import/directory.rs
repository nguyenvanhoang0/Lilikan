//! Kiểm nguồn thư mục của P-A15 trước khi chuyển sang bộ đọc toàn vẹn dùng chung.

use std::{
    fs::{self, File, Metadata},
    io::{self, BufReader, Read, Seek},
    path::{Component, Path, PathBuf},
};

use serde::Deserialize;

use super::{legacy, limits::Limits};
use crate::{
    common::error::AppError,
    foundation::n1_vault::package::{
        CodecRegistry, PackageFileKind, PackageManifest, VerifiedPackage, open_package_with_digest,
    },
};

pub(super) const MANIFEST: &str = "manifest.json";

// Gốc đã chuẩn hóa. Bước dựng vùng tạm (P-A25) gọi thẳng nên tự kiểm vị trí và loại.
pub(super) fn check_directory(
    root: &Path,
    codecs: &CodecRegistry<'_>,
    limits: Limits,
) -> Result<(VerifiedPackage, [u8; 32]), AppError> {
    validate_location(root)?;
    if !root.is_dir() {
        return Err(unreadable(
            &root.display().to_string(),
            "Expected a v2 package directory",
        ));
    }
    let root = root.to_path_buf();
    let manifest = read_manifest(&root, limits)?;
    let file_count = manifest.files.len() as u64 + 1;
    limits.check(0, file_count, MANIFEST)?;
    for entry in &manifest.files {
        validate_relative_path(&entry.path)?;
    }
    let mut bytes = metadata(&root, MANIFEST)?.len();
    for entry in &manifest.files {
        let size = metadata(&root, &entry.path)?.len();
        bytes = bytes.saturating_add(size);
        limits.check(bytes, file_count, &entry.path)?;
        if size != entry.bytes {
            return Err(unreadable(&entry.path, "Size does not match manifest"));
        }
    }
    open_package_with_digest(&root, codecs)
        .map_err(|error| legacy_if_verified(|path| File::open(root.join(path)), &manifest, error))
}

#[derive(Deserialize)]
struct Format {
    format_version: u32,
    min_reader_format_version: u32,
}

pub(super) fn read_manifest(root: &Path, limits: Limits) -> Result<PackageManifest, AppError> {
    limits.check(metadata(root, MANIFEST)?.len(), 1, MANIFEST)?;
    let mut file = File::open(root.join(MANIFEST)).map_err(|error| unreadable(MANIFEST, error))?;
    let header: Format = serde_json::from_reader(BufReader::new(&mut file))
        .map_err(|error| unreadable(MANIFEST, error))?;
    check_format(&header, limits)?;
    file.rewind().map_err(|error| unreadable(MANIFEST, error))?;
    serde_json::from_reader(BufReader::new(file)).map_err(|error| unreadable(MANIFEST, error))
}

/// Đọc manifest từ byte đã đọc của nguồn ZIP, cùng thứ tự kiểm như gói thư mục.
pub(super) fn manifest_from_slice(
    bytes: &[u8],
    limits: Limits,
) -> Result<PackageManifest, AppError> {
    let header: Format =
        serde_json::from_slice(bytes).map_err(|error| unreadable(MANIFEST, error))?;
    check_format(&header, limits)?;
    serde_json::from_slice(bytes).map_err(|error| unreadable(MANIFEST, error))
}

fn check_format(header: &Format, limits: Limits) -> Result<(), AppError> {
    if header.format_version > limits.version || header.min_reader_format_version > limits.version {
        return Err(AppError::new("vault.format_newer").with_detail(MANIFEST));
    }
    if header.format_version != limits.version || header.min_reader_format_version == 0 {
        return Err(unreadable(MANIFEST, "Unsupported package version"));
    }
    Ok(())
}

// Kiểm từng mắt xích để không theo symlink con tới ngoài gốc nguồn.
fn metadata(root: &Path, relative: &str) -> Result<Metadata, AppError> {
    let mut components = relative.split('/').peekable();
    let mut path = root.to_path_buf();
    while let Some(component) = components.next() {
        path.push(component);
        let entry = fs::symlink_metadata(&path).map_err(|error| unreadable(relative, error))?;
        if components.peek().is_none() && entry.is_file() {
            return Ok(entry);
        }
        if !entry.is_dir() {
            break;
        }
    }
    Err(unreadable(
        relative,
        "Expected a regular file in the source",
    ))
}

pub(super) fn validate_relative_path(path: &str) -> Result<(), AppError> {
    if valid_relative_path(path) {
        Ok(())
    } else {
        Err(unreadable(path, INVALID_PATH))
    }
}

pub(super) const INVALID_PATH: &str = "Invalid package path";

pub(super) fn valid_relative_path(path: &str) -> bool {
    path.split('/').all(valid_component)
}

fn valid_component(part: &str) -> bool {
    if part.is_empty()
        || part.ends_with(['.', ' '])
        || part
            .chars()
            .any(|ch| ch.is_ascii_control() || r#"\:*?"<>|"#.contains(ch))
    {
        return false;
    }
    let base = part.split('.').next().unwrap_or_default();
    let device = base.trim_end_matches(' ').to_ascii_uppercase();
    !matches!(
        device.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) && !device
        .strip_prefix("COM")
        .or_else(|| device.strip_prefix("LPT"))
        .is_some_and(|number| {
            matches!(
                number,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}

pub(super) fn validate_location(path: &Path) -> Result<(), AppError> {
    #[cfg(windows)]
    if let Some(Component::Prefix(prefix)) = path.components().next()
        && !matches!(
            prefix.kind(),
            std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)
        )
    {
        return Err(unreadable(
            &path.display().to_string(),
            "Source is not on a local drive",
        ));
    }
    let sync_folder = path.components().any(|component| {
        let Component::Normal(name) = component else {
            return false;
        };
        let name = name.to_string_lossy().to_ascii_lowercase();
        name == "onedrive"
            || name.starts_with("onedrive - ")
            || name == "dropbox"
            || name.starts_with("dropbox (")
    });
    let sync_root = ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .filter_map(|root| root.canonicalize().ok())
        .any(|root| path.starts_with(root));
    if sync_folder || sync_root {
        return Err(unreadable(
            &path.display().to_string(),
            "Known OneDrive or Dropbox source; choose a local NTFS directory",
        ));
    }
    Ok(())
}

pub(super) fn legacy_if_verified<R: Read>(
    open: impl FnOnce(&str) -> io::Result<R>,
    manifest: &PackageManifest,
    error: AppError,
) -> AppError {
    // Bộ đọc chung nêu tên lô trước lỗi UTF-8. Giữ lỗi của bộ đọc nếu
    // thiếu căn cứ bảng mã, lệch kích thước hoặc không khớp dấu băm.
    let Some((path, reason)) = error
        .detail
        .as_deref()
        .and_then(|detail| detail.split_once(": "))
    else {
        return error;
    };
    if error.code != "io.unreadable" || !reason.contains("utf-8") {
        return error;
    }
    let Some(entry) = manifest.files.iter().find(|file| {
        file.path == path
            && matches!(
                file.kind,
                PackageFileKind::Content | PackageFileKind::Records
            )
    }) else {
        return error;
    };
    // Lỗi có kiểu trong lượt dò (vượt trần của nguồn ZIP) thay lỗi UTF-8; lỗi đọc khác
    // thì giữ lỗi của bộ đọc chung như trước.
    match open(path).and_then(|file| legacy::has_verified_signature(file, entry)) {
        Ok(true) => AppError::new("io.legacy_encoding").with_detail(path),
        Ok(false) => error,
        Err(read) => carried_error(&read).unwrap_or(error),
    }
}

/// Lỗi `AppError` mà nguồn đọc gói gói trong `io::Error`, ví dụ lỗi vượt trần.
pub(in crate::foundation::n1_vault) fn carried_error(error: &io::Error) -> Option<AppError> {
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<AppError>())
        .cloned()
}

pub(super) fn unreadable(path: &str, error: impl std::fmt::Display) -> AppError {
    AppError::new("io.unreadable").with_detail(format!("{path}: {error}"))
}
