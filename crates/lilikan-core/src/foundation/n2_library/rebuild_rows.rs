//! N2 · Nạp cấu trúc và quan hệ của gói vào giao dịch dựng Workspace.

use serde_json::{Value, json};

use crate::{
    common::error::AppError,
    foundation::n1_vault::rebuild::{asset_records::version_created, rows::RestoreRows},
};

/// Nạp hoặc đọc kiểm một bản ghi thuộc N2. Loại ngoài N2 để phần điều phối chuyển tiếp.
pub(in crate::foundation) fn restore_record(
    rows: &mut RestoreRows<'_>,
    kind: &str,
    record: &Value,
) -> Result<bool, AppError> {
    let (table, aliases, metadata): (_, &[(&str, &str)], &[&str]) = match kind {
        "scope" => ("scopes", &[], &[]),
        "context" => ("contexts", &[("id", "context_id")], &[]),
        "story" => ("stories", &[("id", "story_id")], &[]),
        "volume" => ("volumes", &[("id", "volume_id")], &[]),
        "chapter" => ("chapters", &[("id", "chapter_id")], &[]),
        "chapter_kind" => ("chapter_kinds", &[], &[]),
        "chapter_placement" => ("chapter_placements", &[], &[]),
        "chapter_status_label" => ("chapter_status_labels", &[], &[]),
        "scope_shared_ref" => ("scope_shared_refs", &[], &[]),
        "doc_placement" => ("doc_placements", &[], &[]),
        "doc_origin" => ("doc_origins", &[], &[]),
        "chapter_doc" => (
            "chapter_docs",
            &[("role", "role_code"), ("sort", "position")],
            &[],
        ),
        "work_progress" => ("work_progress", &[], &[]),
        "asset_version" => ("asset_versions", &[], &["mime", "first_seen_utc_ms"]),
        "asset_use" => ("asset_uses", &[("id", "use_id")], &[]),
        "asset" => {
            rows.apply(
                "asset_items",
                record,
                &[("id", "asset_id"), ("ver", "current_ver")],
                &[
                    "sha256",
                    "mime",
                    "width",
                    "height",
                    "exif_stripped",
                    "version_created_utc_ms",
                    "first_seen_utc_ms",
                ],
            )?;
            let mut version = json!({
                "asset_id": record["id"], "ver": record["ver"], "sha256": record["sha256"],
                "width": record["width"], "height": record["height"],
                "created_utc_ms": version_created(record)?,
            });
            if let Some(stripped) = record.get("exif_stripped") {
                version["exif_stripped"] = stripped.clone();
            }
            rows.apply("asset_versions", &version, &[], &[])?;
            return Ok(true);
        }
        _ => return Ok(false),
    };
    rows.apply(table, record, aliases, metadata)?;
    Ok(true)
}

/// Kiểm bản ghi Library phụ trùng phạm vi đã nạp.
pub(in crate::foundation) fn verify_library(
    rows: &mut RestoreRows<'_>,
    scope: &Value,
) -> Result<(), AppError> {
    rows.verify("scopes", scope, &[], &[])
}
