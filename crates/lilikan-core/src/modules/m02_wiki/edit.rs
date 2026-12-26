//! Một lần sửa hồ sơ và các quy tắc chung của mục, trường.
use super::{
    invalid,
    profile::{ProfileHead, editable_head, finish_edit},
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n5_search::fold_accents,
    },
};
use rusqlite::Transaction;
use uuid::Uuid;

pub(super) fn edit(
    vault: &Vault,
    op: OpId,
    id: Uuid,
    now: UtcMs,
    change: impl FnOnce(&Transaction<'_>, &ProfileHead) -> Result<bool, AppError>,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, id)?;
        if change(tx, &head)? {
            finish_edit(tx, op, &head, now)?;
        }
        Ok(())
    })
}
pub(super) fn code(id: Uuid) -> String {
    format!("u_{}", &id.simple().to_string()[..12])
}
pub(super) fn conflict(id: impl ToString) -> AppError {
    AppError::new("conflict.state").with_detail(id.to_string())
}
pub(super) fn key(name: &str) -> Result<String, AppError> {
    if name.trim().is_empty() {
        return Err(invalid("name"));
    }
    Ok(fold_accents(name.trim()))
}

// Chỉ ghi lại các hàng thực sự đổi thứ tự.
pub(super) fn reorder<T: Eq>(
    mut rows: Vec<(T, i64)>,
    item: &T,
    position: Option<i64>,
    remove: bool,
    mut update: impl FnMut(&T, i64) -> Result<(), AppError>,
) -> Result<bool, AppError> {
    let old = rows
        .iter()
        .position(|(id, _)| id == item)
        .map(|i| rows.remove(i));
    if !remove {
        let index = match position {
            None => rows.len(),
            Some(p) => usize::try_from(p)
                .map_err(|_| invalid("position"))?
                .min(rows.len()),
        };
        rows.insert(index, old.ok_or_else(|| AppError::new("internal.bug"))?);
    }
    let mut changed = false;
    for (i, (id, pos)) in (0_i64..).zip(rows) {
        if pos != i {
            update(&id, i)?;
            changed = true;
        }
    }
    Ok(changed)
}
