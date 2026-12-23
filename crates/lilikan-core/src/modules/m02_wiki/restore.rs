//! M2 đọc hồ sơ cơ bản v1 của gói D03 và nạp trong giao dịch dựng kho của A17.

use rusqlite::{OptionalExtension, Transaction, params};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::object_registry::create_object,
};

const PROFILE_KIND: &str = "wiki_profile";

/// Các trường bắt buộc của hồ sơ Wiki cơ bản v1 trong gói D03.
///
/// Ca nghiệm thu P-M14: bộ giải mã JSON không thể bỏ qua `from_package_record`.
///
/// ```compile_fail,E0277
/// use lilikan_core::modules::m02_wiki::WikiProfileRecord;
///
/// let _ = serde_json::from_value::<WikiProfileRecord>(serde_json::json!({}));
/// ```
pub struct WikiProfileRecord(WikiProfileFields);

#[derive(Deserialize)]
struct WikiProfileFields {
    id: Uuid,
    owner_scope_id: Uuid,
    title: String,
    profile_type: Option<String>,
    created_utc_ms: UtcMs,
    updated_utc_ms: UtcMs,
}

impl WikiProfileRecord {
    /// Đọc bản ghi `wiki_profile` codec 1. Sai loại, phiên bản hoặc trường trả `io.unreadable`.
    /// `profile_type` là chuỗi, hoặc `null` khi bản ghi có mảng `types` rỗng (hồ sơ không nhãn).
    /// Thiếu khóa `profile_type`, hoặc `null` ở bản ghi D03 không có `types`, trả `io.unreadable`.
    pub fn from_package_record(record: &Value) -> Result<Self, AppError> {
        if record["kind"].as_str() != Some(PROFILE_KIND)
            || record["codec_version"].as_u64() != Some(1)
        {
            return Err(AppError::new("io.unreadable")
                .with_detail("Expected a wiki_profile record with codec version 1"));
        }
        // Serde đọc khóa thiếu thành `None`, nên phân biệt thiếu khóa với `null` tại đây.
        let unlabeled = record.get("profile_type").is_some_and(Value::is_null)
            && record["types"].as_array().is_some_and(Vec::is_empty);
        if !unlabeled && !record["profile_type"].is_string() {
            return Err(AppError::new("io.unreadable")
                .with_detail("Wiki profile type must be a string unless types is empty"));
        }
        WikiProfileFields::deserialize(record)
            .map(Self)
            .map_err(|error| {
                AppError::new("io.unreadable").with_detail(format!("Invalid Wiki profile: {error}"))
            })
    }
}

/// Nạp hồ sơ vào Workspace mới trong giao dịch do bên gọi quản lý.
/// Hồ sơ không nhãn thì không thêm hàng nhãn nào.
/// Giữ dữ liệu nguồn, cấu hình tính năng và dòng sổ khớp loại, phạm vi nếu đã có.
/// Thiếu phạm vi, dòng sổ không khớp hoặc trùng hồ sơ chi tiết trả `db.integrity`.
pub fn load_wiki_profile(
    tx: &Transaction<'_>,
    profile: &WikiProfileRecord,
) -> Result<(), AppError> {
    let WikiProfileRecord(profile) = profile;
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
    // A17 có thể đã nạp dòng sổ và trạng thái Lưu trữ trong chính giao dịch dựng kho.
    let registered_matches: Option<bool> = tx
        .query_row(
            "SELECT kind = ?2 AND owner_scope_id IS ?3 FROM objects WHERE object_id = ?1",
            params![
                profile.id.as_bytes(),
                PROFILE_KIND,
                profile.owner_scope_id.as_bytes()
            ],
            |row| row.get(0),
        )
        .optional()?;
    match registered_matches {
        Some(true) => {}
        Some(false) => {
            return Err(AppError::new("db.integrity")
                .with_detail("Registered object has a different kind or owner scope"));
        }
        None => create_object(
            tx,
            profile.id,
            PROFILE_KIND,
            Some(profile.owner_scope_id),
            profile.created_utc_ms,
        )?,
    }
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
    if let Some(profile_type) = &profile.profile_type {
        tx.execute(
            "INSERT INTO wiki_profile_types (profile_id, type_code) VALUES (?1, ?2)",
            params![profile.id.as_bytes(), profile_type],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
