//! N4 · Nạp lại blob và lịch sử với đúng ID và khóa nguồn.

use rusqlite::{Connection, Transaction};
use serde_json::Value;

use super::content::{ContentBlob, read_content};
use crate::{common::error::AppError, foundation::n1_vault::rebuild::rows::RestoreRows};

/// Kiểm và lưu đúng một khóa blob trong giao dịch của bên gọi.
pub(in crate::foundation) fn restore_blob(
    tx: &Transaction<'_>,
    key: &str,
    content: &Value,
) -> Result<(), AppError> {
    let blob = ContentBlob::from_content(content.clone()).map_err(|error| {
        AppError::new("io.unreadable").with_detail(format!(
            "{key}: {}",
            error.detail.as_deref().unwrap_or(&error.code)
        ))
    })?;
    if blob.key() != key {
        return Err(
            AppError::new("io.unreadable").with_detail(format!("Mismatched content key: {key}"))
        );
    }
    blob.store(tx)
}

/// Đọc lại blob theo khóa có trong gói.
pub(in crate::foundation) fn verify_blob(
    db: &Connection,
    key: &str,
    content: &Value,
) -> Result<(), AppError> {
    if read_content(db, key)? != *content {
        return Err(
            AppError::new("io.unreadable").with_detail(format!("Restored content differs: {key}"))
        );
    }
    Ok(())
}

/// Nạp hoặc đọc kiểm một bản ghi phiên bản thuộc N4.
pub(in crate::foundation) fn restore_record(
    rows: &mut RestoreRows<'_>,
    kind: &str,
    record: &Value,
) -> Result<bool, AppError> {
    let (table, aliases): (_, &[(&str, &str)]) = match kind {
        "doc_version" => ("doc_versions", &[("id", "version_id")]),
        "doc_revision" => ("doc_revisions", &[("id", "revision_id")]),
        "doc_head" => ("doc_heads", &[]),
        "doc_version_tip" => ("doc_version_tips", &[]),
        "doc_checkpoint" => ("doc_checkpoints", &[("id", "checkpoint_id")]),
        "doc_pin" => ("doc_pins", &[]),
        "content_asset" => ("content_assets", &[]),
        "branch_meta" => ("branch_meta", &[]),
        "branch_fork_head" => ("branch_fork_heads", &[]),
        "route_node" => ("route_nodes", &[]),
        "route_flag" => ("route_flags", &[]),
        "route_edge" => ("route_edges", &[]),
        "route_merge" => ("route_merges", &[]),
        _ => return Ok(false),
    };
    rows.apply(table, record, aliases, &[])?;
    Ok(true)
}
