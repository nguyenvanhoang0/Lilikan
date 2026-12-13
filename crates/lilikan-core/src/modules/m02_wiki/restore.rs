//! M2 đọc hồ sơ cơ bản v1 của gói D03 và nạp trong giao dịch dựng kho của A17.

use rusqlite::{Transaction, params};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::object_registry::create_object,
};

const PROFILE_KIND: &str = "wiki_profile";

/// Các trường bắt buộc của hồ sơ Wiki cơ bản v1 trong gói D03.
#[derive(Deserialize)]
pub struct WikiProfileRecord {
    id: Uuid,
    owner_scope_id: Uuid,
    title: String,
    profile_type: String,
    created_utc_ms: UtcMs,
    updated_utc_ms: UtcMs,
}

impl WikiProfileRecord {
    /// Đọc bản ghi `wiki_profile` codec 1. Sai loại, phiên bản hoặc trường trả `io.unreadable`.
    pub fn from_package_record(record: &Value) -> Result<Self, AppError> {
        if record["kind"].as_str() != Some(PROFILE_KIND)
            || record["codec_version"].as_u64() != Some(1)
        {
            return Err(AppError::new("io.unreadable")
                .with_detail("Expected a wiki_profile record with codec version 1"));
        }
        Self::deserialize(record).map_err(|error| {
            AppError::new("io.unreadable").with_detail(format!("Invalid Wiki profile: {error}"))
        })
    }
}

/// Nạp hồ sơ vào Workspace mới trong giao dịch do bên gọi quản lý.
/// Giữ ID, dữ liệu nguồn và cấu hình tính năng. Thiếu phạm vi hoặc trùng ID trả `db.integrity`.
pub fn load_wiki_profile(
    tx: &Transaction<'_>,
    profile: &WikiProfileRecord,
) -> Result<(), AppError> {
    // Khóa ngoại của sổ đối tượng hoãn đến commit; từ chối phạm vi thiếu trước mọi ghi của M2.
    let scope_exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM scopes WHERE scope_id = ?1)",
        [profile.owner_scope_id.as_bytes()],
        |row| row.get(0),
    )?;
    if !scope_exists {
        return Err(
            AppError::new("db.integrity").with_detail("Wiki profile owner scope is missing")
        );
    }
    create_object(
        tx,
        profile.id,
        PROFILE_KIND,
        Some(profile.owner_scope_id),
        profile.created_utc_ms,
    )?;
    tx.execute(
        "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            profile.id.as_bytes(),
            profile.title,
            profile.created_utc_ms,
            profile.updated_utc_ms
        ],
    )?;
    tx.execute(
        "INSERT INTO wiki_profile_types (profile_id, type_code) VALUES (?1, ?2)",
        params![profile.id.as_bytes(), profile.profile_type],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests;
