//! Tên chính và bí danh M2, cùng dấu tên của liên kết đã xác nhận.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{ProfileHead, editable_head, finish_edit, invalid, scope_language};
use crate::{
    common::{UtcMs, error::AppError, id::OpId, tag_name::normalized_name},
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Một bí danh giữ nguyên chữ và ngôn ngữ nguồn.
#[derive(Debug, PartialEq, Eq)]
pub struct ProfileAlias {
    /// ID hàng bí danh.
    pub id: Uuid,
    /// Chữ tác giả đã nhập.
    pub text: String,
    /// Ngôn ngữ của hàng tên.
    pub language_tag: String,
}

/// Đổi tên chính ở hồ sơ đích và giữ tên cũ làm bí danh.
/// Hồ sơ Lưu trữ trả `notfound.archived`, tính năng tắt trả `module.off`.
pub fn rename_profile(
    vault: &Vault,
    op_id: OpId,
    id: Uuid,
    title: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, id)?;
        let mut primary = read_primary(tx, head.id)?;
        if head.title == title && primary.as_ref().is_some_and(|name| name.text == title) {
            return Ok(());
        }
        let language = match &primary {
            Some(name) => name.language_tag.clone(),
            None => scope_language(vault, tx, head.scope)?,
        };
        let aliases = read_aliases(tx, head.id)?;
        // Đổi tên giữ từng cách viết; chỉ thao tác thêm hoặc sửa bí danh mới so khóa tên.
        if head.title != title && !head.title.trim().is_empty() {
            let old_alias = aliases.iter().find(|alias| alias.text == head.title);
            match (primary.take(), old_alias) {
                (Some(name), Some(alias)) => {
                    delete_name(tx, name.id, Some(alias.id))?;
                    set_name(tx, alias.id, &head.title, "alias")?;
                }
                (Some(name), None) => set_name(tx, name.id, &head.title, "alias")?,
                (None, Some(alias)) => set_name(tx, alias.id, &head.title, "alias")?,
                (None, None) => {
                    insert_name(tx, head.id, Uuid::new_v4(), &head.title, &language, "alias")?;
                }
            }
        }
        // Ưu tiên giữ ID của tên đã có để neo đã xác nhận vẫn trỏ cùng tên.
        if let Some(alias) = aliases.iter().find(|alias| alias.text == title) {
            if let Some(name) = primary {
                delete_name(tx, name.id, Some(alias.id))?;
            }
            set_name(tx, alias.id, title, "primary")?;
        } else if let Some(name) = primary {
            set_name(tx, name.id, title, "primary")?;
        } else {
            insert_name(tx, head.id, Uuid::new_v4(), title, &language, "primary")?;
        }
        tx.execute(
            "UPDATE wiki_profiles SET title = ?2 WHERE profile_id = ?1",
            params![head.id.as_bytes(), title],
        )?;
        finish_edit(tx, op_id, &head, now)
    })
}

/// Thêm bí danh hoặc trả ID bí danh cùng tên. So như tag: NFC, chữ thường, giữ dấu (P-G47).
/// Trùng tên chính trả `None`. Tên rỗng trả `input.invalid`, tính năng tắt trả `module.off`.
pub fn add_alias(
    vault: &Vault,
    op_id: OpId,
    id: Uuid,
    text: &str,
    now: UtcMs,
) -> Result<Option<Uuid>, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, id)?;
        let (name_id, added) = add_alias_in(vault, tx, &head, text)?;
        if added {
            finish_edit(tx, op_id, &head, now)?;
        }
        Ok(name_id)
    })
}

/// Như `add_alias` trong giao dịch và hồ sơ đã kiểm của bên gọi. Phần thứ hai là `true` khi có
/// hàng mới; bên gọi phát sự kiện.
pub(in crate::modules::m02_wiki) fn add_alias_in(
    vault: &Vault,
    tx: &Transaction<'_>,
    head: &ProfileHead,
    text: &str,
) -> Result<(Option<Uuid>, bool), AppError> {
    let key = alias_key(text)?;
    if key == normalized_name(&head.title) {
        return Ok((None, false));
    }
    if let Some(alias) = matching_alias(&read_aliases(tx, head.id)?, &key) {
        return Ok((Some(alias.id), false));
    }
    let language = alias_language(vault, tx, head)?;
    let name_id = Uuid::new_v4();
    insert_name(tx, head.id, name_id, text, &language, "alias")?;
    Ok((Some(name_id), true))
}

/// Sửa bí danh thuộc hồ sơ đích, giữ ID và ngôn ngữ.
/// Bí danh thiếu trả `notfound.object`, tên trùng trả `conflict.state`, tính năng tắt trả `module.off`.
pub fn edit_alias(
    vault: &Vault,
    op_id: OpId,
    id: Uuid,
    name_id: Uuid,
    text: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, id)?;
        let key = alias_key(text)?;
        let aliases = read_aliases(tx, head.id)?;
        let alias = aliases
            .iter()
            .find(|alias| alias.id == name_id)
            .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki alias not found"))?;
        if alias.text == text {
            return Ok(());
        }
        if key == normalized_name(&head.title)
            || aliases
                .iter()
                .any(|other| other.id != name_id && normalized_name(&other.text) == key)
        {
            return Err(AppError::new("conflict.state").with_detail("Wiki name already exists"));
        }
        tx.execute(
            "UPDATE wiki_names SET name_text = ?2 WHERE name_id = ?1",
            params![name_id.as_bytes(), text],
        )?;
        finish_edit(tx, op_id, &head, now)
    })
}

/// Gỡ bí danh thuộc hồ sơ đích, giữ các liên kết đã xác nhận tới hồ sơ.
/// Bí danh đã vắng giữ nguyên dữ liệu. Tính năng tắt trả `module.off`.
pub fn remove_alias(
    vault: &Vault,
    op_id: OpId,
    id: Uuid,
    name_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, id)?;
        let exists = tx.prepare(
            "SELECT 1 FROM wiki_names WHERE name_id = ?1 AND profile_id = ?2 AND name_role = 'alias'",
        )?.exists(params![name_id.as_bytes(), head.id.as_bytes()])?;
        if exists {
            delete_name(tx, name_id, None)?;
            finish_edit(tx, op_id, &head, now)?;
        }
        Ok(())
    })
}

/// Khóa so trùng tên trong một hồ sơ: «Thành» và «Thanh», «Hòa» và «Hoà» là hai tên khác nhau (P-G47).
/// Phép bỏ dấu chỉ còn dùng để tìm kiếm.
/// Tên rỗng trả `input.invalid`.
fn alias_key(text: &str) -> Result<String, AppError> {
    if text.trim().is_empty() {
        return Err(invalid("name_text"));
    }
    Ok(normalized_name(text))
}

fn alias_language(
    vault: &Vault,
    tx: &Transaction<'_>,
    head: &ProfileHead,
) -> Result<String, AppError> {
    if let Some(name) = read_primary(tx, head.id)? {
        return Ok(name.language_tag);
    }
    scope_language(vault, tx, head.scope)
}

fn matching_alias<'a>(aliases: &'a [ProfileAlias], key: &str) -> Option<&'a ProfileAlias> {
    aliases
        .iter()
        .find(|alias| normalized_name(&alias.text) == key)
}

pub(super) fn insert_name(
    tx: &Transaction<'_>,
    profile: Uuid,
    id: Uuid,
    text: &str,
    language: &str,
    role: &str,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_names (name_id, profile_id, language_tag, name_text, name_role)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id.as_bytes(), profile.as_bytes(), language, text, role],
    )?;
    Ok(())
}

fn set_name(tx: &Transaction<'_>, id: Uuid, text: &str, role: &str) -> Result<(), AppError> {
    tx.execute(
        "UPDATE wiki_names SET name_text = ?2, name_role = ?3, review_code = 'confirmed' WHERE name_id = ?1",
        params![id.as_bytes(), text, role],
    )?;
    Ok(())
}

fn delete_name(tx: &Transaction<'_>, id: Uuid, replacement: Option<Uuid>) -> Result<(), AppError> {
    tx.execute(
        "UPDATE wiki_text_links SET name_id = ?2 WHERE name_id = ?1",
        params![id.as_bytes(), replacement.map(|id| *id.as_bytes())],
    )?;
    tx.execute("DELETE FROM wiki_names WHERE name_id = ?1", [id.as_bytes()])?;
    Ok(())
}

fn read_name(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProfileAlias> {
    Ok(ProfileAlias {
        id: Uuid::from_bytes(row.get(0)?),
        text: row.get(1)?,
        language_tag: row.get(2)?,
    })
}

fn read_primary(conn: &Connection, profile: Uuid) -> Result<Option<ProfileAlias>, AppError> {
    Ok(conn
        .query_row(
            "SELECT name_id, name_text, language_tag FROM wiki_names
         WHERE profile_id = ?1 AND name_role = 'primary' ORDER BY name_id",
            [profile.as_bytes()],
            read_name,
        )
        .optional()?)
}

pub(super) fn read_aliases(
    conn: &Connection,
    profile: Uuid,
) -> Result<Vec<ProfileAlias>, AppError> {
    let mut names = conn.prepare(
        "SELECT name_id, name_text, language_tag FROM wiki_names
         WHERE profile_id = ?1 AND name_role = 'alias' ORDER BY name_id",
    )?;
    Ok(names
        .query_map([profile.as_bytes()], read_name)?
        .collect::<Result<_, _>>()?)
}
