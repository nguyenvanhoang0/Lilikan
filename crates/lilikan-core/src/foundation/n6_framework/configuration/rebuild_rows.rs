//! N6 · Nạp và đọc kiểm cấu hình của gói v2 trong giao dịch dựng kho.

use std::collections::BTreeSet;

use rusqlite::{Transaction, params_from_iter, types::Value as SqlValue};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::rebuild::rows::RestoreRows,
};

fn table_name(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "story_received_default" => "story_received_defaults",
        "scope_setting" => "scope_settings",
        "module_preference" => "module_preferences",
        "feature_override" => "feature_overrides",
        "policy_rule" => "policy_rules",
        "policy_exception" => "policy_exceptions",
        "kit_apply" => "kit_applies",
        _ => return None,
    })
}

/// Ghi hoặc đọc kiểm một bản ghi N6 theo giá trị nguồn. Giao dịch và việc báo
/// lỗi khóa ngoại do A17 quản lý. Khóa và mốc lấy từ gói.
pub(in crate::foundation) fn restore_record(
    rows: &mut RestoreRows<'_>,
    kind: &str,
    record: &Value,
) -> Result<bool, AppError> {
    let Some(table) = table_name(kind) else {
        return Ok(false);
    };
    rows.apply(table, record, &[], &[])?;
    Ok(true)
}

/// Ghi mới hoặc ghi đè một bản ghi cấu hình thuộc P-A67 theo giá trị nguồn.
/// Giao dịch và việc báo lỗi khóa ngoại do N1 quản lý.
pub(in crate::foundation) fn replace_record(
    rows: &mut RestoreRows<'_>,
    kind: &str,
    record: &Value,
) -> Result<bool, AppError> {
    let Some(table) = table_name(kind) else {
        return Ok(false);
    };
    rows.replace(table, record, &[], &[])?;
    Ok(true)
}

/// Đánh dấu hoàn tác mọi lượt áp bộ công cụ chỉ có ở máy (không nằm trong gói)
/// của cùng đích khi tác giả chọn Lấy bản gói.
pub(in crate::foundation) fn undo_kit_applies(
    tx: &Transaction<'_>,
    target_id: Uuid,
    target_kind: &str,
    keep_apply_ids: &BTreeSet<Uuid>,
    undone_utc_ms: UtcMs,
) -> Result<usize, AppError> {
    let mut values = Vec::with_capacity(3 + keep_apply_ids.len());
    values.push(SqlValue::Integer(undone_utc_ms));
    values.push(SqlValue::Blob(target_id.as_bytes().to_vec()));
    values.push(SqlValue::Text(target_kind.to_owned()));
    let filter = if keep_apply_ids.is_empty() {
        String::new()
    } else {
        let placeholders = vec!["?"; keep_apply_ids.len()].join(", ");
        for id in keep_apply_ids {
            values.push(SqlValue::Blob(id.as_bytes().to_vec()));
        }
        format!(" AND apply_id NOT IN ({placeholders})")
    };
    let count = tx.execute(
        &format!(
            "UPDATE kit_applies SET undone_utc_ms = ?1
             WHERE target_id = ?2 AND target_kind = ?3 AND undone_utc_ms IS NULL{filter}"
        ),
        params_from_iter(values),
    )?;
    Ok(count)
}
