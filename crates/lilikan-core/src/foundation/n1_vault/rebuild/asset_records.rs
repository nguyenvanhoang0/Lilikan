//! Siêu dữ liệu byte ảnh của N1 và giờ tạo phiên bản trong định dạng gói v2.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{
    super::package::{PackageFileKind, RestorePackage},
    rows::{RestoreRows, unreadable},
};
use crate::common::error::AppError;

/// Đọc giờ tạo phiên bản. Gói v2 cũ chỉ suy được giờ phiên bản đầu từ giờ
/// tạo mục. Phiên bản sau thiếu giờ riêng trả `io.unreadable`.
pub(in crate::foundation) fn version_created(record: &Value) -> Result<i64, AppError> {
    if record["kind"] == "asset" {
        let version = record["ver"].as_i64();
        if let Some(created) = record.get("version_created_utc_ms") {
            return created.as_i64().ok_or_else(|| bad_version_time(record));
        }
        if version != Some(1) {
            return Err(bad_version_time(record));
        }
    }
    record["created_utc_ms"]
        .as_i64()
        .ok_or_else(|| bad_version_time(record))
}

fn bad_version_time(record: &Value) -> AppError {
    unreadable(format!(
        "Missing or invalid creation time for asset {} version {}",
        record.get("id").unwrap_or(&record["asset_id"]),
        record["ver"],
    ))
}

struct AssetMetadata<'a> {
    mime: Option<&'a str>,
    first_seen: Option<i64>,
    oldest_version: i64,
}

impl<'a> AssetMetadata<'a> {
    fn include(&mut self, hash: &str, record: &'a Value, created: i64) -> Result<(), AppError> {
        self.oldest_version = self.oldest_version.min(created);
        if let Some(mime) = record.get("mime") {
            let mime = mime
                .as_str()
                .filter(|mime| !mime.is_empty())
                .ok_or_else(|| unreadable(format!("Invalid MIME for asset hash: {hash}")))?;
            if self.mime.is_some_and(|previous| previous != mime) {
                return Err(unreadable(format!(
                    "Conflicting MIME for asset hash: {hash}"
                )));
            }
            self.mime = Some(mime);
        }
        if let Some(first_seen) = record.get("first_seen_utc_ms") {
            let first_seen = first_seen.as_i64().ok_or_else(|| {
                unreadable(format!("Invalid first-seen time for asset hash: {hash}"))
            })?;
            if self
                .first_seen
                .is_some_and(|previous| previous != first_seen)
            {
                return Err(unreadable(format!(
                    "Conflicting first-seen time for asset hash: {hash}"
                )));
            }
            self.first_seen = Some(first_seen);
        }
        Ok(())
    }
}

pub(super) fn apply_assets(
    rows: &mut RestoreRows<'_>,
    source: &RestorePackage,
) -> Result<(), AppError> {
    let mut metadata = BTreeMap::new();
    for record in &source.package.records {
        if !matches!(record["kind"].as_str(), Some("asset" | "asset_version")) {
            continue;
        }
        let hash = record["sha256"]
            .as_str()
            .ok_or_else(|| unreadable("Missing asset hash"))?;
        let created = version_created(record)?;
        let facts = metadata.entry(hash).or_insert(AssetMetadata {
            mime: None,
            first_seen: None,
            oldest_version: created,
        });
        facts.include(hash, record, created)?;
    }

    for entry in &source.package.manifest.files {
        if entry.kind != PackageFileKind::Asset {
            continue;
        }
        let facts = metadata
            .get(entry.sha256.as_str())
            .ok_or_else(|| unreadable(format!("Missing asset metadata: {}", entry.sha256)))?;
        let mime = facts
            .mime
            .ok_or_else(|| unreadable(format!("Missing MIME for asset hash: {}", entry.sha256)))?;
        let row = json!({
            "sha256": entry.sha256, "byte_size": entry.bytes, "mime_type": mime,
            "first_seen_utc_ms": facts.first_seen.unwrap_or(facts.oldest_version),
        });
        rows.apply("asset_objects", &row, &[], &[])?;
    }
    Ok(())
}
