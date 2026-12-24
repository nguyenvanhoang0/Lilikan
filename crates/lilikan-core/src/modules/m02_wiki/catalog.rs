//! Khởi tạo danh mục Wiki trong phạm vi đã do N2 tạo.

use std::{collections::BTreeMap, sync::OnceLock};

use rusqlite::{Connection, params};
use serde::Deserialize;
use uuid::Uuid;

use super::{
    definition::{NewDefinition, ValueKind, insert_definition},
    require_scope,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::storage::{DbFile, Vault},
};

const CATALOG: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
));

// Danh sách v0 do M2 sở hữu. TL đã chốt role để kho 0001 đọc lại được giá trị hiện có.
const DEFAULT_DEFINITIONS: &[(&str, NewDefinition<'_>)] = &[
    (
        "overview",
        NewDefinition {
            code: "role",
            name: "Vai trong dàn",
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 0,
        },
    ),
    (
        "overview",
        NewDefinition {
            code: "gender",
            name: "Giới tính",
            kind: ValueKind::Option,
            unit: None,
            time_varying: false,
            sort: 1,
        },
    ),
];

pub(super) fn default_section(code: &str) -> Option<&'static str> {
    DEFAULT_DEFINITIONS
        .iter()
        .find_map(|(section, definition)| (definition.code == code).then_some(*section))
}

#[derive(Deserialize)]
struct CatalogSource {
    m02: WikiCatalog,
    wiki_section: BTreeMap<String, toml::Spanned<SectionSource>>,
}

#[derive(Deserialize)]
struct SectionSource {
    #[serde(rename = "ten")]
    name: String,
    #[serde(rename = "ap_dung")]
    applies_to: Vec<String>,
    feature: Option<String>,
}

#[derive(Deserialize)]
struct WikiCatalog {
    attribute: AttributeCatalog,
}
#[derive(Deserialize)]
struct AttributeCatalog {
    gender_code: [String; 3],
}

struct Defaults {
    sections: Vec<SectionSeed>,
    gender_codes: [String; 3],
}

struct SectionSeed {
    code: String,
    name: String,
    applies_to_json: String,
    feature: Option<String>,
}

fn defaults() -> Result<&'static Defaults, AppError> {
    static DEFAULTS: OnceLock<Result<Defaults, AppError>> = OnceLock::new();
    DEFAULTS
        .get_or_init(parse_defaults)
        .as_ref()
        .map_err(Clone::clone)
}

fn parse_defaults() -> Result<Defaults, AppError> {
    let source: CatalogSource = toml::from_str(CATALOG)
        .map_err(|err| AppError::new("internal.bug").with_detail(err.to_string()))?;
    let mut sections: Vec<_> = source.wiki_section.into_iter().collect();
    sections.sort_by_key(|(_, section)| section.span().start);
    let sections = sections
        .into_iter()
        .map(|(code, section)| {
            let source = section.into_inner();
            Ok(SectionSeed {
                code,
                name: source.name,
                applies_to_json: serde_json::to_string(&source.applies_to)
                    .map_err(|err| AppError::new("internal.bug").with_detail(err.to_string()))?,
                feature: source.feature,
            })
        })
        .collect::<Result<_, AppError>>()?;
    Ok(Defaults {
        sections,
        gender_codes: source.m02.attribute.gender_code,
    })
}

/// Nạp mặc định vào phạm vi Thư viện hoặc Truyện đã có, gồm cả phạm vi của kho nâng từ 0001.
/// Lượt sau chỉ bù hàng thiếu, giữ tên, ID và cờ ẩn hiện hành. Trả `notfound.object`
/// nếu phạm vi chưa có, hoặc `vault.read_only` nếu kho không ghi được.
pub fn initialize_scope(vault: &Vault, scope_id: Uuid, now: UtcMs) -> Result<(), AppError> {
    let defaults = defaults()?;
    vault.write(DbFile::Workspace, |tx| {
        require_scope(tx, scope_id)?;
        for (_, definition) in DEFAULT_DEFINITIONS {
            insert_definition(tx, scope_id, definition, true, now)?;
        }
        // P-B91 chỉ bù lựa chọn cho trường mặc định còn đúng kiểu.
        for (sort,(name,code)) in (0_i64..).zip(["Nam","Nữ","Khác"].into_iter().zip(&defaults.gender_codes)){
            tx.execute("INSERT INTO wiki_attribute_options(option_id,scope_id,attribute_code,name,sort,builtin,builtin_code)
              SELECT ?1,scope_id,attribute_code,?3,?4,1,?5 FROM wiki_attribute_defs
              WHERE scope_id=?2 AND attribute_code='gender' AND builtin=1 AND value_kind='option'
              ON CONFLICT(scope_id,attribute_code,builtin_code) WHERE builtin_code IS NOT NULL DO NOTHING",
              params![Uuid::new_v4().as_bytes(),scope_id.as_bytes(),name,sort,code])?;
        }
        let mut stmt = tx.prepare(
            "INSERT INTO wiki_section_catalog (scope_id, section_code, name, applies_to, feature_key, builtin, sort)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6) ON CONFLICT (scope_id, section_code) DO NOTHING",
        )?;
        for (sort, section) in (0_i64..).zip(&defaults.sections) {
            stmt.execute(params![scope_id.as_bytes(), section.code, section.name, section.applies_to_json, section.feature, sort])?;
        }
        Ok(())
    })
}

pub(super) fn is_builtin_type(code: &str) -> Result<bool, AppError> {
    #[derive(Deserialize)]
    struct Types {
        wiki_type: BTreeMap<String, String>,
    }
    static TYPES: OnceLock<Result<Types, AppError>> = OnceLock::new();
    let types = TYPES
        .get_or_init(|| {
            toml::from_str(CATALOG)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)?;
    Ok(types.wiki_type.contains_key(code))
}

/// Giới tính theo mã mặc định trong danh mục M2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    /// Nam.
    Male,
    /// Nữ.
    Female,
    /// Khác.
    Other,
}

/// Đọc theo chuyển hướng gộp. Trả None nếu không xác định được một mã duy nhất,
/// kể cả khi không đọc được dữ liệu.
pub fn profile_gender(conn: &Connection, profile_id: Uuid) -> Option<Gender> {
    let id = super::lifecycle::resolve_profile_in(conn, profile_id).ok()?;
    let code=conn.query_row("SELECT CASE WHEN count(DISTINCT op.builtin_code)=1
 AND count(*)=count(op.builtin_code) THEN min(op.builtin_code) END
 FROM wiki_attributes a JOIN objects o ON o.object_id=a.profile_id
 JOIN wiki_attribute_defs d ON d.scope_id=o.owner_scope_id AND d.attribute_code=a.attribute_code
 LEFT JOIN wiki_attribute_options op ON op.scope_id=d.scope_id AND op.attribute_code=d.attribute_code
 AND op.option_id=unhex(replace(json_extract(a.value,'$'),'-',''))
 WHERE a.profile_id=?1 AND a.attribute_code='gender' AND d.builtin=1 AND d.value_kind='option'",
 [id.as_bytes()],|r|r.get::<_,Option<String>>(0)).ok()??;
    defaults()
        .ok()?
        .gender_codes
        .iter()
        .zip([Gender::Male, Gender::Female, Gender::Other])
        .find_map(|(key, gender)| (key == &code).then_some(gender))
}
