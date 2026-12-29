//! N3 · Nạp dữ liệu bản văn và định dạng trong giao dịch dựng Workspace.

use serde_json::Value;

use crate::{common::error::AppError, foundation::n1_vault::rebuild::rows::RestoreRows};

/// Nạp hoặc đọc kiểm một bản ghi thuộc N3.
pub(in crate::foundation) fn restore_record(
    rows: &mut RestoreRows<'_>,
    kind: &str,
    record: &Value,
) -> Result<bool, AppError> {
    let (table, aliases, metadata): (_, &[(&str, &str)], &[&str]) = match kind {
        "doc" => ("docs", &[("id", "doc_id")], &["owner_scope_id"]),
        "format_role_set" => ("format_role_sets", &[], &[]),
        "format_role_rule" => ("format_role_rules", &[], &[]),
        "text_anchor" => ("text_anchors", &[], &[]),
        "anchor_revision" => ("anchor_revisions", &[], &[]),
        "doc_note" => ("doc_notes", &[], &[]),
        "check_dismissal" => ("check_dismissals", &[], &[]),
        "relation_evidence" => ("relation_evidence", &[], &[]),
        _ => return Ok(false),
    };
    rows.apply(table, record, aliases, metadata)?;
    Ok(true)
}
