//! M3 · Quan hệ và thế giới. Sở hữu các bảng rel_.

use std::sync::OnceLock;

use rusqlite::params;
use uuid::Uuid;

use crate::common::{
    UtcMs,
    error::{AppError, FieldError},
    id::OpId,
};
use crate::foundation::n1_vault::{
    object_registry::create_object,
    storage::{DbFile, Vault},
};

/// Đầu vào tạo loại quan hệ tự đặt trong một phạm vi.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateRelationType {
    pub scope_id: Uuid,
    pub family_no: Option<i64>,
    pub name: String,
    pub from_types: Vec<String>,
    pub to_types: Vec<String>,
    pub half_edge: bool,
    pub directed: bool,
    pub inverse_name: Option<String>,
    pub max_count: Option<i64>,
    pub max_side: Option<String>,
    pub variants: Option<Vec<String>>,
    pub important: bool,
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
    create_relation_type_as(vault, OpId::new(), request, now)
}

/// Như `create_relation_type`, ID loại là `op_id`. Gửi lại cùng dữ liệu trả ID cũ,
/// khác dữ liệu trả `conflict.state`.
pub fn create_relation_type_as(
    vault: &Vault,
    op_id: OpId,
    request: CreateRelationType,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let family_no = validate_family(&request)?;
    if !request.directed && request.half_edge {
        return Err(invalid_fields([("half_edge", "invalid")]));
    }
    if request.max_count.is_some_and(|n| n < 1) {
        return Err(invalid_fields([("max_count", "invalid")]));
    }
    if request.directed && request.max_count.is_some() && request.max_side.is_none() {
        return Err(invalid_fields([("max_side", "required")]));
    }
    if !matches!(
        request.max_side.as_deref(),
        None | Some("source" | "target")
    ) {
        return Err(invalid_fields([("max_side", "invalid")]));
    }
    vault.write(DbFile::Workspace, |tx| {
        // P-M03 vẫn cho phép tạo loại tự đặt ở Thư viện.
        if tx
            .prepare("SELECT 1 FROM stories WHERE story_id=?1")?
            .exists([request.scope_id.as_bytes()])?
        {
            require_features(tx, request.scope_id)?;
            if let Some(id) = created_type(tx, op_id, &request)? {
                return Ok(id);
            }
            catalog::seed(tx, request.scope_id, now)?;
        } else if let Some(id) = created_type(tx, op_id, &request)? {
            return Ok(id);
        }
        insert_type(tx, op_id.0, &request, family_no, None, now)
    })
}

/// Loại đã tạo ở lượt trước với cùng mã. Mã đang thuộc thứ khác hoặc dữ liệu khác trả
/// `conflict.state`.
fn created_type(
    tx: &rusqlite::Transaction,
    op_id: OpId,
    request: &CreateRelationType,
) -> Result<Option<Uuid>, AppError> {
    if !tx
        .prepare("SELECT 1 FROM objects WHERE object_id=?1")?
        .exists([op_id.0.as_bytes()])?
    {
        return Ok(None);
    }
    let found = direct::lists::types_by_ids(tx, &[op_id.0])?;
    match found.get(&op_id.0) {
        Some(row) if row.spec == *request => Ok(Some(row.id)),
        _ => Err(AppError::new("conflict.state")),
    }
}

/// Bật ghi M3 khi Truyện cho phép cả Wiki và Quan hệ.
fn require_features(tx: &rusqlite::Transaction, scope: Uuid) -> Result<bool, AppError> {
    use crate::{
        common::id::StoryId,
        foundation::n6_framework::configuration::{ScopeTarget, read_scope_features},
    };
    let features = read_scope_features(tx, ScopeTarget::Story(StoryId(scope)))?;
    let on = |key: &str| features.get(key).is_some_and(|f| f.value);
    for key in ["wiki.prof", "wiki.rel"] {
        if !on(key) {
            return Err(AppError::new("module.off").with_detail(key));
        }
    }
    Ok(on("tl.world"))
}

/// Gieo mẫu còn thiếu của Truyện, trả module.off nếu tính năng tắt.
pub fn seed_types(vault: &Vault, scope: Uuid, now: UtcMs) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_features(tx, scope)?;
        catalog::seed(tx, scope, now)
    })
}

fn insert_type(
    tx: &rusqlite::Transaction,
    type_id: Uuid,
    request: &CreateRelationType,
    family_no: i64,
    code: Option<&str>,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let json = |v: &Vec<String>| {
        serde_json::to_string(v)
            .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))
    };
    create_object(tx, type_id, "rel_type", Some(request.scope_id), now)?;
    tx.execute(
        "INSERT INTO rel_types(type_id, scope_id, family_no, name, from_types,
            to_types, half_edge, must_coexist, acyclic, transitive, min_age_gap,
            created_utc_ms, inverse_name, directed, max_count, max_side, variants,
            important, builtin, builtin_code)     VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
            ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
        params![
            type_id.as_bytes(),
            request.scope_id.as_bytes(),
            family_no,
            request.name,
            json(&request.from_types)?,
            json(&request.to_types)?,
            request.half_edge,
            request.must_coexist,
            request.acyclic,
            request.transitive,
            request.min_age_gap,
            now,
            request.inverse_name,
            request.directed,
            request.max_count,
            request.max_side,
            request.variants.as_ref().map(json).transpose()?,
            request.important,
            code.is_some(),
            code
        ],
    )?;
    Ok(type_id)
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

/// Các tập mã của `[m03.relation]` trong danh mục.
struct RelationCodes {
    family_no: Vec<i64>,
    end_reason: Vec<String>,
}

fn relation_codes() -> Result<&'static RelationCodes, AppError> {
    const CATALOG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    ));
    static CODES: OnceLock<Result<RelationCodes, AppError>> = OnceLock::new();
    CODES
        .get_or_init(|| {
            let catalog: toml::Table = toml::from_str(CATALOG)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            let list = |key: &str| {
                catalog
                    .get("m03")
                    .and_then(|section| section.get("relation"))
                    .and_then(|section| section.get(key))
                    .and_then(toml::Value::as_array)
                    .filter(|values| !values.is_empty())
            };
            let codes = || {
                let text = |value: &toml::Value| value.as_str().map(str::to_owned);
                Some(RelationCodes {
                    family_no: list("family_no")?
                        .iter()
                        .map(toml::Value::as_integer)
                        .collect::<Option<_>>()?,
                    end_reason: list("end_reason")?
                        .iter()
                        .map(text)
                        .collect::<Option<_>>()?,
                })
            };
            codes().ok_or_else(|| {
                AppError::new("internal.bug").with_detail("Invalid m03.relation catalog")
            })
        })
        .as_ref()
        .map_err(Clone::clone)
}

fn family_numbers() -> Result<&'static [i64], AppError> {
    Ok(&relation_codes()?.family_no)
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

mod catalog;
pub mod commands;
mod direct;
mod package;
#[cfg(test)]
mod tests;
pub use direct::*;
pub use package::RelationPackageCodec;
mod ranks;
pub use ranks::*;
mod skills;
pub use skills::*;
mod text_move;
pub use text_move::RelationTextMove;
