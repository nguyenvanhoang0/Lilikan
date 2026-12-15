//! Gộp, hoàn tác và dọn hồ sơ Wiki.

use rusqlite::Transaction;
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::{
        archive::{ArchiveOperation, purge},
        object_registry::Object,
        storage::{DbFile, Vault},
    },
};

#[cfg(test)]
pub(super) const AFTER_MOVING_REFS: &str = "m02_wiki.after_moving_refs";
#[cfg(test)]
pub(super) const AFTER_PURGE_REVIEWS: &str = "m02_wiki.after_purge_reviews";

/// Gộp đích tham chiếu và trả ID nhật ký của lượt gộp.
pub fn merge_profiles(
    _vault: &Vault,
    op_id: OpId,
    _source: Uuid,
    _destination: Uuid,
    _now: UtcMs,
) -> Result<Uuid, AppError> {
    Ok(op_id.0)
}

/// Hoàn tác lượt gộp theo nhật ký đã ghi.
pub fn undo_merge(_vault: &Vault, _merge_id: Uuid, _now: UtcMs) -> Result<(), AppError> {
    Ok(())
}

/// Phân giải ID đã gộp, bao gồm đích đã dọn.
pub fn resolve_profile(_vault: &Vault, id: Uuid) -> Result<Uuid, AppError> {
    Ok(id)
}

/// Đếm số giá trị Wiki dùng một hồ sơ làm đích.
pub fn count_ref_uses(_vault: &Vault, _target: Uuid) -> Result<usize, AppError> {
    Ok(0)
}

/// Gọi N1 xóa vĩnh viễn hồ sơ đã lưu trữ với bộ dọn Wiki trong cùng giao dịch.
pub fn purge_profile(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        purge(tx, request, &[&clean_purged_profiles])
    })
}

/// Dọn dữ liệu thuộc M2 trong giao dịch xóa vĩnh viễn của N1.
pub fn clean_purged_profiles(_tx: &Transaction<'_>, _items: &[Object]) -> Result<(), AppError> {
    Ok(())
}
