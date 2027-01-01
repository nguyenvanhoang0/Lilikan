//! Gói Truyện và bản thảo rời chụp sau một gói Toàn Thư viện, cùng kho và cùng thư mục (P-G72).
//! Chỉ đọc kê khai. Mới hay cũ so bằng `commit_seq`; giờ công bố chỉ để hiện. So được vì số của một mã kho
//! không bao giờ lùi: kho dựng lại đếm tiếp từ số lớn nhất từng thấy (`highest_commit_seq`).

use std::{
    cmp::Reverse,
    path::{Path, PathBuf},
};

use uuid::Uuid;

use super::publications::{
    MANIFEST, Peeked, generation_folders, peek_generation, uuid_directories,
};
use crate::common::{clock::Clock, error::AppError};
use crate::foundation::n1_vault::{
    package::{BACKUP_PACKAGE, PackageScope, StagingIo},
    rebuild::NewerPackages,
};

/// Phần viết sau một gói Toàn Thư viện, đủ cho hộp Phục hồi nói trước khi lấy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LaterWriting {
    pub stories: u32,
    /// Bản thảo rời ở Thư viện.
    pub library_items: u32,
    /// Giờ công bố của gói chụp sau cùng.
    pub latest_utc_ms: i64,
}

/// Thế hệ mới nhất còn đọc được kê khai của một phạm vi.
pub(super) struct LatestPart {
    scope: PackageScope,
    commit_seq: i64,
    published_utc_ms: i64,
}

/// Mọi phạm vi ngoài Toàn Thư viện của một kho. Mỗi phạm vi thường chỉ mở một kê khai, vì thế hệ
/// sau luôn chụp sau: Truyện có hàng trăm thế hệ vẫn dò nhanh.
pub(super) fn latest_parts(
    vault_folder: &Path,
    vault_id: Uuid,
    io: StagingIo<'_>,
) -> Result<Vec<LatestPart>, AppError> {
    let mut parts = Vec::new();
    for (scope, root) in part_folders(vault_folder, io)? {
        // Một thư mục hỏng không che các Truyện khác; lượt phục hồi sẽ nêu nó.
        let Ok(folders) = generation_folders(&root, io) else {
            continue;
        };
        let mut generations = folders.complete;
        generations.sort_by_key(|(generation, _)| Reverse(*generation));
        for (generation, path) in generations {
            if let Peeked::Readable(found) =
                peek_generation(&path, generation, vault_id, scope, io)?
            {
                parts.push(LatestPart {
                    scope,
                    commit_seq: found.generation.commit_seq,
                    published_utc_ms: found.generation.published_utc_ms,
                });
                break;
            }
        }
    }
    Ok(parts)
}

/// Gộp các phạm vi chụp sau `commit_seq`. Trống khi không có phạm vi nào.
pub(super) fn later_than(parts: &[LatestPart], commit_seq: i64) -> Option<LaterWriting> {
    let later: Vec<_> = parts
        .iter()
        .filter(|part| part.commit_seq > commit_seq)
        .collect();
    // Không viết gì giữa hai lượt sao lưu thì hai gói cùng `commit_seq`: lúc đó lấy giờ sau cùng.
    let last = later
        .iter()
        .max_by_key(|part| (part.commit_seq, part.published_utc_ms))?;
    let stories = later
        .iter()
        .filter(|part| matches!(part.scope, PackageScope::Story(_)))
        .count();
    Some(LaterWriting {
        stories: u32::try_from(stories).unwrap_or(u32::MAX),
        library_items: u32::try_from(later.len() - stories).unwrap_or(u32::MAX),
        latest_utc_ms: last.published_utc_ms,
    })
}

/// Phần viết sau từng thế hệ Toàn Thư viện đã công bố, cùng thứ tự với `generations`. Dùng khi kho
/// đang mở, lúc danh sách thế hệ không đi qua `discover_backup`.
pub fn later_writing(
    generations: &[super::BackupGeneration],
    clock: &dyn Clock,
) -> Result<Vec<Option<LaterWriting>>, AppError> {
    let io = StagingIo(Some(clock));
    let Some((vault_folder, vault_id)) = generations
        .first()
        .and_then(|generation| library_owner(&generation.directory))
    else {
        return Ok(vec![None; generations.len()]);
    };
    let parts = latest_parts(&vault_folder, vault_id, io)?;
    Ok(generations
        .iter()
        .map(|generation| later_than(&parts, generation.commit_seq))
        .collect())
}

/// Các gói để ghép vào gói Toàn Thư viện ở `selected`, mỗi phạm vi mới nhất trước. Thế hệ không đọc
/// được kê khai vẫn có mặt, để lượt phục hồi lùi qua nó và nói ra. Gói đứng rời khỏi thư mục sao lưu
/// thì không có gói nào kèm.
pub fn newer_packages(selected: &Path, clock: &dyn Clock) -> Result<Vec<NewerPackages>, AppError> {
    let io = StagingIo(Some(clock));
    let generation = if selected.join(MANIFEST).is_file() {
        selected.parent().unwrap_or(selected)
    } else {
        selected
    };
    let Some((vault_folder, vault_id)) = library_owner(generation) else {
        return Ok(Vec::new());
    };
    let Some(name) = generation.file_name().and_then(|name| name.to_str()) else {
        return Ok(Vec::new());
    };
    let Some(number) = super::publications::Generation::from_name(name) else {
        return Ok(Vec::new());
    };
    let library = match peek_generation(generation, number, vault_id, PackageScope::Library, io)? {
        Peeked::Readable(found) => found.generation.commit_seq,
        // Chính gói Toàn Thư viện hỏng: lượt phục hồi báo lỗi của nó.
        Peeked::Unreadable(_) => return Ok(Vec::new()),
    };
    let mut newer = Vec::new();
    for (scope, root) in part_folders(&vault_folder, io)? {
        let mut found = match generation_folders(&root, io) {
            Ok(folders) => folders.complete,
            // Đưa chính thư mục hỏng vào, để phạm vi này được nêu là chưa lấy được.
            Err(_) => {
                newer.push(NewerPackages {
                    scope,
                    generations: vec![root],
                });
                continue;
            }
        };
        found.sort_by_key(|(generation, _)| Reverse(*generation));
        let mut generations = Vec::new();
        for (generation, path) in found {
            if let Peeked::Readable(found) =
                peek_generation(&path, generation, vault_id, scope, io)?
                && found.generation.commit_seq <= library
            {
                break;
            }
            generations.push(path.join(BACKUP_PACKAGE));
        }
        if !generations.is_empty() {
            newer.push(NewerPackages { scope, generations });
        }
    }
    Ok(newer)
}

/// Số mốc lớn nhất trong mọi gói đọc được kê khai của `vault_id` ở nơi sao lưu `destination`; không có gói nào
/// thì 0. Nơi đang rút hay không đọc được cũng trả 0: nó không được chặn lượt phục hồi.
pub(in crate::foundation::n1_vault) fn highest_commit_seq(
    destination: &Path,
    vault_id: Uuid,
    clock: &dyn Clock,
) -> i64 {
    let io = StagingIo(Some(clock));
    let vault_folder = destination.join("backup").join(vault_id.to_string());
    let mut scopes = part_folders(&vault_folder, io).unwrap_or_default();
    for (_, root) in uuid_directories(&vault_folder.join("library"), io).unwrap_or_default() {
        scopes.push((PackageScope::Library, root));
    }
    let mut highest = 0;
    for (scope, root) in scopes {
        let Ok(folders) = generation_folders(&root, io) else {
            continue;
        };
        for (generation, path) in folders.complete {
            if let Ok(Peeked::Readable(found)) =
                peek_generation(&path, generation, vault_id, scope, io)
            {
                highest = highest.max(found.generation.commit_seq);
            }
        }
    }
    highest
}

/// Nơi sao lưu chứa gói ở `<nơi lưu>/backup/<kho>/<loại>/<phạm vi>/<thế hệ>/package`. Gói đứng rời thì rỗng.
pub(in crate::foundation::n1_vault) fn destination_of(package: &Path) -> Option<&Path> {
    let folder = package.ancestors().nth(5)?;
    (folder.file_name()? == "backup").then(|| folder.parent())?
}

fn part_folders(
    vault_folder: &Path,
    io: StagingIo<'_>,
) -> Result<Vec<(PackageScope, PathBuf)>, AppError> {
    let mut parts = Vec::new();
    for (id, root) in uuid_directories(&vault_folder.join("story"), io)? {
        parts.push((PackageScope::Story(id), root));
    }
    for (id, root) in uuid_directories(&vault_folder.join("library_item"), io)? {
        parts.push((PackageScope::LibraryItem(id), root));
    }
    Ok(parts)
}

/// Thư mục của kho và mã kho, từ một thế hệ ở `<kho>/library/<phạm vi>/<thế hệ>`.
fn library_owner(generation: &Path) -> Option<(PathBuf, Uuid)> {
    let kind = generation.parent()?.parent()?;
    if kind.file_name()? != "library" {
        return None;
    }
    let vault_folder = kind.parent()?;
    let vault_id = Uuid::parse_str(vault_folder.file_name()?.to_str()?).ok()?;
    Some((vault_folder.to_path_buf(), vault_id))
}
