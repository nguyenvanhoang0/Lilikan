//! Nhận ra bộ tệp trong một thư mục thuộc kho nào (P-E90), theo cả gói Toàn Thư viện, gói Truyện lẫn gói
//! của bản thảo độc lập. Chỉ đọc. Không xét nơi đồng bộ: thư mục kho được nằm ở đó, chỉ nơi lưu thì không.

use std::path::Path;

use uuid::Uuid;

use super::{
    discovery::damaged,
    publications::{Peeked, Source, generation_folders, peek_generation, uuid_directories, verify},
};
use crate::common::error::AppError;
use crate::foundation::n1_vault::package::{CodecRegistry, PackageScope, StagingIo};

/// Kho có gói trong thư mục. Có gói của kho đang hỏi thì gói của kho khác không tính.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FolderOwner {
    Own,
    Other(Uuid),
    Unclaimed,
}

/// Độ sâu khi xét một thế hệ.
#[derive(Clone, Copy)]
pub(super) enum Check<'a> {
    /// Chỉ đọc kê khai, để ổ chậm không làm chậm việc mở kho.
    Manifest,
    /// Kiểm đủ nội dung gói trước khi đổi đích của kho.
    Package(&'a CodecRegistry<'a>),
}

/// Thư mục có gói của kho khác mà không có gói nào của kho này. Chưa đọc được thì chưa đủ căn cứ, trả `false`.
pub(in crate::foundation::n1_vault) fn holds_only_other_vaults(
    folder: &Path,
    vault_id: Uuid,
) -> bool {
    matches!(
        folder_owner(folder, vault_id, Check::Manifest, StagingIo(None)),
        Ok(FolderOwner::Other(_))
    )
}

/// Trả lỗi của gói khi kho này có thế hệ trong thư mục nhưng không thế hệ nào đạt.
pub(super) fn folder_owner(
    folder: &Path,
    vault_id: Uuid,
    check: Check<'_>,
    io: StagingIo<'_>,
) -> Result<FolderOwner, AppError> {
    let vaults = uuid_directories(&folder.join("backup"), io)?;
    let (own, others): (Vec<_>, Vec<_>) = vaults.into_iter().partition(|(id, _)| *id == vault_id);
    // Thường gặp nhất khi mở kho: không có gì của kho khác thì không cần đọc kê khai nào.
    if others.is_empty() && matches!(check, Check::Manifest) {
        return Ok(FolderOwner::Unclaimed);
    }
    for (id, vault_folder) in &own {
        if has_generation(vault_folder, *id, check, io)? {
            return Ok(FolderOwner::Own);
        }
    }
    for (id, vault_folder) in &others {
        // Gói hỏng của kho khác không nói gì về kho này.
        if has_generation(vault_folder, *id, check, io).unwrap_or(false) {
            return Ok(FolderOwner::Other(*id));
        }
    }
    Ok(FolderOwner::Unclaimed)
}

/// Phạm vi của gói theo ID trên tên thư mục.
type ScopeOf = fn(Uuid) -> PackageScope;

fn has_generation(
    vault_folder: &Path,
    vault_id: Uuid,
    check: Check<'_>,
    io: StagingIo<'_>,
) -> Result<bool, AppError> {
    let kinds: [(&str, ScopeOf); 3] = [
        ("library", |_| PackageScope::Library),
        ("story", PackageScope::Story),
        ("library_item", PackageScope::LibraryItem),
    ];
    let mut failure = None;
    for (kind, scope) in kinds {
        for (scope_id, root) in uuid_directories(&vault_folder.join(kind), io)? {
            let source = Source {
                vault_id,
                scope_id,
                scope: scope(scope_id),
            };
            let mut generations = generation_folders(&root, io)?.complete;
            generations.sort_unstable_by_key(|(generation, _)| std::cmp::Reverse(*generation));
            for (generation, path) in generations {
                let accepted = match check {
                    Check::Manifest => {
                        peek_generation(&path, generation, vault_id, source.scope, io).map(
                            |peeked| match peeked {
                                Peeked::Readable(_) => Ok(()),
                                Peeked::Unreadable(error) => Err(error),
                            },
                        )?
                    }
                    Check::Package(codecs) => verify(path, generation, source, codecs, io)
                        .and_then(|verified| {
                            verified
                                .map(|_| ())
                                .ok_or_else(|| damaged("Backup generation is damaged"))
                        }),
                };
                match accepted {
                    Ok(()) => return Ok(true),
                    Err(error) => {
                        failure.get_or_insert(error);
                    }
                }
            }
        }
    }
    failure.map_or(Ok(false), Err)
}
