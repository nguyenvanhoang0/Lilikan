//! Ghi và dọn tệp mà không đụng tới tệp tác giả tự đặt hoặc đã sửa.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fs, io,
    path::{Component, Path, PathBuf},
    sync::atomic::AtomicBool,
};

use super::Files;
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        backup::{
            publications::{hash_file, sync_directory},
            runner::check_cancelled,
            support::create_root,
        },
        export::{folded, markdown_hash},
        package::StagingIo,
    },
};

/// Một tệp phải có sau lượt này.
pub(super) struct Target {
    pub path: String,
    pub bytes: Vec<u8>,
    pub hash: String,
}

impl Target {
    pub fn new(path: String, bytes: Vec<u8>) -> Self {
        let hash = markdown_hash(&bytes);
        Self { path, bytes, hash }
    }
}

pub(super) enum Found {
    Missing,
    /// Băm của tệp.
    File(String),
    Directory,
    /// Liên kết, hay thứ khác không phải tệp, thư mục thường.
    Other,
}

pub(super) fn find(io: StagingIo<'_>, path: &Path) -> Result<Found, AppError> {
    io.run(|| match path.symlink_metadata() {
        Ok(metadata) if metadata.is_file() => hash_file(path).map(Found::File),
        Ok(metadata) if metadata.is_dir() => Ok(Found::Directory),
        Ok(_) => Ok(Found::Other),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Found::Missing),
        Err(error) => Err(error),
    })
}

/// Thêm băm sắp ghi vào tệp kê, giữ băm cũ: bị ngắt ở đâu thì tệp trên đĩa cũng khớp một trong hai.
pub(super) fn intend(files: &mut Files, targets: &[Target]) {
    for target in targets {
        let hashes = files.entry(target.path.clone()).or_default();
        if !hashes.contains(&target.hash) {
            hashes.push(target.hash.clone());
        }
    }
}

/// Ghi qua tệp tạm rồi đổi tên, nên không bao giờ có tệp ghi dở mang tên thật.
pub(super) fn replace_file(
    io: StagingIo<'_>,
    temporary: &Path,
    path: &Path,
    bytes: &[u8],
) -> Result<(), AppError> {
    let written = (|| {
        let mut file = io.create("readable.create", temporary)?;
        io.write("readable.write", &mut file, bytes)?;
        io.sync("readable.sync", &file)?;
        drop(file);
        io.rename("readable.rename", temporary, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(temporary);
    }
    written
}

/// Tệp đang bị chương trình khác giữ hoặc không cho ghi: bỏ qua riêng nó, lượt sau làm lại.
pub(super) fn is_held(error: &AppError) -> bool {
    matches!(error.code.as_str(), "op.timeout" | "io.permission")
}

pub(super) struct Store<'a> {
    pub io: StagingIo<'a>,
    pub directory: &'a Path,
    pub temporary: &'a Path,
}

impl Store<'_> {
    /// Ghi các tệp đích, rồi bỏ tệp cũ Lilikan đã ghi mà lượt này không còn. `files` phải đã có ý định của
    /// lượt này ([`intend`]); xong thì chỉ còn đúng những gì đang nằm trên đĩa. Trả sai khi còn tệp bị giữ.
    pub fn apply(
        &self,
        files: &mut Files,
        targets: &[Target],
        cancel: &AtomicBool,
    ) -> Result<bool, AppError> {
        // Tệp kê có thể bị sửa tay: không theo đường dẫn nào ra ngoài thư mục này.
        files.retain(|path, _| is_inside(path));
        let wanted: HashSet<_> = targets.iter().map(|target| target.path.as_str()).collect();
        let names: HashSet<_> = targets.iter().map(|target| folded(&target.path)).collect();
        // Chỉ đổi chữ hoa, chữ thường thì trên Windows là cùng một tệp, nên phải bỏ tên cũ trước khi ghi.
        let (respelled, stale): (Vec<_>, Vec<_>) = files
            .keys()
            .filter(|path| !wanted.contains(path.as_str()))
            .cloned()
            .partition(|path| names.contains(&folded(path)));
        let mut touched = BTreeSet::new();
        let mut complete = true;
        for path in respelled {
            complete &= self.remove(files, &path, &mut touched, cancel)?;
        }
        for target in targets {
            complete &= self.write(files, target, &mut touched, cancel)?;
        }
        for path in stale {
            complete &= self.remove(files, &path, &mut touched, cancel)?;
        }
        for folder in touched {
            if folder.is_dir() {
                sync_directory(self.io, &folder)?;
            }
        }
        Ok(complete)
    }

    fn write(
        &self,
        files: &mut Files,
        target: &Target,
        touched: &mut BTreeSet<PathBuf>,
        cancel: &AtomicBool,
    ) -> Result<bool, AppError> {
        check_cancelled(cancel)?;
        let path = self.directory.join(&target.path);
        let hashes = files.entry(target.path.clone()).or_default();
        let written = find(self.io, &path).and_then(|found| match found {
            Found::File(hash) if hash == target.hash => Ok(true),
            Found::File(hash) if !hashes.contains(&hash) => Ok(false),
            Found::Directory | Found::Other => Ok(false),
            Found::Missing | Found::File(_) => {
                let folder = path.parent().unwrap_or(self.directory);
                create_root(self.io, self.directory, folder)?;
                replace_file(self.io, self.temporary, &path, &target.bytes)?;
                touched.insert(folder.to_path_buf());
                Ok(true)
            }
        });
        match written {
            Ok(true) => {
                *hashes = vec![target.hash.clone()];
                Ok(true)
            }
            // Tác giả vừa đặt hay sửa tệp này: lượt sau chọn tên khác.
            Ok(false) => {
                files.remove(&target.path);
                Ok(false)
            }
            Err(error) if is_held(&error) => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn remove(
        &self,
        files: &mut Files,
        path: &str,
        touched: &mut BTreeSet<PathBuf>,
        cancel: &AtomicBool,
    ) -> Result<bool, AppError> {
        check_cancelled(cancel)?;
        let full = self.directory.join(path);
        let removed = find(self.io, &full).and_then(|found| {
            if let Found::File(hash) = found
                && files.get(path).is_some_and(|hashes| hashes.contains(&hash))
            {
                self.io.run(|| fs::remove_file(&full))?;
                // Thư mục còn tệp của tác giả thì hệ tệp không cho bỏ.
                for folder in full.ancestors().skip(1) {
                    if folder == self.directory || fs::remove_dir(folder).is_err() {
                        touched.insert(folder.to_path_buf());
                        break;
                    }
                }
            }
            Ok(())
        });
        match removed {
            Ok(()) => {
                files.remove(path);
                Ok(true)
            }
            Err(error) if is_held(&error) => Ok(false),
            Err(error) => Err(error),
        }
    }
}

fn is_inside(path: &str) -> bool {
    Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
}

/// Băm đã ghi của từng tên, gộp các tên chỉ khác chữ hoa, chữ thường.
pub(super) fn by_folded_name(files: &Files) -> HashMap<String, Vec<&str>> {
    let mut known = HashMap::<_, Vec<_>>::new();
    for (path, hashes) in files {
        known
            .entry(folded(path))
            .or_default()
            .extend(hashes.iter().map(String::as_str));
    }
    known
}
