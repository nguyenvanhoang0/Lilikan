//! Danh mục tag và liên kết của Ý tưởng trong cùng phạm vi.

use crate::common::tag_name::normalized_name;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{idea_target, invalid, record_idea_changed, require_quick, scope_target};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Tag theo ID ổn định. Tên giữ nguyên chữ tác giả đã lưu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub id: Uuid,
    pub name: String,
}

/// Trả danh mục của phạm vi theo tên và ID, kể cả khi tắt ghi ý tưởng.
pub fn list_tags(vault: &Vault, scope_id: Uuid) -> Result<Vec<Tag>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        scope_target(conn, scope_id)?;
        scope_tags(conn, scope_id)
    })
}

/// Trả các tag của một ý, kể cả ý đã Lưu trữ hoặc khi tắt ghi ý tưởng.
pub fn tags_for_idea(vault: &Vault, idea_id: Uuid) -> Result<Vec<Tag>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        idea_target(conn, idea_id)?;
        linked_tags(conn, idea_id)
    })
}

/// Tạo tag hoặc dùng lại tag cùng tên sau khi so hoa thường và khoảng trắng.
/// Tên trắng trả `input.invalid`; phạm vi tắt ghi trả `module.off`.
pub fn create_tag(vault: &Vault, op_id: OpId, scope_id: Uuid, name: &str) -> Result<Tag, AppError> {
    let key = name_key(name)?;
    vault.write(DbFile::Workspace, |tx| {
        require_quick(tx, scope_id)?;
        if let Some(tag) = tag_with_name(tx, scope_id, &key, None)? {
            return Ok(tag);
        }
        let id = op_id.0;
        tx.execute(
            "INSERT INTO idea_tags (tag_id, scope_id, name) VALUES (?1, ?2, ?3)",
            params![id.as_bytes(), scope_id.as_bytes(), name],
        )?;
        Ok(Tag {
            id,
            name: name.into(),
        })
    })
}

/// Đổi tên theo ID và phát một sự kiện trên mỗi ý dùng tag trong cùng giao dịch.
/// Tên trắng trả `input.invalid`, trùng tên tag khác trả `conflict.state`.
pub fn rename_tag(
    vault: &Vault,
    op_id: OpId,
    scope_id: Uuid,
    id: Uuid,
    name: &str,
    now: UtcMs,
) -> Result<Tag, AppError> {
    let key = name_key(name)?;
    vault.write(DbFile::Workspace, |tx| {
        require_quick(tx, scope_id)?;
        let old = find_tag(tx, scope_id, id)?.ok_or_else(|| AppError::new("notfound.object"))?;
        if old.name == name {
            return Ok(old);
        }
        if tag_with_name(tx, scope_id, &key, Some(id))?.is_some() {
            return Err(AppError::new("conflict.state").with_detail("Tag name already exists"));
        }
        tx.execute(
            "UPDATE idea_tags SET name = ?2 WHERE tag_id = ?1",
            params![id.as_bytes(), name],
        )?;
        notify_linked_ideas(tx, id, scope_id, op_id, now)?;
        Ok(Tag {
            id,
            name: name.into(),
        })
    })
}

/// Xóa tag và mọi liên kết trong một giao dịch. Gửi lại khi tag đã xóa không đổi dữ liệu.
/// Tắt ghi ở phạm vi của tag trả `module.off`.
pub fn remove_tag(
    vault: &Vault,
    op_id: OpId,
    scope_id: Uuid,
    id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_quick(tx, scope_id)?;
        if find_tag(tx, scope_id, id)?.is_none() {
            return Ok(());
        }
        notify_linked_ideas(tx, id, scope_id, op_id, now)?;
        tx.execute(
            "DELETE FROM idea_tag_links WHERE tag_id = ?1",
            [id.as_bytes()],
        )?;
        tx.execute("DELETE FROM idea_tags WHERE tag_id = ?1", [id.as_bytes()])?;
        Ok(())
    })
}

/// Đặt hoặc gỡ liên kết với tag cùng phạm vi. Gửi lại giữ số liên kết và sự kiện.
/// Ý Lưu trữ trả `notfound.archived`; tag khác phạm vi trả `conflict.state`, tắt ghi trả `module.off`.
pub fn link_tag(
    vault: &Vault,
    op_id: OpId,
    idea_id: Uuid,
    tag_id: Uuid,
    linked: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let target = idea_target(tx, idea_id)?;
        require_quick(tx, target.scope_id)?;
        if target.archived {
            return Err(AppError::new("notfound.archived"));
        }
        let scope = tx
            .query_row(
                "SELECT scope_id FROM idea_tags WHERE tag_id = ?1",
                [tag_id.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        if scope != target.scope_id {
            return Err(AppError::new("conflict.state").with_detail("Tag belongs to another scope"));
        }
        let sql = if linked {
            "INSERT INTO idea_tag_links (idea_id, tag_id) VALUES (?1, ?2)
             ON CONFLICT (idea_id, tag_id) DO NOTHING"
        } else {
            "DELETE FROM idea_tag_links WHERE idea_id = ?1 AND tag_id = ?2"
        };
        if tx.execute(sql, params![idea_id.as_bytes(), tag_id.as_bytes()])? != 0 {
            record_idea_changed(tx, idea_id, scope, op_id, now)?;
        }
        Ok(())
    })
}

pub(super) fn linked_tags(conn: &Connection, idea_id: Uuid) -> Result<Vec<Tag>, AppError> {
    let mut query = conn.prepare(
        "SELECT t.tag_id, t.name FROM idea_tag_links l JOIN idea_tags t USING (tag_id)
         WHERE l.idea_id = ?1 ORDER BY t.name, t.tag_id",
    )?;
    Ok(query
        .query_map([idea_id.as_bytes()], read_tag)?
        .collect::<rusqlite::Result<_>>()?)
}

fn scope_tags(conn: &Connection, scope_id: Uuid) -> Result<Vec<Tag>, AppError> {
    let mut query = conn
        .prepare("SELECT tag_id, name FROM idea_tags WHERE scope_id = ?1 ORDER BY name, tag_id")?;
    Ok(query
        .query_map([scope_id.as_bytes()], read_tag)?
        .collect::<rusqlite::Result<_>>()?)
}

fn read_tag(row: &rusqlite::Row<'_>) -> rusqlite::Result<Tag> {
    Ok(Tag {
        id: Uuid::from_bytes(row.get(0)?),
        name: row.get(1)?,
    })
}

fn find_tag(conn: &Connection, scope_id: Uuid, id: Uuid) -> Result<Option<Tag>, AppError> {
    Ok(conn
        .query_row(
            "SELECT tag_id, name FROM idea_tags WHERE tag_id = ?1 AND scope_id = ?2",
            params![id.as_bytes(), scope_id.as_bytes()],
            read_tag,
        )
        .optional()?)
}

fn tag_with_name(
    conn: &Connection,
    scope_id: Uuid,
    key: &str,
    except: Option<Uuid>,
) -> Result<Option<Tag>, AppError> {
    Ok(scope_tags(conn, scope_id)?
        .into_iter()
        .find(|tag| Some(tag.id) != except && normalized_name(&tag.name) == key))
}

fn name_key(name: &str) -> Result<String, AppError> {
    let key = normalized_name(name);
    if key.is_empty() {
        return Err(invalid("name", "required"));
    }
    if name
        .chars()
        .any(|character| character.is_control() && character != '\t')
    {
        return Err(invalid("name", "invalid"));
    }
    Ok(key)
}

fn notify_linked_ideas(
    tx: &Transaction<'_>,
    tag_id: Uuid,
    tag_scope_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    let mut query = tx.prepare(
        "SELECT l.idea_id, o.owner_scope_id FROM idea_tag_links l
         JOIN objects o ON o.object_id = l.idea_id
         WHERE l.tag_id = ?1 AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'
         ORDER BY l.idea_id",
    )?;
    for row in query.query_map([tag_id.as_bytes()], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?)))
    })? {
        let (idea_id, scope) = row?;
        if scope != tag_scope_id {
            require_quick(tx, scope)?;
        }
        record_idea_changed(tx, idea_id, scope, op_id, now)?;
    }
    Ok(())
}

// Tag thuộc phạm vi đích. Dùng lại tag đồng tên của đích và giữ màu khi tạo mới.
pub(super) fn copy_tags(
    tx: &Transaction<'_>,
    source: Uuid,
    destination: Uuid,
    scope_id: Uuid,
) -> Result<(), AppError> {
    let mut statement = tx.prepare(
        "SELECT t.name, t.color FROM idea_tag_links l JOIN idea_tags t USING (tag_id)
         WHERE l.idea_id = ?1 ORDER BY t.tag_id",
    )?;
    let tags = statement.query_map([source.as_bytes()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
    })?;
    for tag in tags {
        let (name, color) = tag?;
        let tag_id =
            if let Some(existing) = tag_with_name(tx, scope_id, &normalized_name(&name), None)? {
                existing.id
            } else {
                let id = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO idea_tags (tag_id, scope_id, name, color) VALUES (?1, ?2, ?3, ?4)",
                    params![id.as_bytes(), scope_id.as_bytes(), name, color],
                )?;
                id
            };
        tx.execute(
            "INSERT INTO idea_tag_links (idea_id, tag_id) VALUES (?1, ?2)
             ON CONFLICT (idea_id, tag_id) DO NOTHING",
            params![destination.as_bytes(), tag_id.as_bytes()],
        )?;
    }
    Ok(())
}

// Một lượt đọc cho cả trang, dùng cùng chuẩn tên với tạo thẻ.
pub(super) fn page_tags(
    conn: &Connection,
) -> Result<std::collections::HashMap<Uuid, Vec<Tag>>, AppError> {
    let mut result = std::collections::HashMap::new();
    let mut stmt=conn.prepare("SELECT t.tag_id,t.name,l.idea_id FROM idea_tag_links l JOIN idea_tags t USING(tag_id) ORDER BY t.name,t.tag_id")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        result
            .entry(Uuid::from_bytes(row.get(2)?))
            .or_insert_with(Vec::new)
            .push(read_tag(row)?);
    }
    Ok(result)
}
