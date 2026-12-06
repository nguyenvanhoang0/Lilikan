//! Thiết lập trên máy, lưu giá trị JSON theo danh mục N6.

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{
    catalog::{Setting, SettingKind, catalog, invalid},
    scope::decode,
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Yêu cầu cfg_local_get theo một khóa thiết lập trên máy.
#[derive(Debug, Deserialize, Serialize)]
pub struct CfgLocalGetReq {
    pub key: String,
}

/// Giá trị hiện hành hoặc mặc định của khóa.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CfgLocalGetRes {
    pub value: Value,
}

/// Yêu cầu cfg_local_set. Khóa và giá trị theo mục setting.local của danh mục.
#[derive(Debug, Deserialize, Serialize)]
pub struct CfgLocalSetReq {
    pub op_id: OpId,
    pub key: String,
    pub value: Value,
}

/// Giá trị đã lưu của khóa.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CfgLocalSetRes {
    pub value: Value,
}

/// Đọc thiết lập máy. Khóa lạ trả `input.invalid`; thiếu dòng lấy mặc định của danh mục.
pub fn cfg_local_get(vault: &Vault, req: CfgLocalGetReq) -> Result<CfgLocalGetRes, AppError> {
    let setting = local_setting(&req.key)?;
    vault.read(DbFile::Workspace, |conn| {
        let stored: Option<String> = conn
            .query_row(
                "SELECT value FROM local_settings WHERE setting_key = ?1",
                [&req.key],
                |row| row.get(0),
            )
            .optional()?;
        let value = match stored {
            Some(encoded) => decode(&encoded)?,
            None => setting.default.clone(),
        };
        Ok(CfgLocalGetRes { value })
    })
}

/// Ghi đúng kiểu trong một giao dịch. Khóa hay giá trị sai trả `input.invalid` trước khi ghi.
/// Ghi lại cùng giá trị giữ nguyên dấu thời gian.
pub fn cfg_local_set(
    vault: &Vault,
    req: CfgLocalSetReq,
    now: UtcMs,
) -> Result<CfgLocalSetRes, AppError> {
    let setting = local_setting(&req.key)?;
    if !matches_setting(setting, &req.value) {
        return Err(invalid(
            "value",
            format!("Invalid value for local setting {}", req.key),
        ));
    }
    vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO local_settings (setting_key, value, updated_utc_ms) VALUES (?1, ?2, ?3)
             ON CONFLICT (setting_key) DO UPDATE SET value = excluded.value, updated_utc_ms = excluded.updated_utc_ms
             WHERE local_settings.value <> excluded.value",
            params![req.key, req.value.to_string(), now],
        )?;
        Ok(CfgLocalSetRes { value: req.value })
    })
}

fn local_setting(key: &str) -> Result<&'static Setting, AppError> {
    catalog()?
        .settings
        .local
        .get(key)
        .ok_or_else(|| invalid("key", format!("Unknown local setting {key}")))
}

fn matches_setting(setting: &Setting, value: &Value) -> bool {
    match setting.kind {
        SettingKind::Bool => value.is_boolean(),
        SettingKind::Enum => value
            .as_str()
            .is_some_and(|text| setting.choices.iter().any(|choice| choice == text)),
        SettingKind::String => value.is_string(),
        SettingKind::Uuid => value.as_str().is_some_and(|text| {
            (text.is_empty() && setting.default.as_str() == Some(""))
                || Uuid::parse_str(text).is_ok_and(|id| id.hyphenated().to_string() == text)
        }),
        SettingKind::Int => {
            // Kiểm ở miền số nguyên an toàn qua JSON (MHT-01).
            const MAX_SAFE_INTEGER: i64 = (1_i64 << 53) - 1;
            value
                .as_i64()
                .is_some_and(|number| (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&number))
        }
    }
}
