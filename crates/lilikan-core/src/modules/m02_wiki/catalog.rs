//! Khởi tạo danh mục Wiki trong phạm vi đã do N2 tạo.

use std::{collections::BTreeMap, sync::OnceLock};

use rusqlite::{Connection, Transaction, params};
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

fn default_sections() -> Result<&'static [SectionSeed], AppError> {
    static SECTIONS: OnceLock<Result<Vec<SectionSeed>, AppError>> = OnceLock::new();
    SECTIONS
        .get_or_init(parse_sections)
        .as_deref()
        .map_err(Clone::clone)
}

/// Nạp mặc định vào phạm vi Thư viện hoặc Truyện đã có, gồm cả phạm vi của kho nâng từ 0001.
/// Lượt sau chỉ bù hàng thiếu, giữ tên, ID và cờ ẩn hiện hành. Trả `notfound.object`
/// nếu phạm vi chưa có, hoặc `vault.read_only` nếu kho không ghi được.
pub fn initialize_scope(vault: &Vault, scope_id: Uuid, now: UtcMs) -> Result<(), AppError> {
    let sections = default_sections()?;
    vault.write(DbFile::Workspace, |tx| {
        require_scope(tx, scope_id)?;
        insert_defaults(tx, scope_id, sections, now)
    })
}

/// Bù mặc định cho mọi phạm vi Thư viện và Truyện còn thiếu, kể cả Truyện đang Lưu trữ, trong một
/// giao dịch. Trả số phạm vi đã bù. Kho đã đủ thì chỉ đọc, không mở lượt ghi; kho chỉ đọc trả 0
/// trước khi đọc, vì kho cũ mở chỉ đọc có thể chưa có bảng định nghĩa trường.
pub fn initialize_missing_scopes(vault: &Vault, now: UtcMs) -> Result<usize, AppError> {
    if vault.is_read_only() {
        return Ok(0);
    }
    let sections = default_sections()?;
    let scopes = vault.read(DbFile::Workspace, |conn| missing_scopes(conn, sections))?;
    if scopes.is_empty() {
        return Ok(0);
    }
    vault.write(DbFile::Workspace, |tx| {
        for scope_id in &scopes {
            insert_defaults(tx, *scope_id, sections, now)?;
        }
        Ok(scopes.len())
    })
}

/// Phạm vi thiếu ít nhất một mã mặc định. Chỉ so mã, nên trường tác giả tạo trùng mã và trường
/// có sẵn đã đổi tên, đổi kiểu hoặc ẩn không tính là thiếu. Bỏ qua Truyện đã xóa vĩnh viễn.
fn missing_scopes(conn: &Connection, sections: &[SectionSeed]) -> Result<Vec<Uuid>, AppError> {
    let definition_codes: Vec<_> = DEFAULT_DEFINITIONS
        .iter()
        .map(|(_, definition)| definition.code)
        .collect();
    let section_codes: Vec<_> = sections
        .iter()
        .map(|section| section.code.as_str())
        .collect();
    let mut stmt = conn.prepare(
        "SELECT s.scope_id FROM scopes AS s JOIN objects AS o ON o.object_id = s.scope_id
         WHERE o.lifecycle <> 'purged_stub'
           AND (EXISTS (SELECT 1 FROM json_each(?1) AS code WHERE NOT EXISTS (
                  SELECT 1 FROM wiki_attribute_defs AS d
                  WHERE d.scope_id = s.scope_id AND d.attribute_code = code.value))
             OR EXISTS (SELECT 1 FROM json_each(?2) AS code WHERE NOT EXISTS (
                  SELECT 1 FROM wiki_section_catalog AS c
                  WHERE c.scope_id = s.scope_id AND c.section_code = code.value)))",
    )?;
    let rows = stmt.query_map(
        params![
            serde_json::json!(definition_codes).to_string(),
            serde_json::json!(section_codes).to_string()
        ],
        |row| row.get(0).map(Uuid::from_bytes),
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn insert_defaults(
    tx: &Transaction<'_>,
    scope_id: Uuid,
    sections: &[SectionSeed],
    now: UtcMs,
) -> Result<(), AppError> {
    for (_, definition) in DEFAULT_DEFINITIONS {
        insert_definition(tx, scope_id, definition, true, now)?;
    }
    let mut stmt = tx.prepare_cached(
        "INSERT INTO wiki_section_catalog (scope_id, section_code, name, applies_to, feature_key, builtin, sort)
         VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6) ON CONFLICT (scope_id, section_code) DO NOTHING",
    )?;
    for (sort, section) in (0_i64..).zip(sections) {
        stmt.execute(params![
            scope_id.as_bytes(),
            section.code,
            section.name,
            section.applies_to_json,
            section.feature,
            sort
        ])?;
    }
    Ok(())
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
