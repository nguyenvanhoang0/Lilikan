//! Lấy byte ảnh từ vùng tạm đã xác thực và công bố theo hash của N1.

use std::{collections::BTreeMap, fs::File, path::Path};

use rusqlite::Transaction;
use serde_json::Value;

use super::{
    Vault,
    records::{text, unreadable},
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        assets::{AssetInput, StagedAsset},
        package::{PackageFileKind, RestorePackage},
    },
};

pub(super) type Prepared = BTreeMap<String, StagedAsset>;

pub(super) fn prepare(
    vault: &Vault,
    source: &RestorePackage,
    path: &Path,
) -> Result<Prepared, AppError> {
    let mut mime = BTreeMap::<&str, &str>::new();
    for record in &source.package.records {
        if matches!(record["kind"].as_str(), Some("asset" | "asset_version"))
            && let Some(kind) = record["mime"].as_str()
        {
            let hash = text(record, "sha256")?;
            if mime.insert(hash, kind).is_some_and(|before| before != kind) {
                return Err(unreadable(format!("Conflicting MIME type for {hash}")));
            }
        }
    }
    let mut result = BTreeMap::new();
    for file in source
        .package
        .manifest
        .files
        .iter()
        .filter(|file| file.kind == PackageFileKind::Asset)
    {
        let mime_type = mime
            .get(file.sha256.as_str())
            .ok_or_else(|| unreadable(format!("Missing MIME type for {}", file.sha256)))?;
        let asset = vault.stage_asset(
            File::open(path.join(&file.path))?,
            AssetInput {
                byte_size: file.bytes,
                mime_type,
                sha256: Some(&file.sha256),
            },
            |_, _| Ok(()),
        )?;
        result.insert(file.sha256.clone(), asset);
    }
    Ok(result)
}

pub(super) fn publish_for(
    vault: &Vault,
    tx: &Transaction<'_>,
    record: &Value,
    assets: &mut Prepared,
) -> Result<(), AppError> {
    if matches!(record["kind"].as_str(), Some("asset" | "asset_version"))
        && let Some(asset) = assets.remove(text(record, "sha256")?)
    {
        vault.publish_asset(tx, asset)?;
    }
    Ok(())
}
