//! M3 · Quan hệ và thế giới. Sở hữu các bảng rel_.

use std::sync::OnceLock;

use rusqlite::params;
use uuid::Uuid;

use crate::common::{
    UtcMs,
    error::{AppError, FieldError},
};
use crate::foundation::n1_vault::{
    object_registry::create_object,
    storage::{DbFile, Vault},
};

/// Đầu vào tạo loại quan hệ tự đặt trong một phạm vi.
pub struct CreateRelationType {
    pub scope_id: Uuid,
    pub family_no: Option<i64>,
    pub name: String,
    pub from_types: Vec<String>,
    pub to_types: Vec<String>,
    pub half_edge: bool,
    pub must_coexist: bool,
    pub acyclic: bool,
    pub transitive: bool,
    pub min_age_gap: Option<i64>,
}

/// Tạo loại quan hệ, đăng ký ID và ghi dữ liệu trong cùng giao dịch.
/// Trả `input.invalid` trước khi ghi nếu thiếu họ, họ lạ hoặc họ Khác có thuộc tính suy luận.
pub fn create_relation_type(
    vault: &Vault,
    request: CreateRelationType,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let family_no = validate_family(&request)?;
    let type_id = Uuid::new_v4();
    let from_types = serde_json::to_string(&request.from_types)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    let to_types = serde_json::to_string(&request.to_types)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;

    vault.write(DbFile::Workspace, |tx| {
        create_object(tx, type_id, "rel_type", Some(request.scope_id), now)?;
        tx.execute(
            "INSERT INTO rel_types
                (type_id, scope_id, family_no, name, from_types, to_types, half_edge,
                 must_coexist, acyclic, transitive, min_age_gap, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                type_id.as_bytes(),
                request.scope_id.as_bytes(),
                family_no,
                request.name,
                from_types,
                to_types,
                request.half_edge,
                request.must_coexist,
                request.acyclic,
                request.transitive,
                request.min_age_gap,
                now
            ],
        )?;
        Ok(type_id)
    })
}

fn validate_family(request: &CreateRelationType) -> Result<i64, AppError> {
    // Đặc tả 30/11 §4.2 dành riêng họ 17 cho hiển thị và tra cứu.
    const OTHER_FAMILY: i64 = 17;
    let family_no = request
        .family_no
        .ok_or_else(|| invalid_fields([("family_no", "required")]))?;
    if !family_numbers()?.contains(&family_no) {
        return Err(invalid_fields([("family_no", "invalid")]));
    }
    if family_no == OTHER_FAMILY {
        let fields: Vec<_> = [
            ("half_edge", request.half_edge),
            ("must_coexist", request.must_coexist),
            ("acyclic", request.acyclic),
            ("transitive", request.transitive),
            ("min_age_gap", request.min_age_gap.is_some()),
        ]
        .into_iter()
        .filter_map(|(field, set)| set.then_some((field, "invalid")))
        .collect();
        if !fields.is_empty() {
            return Err(invalid_fields(fields));
        }
    }
    Ok(family_no)
}

fn family_numbers() -> Result<&'static [i64], AppError> {
    const CATALOG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    ));
    static FAMILIES: OnceLock<Result<Vec<i64>, AppError>> = OnceLock::new();
    FAMILIES
        .get_or_init(|| {
            let catalog: toml::Table = toml::from_str(CATALOG)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            let families: Option<Vec<i64>> = catalog
                .get("m03")
                .and_then(|section| section.get("relation"))
                .and_then(|section| section.get("family_no"))
                .and_then(toml::Value::as_array)
                .and_then(|values| values.iter().map(toml::Value::as_integer).collect());
            families.filter(|values| !values.is_empty()).ok_or_else(|| {
                AppError::new("internal.bug").with_detail("Invalid m03.relation.family_no catalog")
            })
        })
        .as_deref()
        .map_err(Clone::clone)
}

fn invalid_fields<'a>(fields: impl IntoIterator<Item = (&'a str, &'a str)>) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(
        fields
            .into_iter()
            .map(|(field, reason)| FieldError {
                field: field.into(),
                reason_key: reason.into(),
            })
            .collect(),
    );
    error
}

#[cfg(test)]
mod tests;
