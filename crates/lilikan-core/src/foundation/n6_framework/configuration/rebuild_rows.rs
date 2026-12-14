//! N6 · Nạp và đọc kiểm cấu hình của gói v2 trong giao dịch dựng kho.

use serde_json::Value;

use crate::{common::error::AppError, foundation::n1_vault::rebuild::rows::RestoreRows};

/// Ghi hoặc đọc kiểm một bản ghi N6 theo giá trị nguồn. Giao dịch và việc báo
/// lỗi khóa ngoại do A17 quản lý. Khóa và mốc lấy từ gói.
pub(in crate::foundation) fn restore_record(
    rows: &mut RestoreRows<'_>,
    kind: &str,
    record: &Value,
) -> Result<bool, AppError> {
    let table = match kind {
        "story_received_default" => "story_received_defaults",
        "scope_setting" => "scope_settings",
        "module_preference" => "module_preferences",
        "feature_override" => "feature_overrides",
        "policy_rule" => "policy_rules",
        "policy_exception" => "policy_exceptions",
        "kit_apply" => "kit_applies",
        _ => return Ok(false),
    };
    rows.apply(table, record, &[], &[])?;
    Ok(true)
}
