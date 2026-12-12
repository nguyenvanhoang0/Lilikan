//! Tên tệp Windows và công bố một tệp Markdown hoàn chỉnh trong thư mục đích.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::{breakpoint::breakpoint, error::AppError};

// P-A19, bất biến 3: đếm đơn vị UTF-16 trên lối đích Windows.
const MAX_PATH_UNITS: usize = 240;

// Hai việc xuất trong cùng tiến trình có thể chọn cùng thư mục.
static PUBLICATION: Mutex<()> = Mutex::new(());

pub(super) fn output_directory(directory: &Path) -> Result<PathBuf, AppError> {
    let directory = directory.canonicalize().map_err(export_io)?;
    if !directory.is_dir() || directory.to_str().is_none() {
        return Err(AppError::new("input.invalid").with_detail("Expected a destination directory"));
    }
    Ok(directory)
}

pub(super) fn file_name(directory: &Path, index: usize, title: &str) -> Result<String, AppError> {
    let prefix = format!("{index:03}-");
    let extension = ".md";
    let mut stem = title
        .chars()
        .filter(|&character| {
            !character.is_control()
                && !matches!(
                    character,
                    '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
                )
        })
        .collect::<String>();
    stem = clean_stem(&stem).to_owned();

    let available = MAX_PATH_UNITS
        .checked_sub(path_units(&directory.join(format!("{prefix}{extension}"))))
        .filter(|&available| available > 0)
        .ok_or_else(path_too_long)?;
    if stem.is_empty() {
        stem.push_str("Chương");
    }
    let mut units = 0;
    let mut end = 0;
    for character in stem.chars() {
        units += character.len_utf16();
        let next = end + character.len_utf8();
        if units > available || !component_fits(prefix.len() + next + extension.len()) {
            break;
        }
        end = next;
    }
    let mut stem = clean_stem(&stem[..end]).to_owned();
    if stem.is_empty() {
        return Err(path_too_long());
    }
    let first = stem.split('.').next().unwrap_or_default().trim_end();
    if is_device_name(first) {
        let insertion = stem.find('.').unwrap_or(stem.len());
        if stem.encode_utf16().count() == available {
            let (last, _) = stem[..insertion]
                .char_indices()
                .next_back()
                .ok_or_else(path_too_long)?;
            stem.replace_range(last..insertion, "_");
        } else {
            stem.insert(insertion, '_');
        }
    }
    Ok(format!("{prefix}{stem}{extension}"))
}

fn clean_stem(text: &str) -> &str {
    text.trim_start()
        .trim_end_matches(|character: char| character == '.' || character.is_whitespace())
}

fn is_device_name(stem: &str) -> bool {
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || upper
        .strip_prefix("COM")
        .or_else(|| upper.strip_prefix("LPT"))
        .is_some_and(|n| {
            matches!(
                n,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}

fn path_units(path: &Path) -> usize {
    let path = path.to_string_lossy();
    let ordinary = path.strip_prefix(r"\\?\").unwrap_or(&path);
    ordinary.encode_utf16().count()
}

#[cfg(unix)]
fn component_fits(bytes: usize) -> bool {
    // Hệ tệp Linux chạy bộ thử giới hạn mỗi thành phần theo byte UTF-8.
    bytes <= 255
}

#[cfg(not(unix))]
fn component_fits(_: usize) -> bool {
    true
}

fn path_too_long() -> AppError {
    AppError::new("input.too_large").with_detail("Destination leaves no room for a chapter name")
}

pub(super) fn publish(
    directory: &Path,
    name: &str,
    job_id: Uuid,
    bytes: &[u8],
    recorded_hash: Option<&str>,
) -> Result<String, AppError> {
    let _guard = PUBLICATION.lock().map_err(|error| {
        AppError::new("internal.bug").with_detail(format!("Export publication lock: {error}"))
    })?;
    let path = directory.join(name);
    let temporary = directory.join(format!(".{}.tmp", job_id.simple()));
    let hash = format!("{:x}", Sha256::digest(bytes));
    if recorded_hash.is_some_and(|expected| expected != hash) {
        return Err(AppError::new("conflict.state")
            .with_detail("Markdown output differs from the recorded export"));
    }
    remove_temporary(&temporary)?;
    if verify_file(&path, &hash)? {
        return Ok(hash);
    }

    #[cfg(test)]
    crate::common::breakpoint::hit("markdown_export.before_create_temp")
        .map_err(|_| export_io(io::ErrorKind::PermissionDenied.into()))?;
    {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(export_io)?;
        file.write_all(bytes).map_err(export_io)?;
        file.sync_all().map_err(export_io)?;
    }
    breakpoint!("markdown_export.after_stage");
    if !verify_file(&path, &hash)? {
        fs::rename(&temporary, &path).map_err(export_io)?;
        #[cfg(unix)]
        File::open(directory)
            .and_then(|file| file.sync_all())
            .map_err(export_io)?;
    } else {
        remove_temporary(&temporary)?;
    }
    // SQLite có thể chưa ghi nhận công bố tại đây. Lần sau nhận lại theo băm.
    breakpoint!("markdown_export.after_publish");
    Ok(hash)
}

fn remove_temporary(temporary: &Path) -> Result<(), AppError> {
    match fs::remove_file(temporary) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(export_io(error)),
    }
}

pub(super) fn verify_file(path: &Path, expected: &str) -> Result<bool, AppError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.is_file() => Err(occupied(path)),
        Ok(_) => {
            let mut file = File::open(path).map_err(export_io)?;
            let mut hash = Sha256::new();
            io::copy(&mut file, &mut hash).map_err(export_io)?;
            if format!("{:x}", hash.finalize()) != expected {
                return Err(occupied(path));
            }
            Ok(true)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(export_io(error)),
    }
}

fn occupied(path: &Path) -> AppError {
    AppError::new("conflict.state")
        .with_detail(format!("Export path is occupied: {}", path.display()))
}

fn export_io(error: io::Error) -> AppError {
    match error.kind() {
        io::ErrorKind::StorageFull => AppError::new("io.disk_full").with_detail(error.to_string()),
        io::ErrorKind::ReadOnlyFilesystem => {
            AppError::new("io.permission").with_detail(error.to_string())
        }
        _ => AppError::from(error),
    }
}
