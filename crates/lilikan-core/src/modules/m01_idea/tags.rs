//! Danh mục tag và liên kết của Ý tưởng trong cùng phạm vi.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use unicode_normalization::UnicodeNormalization;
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
/// Tên trắng trả `input.invalid`; phạm vi tắt ghi trả `conflict.state`.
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
/// Tắt ghi ở phạm vi của tag trả `conflict.state`.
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
/// Ý Lưu trữ trả `notfound.archived`; tag khác phạm vi hoặc tắt ghi trả `conflict.state`.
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

fn normalized_name(name: &str) -> String {
    let words = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut folded = String::with_capacity(words.len());
    for character in words.nfd() {
        push_case_fold(&mut folded, character);
    }
    folded.nfc().collect()
}

// Unicode 18, CaseFolding.txt (C/F) và UnicodeData.txt. Sau NFD, chỉ cần
// các mã khác Unicode lowercase trên Rust 1.88 trở lên. Nhóm Cherokee giữ
// mẫu chữ hoa theo bảng case fold. Dữ liệu theo Unicode License v3.
// https://www.unicode.org/Public/18.0.0/ucd/CaseFolding.txt
/*
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2026 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0
*/
fn push_case_fold(folded: &mut String, character: char) {
    let mapped = match character {
        '\u{13a0}'..='\u{13f5}' => {
            folded.push(character);
            return;
        }
        '\u{13f8}'..='\u{13fd}' => {
            folded.extend(char::from_u32(character as u32 - 8));
            return;
        }
        '\u{ab70}'..='\u{abbf}' => {
            folded.extend(char::from_u32(character as u32 - 0x97d0));
            return;
        }
        '\u{b5}' => "\u{3bc}",
        '\u{df}' => "\u{73}\u{73}",
        '\u{149}' => "\u{2bc}\u{6e}",
        '\u{17f}' => "\u{73}",
        '\u{345}' => "\u{3b9}",
        '\u{3c2}' => "\u{3c3}",
        '\u{3d0}' => "\u{3b2}",
        '\u{3d1}' => "\u{3b8}",
        '\u{3d5}' => "\u{3c6}",
        '\u{3d6}' => "\u{3c0}",
        '\u{3f0}' => "\u{3ba}",
        '\u{3f1}' => "\u{3c1}",
        '\u{3f5}' => "\u{3b5}",
        '\u{587}' => "\u{565}\u{582}",
        '\u{1c80}' => "\u{432}",
        '\u{1c81}' => "\u{434}",
        '\u{1c82}' => "\u{43e}",
        '\u{1c83}' => "\u{441}",
        '\u{1c84}' => "\u{442}",
        '\u{1c85}' => "\u{442}",
        '\u{1c86}' => "\u{44a}",
        '\u{1c87}' => "\u{463}",
        '\u{1c88}' => "\u{a64b}",
        '\u{1e9a}' => "\u{61}\u{2be}",
        '\u{1e9e}' => "\u{73}\u{73}",
        '\u{a7ce}' => "\u{a7cf}",
        '\u{a7d2}' => "\u{a7d3}",
        '\u{a7d4}' => "\u{a7d5}",
        '\u{a7dd}' => "\u{277}",
        '\u{a7e2}' => "\u{27c}",
        '\u{ab6c}' => "\u{ab4b}",
        '\u{ab6d}' => "\u{ab4c}",
        '\u{fb00}' => "\u{66}\u{66}",
        '\u{fb01}' => "\u{66}\u{69}",
        '\u{fb02}' => "\u{66}\u{6c}",
        '\u{fb03}' => "\u{66}\u{66}\u{69}",
        '\u{fb04}' => "\u{66}\u{66}\u{6c}",
        '\u{fb05}' => "\u{73}\u{74}",
        '\u{fb06}' => "\u{73}\u{74}",
        '\u{fb13}' => "\u{574}\u{576}",
        '\u{fb14}' => "\u{574}\u{565}",
        '\u{fb15}' => "\u{574}\u{56b}",
        '\u{fb16}' => "\u{57e}\u{576}",
        '\u{fb17}' => "\u{574}\u{56d}",
        '\u{16ea0}' => "\u{16ebb}",
        '\u{16ea1}' => "\u{16ebc}",
        '\u{16ea2}' => "\u{16ebd}",
        '\u{16ea3}' => "\u{16ebe}",
        '\u{16ea4}' => "\u{16ebf}",
        '\u{16ea5}' => "\u{16ec0}",
        '\u{16ea6}' => "\u{16ec1}",
        '\u{16ea7}' => "\u{16ec2}",
        '\u{16ea8}' => "\u{16ec3}",
        '\u{16ea9}' => "\u{16ec4}",
        '\u{16eaa}' => "\u{16ec5}",
        '\u{16eab}' => "\u{16ec6}",
        '\u{16eac}' => "\u{16ec7}",
        '\u{16ead}' => "\u{16ec8}",
        '\u{16eae}' => "\u{16ec9}",
        '\u{16eaf}' => "\u{16eca}",
        '\u{16eb0}' => "\u{16ecb}",
        '\u{16eb1}' => "\u{16ecc}",
        '\u{16eb2}' => "\u{16ecd}",
        '\u{16eb3}' => "\u{16ece}",
        '\u{16eb4}' => "\u{16ecf}",
        '\u{16eb5}' => "\u{16ed0}",
        '\u{16eb6}' => "\u{16ed1}",
        '\u{16eb7}' => "\u{16ed2}",
        '\u{16eb8}' => "\u{16ed3}",
        '\u{1df40}' => "\u{1df41}",
        '\u{1df48}' => "\u{1df49}",
        '\u{1df4a}' => "\u{1df4b}",
        '\u{1df4d}' => "\u{1df4e}",
        '\u{1df51}' => "\u{1df52}",
        '\u{1df68}' => "\u{1df69}",
        '\u{1df6a}' => "\u{1df6b}",
        '\u{1df6c}' => "\u{1df6d}",
        '\u{1df6e}' => "\u{1df6f}",
        '\u{1df72}' => "\u{1df73}",
        '\u{1df74}' => "\u{1df75}",
        '\u{1df76}' => "\u{1df77}",
        '\u{1df78}' => "\u{1df79}",
        '\u{1df7a}' => "\u{1df7b}",
        '\u{1df7c}' => "\u{1df7d}",
        '\u{1df7e}' => "\u{1df7f}",
        '\u{1df95}' => "\u{73}\u{73}",
        _ => {
            folded.extend(character.to_lowercase());
            return;
        }
    };
    folded.push_str(mapped);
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
