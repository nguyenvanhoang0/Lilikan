//! Mục theo hồ sơ và gợi ý theo danh mục. Mục con giữ mã khi đổi cha hoặc cờ ẩn.

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{
    available_wiki_features, definition::require_changed, invalid, profile_scope,
    require_wiki_enabled,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Mục lưu trong danh mục, phù hợp với nhãn của hồ sơ và tính năng bật.
#[derive(Debug, Eq, PartialEq)]
pub struct SectionSuggestion {
    pub code: String,
    pub name: String,
}

/// Mục đã thêm vào hồ sơ. Cờ ẩn và thu gọn giữ độc lập.
#[derive(Debug, Eq, PartialEq)]
pub struct ProfileSection {
    pub code: String,
    pub name: Option<String>,
    pub parent_code: Option<String>,
    pub position: i64,
    pub collapsed: bool,
    pub hidden: bool,
}

/// Gợi ý mỗi mục đúng một lần nếu khớp ít nhất một nhãn hay dùng chung.
/// Wiki tắt trả `module.off`; hồ sơ hoặc phạm vi thiếu trả `notfound.object`.
pub fn suggest_sections(
    vault: &Vault,
    profile_id: Uuid,
) -> Result<Vec<SectionSuggestion>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_suggestions(conn, profile_scope(conn, profile_id)?, profile_id)
    })
}

/// Như `suggest_sections`, trên ảnh chụp do bên gọi giữ.
pub(super) fn read_suggestions(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
) -> Result<Vec<SectionSuggestion>, AppError> {
    let features = available_wiki_features(conn, scope_id)?;
    let enabled = |feature: &str| features.get(feature).is_some_and(|status| status.value);
    let mut stmt = conn.prepare(
        "SELECT section_code, name, feature_key FROM wiki_section_catalog AS s
         WHERE scope_id = ?1 AND EXISTS (
            SELECT 1 FROM json_each(s.applies_to) AS t WHERE t.value = '*' OR EXISTS (
                SELECT 1 FROM wiki_profile_types AS p WHERE p.profile_id = ?2 AND p.type_code = t.value
            )
         ) ORDER BY sort, section_code",
    )?;
    let rows = stmt.query_map(params![scope_id.as_bytes(), profile_id.as_bytes()], |row| {
        Ok((
            SectionSuggestion {
                code: row.get(0)?,
                name: row.get(1)?,
            },
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut suggestions = Vec::new();
    for row in rows {
        let (section, feature) = row?;
        if feature.as_deref().is_none_or(enabled) {
            suggestions.push(section);
        }
    }
    Ok(suggestions)
}

/// Thêm mục gốc có trong danh mục của phạm vi. Mã không có trả `input.invalid`;
/// hồ sơ thiếu trả `notfound.object`. Lặp lại giữ mục hiện có.
/// Khi Wiki tắt trả `module.off`.
pub fn add_catalog_section(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    position: i64,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope_id = profile_scope(tx, profile_id)?;
        require_wiki_enabled(tx, scope_id)?;
        if !tx
            .prepare(
                "SELECT 1 FROM wiki_section_catalog WHERE scope_id = ?1 AND section_code = ?2",
            )?
            .exists(params![scope_id.as_bytes(), code])?
        {
            return Err(invalid("section_code"));
        }
        tx.execute(
            "INSERT INTO wiki_sections (profile_id, section_code, position) VALUES (?1, ?2, ?3)
             ON CONFLICT (profile_id, section_code) DO NOTHING",
            params![profile_id.as_bytes(), code, position],
        )?;
        Ok(())
    })
}

/// Tạo mục con riêng dưới mục gốc của cùng hồ sơ. Cha sai trả `input.invalid`;
/// trùng mã trả `conflict.state` và giữ mục có trước.
/// Khi Wiki tắt trả `module.off`.
pub fn create_subsection(
    vault: &Vault,
    profile_id: Uuid,
    parent_code: &str,
    name: &str,
    position: i64,
) -> Result<String, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope_id = profile_scope(tx, profile_id)?;
        require_wiki_enabled(tx, scope_id)?;
        require_parent(tx, profile_id, parent_code)?;
        let hex = Uuid::new_v4().simple().to_string();
        let code = format!("u_{}", &hex[..12]);
        if tx.prepare("SELECT 1 FROM wiki_section_catalog WHERE scope_id = ?1 AND section_code = ?2")?
            .exists(params![scope_id.as_bytes(), code])? {
            return Err(AppError::new("conflict.state").with_detail("Subsection code is reserved"));
        }
        let inserted = tx.execute(
            "INSERT INTO wiki_sections (profile_id, section_code, name, parent_section_code, position)
             VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT (profile_id, section_code) DO NOTHING",
            params![profile_id.as_bytes(), code, name, parent_code, position],
        )?;
        if inserted == 0 {
            return Err(AppError::new("conflict.state").with_detail("Subsection code is already in use"));
        }
        Ok(code)
    })
}

fn require_parent(conn: &Connection, profile_id: Uuid, code: &str) -> Result<(), AppError> {
    let valid = conn.prepare(
        "SELECT 1 FROM wiki_sections WHERE profile_id = ?1 AND section_code = ?2 AND parent_section_code IS NULL",
    )?.exists(params![profile_id.as_bytes(), code])?;
    if !valid {
        return Err(invalid("parent_section_code"));
    }
    Ok(())
}

/// Dời mục con, giữ nguyên mã, giá trị và trạng thái thu gọn/ẩn.
/// Trả `input.invalid` nếu cha sai, `notfound.object` nếu mục con không có.
/// Khi Wiki tắt trả `module.off`.
pub fn move_subsection(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    parent_code: &str,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, profile_scope(tx, profile_id)?)?;
        require_parent(tx, profile_id, parent_code)?;
        require_changed(tx.execute(
            "UPDATE wiki_sections SET parent_section_code = ?3
             WHERE profile_id = ?1 AND section_code = ?2 AND parent_section_code IS NOT NULL",
            params![profile_id.as_bytes(), code, parent_code],
        )?)
    })
}

/// Đổi tên mục con trong đúng hồ sơ. Giữ nguyên mã; mục con thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn rename_subsection(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    name: &str,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, profile_scope(tx, profile_id)?)?;
        require_changed(tx.execute(
            "UPDATE wiki_sections SET name = ?3
         WHERE profile_id = ?1 AND section_code = ?2 AND parent_section_code IS NOT NULL",
            params![profile_id.as_bytes(), code, name],
        )?)
    })
}

/// Ẩn hoặc hiện mục con, giữ nguyên giá trị và cờ thu gọn.
/// Mục con thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn set_subsection_hidden(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    hidden: bool,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, profile_scope(tx, profile_id)?)?;
        require_changed(tx.execute(
            "UPDATE wiki_sections SET hidden = ?3
         WHERE profile_id = ?1 AND section_code = ?2 AND parent_section_code IS NOT NULL",
            params![profile_id.as_bytes(), code, hidden],
        )?)
    })
}

/// Đọc các mục theo thứ tự lưu, có thể lấy cả mục ẩn. Hồ sơ thiếu trả `notfound.object`.
pub fn list_sections(
    vault: &Vault,
    profile_id: Uuid,
    include_hidden: bool,
) -> Result<Vec<ProfileSection>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_sections(
            conn,
            profile_scope(conn, profile_id)?,
            profile_id,
            include_hidden,
        )
    })
}

/// Như `list_sections`, trên ảnh chụp do bên gọi giữ.
pub(super) fn read_sections(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
    include_hidden: bool,
) -> Result<Vec<ProfileSection>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT s.section_code, coalesce(s.name, c.name), s.parent_section_code, s.position, s.collapsed, s.hidden
         FROM wiki_sections AS s LEFT JOIN wiki_section_catalog AS c ON c.scope_id = ?3 AND c.section_code = s.section_code
         WHERE s.profile_id = ?1 AND (?2 OR s.hidden = 0) ORDER BY s.position, s.section_code",
    )?;
    let rows = stmt.query_map(
        params![profile_id.as_bytes(), include_hidden, scope_id.as_bytes()],
        |row| {
            Ok(ProfileSection {
                code: row.get(0)?,
                name: row.get(1)?,
                parent_code: row.get(2)?,
                position: row.get(3)?,
                collapsed: row.get(4)?,
                hidden: row.get(5)?,
            })
        },
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}
