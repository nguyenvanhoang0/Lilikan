//! Lưu trữ và khôi phục Ý tưởng qua vòng đời N1.

use rusqlite::{Transaction, params};
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::{
        archive::{self, ArchiveOperation},
        storage::{DbFile, Vault},
    },
};

use super::{
    idea_target, record_idea_changed, require_active_idea, require_feature, require_quick,
    validate_code,
};

/// Lưu trữ ý và Doc nội dung cùng lượt để Doc không còn xuất hiện trong kết quả tìm đang hoạt động.
/// Tính năng tắt trả `module.off`. Trả lại kết quả cũ nếu gửi lại cùng lượt.
pub fn archive_idea(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| archive_tx(tx, request))
}

pub(super) fn archive_tx(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
) -> Result<(), AppError> {
    let target = idea_target(tx, request.root_object_id)?;
    require_quick(tx, target.scope_id)?;
    let children: Vec<_> = target.doc_id.into_iter().map(|doc| doc.0).collect();
    archive::archive(tx, request, &children)
}

/// Khôi phục cùng lượt Lưu trữ, giữ ID, Doc và liên kết tag. Tính năng tắt trả `module.off`.
pub fn restore_idea(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| restore_tx(tx, request))
}

pub(super) fn restore_tx(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
) -> Result<(), AppError> {
    let target = idea_target(tx, request.root_object_id)?;
    require_quick(tx, target.scope_id)?;
    archive::restore(tx, request, |_, _| Ok(()))
}

/// Đổi vòng đời của ý đang hoạt động. Mã lạ trả `input.invalid`. Ý Lưu trữ
/// trả `conflict.state`, tắt `idea.review` trả `module.off`. Gửi lại cùng giá trị giữ nguyên mốc sửa.
pub fn set_idea_lifecycle(
    vault: &Vault,
    op_id: OpId,
    id: Uuid,
    lifecycle_code: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    validate_code("lifecycle_code", lifecycle_code, |codes| {
        &codes.lifecycle_code
    })?;
    vault.write(DbFile::Workspace, |tx| {
        let idea = idea_target(tx, id)?;
        require_feature(tx, idea.scope_id, "idea.review")?;
        set_tx(tx, op_id, id, lifecycle_code, now)
    })
}

// Hoàn tác vẫn được trả vòng đời cũ khi tác giả đã tắt duyệt.
pub(super) fn set_tx(
    tx: &Transaction<'_>,
    op_id: OpId,
    id: Uuid,
    lifecycle_code: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    let idea = idea_target(tx, id)?;
    require_active_idea(&idea)?;
    if tx.execute(
        "UPDATE ideas SET lifecycle_code = ?2 WHERE idea_id = ?1 AND lifecycle_code <> ?2",
        params![id.as_bytes(), lifecycle_code],
    )? != 0
    {
        record_idea_changed(tx, id, idea.scope_id, op_id, now)?;
    }
    Ok(())
}
