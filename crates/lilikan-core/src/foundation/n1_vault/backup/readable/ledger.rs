//! Tệp kê `.lilikan.json`: bộ này của kho nào, đang theo gói nào, tệp nào do Lilikan ghi.

use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    Files,
    files::{Found, Store, Target, by_folded_name, find, intend, replace_file},
    guide, short_title,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        export::{folded, safe_name},
        package::{PackageScope, StagingIo},
    },
};

const LEDGER: &str = ".lilikan.json";
const TEMPORARY: &str = ".lilikan.tmp";
const SHELF_PREFIX: &str = "Đọc bằng Markdown - ";
const GUIDE_PREFIX: &str = "Đọc trước - ";
const FORMAT: u32 = 1;

/// Một phạm vi đã có bản sao lưu: dòng của nó ở «Đọc trước» và các tệp Markdown của nó.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Entry {
    pub scope: PackageScope,
    pub title: String,
    /// Giờ của bản hiện hành, đã đổi sang lịch của máy.
    pub local_time: String,
    /// Thư mục của bản hiện hành, tính từ thư mục chứa «Đọc trước».
    pub directory: String,
    /// Gói mà các tệp Markdown đã theo đủ. Trống thì lượt sau dựng lại.
    pub followed: Option<Uuid>,
    /// Thư mục của Truyện trong bộ Markdown.
    pub folder: Option<String>,
    pub files: Files,
    /// Số tệp bỏ qua vì đường dẫn quá dài.
    pub skipped: usize,
    pub has_working: bool,
    pub has_translation: bool,
}

impl Entry {
    pub fn new(scope: PackageScope) -> Self {
        Self {
            scope,
            title: String::new(),
            local_time: String::new(),
            directory: String::new(),
            followed: None,
            folder: None,
            files: Files::new(),
            skipped: 0,
            has_working: false,
            has_translation: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Ledger {
    format: u32,
    vault_id: Uuid,
    /// Tệp «Đọc trước», nằm cạnh thư mục này.
    guide: Files,
    pub entries: Vec<Entry>,
}

/// Bộ Markdown của một kho trong nơi lưu, cùng tệp kê đã đọc.
pub(super) struct Shelf<'a> {
    pub io: StagingIo<'a>,
    /// Thư mục `backup`.
    root: PathBuf,
    pub directory: PathBuf,
    temporary: PathBuf,
    pub ledger: Ledger,
    saved: Option<Ledger>,
}

impl<'a> Shelf<'a> {
    /// Tìm bộ của kho theo mã kho, không theo tên thư mục; đổi tên khi thư mục kho đã đổi tên (P-A93).
    pub fn open(
        io: StagingIo<'a>,
        root: &Path,
        vault_id: Uuid,
        vault_name: &str,
    ) -> Result<Self, AppError> {
        let mut own = Vec::new();
        let mut others = HashSet::new();
        for name in folders(io, root)? {
            match owner(io, &root.join(&name))? {
                Some(id) if id == vault_id => own.push(name),
                Some(_) => {
                    others.insert(folded(&name));
                }
                None => {}
            }
        }
        // Tác giả có thể đã chép bộ này sang tên riêng; bộ mang tên do Lilikan đặt đứng trước.
        own.sort_by_key(|name| !name.starts_with(SHELF_PREFIX));
        let mut wanted = None;
        for name in names(root, SHELF_PREFIX, vault_name, vault_id, "") {
            let name = name?;
            if let Some(index) = own.iter().position(|own| folded(own) == folded(&name)) {
                own.swap(0, index);
                wanted = Some(name);
                break;
            }
            // Hai kho có tên chỉ khác chữ hoa, chữ thường vẫn là trùng tên (MHT-07).
            if others.contains(&folded(&name)) {
                continue;
            }
            let usable = match find(io, &root.join(&name))? {
                Found::Missing => true,
                // Thư mục không có tệp kê đọc được: dùng chung được, tệp có sẵn trong đó không bị đè.
                Found::Directory => own.is_empty(),
                _ => false,
            };
            if usable {
                wanted = Some(name);
                break;
            }
        }
        let wanted = wanted.ok_or_else(|| {
            AppError::new("conflict.state").with_detail("No free name for the readable folder")
        })?;
        let name = match own.into_iter().next() {
            // Một tệp trong đó đang mở thì Windows không cho đổi tên: dùng tiếp tên cũ, lượt sau thử lại.
            Some(own)
                if own != wanted
                    && io
                        .rename(
                            "readable.rename_folder",
                            &root.join(&own),
                            &root.join(&wanted),
                        )
                        .is_err() =>
            {
                own
            }
            _ => wanted,
        };
        let directory = root.join(&name);
        io.run(|| match fs::create_dir(&directory) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            result => result,
        })?;
        let temporary = directory.join(TEMPORARY);
        io.run(|| match fs::remove_file(&temporary) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        })?;
        let saved = read_ledger(io, &directory)?
            .filter(|ledger| ledger.vault_id == vault_id && ledger.format == FORMAT);
        Ok(Self {
            io,
            root: root.to_path_buf(),
            directory,
            temporary,
            ledger: saved.clone().unwrap_or(Ledger {
                format: FORMAT,
                vault_id,
                guide: Files::new(),
                entries: Vec::new(),
            }),
            saved,
        })
    }

    /// Bỏ mục của phạm vi khỏi tệp kê trong bộ nhớ và trả lại nó.
    pub fn take(&mut self, scope: PackageScope) -> Option<Entry> {
        let index = self
            .ledger
            .entries
            .iter()
            .position(|entry| entry.scope == scope)?;
        Some(self.ledger.entries.remove(index))
    }

    pub fn files(&self) -> Store<'_> {
        Store {
            io: self.io,
            directory: &self.directory,
            temporary: &self.temporary,
        }
    }

    /// Ghi tệp kê khi có đổi.
    pub fn save(&mut self) -> Result<(), AppError> {
        // Thứ tự cố định để lượt không đổi gì thì không ghi lại tệp.
        self.ledger
            .entries
            .sort_by_cached_key(|entry| serde_json::to_string(&entry.scope).unwrap_or_default());
        if self.saved.as_ref() == Some(&self.ledger) {
            return Ok(());
        }
        let bytes = serde_json::to_vec(&self.ledger)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        replace_file(
            self.io,
            &self.temporary,
            &self.directory.join(LEDGER),
            &bytes,
        )?;
        self.saved = Some(self.ledger.clone());
        Ok(())
    }

    /// Đường dẫn tính từ thư mục chứa «Đọc trước», viết theo kiểu Windows.
    pub fn relative(&self, path: &Path) -> Result<String, AppError> {
        let inside = path.strip_prefix(&self.root).map_err(|_| {
            AppError::new("internal.bug").with_detail("Backup is outside the destination")
        })?;
        Ok(inside
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("\\"))
    }

    /// Viết lại «Đọc trước» khi nội dung hay tên kho đã đổi. Tệp trùng tên không do Lilikan ghi được giữ.
    pub fn write_guide(&mut self, vault_name: &str, cancel: &AtomicBool) -> Result<(), AppError> {
        let folder = self.directory.file_name().unwrap_or_default();
        let text = guide::text(vault_name, &folder.to_string_lossy(), &self.ledger.entries);
        let mut target = Target::new(String::new(), guide::encode(&text));
        let mut guide = self.ledger.guide.clone();
        let known = by_folded_name(&self.ledger.guide);
        for name in names(
            &self.root,
            GUIDE_PREFIX,
            vault_name,
            self.ledger.vault_id,
            ".txt",
        ) {
            target.path = name?;
            let known = known.get(&folded(&target.path));
            if match find(self.io, &self.root.join(&target.path))? {
                Found::Missing => true,
                Found::File(hash) => {
                    hash == target.hash || known.is_some_and(|known| known.contains(&hash.as_str()))
                }
                _ => false,
            } {
                break;
            }
        }
        let targets = [target];
        intend(&mut guide, &targets);
        self.ledger.guide.clone_from(&guide);
        self.save()?;
        let store = Store {
            io: self.io,
            directory: &self.root,
            temporary: &self.temporary,
        };
        let result = store.apply(&mut guide, &targets, cancel);
        self.ledger.guide = guide;
        self.save()?;
        result.map(|_| ())
    }
}

/// Các tên lần lượt thử: tên kho, rồi thêm bốn ký tự đầu của mã, rồi cả mã và số đếm.
fn names<'a>(
    directory: &'a Path,
    prefix: &'a str,
    vault_name: &str,
    vault_id: Uuid,
    extension: &'a str,
) -> impl Iterator<Item = Result<String, AppError>> + 'a {
    let title = short_title(vault_name);
    let id = vault_id.to_string();
    let marks = [
        String::new(),
        format!(" ({})", &id[..4]),
        format!(" ({id})"),
    ];
    let numbered = (2..100).map(move |copy| format!(" ({id} {copy})"));
    marks.into_iter().chain(numbered).map(move |mark| {
        let ending = format!("{mark}{extension}");
        safe_name(directory, prefix, &title, &ending, "Kho Lilikan")
    })
}

/// Thư mục có thể là bộ Markdown, theo tên để lượt nào cũng chọn cùng một bộ.
fn folders(io: StagingIo<'_>, root: &Path) -> Result<Vec<String>, AppError> {
    io.run(|| {
        let mut names = Vec::new();
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            // Thư mục mang mã kho là nơi chứa gói.
            if Uuid::parse_str(&name).is_err() && entry.file_type()?.is_dir() {
                names.push(name);
            }
        }
        names.sort_unstable();
        Ok(names)
    })
}

fn owner(io: StagingIo<'_>, directory: &Path) -> Result<Option<Uuid>, AppError> {
    #[derive(Deserialize)]
    struct Owner {
        vault_id: Uuid,
    }
    Ok(read_bytes(io, directory)?
        .and_then(|bytes| serde_json::from_slice::<Owner>(&bytes).ok())
        .map(|owner| owner.vault_id))
}

/// Tệp kê hỏng hoặc bị sửa thì coi như không có: nội dung trùng khớp vẫn nhận lại được, tệp khác được giữ.
fn read_ledger(io: StagingIo<'_>, directory: &Path) -> Result<Option<Ledger>, AppError> {
    Ok(read_bytes(io, directory)?.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
}

fn read_bytes(io: StagingIo<'_>, directory: &Path) -> Result<Option<Vec<u8>>, AppError> {
    io.run(|| match fs::read(directory.join(LEDGER)) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    })
}
