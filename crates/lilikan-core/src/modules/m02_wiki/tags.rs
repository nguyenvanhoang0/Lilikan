//! Tag của hồ sơ. Tag thuộc phạm vi của hồ sơ, so tên bằng `normalized_name`; tag không còn ai dùng
//! thì để yên trong kho và không được đọc ra (phiếu P-F17).

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    profile::{editable_head, finish_edit},
    read_model::id_list,
    require_scope,
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::OpId,
        tag_name::normalized_name,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n5_search::fold_accents,
    },
};

/// Một tag hiện trên hồ sơ.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTag {
    /// Tên theo cách viết đã lưu.
    pub name: String,
    /// Chỉ có ở hồ sơ đã gộp vào hồ sơ này. Gỡ từ đây thì gỡ ở chính hồ sơ đó.
    pub merged: bool,
}

/// Gắn hoặc gỡ một tag theo tên. Gỡ thì gỡ cả ở các hồ sơ đã gộp vào hồ sơ này. Gắn thì dùng lại tag cùng tên trong phạm vi của hồ sơ, chưa có thì tạo với ID
/// là `op_id`. Không đổi gì thì không phát sự kiện. Tên trống hoặc có ký tự điều khiển trả `input.invalid`;
/// `op_id` đã tạo tag tên khác trả `conflict.state`; hồ sơ Lưu trữ trả `notfound.archived`, Wiki tắt trả `module.off`.
pub fn set_profile_tag(
    vault: &Vault,
    op_id: OpId,
    profile_id: Uuid,
    name: &str,
    linked: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    let key = name_key(name)?;
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, profile_id)?;
        let same_name = tags_with_key(tx, head.scope, &key)?;
        let changed = if linked {
            link(tx, op_id, head.scope, head.id, name.trim(), &same_name)?
        } else {
            unlink(tx, head.id, &same_name)?
        };
        if changed {
            finish_edit(tx, op_id, &head, now)?;
        }
        Ok(())
    })
}

fn link(
    tx: &Transaction<'_>,
    op_id: OpId,
    scope: Uuid,
    profile: Uuid,
    name: &str,
    same_name: &[Uuid],
) -> Result<bool, AppError> {
    let created: Option<[u8; 16]> = tx
        .query_row(
            "SELECT tag_id FROM wiki_tags WHERE tag_id = ?1",
            [op_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    if created.is_some() && !same_name.contains(&op_id.0) {
        return Err(
            AppError::new("conflict.state").with_detail("Tag creation operation already used")
        );
    }
    // Gói nạp tên thô có thể để hai tag cùng khóa: đã mang một tag thì coi như đã gắn.
    let mut linked =
        tx.prepare("SELECT 1 FROM wiki_tag_links WHERE profile_id = ?1 AND tag_id = ?2")?;
    for tag in same_name {
        if linked.exists(params![profile.as_bytes(), tag.as_bytes()])? {
            return Ok(false);
        }
    }
    let tag = match same_name.first() {
        Some(tag) => *tag,
        None => {
            tx.execute(
                "INSERT INTO wiki_tags (tag_id, scope_id, name) VALUES (?1, ?2, ?3)",
                params![op_id.to_bytes(), scope.as_bytes(), name],
            )?;
            op_id.0
        }
    };
    tx.execute(
        "INSERT INTO wiki_tag_links (profile_id, tag_id) VALUES (?1, ?2)",
        params![profile.as_bytes(), tag.as_bytes()],
    )?;
    Ok(true)
}

/// Gỡ cả ở các hồ sơ đã gộp vào `profile`, vì tag của chúng hiện ở đây.
fn unlink(tx: &Transaction<'_>, profile: Uuid, same_name: &[Uuid]) -> Result<bool, AppError> {
    let mut remove = tx.prepare(
        "WITH RECURSIVE carrier(id) AS (
           SELECT ?1 UNION
           SELECT r.from_profile_id FROM carrier c JOIN wiki_redirects r ON r.to_profile_id = c.id
         )
         DELETE FROM wiki_tag_links WHERE profile_id IN carrier AND tag_id = ?2",
    )?;
    let mut removed = 0;
    for tag in same_name {
        removed += remove.execute(params![profile.as_bytes(), tag.as_bytes()])?;
    }
    Ok(removed != 0)
}

/// Tên các tag đang có hồ sơ dùng trong phạm vi, xếp theo tên bỏ dấu; mỗi khóa một tên. Hồ sơ Lưu trữ không tính,
/// hồ sơ đã gộp vào một hồ sơ đang dùng thì có. Xóa vĩnh viễn đã bỏ liên kết tag; điều kiện `purged_stub` ở đây và ở
/// `read_tags` chỉ là lớp chắn. Đọc cả khi Wiki tắt. Phạm vi thiếu trả `notfound.object`.
pub(super) fn list_tags(conn: &Connection, scope: Uuid) -> Result<Vec<String>, AppError> {
    require_scope(conn, scope)?;
    let mut query = conn.prepare(
        "WITH RECURSIVE used(id) AS (
           SELECT p.profile_id FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
           WHERE o.owner_scope_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present'
             AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
           UNION
           SELECT r.from_profile_id FROM used u JOIN wiki_redirects r ON r.to_profile_id = u.id
         )
         SELECT DISTINCT t.name FROM used u JOIN objects o ON o.object_id = u.id
         JOIN wiki_tag_links l ON l.profile_id = u.id JOIN wiki_tags t USING (tag_id)
         WHERE o.lifecycle <> 'purged_stub' ORDER BY t.name COLLATE BINARY",
    )?;
    let mut names = BTreeMap::new();
    for name in query.query_map([scope.as_bytes()], |row| row.get::<_, String>(0))? {
        let name = name?;
        names.entry(normalized_name(&name)).or_insert(name);
    }
    let mut names: Vec<_> = names.into_values().collect();
    sort_by_name(&mut names, |name| name);
    Ok(names)
}

/// Tag của nhiều hồ sơ trong một câu đọc, kèm tag của các hồ sơ đã gộp vào. Tag có ở cả hai bên là của hồ sơ giữ lại.
pub(super) fn read_tags(
    conn: &Connection,
    ids: &[Uuid],
) -> Result<BTreeMap<Uuid, Vec<WikiProfileTag>>, AppError> {
    let mut query = conn.prepare(
        "WITH RECURSIVE ids AS (SELECT unhex(value) AS id FROM json_each(?1)),
         carrier(id, target, merged) AS (
           SELECT id, id, 0 FROM ids
           UNION
           SELECT r.from_profile_id, c.target, 1
           FROM carrier c JOIN wiki_redirects r ON r.to_profile_id = c.id
         )
         SELECT c.target, t.name, min(c.merged) FROM carrier c
         JOIN objects o ON o.object_id = c.id
         JOIN wiki_tag_links l ON l.profile_id = c.id JOIN wiki_tags t USING (tag_id)
         WHERE c.merged = 0 OR o.lifecycle <> 'purged_stub'
         GROUP BY c.target, t.name ORDER BY c.target, min(c.merged), t.name COLLATE BINARY",
    )?;
    let rows = query.query_map([id_list(ids)], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            WikiProfileTag {
                name: row.get(1)?,
                merged: row.get(2)?,
            },
        ))
    })?;
    let mut by_key: BTreeMap<Uuid, BTreeMap<String, WikiProfileTag>> = BTreeMap::new();
    for row in rows {
        let (id, tag) = row?;
        // Tag của chính hồ sơ đọc trước nên thắng tag cùng khóa của hồ sơ đã gộp.
        by_key
            .entry(id)
            .or_default()
            .entry(normalized_name(&tag.name))
            .or_insert(tag);
    }
    Ok(by_key
        .into_iter()
        .map(|(id, tags)| {
            let mut tags: Vec<_> = tags.into_values().collect();
            sort_by_name(&mut tags, |tag| &tag.name);
            (id, tags)
        })
        .collect())
}

fn sort_by_name<T>(items: &mut [T], name: impl Fn(&T) -> &String) {
    items.sort_by_cached_key(|item| (fold_accents(name(item)), name(item).clone()));
}

/// Tag cùng khóa trong phạm vi, tên đầu theo byte đứng trước như khi sao chép hồ sơ.
fn tags_with_key(conn: &Connection, scope: Uuid, key: &str) -> Result<Vec<Uuid>, AppError> {
    let mut query = conn.prepare(
        "SELECT tag_id, name FROM wiki_tags WHERE scope_id = ?1 ORDER BY name COLLATE BINARY",
    )?;
    let rows = query.query_map([scope.as_bytes()], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?))
    })?;
    let mut tags = Vec::new();
    for row in rows {
        let (id, name) = row?;
        if normalized_name(&name) == key {
            tags.push(id);
        }
    }
    Ok(tags)
}

fn name_key(name: &str) -> Result<String, AppError> {
    let invalid = |reason: &str| {
        let mut error = AppError::new("input.invalid");
        error.fields = Some(vec![FieldError {
            field: "name".into(),
            reason_key: reason.into(),
        }]);
        error
    };
    if name.chars().any(char::is_control) {
        return Err(invalid("invalid"));
    }
    let key = normalized_name(name);
    if key.is_empty() {
        return Err(invalid("required"));
    }
    Ok(key)
}
