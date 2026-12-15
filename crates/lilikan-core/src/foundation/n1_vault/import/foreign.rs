//! Giữ nguyên bản ghi của codec chưa cài để bên nhận nhập lại khi hiểu được.

use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    super::package::RestorePackage,
    records::{unreadable, uuid},
};
use crate::common::error::AppError;

pub(super) struct ForeignRecord {
    pub module: String,
    pub key: String,
    version: i64,
    scope: Option<Uuid>,
    payload: String,
}

pub(super) fn read(
    source: &RestorePackage,
    directory: &Path,
) -> Result<Vec<ForeignRecord>, AppError> {
    let mut records = Vec::new();
    for entry in &source.package.manifest.files {
        let Some(module) = entry
            .codec
            .as_ref()
            .filter(|name| source.package.unsupported_codecs.contains(name))
        else {
            continue;
        };
        for raw in BufReader::new(File::open(directory.join(&entry.path))?).lines() {
            let raw = raw?;
            if raw.is_empty() {
                continue;
            }
            let record: Value = serde_json::from_str(&raw)
                .map_err(|error| unreadable(format!("{}: {error}", entry.path)))?;
            let version = record["codec_version"]
                .as_i64()
                .filter(|version| *version > 0)
                .ok_or_else(|| unreadable(format!("Missing codec version in {}", entry.path)))?;
            let key = record["record_key"]
                .as_str()
                .or_else(|| record["id"].as_str())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("{:x}", Sha256::digest(raw.as_bytes())));
            records.push(ForeignRecord {
                module: module.clone(),
                key,
                scope: uuid(&record, "scope_id").or_else(|| uuid(&record, "owner_scope_id")),
                version,
                payload: raw,
            });
        }
    }
    Ok(records)
}

impl ForeignRecord {
    pub(super) fn store(
        &self,
        tx: &Transaction<'_>,
        package: Uuid,
        now: crate::common::UtcMs,
    ) -> Result<bool, AppError> {
        let previous: Option<(i64, String)> = tx
            .query_row(
                "SELECT codec_version, payload FROM pkg_foreign_records
             WHERE package_id = ?1 AND module_code = ?2 AND record_key = ?3",
                params![package.as_bytes(), self.module, self.key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((version, payload)) = previous {
            if version != self.version || payload != self.payload {
                return Err(AppError::new("conflict.state").with_detail(format!(
                    "Foreign record differs for {}/{}",
                    self.module, self.key
                )));
            }
            return Ok(false);
        }
        tx.execute(
            "INSERT INTO pkg_foreign_records
             (package_id, module_code, record_key, codec_version, scope_id, payload, received_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                package.as_bytes(), self.module, self.key, self.version,
                self.scope.as_ref().map(Uuid::as_bytes), self.payload,
                now,
            ],
        )?;
        Ok(true)
    }
}
