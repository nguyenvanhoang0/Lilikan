//! Lưu trữ và khôi phục Ý tưởng qua vòng đời N1.

use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        archive::{self, ArchiveOperation},
        storage::{DbFile, Vault},
    },
};

use super::{idea_target, require_quick};

/// Lưu trữ ý và Doc nội dung cùng lượt để Doc không còn xuất hiện trong kết quả tìm đang hoạt động.
/// Tính năng tắt trả `conflict.state`. Trả lại kết quả cũ nếu gửi lại cùng lượt.
pub fn archive_idea(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let target = idea_target(tx, request.root_object_id)?;
        require_quick(tx, target.scope_id)?;
        let children: Vec<_> = target.doc_id.into_iter().map(|doc| doc.0).collect();
        archive::archive(tx, request, &children)
    })
}

/// Khôi phục cùng lượt Lưu trữ, giữ ID, Doc và liên kết tag. Tính năng tắt trả `conflict.state`.
pub fn restore_idea(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let target = idea_target(tx, request.root_object_id)?;
        require_quick(tx, target.scope_id)?;
        archive::restore(tx, request, |_, _| Ok(()))
    })
}
