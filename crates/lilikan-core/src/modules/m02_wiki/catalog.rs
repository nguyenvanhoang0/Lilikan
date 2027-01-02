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
    common::{
        UtcMs,
        core_text::{Text, TextLanguage, by_code, core_text},
        error::AppError,
    },
    contracts::templates::{TemplateHook, template_language},
    foundation::n1_vault::storage::{DbFile, Vault},
};

const CATALOG: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
));

/// Trường tạo sẵn ở mọi phạm vi. Tên theo mã ở `core_text.toml`.
struct DefaultField {
    section: &'static str,
    code: &'static str,
    kind: ValueKind,
}

// Danh sách v0 do M2 sở hữu. TL đã chốt role để kho 0001 đọc lại được giá trị hiện có.
const DEFAULT_FIELDS: [DefaultField; 2] = [
    DefaultField {
        section: "overview",
        code: "role",
        kind: ValueKind::Text,
    },
    DefaultField {
        section: "overview",
        code: "gender",
        kind: ValueKind::Option,
    },
];

/// Mục của trường có sẵn: trường mặc định, rồi trường tạo từ gợi ý.
pub(super) fn builtin_section(code: &str) -> Option<&'static str> {
    DEFAULT_FIELDS
        .iter()
        .find_map(|field| (field.code == code).then_some(field.section))
        .or_else(|| {
            field_suggestions()
                .ok()?
                .iter()
                .find_map(|field| (field.code == code).then_some(field.section_code.as_str()))
        })
}

/// Trường gợi ý của danh mục. Tách khỏi `DEFAULT_FIELDS` vì chỉ ghi vào kho khi tác giả chọn.
pub(super) struct FieldSuggestion {
    pub code: String,
    /// Tên theo ngôn ngữ của Truyện.
    pub name: &'static Text,
    pub section_code: String,
    /// Tính năng của mục, tắt thì không gợi ý.
    pub feature: Option<String>,
    /// Trường tạo từ gợi ý này bật sẵn «Nhiều điều cùng lúc».
    pub many: bool,
}

/// Mọi trường gợi ý, theo thứ tự trong `[wiki_field_suggestion]`.
pub(super) fn field_suggestions() -> Result<&'static [FieldSuggestion], AppError> {
    #[derive(Deserialize)]
    struct Field {
        #[serde(rename = "muc")]
        section: String,
        #[serde(rename = "nhieu_dieu", default)]
        many: bool,
    }
    #[derive(Deserialize)]
    struct Source {
        wiki_section: BTreeMap<String, SectionSource>,
        wiki_field_suggestion: BTreeMap<String, toml::Spanned<Field>>,
    }
    static FIELDS: OnceLock<Result<Vec<FieldSuggestion>, AppError>> = OnceLock::new();
    FIELDS
        .get_or_init(|| {
            let source: Source = toml::from_str(CATALOG)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            let mut fields: Vec<_> = source.wiki_field_suggestion.into_iter().collect();
            fields.sort_by_key(|(_, field)| field.span().start);
            let names = &core_text()?.wiki_field;
            fields
                .into_iter()
                .map(|(code, field)| {
                    let field = field.into_inner();
                    let section = source.wiki_section.get(&field.section);
                    Ok(FieldSuggestion {
                        name: by_code(names, &code)?,
                        code,
                        feature: section.and_then(|section| section.feature.clone()),
                        section_code: field.section,
                        many: field.many,
                    })
                })
                .collect()
        })
        .as_ref()
        .map(Vec::as_slice)
        .map_err(Clone::clone)
}

#[derive(Deserialize)]
struct CatalogSource {
    m02: WikiCatalog,
    wiki_section: BTreeMap<String, toml::Spanned<SectionSource>>,
}

#[derive(Deserialize)]
struct SectionSource {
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
    name: &'static Text,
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
    let names = &core_text()?.wiki_section;
    let sections = sections
        .into_iter()
        .map(|(code, section)| {
            let source = section.into_inner();
            Ok(SectionSeed {
                name: by_code(names, &code)?,
                code,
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
        insert_defaults(tx, scope_id, defaults, now)
    })
}

/// Bù mặc định cho mọi phạm vi Thư viện và Truyện còn thiếu, kể cả Truyện đang Lưu trữ, trong một
/// giao dịch. Trả số phạm vi đã bù. Kho đã đủ thì chỉ đọc, không mở lượt ghi; kho chỉ đọc trả 0
/// trước khi đọc, vì kho cũ mở chỉ đọc có thể chưa có bảng định nghĩa trường.
pub fn initialize_missing_scopes(vault: &Vault, now: UtcMs) -> Result<usize, AppError> {
    if vault.is_read_only() {
        return Ok(0);
    }
    let defaults = defaults()?;
    let scopes = vault.read(DbFile::Workspace, |conn| missing_scopes(conn, defaults))?;
    if scopes.is_empty() {
        return Ok(0);
    }
    vault.write(DbFile::Workspace, |tx| {
        for scope_id in &scopes {
            insert_defaults(tx, *scope_id, defaults, now)?;
        }
        Ok(scopes.len())
    })
}

/// Phạm vi thiếu ít nhất một mã mặc định. Chỉ so mã, nên trường tác giả tạo trùng mã và trường
/// có sẵn đã đổi tên, đổi kiểu hoặc ẩn không tính là thiếu. Lựa chọn Giới tính chỉ xét khi trường
/// còn là mặc định và còn kiểu lựa chọn. Bỏ qua Truyện đã xóa vĩnh viễn.
fn missing_scopes(conn: &Connection, defaults: &Defaults) -> Result<Vec<Uuid>, AppError> {
    let definition_codes = DEFAULT_FIELDS.map(|field| field.code);
    let section_codes: Vec<_> = defaults
        .sections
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
                  WHERE c.scope_id = s.scope_id AND c.section_code = code.value))
             OR EXISTS (SELECT 1 FROM wiki_attribute_defs AS d JOIN json_each(?3) AS code
                  WHERE d.scope_id = s.scope_id AND d.attribute_code = 'gender'
                    AND d.builtin = 1 AND d.value_kind = 'option' AND NOT EXISTS (
                      SELECT 1 FROM wiki_attribute_options AS op
                      WHERE op.scope_id = d.scope_id AND op.attribute_code = d.attribute_code
                        AND op.builtin_code = code.value)))",
    )?;
    let rows = stmt.query_map(
        params![
            serde_json::json!(definition_codes).to_string(),
            serde_json::json!(section_codes).to_string(),
            serde_json::json!(defaults.gender_codes).to_string()
        ],
        |row| row.get(0).map(Uuid::from_bytes),
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn insert_defaults(
    tx: &Transaction<'_>,
    scope_id: Uuid,
    defaults: &Defaults,
    now: UtcMs,
) -> Result<(), AppError> {
    let text = core_text()?;
    let language = template_language(tx, scope_id)?;
    for (sort, field) in (0_i64..).zip(DEFAULT_FIELDS) {
        let definition = NewDefinition {
            code: field.code,
            name: by_code(&text.wiki_field, field.code)?.get(language),
            kind: field.kind,
            unit: None,
            time_varying: false,
            sort,
        };
        insert_definition(tx, scope_id, &definition, true, now)?;
    }
    // Chỉ bù lựa chọn cho trường mặc định còn đúng kiểu.
    for (sort, code) in (0_i64..).zip(&defaults.gender_codes) {
        let name = by_code(&text.gender_option, code)?.get(language);
        tx.execute(
            "INSERT INTO wiki_attribute_options (option_id, scope_id, attribute_code, name, sort, builtin, builtin_code)
             SELECT ?1, scope_id, attribute_code, ?3, ?4, 1, ?5 FROM wiki_attribute_defs
             WHERE scope_id = ?2 AND attribute_code = 'gender' AND builtin = 1 AND value_kind = 'option'
             ON CONFLICT (scope_id, attribute_code, builtin_code) WHERE builtin_code IS NOT NULL DO NOTHING",
            params![Uuid::new_v4().as_bytes(), scope_id.as_bytes(), name, sort, code],
        )?;
    }
    let mut stmt = tx.prepare_cached(
        "INSERT INTO wiki_section_catalog (scope_id, section_code, name, applies_to, feature_key, builtin, sort)
         VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6) ON CONFLICT (scope_id, section_code) DO NOTHING",
    )?;
    for (sort, section) in (0_i64..).zip(&defaults.sections) {
        stmt.execute(params![
            scope_id.as_bytes(),
            section.code,
            section.name.get(language),
            section.applies_to_json,
            section.feature,
            sort
        ])?;
    }
    Ok(())
}

/// Trường, lựa chọn và mục có sẵn của Wiki.
pub struct WikiTemplates;

impl TemplateHook for WikiTemplates {
    fn translate(
        &self,
        tx: &Transaction<'_>,
        scope_id: Uuid,
        language: TextLanguage,
    ) -> Result<(), AppError> {
        let text = core_text()?;
        for (table, sql) in [
            (
                &text.wiki_field,
                // Tác giả đã có trường riêng trùng tên mới thì giữ tên cũ.
                "UPDATE wiki_attribute_defs AS own SET name = ?3
                 WHERE scope_id = ?1 AND attribute_code = ?2 AND builtin = 1 AND name = ?4
                   AND NOT EXISTS (SELECT 1 FROM wiki_attribute_defs AS other
                     WHERE other.scope_id = own.scope_id AND other.attribute_code <> own.attribute_code
                       AND lower(other.name) = lower(?3))",
            ),
            (
                &text.gender_option,
                "UPDATE wiki_attribute_options SET name = ?3
                 WHERE scope_id = ?1 AND builtin_code = ?2 AND attribute_code = 'gender' AND name = ?4",
            ),
            (
                &text.wiki_section,
                "UPDATE wiki_section_catalog SET name = ?3
                 WHERE scope_id = ?1 AND section_code = ?2 AND builtin = 1 AND name = ?4",
            ),
        ] {
            let mut stmt = tx.prepare(sql)?;
            for (code, name) in table {
                let (new, old) = (name.get(language), name.get(language.other()));
                stmt.execute(params![scope_id.as_bytes(), code, new, old])?;
            }
        }
        Ok(())
    }
}

/// Mã và tên các loại có sẵn, theo thứ tự trong `[wiki_type]`.
pub(super) fn builtin_types() -> Result<&'static [(String, &'static Text)], AppError> {
    #[derive(Deserialize)]
    struct Source {
        wiki_type: BTreeMap<String, toml::Spanned<String>>,
    }
    static TYPES: OnceLock<Result<Vec<(String, &'static Text)>, AppError>> = OnceLock::new();
    TYPES
        .get_or_init(|| {
            let source: Source = toml::from_str(CATALOG)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            let mut types: Vec<_> = source.wiki_type.into_iter().collect();
            types.sort_by_key(|(_, name)| name.span().start);
            let names = &core_text()?.wiki_type;
            types
                .into_iter()
                .map(|(code, _)| {
                    let name = by_code(names, &code)?;
                    Ok((code, name))
                })
                .collect()
        })
        .as_ref()
        .map(Vec::as_slice)
        .map_err(Clone::clone)
}

pub(super) fn is_builtin_type(code: &str) -> Result<bool, AppError> {
    Ok(builtin_types()?.iter().any(|(builtin, _)| builtin == code))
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
    gender_from_code(&code)
}

pub(super) fn gender_from_code(code: &str) -> Option<Gender> {
    defaults()
        .ok()?
        .gender_codes
        .iter()
        .zip([Gender::Male, Gender::Female, Gender::Other])
        .find_map(|(key, gender)| (key == code).then_some(gender))
}
