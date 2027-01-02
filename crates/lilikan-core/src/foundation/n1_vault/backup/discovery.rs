//! Dò bản sao lưu trong một thư mục khi chưa mở kho nào (P-E71). Chỉ đọc, và chỉ nhìn đúng nơi bộ
//! tệp nằm (`backup/<kho>/<loại>/<phạm vi>/<thế hệ>`) nên thư mục nhiều tệp lạ vẫn dò nhanh.
//! Nội dung gói chưa được kiểm ở đây: lượt phục hồi kiểm đủ.

use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::{
    BackupGeneration,
    publications::{
        GenerationFolders, MANIFEST, Peeked, generation_folders, peek_generation, uuid_directories,
    },
};
use crate::common::{clock::Clock, error::AppError};
use crate::foundation::n1_vault::package::{BACKUP_PACKAGE, PackageScope, StagingIo};

const BACKUP_FOLDER: &str = "backup";

/// Một thế hệ Toàn Thư viện đọc được kê khai.
#[derive(Clone, Debug)]
pub struct FoundGeneration {
    pub generation: BackupGeneration,
    /// Số Truyện đang hoạt động lúc chụp; gói cũ không ghi số này.
    pub story_count: Option<u32>,
}

/// Các thế hệ của kho có gói mới nhất trong thư mục.
#[derive(Clone, Debug)]
pub struct FoundLibrary {
    pub vault_id: Uuid,
    /// Thế hệ mới đứng trước, luôn có ít nhất một.
    pub generations: Vec<FoundGeneration>,
    /// Có bản mới hơn thế hệ đầu nhưng không đọc được.
    pub newer_unreadable: bool,
    /// Thư mục còn gói Toàn Thư viện của kho khác, kể cả khi gói đó không đọc được.
    pub other_vaults: bool,
}

/// Thứ Lilikan nhận ra trong thư mục.
#[derive(Clone, Debug)]
pub enum FoundBackup {
    Library(FoundLibrary),
    /// Chỉ có gói của từng Truyện hoặc mục Thư viện.
    StoriesOnly,
    /// Có bộ tệp Toàn Thư viện nhưng không thế hệ nào đọc được kê khai.
    Unreadable(AppError),
    None,
}

/// Dò mọi kho có gói trong `folder` theo ngày công bố. Không ghi, không đổi thư mục.
/// Thư mục đồng bộ (OneDrive, Dropbox) vẫn dò được vì chỉ đọc.
pub fn discover_backup(folder: &Path, clock: &dyn Clock) -> Result<FoundBackup, AppError> {
    discover(folder, None, clock)
}

/// Như [`discover_backup`], nhưng gói của `vault_id` được chọn trước, kể cả khi kho khác có gói mới hơn.
pub fn discover_backup_of(
    folder: &Path,
    vault_id: Uuid,
    clock: &dyn Clock,
) -> Result<FoundBackup, AppError> {
    discover(folder, Some(vault_id), clock)
}

fn discover(
    folder: &Path,
    preferred: Option<Uuid>,
    clock: &dyn Clock,
) -> Result<FoundBackup, AppError> {
    let io = StagingIo(Some(clock));
    let mut libraries: Vec<FoundLibrary> = Vec::new();
    let mut unreadable = None;
    let mut stories = false;
    // Đếm cả kho không còn gói nào đọc được: tác giả vẫn cần biết nó có trong thư mục.
    let mut library_vaults = 0;
    for (vault_id, vault_folder) in vault_folders(folder, io)? {
        let mut generations = Vec::new();
        let mut failed = Vec::new();
        let mut has_library = false;
        for (scope_id, root) in uuid_directories(&vault_folder.join("library"), io)? {
            let GenerationFolders { complete, partial } = generation_folders(&root, io)?;
            if complete.is_empty() && partial {
                unreadable.get_or_insert_with(|| damaged("Unfinished backup generation"));
            }
            has_library |= !complete.is_empty();
            for (generation, path) in complete {
                match peek_generation(&path, generation, vault_id, PackageScope::Library, io)? {
                    Peeked::Readable(found) => generations.push((generation.number, found)),
                    Peeked::Unreadable(error) => failed.push((scope_id, generation.number, error)),
                }
            }
        }
        library_vaults += usize::from(has_library);
        if generations.is_empty() {
            // Lý do của thế hệ mới nhất là lý do tác giả cần biết.
            failed.sort_by_key(|(_, number, _)| *number);
            if let Some((_, _, error)) = failed.pop() {
                unreadable = Some(error);
            }
        } else {
            generations.sort_by_key(|(number, found)| {
                std::cmp::Reverse((found.generation.published_utc_ms, *number))
            });
            let newest = generations.iter().map(|(number, _)| *number).max();
            libraries.push(FoundLibrary {
                vault_id,
                newer_unreadable: failed.iter().any(|(_, number, _)| Some(*number) > newest),
                generations: generations.into_iter().map(|(_, found)| found).collect(),
                other_vaults: false,
            });
        }
        for kind in ["story", "library_item"] {
            if stories {
                break;
            }
            for (_, root) in uuid_directories(&vault_folder.join(kind), io)? {
                stories |= !generation_folders(&root, io)?.complete.is_empty();
            }
        }
    }
    let newest = libraries.into_iter().max_by_key(|library| {
        let published = library
            .generations
            .first()
            .map(|found| found.generation.published_utc_ms);
        (preferred == Some(library.vault_id), published)
    });
    Ok(match (newest, unreadable) {
        (Some(library), _) => FoundBackup::Library(FoundLibrary {
            other_vaults: library_vaults > 1,
            ..library
        }),
        (None, Some(error)) => FoundBackup::Unreadable(error),
        (None, None) if stories => FoundBackup::StoriesOnly,
        (None, None) => FoundBackup::None,
    })
}

/// Thư mục `<kho>` của các bản sao lưu, dù tác giả chỉ vào nơi lưu, vào `backup` hay vào đúng một kho (P-C50).
fn vault_folders(folder: &Path, io: StagingIo<'_>) -> Result<Vec<(Uuid, PathBuf)>, AppError> {
    let inside = uuid_directories(&folder.join(BACKUP_FOLDER), io)?;
    if !inside.is_empty() {
        return Ok(inside);
    }
    let name = folder.file_name().and_then(|name| name.to_str());
    if name.is_some_and(|name| name.eq_ignore_ascii_case(BACKUP_FOLDER)) {
        return uuid_directories(folder, io);
    }
    Ok(name
        .and_then(|name| Uuid::parse_str(name).ok())
        .map(|vault_id| (vault_id, folder.to_path_buf()))
        .into_iter()
        .collect())
}

/// Gói mới nhất đọc được kê khai của một phạm vi.
pub(in crate::foundation::n1_vault) struct NewestPackage {
    pub vault_id: Uuid,
    pub scope: PackageScope,
    pub published_utc_ms: i64,
    /// Thư mục gói, không phải thư mục thế hệ.
    pub directory: PathBuf,
    /// Có thế hệ mới hơn nhưng không đọc được.
    pub newer_unreadable: bool,
}

/// Gói mới nhất của từng phạm vi ở mọi kho trong `folder` (P-A90), kèm lỗi đầu tiên của thế hệ không
/// đọc được. Cùng cách nhìn thư mục với `discover_backup`.
pub(in crate::foundation::n1_vault) fn newest_packages(
    folder: &Path,
    clock: &dyn Clock,
) -> Result<(Vec<NewestPackage>, Option<AppError>), AppError> {
    let io = StagingIo(Some(clock));
    let mut packages = Vec::new();
    let mut unreadable = None;
    for (vault_id, vault_folder) in vault_folders(folder, io)? {
        for (kind, scope) in [
            ("library", None),
            (
                "story",
                Some(PackageScope::Story as fn(Uuid) -> PackageScope),
            ),
            ("library_item", Some(PackageScope::LibraryItem)),
        ] {
            for (scope_id, root) in uuid_directories(&vault_folder.join(kind), io)? {
                let scope = scope.map_or(PackageScope::Library, |scope| scope(scope_id));
                let mut generations = generation_folders(&root, io)?.complete;
                generations.sort_by_key(|(generation, _)| std::cmp::Reverse(*generation));
                let mut newer_unreadable = false;
                for (generation, path) in generations {
                    match peek_generation(&path, generation, vault_id, scope, io)? {
                        Peeked::Readable(found) => {
                            packages.push(NewestPackage {
                                vault_id,
                                scope,
                                published_utc_ms: found.generation.published_utc_ms,
                                directory: path.join(BACKUP_PACKAGE),
                                newer_unreadable,
                            });
                            break;
                        }
                        Peeked::Unreadable(error) => {
                            newer_unreadable = true;
                            unreadable.get_or_insert(error);
                        }
                    }
                }
            }
        }
    }
    Ok((packages, unreadable))
}

/// Thư mục gói của một thế hệ. Danh sách sao lưu nêu thư mục thế hệ, còn lượt phục hồi đọc gói nằm
/// bên trong; thư mục đã là gói thì giữ nguyên.
pub fn package_directory(selected: PathBuf) -> PathBuf {
    let package = selected.join(BACKUP_PACKAGE);
    if !selected.join(MANIFEST).is_file() && package.join(MANIFEST).is_file() {
        package
    } else {
        selected
    }
}

pub(super) fn damaged(detail: &str) -> AppError {
    AppError::new("io.unreadable").with_detail(detail)
}
