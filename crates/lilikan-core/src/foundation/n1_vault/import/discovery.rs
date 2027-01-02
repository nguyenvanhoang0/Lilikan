//! Tìm gói trong thư mục tác giả chỉ vào khi bản thân thư mục đó không phải gói (P-A90): nơi lưu của
//! bản sao lưu, thư mục kho, hoặc thư mục có tệp `.lilikan`. Chỉ đọc; lượt xem trước kiểm đủ nội dung.

use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use serde_json::Value;
use uuid::Uuid;

use super::{ZipProbe, archive, directory, limits::Limits};
use crate::{
    common::{clock::Clock, error::AppError},
    foundation::n1_vault::{
        backup::newest_packages,
        package::{EntrySource, PackageFileKind, PackageManifest, PackageScope},
    },
};

const EXTENSION: &str = "lilikan";

/// Gói mới nhất của một phạm vi.
#[derive(Clone, Debug)]
pub struct FoundPackage {
    /// Thư mục gói hoặc tệp `.lilikan`, gửi lại được cho lượt xem trước.
    pub path: PathBuf,
    pub scope: PackageScope,
    /// Tên Truyện trong gói; trống khi Truyện chưa đặt tên hoặc gói không phải một Truyện.
    pub title: Option<String>,
    pub published_utc_ms: i64,
    /// Cạnh gói này còn bản sao lưu mới hơn của cùng phạm vi nhưng không đọc được (P-C50).
    pub newer_unreadable: bool,
}

/// Các gói nhận ra trong thư mục, gói công bố sau đứng trước.
#[derive(Clone, Debug, Default)]
pub struct FoundPackages {
    pub packages: Vec<FoundPackage>,
    /// Có gói cả Thư viện của kho khác. Gói đó không nhập được nên không nằm trong `packages`.
    pub other_library: bool,
}

/// Dò gói nhập được vào kho `vault_id`. Trả `None` khi chính `folder` là gói.
/// Chỉ báo lỗi của một gói hỏng khi không còn gói nào khác để chọn.
pub fn discover_packages(
    folder: &Path,
    vault_id: Option<Uuid>,
    clock: &dyn Clock,
) -> Result<Option<FoundPackages>, AppError> {
    if folder.join(directory::MANIFEST).is_file() {
        return Ok(None);
    }
    let limits = Limits::from_catalog()?;
    let (generations, mut unreadable) = newest_packages(folder, clock)?;
    let mut found = FoundPackages::default();
    for package in generations {
        let title = story_title(package.scope, || {
            directory::read_manifest(&package.directory, limits)
                .map(|manifest| (manifest, FolderSource(&package.directory)))
        });
        found.add(
            Some(package.vault_id) == vault_id,
            FoundPackage {
                path: package.directory,
                scope: package.scope,
                title,
                published_utc_ms: package.published_utc_ms,
                newer_unreadable: package.newer_unreadable,
            },
        );
    }
    for path in package_files(folder)? {
        match peek_archive(&path, limits) {
            Ok((manifest, title)) => found.add(
                manifest.vault_id.is_some() && manifest.vault_id == vault_id,
                FoundPackage {
                    path,
                    scope: manifest.scope,
                    title,
                    published_utc_ms: manifest.created_utc_ms,
                    newer_unreadable: false,
                },
            ),
            Err(error) => {
                unreadable.get_or_insert(error);
            }
        }
    }
    if let Some(error) = unreadable
        && found.packages.is_empty()
        && !found.other_library
    {
        return Err(error);
    }
    found
        .packages
        .sort_by_key(|package| std::cmp::Reverse(package.published_utc_ms));
    Ok(Some(found))
}

impl FoundPackages {
    // Mỗi phạm vi giữ một gói mới nhất, dù nằm trong bộ sao lưu hay là tệp rời.
    fn add(&mut self, same_vault: bool, mut package: FoundPackage) {
        if package.scope == PackageScope::Library && !same_vault {
            self.other_library = true;
            return;
        }
        match self
            .packages
            .iter_mut()
            .find(|known| known.scope == package.scope)
        {
            Some(known) => {
                // Không biết bản hỏng ra đời lúc nào, nên gói nào được chọn cũng phải nhắc tới nó.
                package.newer_unreadable |= known.newer_unreadable;
                if known.published_utc_ms < package.published_utc_ms {
                    *known = package;
                } else {
                    known.newer_unreadable = package.newer_unreadable;
                }
            }
            None => self.packages.push(package),
        }
    }
}

fn package_files(folder: &Path) -> Result<Vec<PathBuf>, AppError> {
    let unreadable = |error| directory::unreadable(&folder.display().to_string(), error);
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(unreadable)? {
        let entry = entry.map_err(unreadable)?;
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
            && entry.file_type().map_err(unreadable)?.is_file()
        {
            files.push(path);
        }
    }
    Ok(files)
}

fn peek_archive(
    path: &Path,
    limits: Limits,
) -> Result<(PackageManifest, Option<String>), AppError> {
    let cancel = AtomicBool::new(false);
    let mut source = archive::open_zip(path, limits, &mut ZipProbe::default(), &cancel, None)?;
    let manifest = source.read_manifest(limits)?;
    let title = story_title(manifest.scope, || Ok((manifest.clone(), source)));
    Ok((manifest, title))
}

struct FolderSource<'a>(&'a Path);

impl EntrySource for FolderSource<'_> {
    fn file_names(&self) -> Vec<String> {
        Vec::new()
    }

    fn open(&mut self, relative: &str) -> std::io::Result<Box<dyn Read + '_>> {
        Ok(Box::new(File::open(self.0.join(relative))?))
    }
}

// Tên chỉ để tác giả nhận ra gói: đọc không được thì để trống, lượt xem trước sẽ báo lỗi của gói.
fn story_title<S: EntrySource>(
    scope: PackageScope,
    open: impl FnOnce() -> Result<(PackageManifest, S), AppError>,
) -> Option<String> {
    let PackageScope::Story(story) = scope else {
        return None;
    };
    let (manifest, mut source) = open().ok()?;
    for file in manifest
        .files
        .iter()
        .filter(|file| file.kind == PackageFileKind::Records && file.codec.is_none())
    {
        if !directory::valid_relative_path(&file.path) {
            return None;
        }
        for line in BufReader::new(source.open(&file.path).ok()?).lines() {
            let record: Value = serde_json::from_str(&line.ok()?).ok()?;
            if record["kind"] == "story" && record["id"] == story.to_string() {
                return record["title"]
                    .as_str()
                    .filter(|title| !title.is_empty())
                    .map(str::to_owned);
            }
        }
    }
    None
}
