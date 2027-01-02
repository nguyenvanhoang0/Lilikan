//! Tên tệp Windows và công bố một tệp Markdown hoàn chỉnh trong thư mục đích.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    common::{
        breakpoint::breakpoint,
        error::{AppError, FieldError},
    },
    foundation::n1_vault::file_errors::destination_error,
};

// P-A19, bất biến 3: đếm đơn vị UTF-16 trên lối đích Windows.
const MAX_PATH_UNITS: usize = 240;

// Hai việc xuất trong cùng tiến trình có thể chọn cùng thư mục.
pub(super) static PUBLICATION: Mutex<()> = Mutex::new(());

#[cfg(test)]
thread_local! {
    pub(super) static AFTER_STAGE: std::cell::Cell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::Cell::new(None) };
}

pub(super) fn output_directory(directory: &Path) -> Result<PathBuf, AppError> {
    let directory = directory.canonicalize().map_err(export_io)?;
    if !directory.is_dir() || directory.to_str().is_none() {
        return Err(AppError::new("input.invalid").with_detail("Expected a destination directory"));
    }
    Ok(directory)
}

/// Tên tệp Windows an toàn: `prefix`, phần đọc được của `title`, `suffix` rồi `.md`.
/// `prefix` và `suffix` luôn còn đủ, chỉ phần tên bị rút cho vừa đường dẫn. `unreadable` thay tên không còn
/// chữ nào đọc được.
pub(super) fn file_name(
    directory: &Path,
    prefix: &str,
    title: &str,
    suffix: &str,
    unreadable: &str,
) -> Result<String, AppError> {
    safe_name(
        directory,
        prefix,
        title,
        &format!("{suffix}.md"),
        unreadable,
    )
}

/// Cùng luật làm sạch cho mọi tệp xuất. `untitled` thay tên không còn chữ nào đọc được.
pub(super) fn safe_name(
    directory: &Path,
    prefix: &str,
    title: &str,
    ending: &str,
    untitled: &str,
) -> Result<String, AppError> {
    let stem = title
        .chars()
        .filter(|&character| {
            !character.is_control()
                && !matches!(
                    character,
                    '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
                )
        })
        .collect::<String>();
    let stem = clean_stem(&stem);

    let available = MAX_PATH_UNITS
        .checked_sub(path_units(&directory.join(format!("{prefix}{ending}"))))
        .filter(|&available| available > 0)
        .ok_or_else(path_too_long)?;
    let fixed_bytes = prefix.len() + ending.len();
    let mut fitted = fit_stem(stem, available, fixed_bytes);
    if fitted.is_empty() {
        // Dãy dấu chấm đầu tên có thể chiếm hết chỗ trước phần tên đọc được.
        let readable = stem.trim_start_matches(|c: char| c == '.' || c.is_whitespace());
        fitted = fit_stem(readable, available, fixed_bytes);
    }
    if fitted.is_empty() {
        fitted = fit_stem(untitled, available, fixed_bytes);
    }
    let mut stem = fitted.to_owned();
    let first = stem.split('.').next().unwrap_or_default().trim_end();
    if is_device_name(first) {
        let insertion = stem.find('.').unwrap_or(stem.len());
        if stem.encode_utf16().count() == available || !component_fits(fixed_bytes + stem.len() + 1)
        {
            let (last, _) = stem[..insertion]
                .char_indices()
                .next_back()
                .ok_or_else(path_too_long)?;
            stem.replace_range(last..insertion, "_");
        } else {
            stem.insert(insertion, '_');
        }
    }
    Ok(format!("{prefix}{stem}{ending}"))
}

fn fit_stem(stem: &str, available: usize, fixed_bytes: usize) -> &str {
    let mut units = 0;
    let mut end = 0;
    for character in stem.chars() {
        units += character.len_utf16();
        let next = end + character.len_utf8();
        if units > available || !component_fits(fixed_bytes + next) {
            break;
        }
        end = next;
    }
    clean_stem(&stem[..end])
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
    replace_hash: Option<&str>,
) -> Result<String, AppError> {
    let _guard = PUBLICATION.lock().map_err(|error| {
        AppError::new("internal.bug").with_detail(format!("Export publication lock: {error}"))
    })?;
    let path = directory.join(name);
    let temporary = directory.join(format!(".{}.tmp", job_id.simple()));
    let hash = markdown_hash(bytes);
    if recorded_hash.is_some_and(|expected| expected != hash) {
        return Err(AppError::new("conflict.state")
            .with_detail("Markdown output differs from the recorded export"));
    }
    remove_temporary(&temporary)?;
    if verify_file(&path, name, &hash, replace_hash)? {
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
    #[cfg(test)]
    if let Some(action) = AFTER_STAGE.take() {
        action();
    }
    // Chỉ thay đúng băm đích đã chốt cho ID này.
    if !verify_file(&path, name, &hash, replace_hash)? {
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

pub(super) fn remove_temporary(temporary: &Path) -> Result<(), AppError> {
    match fs::remove_file(temporary) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(export_io(error)),
    }
}

pub(super) fn markdown_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) enum Destination {
    Missing,
    File(String),
    Other,
}

pub(super) fn inspect_destination(path: &Path) -> Result<Destination, AppError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.is_file() => Ok(Destination::Other),
        Ok(_) => {
            let mut file = File::open(path).map_err(export_io)?;
            let mut hash = Sha256::new();
            io::copy(&mut file, &mut hash).map_err(export_io)?;
            Ok(Destination::File(format!("{:x}", hash.finalize())))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Destination::Missing),
        Err(error) => Err(export_io(error)),
    }
}

fn verify_file(
    path: &Path,
    name: &str,
    expected: &str,
    replace_hash: Option<&str>,
) -> Result<bool, AppError> {
    match inspect_destination(path)? {
        Destination::Missing => Ok(false),
        Destination::File(actual) if actual == expected => Ok(true),
        Destination::File(actual) if Some(actual.as_str()) == replace_hash => Ok(false),
        _ => Err(occupied([name.to_owned()])),
    }
}

pub(super) fn occupied(names: impl IntoIterator<Item = String>) -> AppError {
    let mut error = AppError::new("conflict.state").with_detail("Export paths are occupied");
    error.fields = Some(
        names
            .into_iter()
            .map(|field| FieldError {
                field,
                reason_key: "exists".to_owned(),
            })
            .collect(),
    );
    error
}

pub(super) fn export_io(error: io::Error) -> AppError {
    if let Some(error) = destination_error(&error) {
        return error;
    }
    match error.kind() {
        io::ErrorKind::StorageFull => AppError::new("io.disk_full").with_detail(error.to_string()),
        io::ErrorKind::ReadOnlyFilesystem => {
            AppError::new("io.permission").with_detail(error.to_string())
        }
        _ => AppError::from(error),
    }
}

#[cfg(test)]
mod tests {
    use std::{num::NonZeroUsize, sync::atomic::AtomicBool};

    use crate::{common::breakpoint::with_breakpoints, foundation::n1_vault::storage::DbFile};
    use rusqlite::params;

    use super::super::{ExportScope, test_support::StoryFixture};
    use super::*;

    const STAGED: &str = "markdown_export.after_stage";

    // Duyệt P-A19 vòng 1, B3: đích 220 đơn vị, tên đọc được nằm sau dãy dấu chấm.
    #[test]
    fn review_recovers_chapter_names_after_trimming_dots() {
        let fixture = StoryFixture::new();
        let root = fixture._root.0.canonicalize().unwrap();
        let root_text = root.to_str().unwrap();
        let root_units = root_text
            .strip_prefix(r"\\?\")
            .unwrap_or(root_text)
            .encode_utf16()
            .count();
        let output = root.join("a".repeat(220 - root_units - 1));
        fs::create_dir(&output).unwrap();
        for (title, name) in [
            ("............Chương", "002-Chương.md"),
            ("............Mở đầu", "002-Mở đầu.md"),
            (". . . . . . . . . . . .", "002-Chương.md"),
        ] {
            fixture
                .vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "UPDATE chapters SET title = ?1 WHERE chapter_id = ?2",
                        params![title, fixture.second.chapter_id.to_bytes()],
                    )?;
                    Ok(())
                })
                .unwrap();
            let mut request = fixture.request();
            request.directory = output.clone();
            request.scope = ExportScope::Chapter(fixture.second.chapter_id);
            assert_eq!(fixture.run(request).item_count, 1);
            let path = output.join(name);
            assert!(
                fs::read_to_string(&path)
                    .unwrap()
                    .starts_with(&format!("# {title}\n"))
            );
            fs::remove_file(path).unwrap();
        }

        // Kiểm biên cắt khi chỉ còn đúng một đơn vị hoặc cạn hẳn ngân sách.
        let short_budget = PathBuf::from("a".repeat(231));
        assert_eq!(
            file_name(&short_budget, "001-", "🙂", "", "Chương").unwrap(),
            "001-C.md"
        );
        let no_budget = PathBuf::from("a".repeat(232));
        assert_eq!(
            file_name(&no_budget, "001-", "Chương", "", "Chương")
                .unwrap_err()
                .code,
            "input.too_large"
        );
    }

    // Nghiệm thu P-A19, ca 15: cắt theo đơn vị UTF-16, giữ chữ tiếng Việt và emoji.
    #[test]
    fn cuts_long_destination_name_at_character_boundary() {
        let fixture = StoryFixture::new();
        let title = "ế🙂".repeat(120);
        fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title = ?1 WHERE chapter_id = ?2",
                    params![title, fixture.third.chapter_id.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        let mut request = fixture.request();
        request.scope = ExportScope::Chapter(fixture.third.chapter_id);
        assert_eq!(fixture.run(request).item_count, 1);
        let name = fixture.names().pop().unwrap();
        assert!(name.starts_with("003-ế🙂"));
        assert!(name.ends_with(".md"));
        assert!(
            fixture
                .output
                .join(name)
                .to_str()
                .unwrap()
                .encode_utf16()
                .count()
                <= 240
        );
    }

    // Nghiệm thu P-A19, ca 16: lỗi ghi trả mã danh mục, không công bố kết quả.
    #[test]
    fn unwritable_destination_never_publishes_a_file() {
        let fixture = StoryFixture::new();
        let request = fixture.request();
        let job = fixture.vault.enqueue_markdown_export(request).unwrap();
        let (result, visits) = with_breakpoints(
            &[("markdown_export.before_create_temp", NonZeroUsize::MIN)],
            || {
                fixture
                    .vault
                    .run_markdown_export(job, &AtomicBool::new(false))
            },
        )
        .unwrap();
        assert_eq!(visits.get("markdown_export.before_create_temp"), Some(&1));
        assert_eq!(result.unwrap_err().code, "io.permission");
        assert!(fixture.names().is_empty());
        assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
    }

    // Nghiệm thu P-A19, bất biến 4: băm khác thì giữ nguyên tệp của tác giả.
    #[test]
    fn refuses_to_replace_an_existing_different_file() {
        let fixture = StoryFixture::new();
        let path = fixture.output.join("001-Gặp lại.md");
        fs::write(&path, "Tệp của tác giả").unwrap();
        let job = fixture
            .vault
            .enqueue_markdown_export(fixture.request())
            .unwrap();
        let error = fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
            .unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
        assert_eq!(fixture.names(), ["001-Gặp lại.md"]);
        assert_eq!(fs::read_to_string(path).unwrap(), "Tệp của tác giả");
    }

    // Nghiệm thu P-A19, bất biến 5: tệp tạm chưa đổi tên thì chưa tính tiến độ.
    #[test]
    fn interruption_during_staging_preserves_only_a_temporary_file() {
        let fixture = StoryFixture::new();
        let job = fixture
            .vault
            .enqueue_markdown_export(fixture.request())
            .unwrap();
        let cancel = AtomicBool::new(false);
        let (result, visits) = with_breakpoints(&[(STAGED, NonZeroUsize::MIN)], || {
            fixture.vault.run_markdown_export(job, &cancel)
        })
        .unwrap();
        assert!(result.is_err());
        assert_eq!(visits.get(STAGED), Some(&1));
        assert_eq!(fixture.names().len(), 1);
        assert!(fixture.names()[0].ends_with(".tmp"));
        assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
        assert_eq!(
            fixture
                .vault
                .run_markdown_export(job, &cancel)
                .unwrap()
                .item_count,
            3
        );
        assert_eq!(fixture.names().len(), 3);
    }
}
