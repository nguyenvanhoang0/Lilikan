//! Khởi tạo danh mục Wiki trong phạm vi đã do N2 tạo.

use std::{collections::BTreeMap, sync::OnceLock};

use rusqlite::params;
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
const DEFAULT_DEFINITIONS: &[(&str, NewDefinition<'_>)] = &[(
    "overview",
    NewDefinition {
        code: "role",
        name: "Vai trong dàn",
        kind: ValueKind::Text,
        unit: None,
        time_varying: false,
        sort: 0,
    },
)];

pub(super) fn default_section(code: &str) -> Option<&'static str> {
    DEFAULT_DEFINITIONS
        .iter()
        .find_map(|(section, definition)| (definition.code == code).then_some(*section))
}

#[derive(Deserialize)]
struct CatalogSource {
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

struct SectionSeed {
    code: String,
    name: String,
    applies_to_json: String,
    feature: Option<String>,
}

fn parse_sections() -> Result<Vec<SectionSeed>, AppError> {
    let source: CatalogSource = toml::from_str(CATALOG)
        .map_err(|err| AppError::new("internal.bug").with_detail(err.to_string()))?;
    let mut sections: Vec<_> = source.wiki_section.into_iter().collect();
    sections.sort_by_key(|(_, section)| section.span().start);
    sections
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
        .collect()
}

/// Nạp mặc định vào phạm vi Thư viện hoặc Truyện đã có, gồm cả phạm vi của kho nâng từ 0001.
/// Lượt sau chỉ bù hàng thiếu, giữ tên, ID và cờ ẩn hiện hành. Trả `notfound.object`
/// nếu phạm vi chưa có, hoặc `vault.read_only` nếu kho không ghi được.
pub fn initialize_scope(vault: &Vault, scope_id: Uuid, now: UtcMs) -> Result<(), AppError> {
    static SECTIONS: OnceLock<Result<Vec<SectionSeed>, AppError>> = OnceLock::new();
    let sections = SECTIONS
        .get_or_init(parse_sections)
        .as_ref()
        .map_err(Clone::clone)?;
    vault.write(DbFile::Workspace, |tx| {
        require_scope(tx, scope_id)?;
        for (_, definition) in DEFAULT_DEFINITIONS {
            insert_definition(tx, scope_id, definition, true, now)?;
        }
        let mut stmt = tx.prepare(
            "INSERT INTO wiki_section_catalog (scope_id, section_code, name, applies_to, feature_key, builtin, sort)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6) ON CONFLICT (scope_id, section_code) DO NOTHING",
        )?;
        for (sort, section) in (0_i64..).zip(sections) {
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
