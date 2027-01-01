//! Đọc và ghi các hàng Idea bằng giao dịch do N1 quản lý.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::{error::AppError, id::ContextId},
    foundation::{
        n1_vault::{
            import::ImportLoadContext, object_registry::create_object, package::PackageSelection,
        },
        n2_library::{invalidate_volume_undo_placement, shared_refs::carry_shared_ref},
    },
};

use super::records::{IDEA_KIND, IdeaRecord, Placement, Tag, Usage, VERSION, unreadable};

pub(super) fn read(db: &Connection, id: Uuid) -> Result<Option<IdeaRecord>, AppError> {
    let idea = db
        .query_row(
            "SELECT o.owner_scope_id, i.title, i.body_doc_id, i.lifecycle_code,
                    i.created_utc_ms, i.updated_utc_ms
             FROM ideas i JOIN objects o ON o.object_id = i.idea_id
             WHERE i.idea_id = ?1 AND o.kind = ?2",
            params![id.as_bytes(), IDEA_KIND],
            |row| {
                Ok(IdeaRecord {
                    kind: IDEA_KIND.to_owned(),
                    codec_version: VERSION,
                    id,
                    owner_scope_id: row.get(0).map(Uuid::from_bytes)?,
                    title: row.get(1)?,
                    body_doc_id: row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
                    lifecycle_code: row.get(3)?,
                    created_utc_ms: row.get(4)?,
                    updated_utc_ms: row.get(5)?,
                    tags: Vec::new(),
                    placements: Vec::new(),
                    usages: Vec::new(),
                })
            },
        )
        .optional()?;
    let Some(mut idea) = idea else {
        return Ok(None);
    };

    let mut tags = db.prepare_cached(
        "SELECT t.tag_id, t.name, t.color, t.scope_id FROM idea_tag_links l
         LEFT JOIN idea_tags t ON t.tag_id = l.tag_id
         WHERE l.idea_id = ?1 ORDER BY l.tag_id",
    )?;
    let mut rows = tags.query([id.as_bytes()])?;
    while let Some(row) = rows.next()? {
        if row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes) != Some(idea.owner_scope_id) {
            return Err(unreadable(
                "Missing Idea tag or tag belongs to a different scope",
            ));
        }
        idea.tags.push(Tag {
            tag_id: row.get(0).map(Uuid::from_bytes)?,
            name: row.get(1)?,
            color: row.get(2)?,
        });
    }
    let mut placements = db.prepare_cached(
        "SELECT context_id, volume_id FROM idea_placements WHERE idea_id = ?1 ORDER BY context_id",
    )?;
    idea.placements = placements
        .query_map([id.as_bytes()], |row| {
            Ok(Placement {
                context_id: row.get(0).map(Uuid::from_bytes)?,
                volume_id: row.get(1).map(Uuid::from_bytes)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let mut usages = db.prepare_cached(
        "SELECT use_id, context_id, target_id, target_kind, use_code, anchor_id, binding_no,
                operation_id, created_utc_ms, detached_utc_ms, was_used
         FROM idea_uses WHERE idea_id = ?1 ORDER BY use_id",
    )?;
    let rows = usages.query_map([id.as_bytes()], |row| {
        Ok(Usage {
            use_id: row.get(0).map(Uuid::from_bytes)?,
            context_id: row.get(1).map(Uuid::from_bytes)?,
            target_id: row.get(2).map(Uuid::from_bytes)?,
            target_kind: row.get(3)?,
            use_code: row.get(4)?,
            anchor_id: row.get::<_, Option<[u8; 16]>>(5)?.map(Uuid::from_bytes),
            binding_no: row.get(6)?,
            operation_id: row.get(7).map(Uuid::from_bytes)?,
            created_utc_ms: row.get(8)?,
            detached_utc_ms: row.get(9)?,
            was_used: row.get(10)?,
            external_context: false,
            external_target: None,
        })
    })?;
    idea.usages = rows.collect::<Result<_, _>>()?;
    Ok(Some(idea))
}

pub(super) fn library_ideas_used_in_scope(
    db: &Connection,
    selection: &PackageSelection,
) -> Result<BTreeSet<Uuid>, AppError> {
    // Lượt dùng đã áp vào ngữ cảnh được chọn cũng kéo ý Thư viện vào ảnh chụp.
    let mut query = db.prepare(
        "SELECT DISTINCT u.idea_id, c.scope_id FROM idea_uses u
         JOIN contexts c ON c.context_id = u.context_id
         JOIN objects o ON o.object_id = u.idea_id
         JOIN scopes s ON s.scope_id = o.owner_scope_id
         WHERE s.scope_kind = 'library'",
    )?;
    let mut ideas = BTreeSet::new();
    for row in query.query_map([], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?)))
    })? {
        let (idea, scope) = row?;
        if selection.contains_scope(scope) {
            ideas.insert(idea);
        }
    }
    Ok(ideas)
}

pub(super) fn context_scope(db: &Connection, context: Uuid) -> Result<(Uuid, bool), AppError> {
    Ok(db.query_row(
        "SELECT c.scope_id, s.scope_kind = 'library' FROM contexts c
         JOIN scopes s ON s.scope_id = c.scope_id WHERE c.context_id = ?1",
        [context.as_bytes()],
        |row| Ok((row.get(0).map(Uuid::from_bytes)?, row.get(1)?)),
    )?)
}

pub(super) fn is_library_scope(db: &Connection, scope: Uuid) -> Result<bool, AppError> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM scopes WHERE scope_id = ?1 AND scope_kind = 'library')",
        [scope.as_bytes()],
        |row| row.get(0),
    )?)
}

pub(super) fn includes_target(
    db: &Connection,
    selection: &PackageSelection,
    id: Uuid,
    kind: &str,
) -> Result<bool, AppError> {
    if kind == "context" {
        let (scope, library) = context_scope(db, id)?;
        // Ảnh chụp gói chọn phần vẫn mang các ngữ cảnh gốc của Thư viện.
        return Ok(library || selection.contains_scope(scope));
    }
    Ok(kind == "library" || selection.contains_object(id))
}

pub(super) fn require_doc(db: &Connection, id: Uuid) -> Result<(), AppError> {
    let exists: bool = db.query_row(
        "SELECT EXISTS (SELECT 1 FROM docs WHERE doc_id = ?1)",
        [id.as_bytes()],
        |row| row.get(0),
    )?;
    if !exists {
        return Err(unreadable(format!("Missing Idea body document {id}")));
    }
    Ok(())
}

/// Từ chối bản sao trỏ Doc nội dung của ý khác: sửa một ý sẽ đổi cả ý kia (P-K11).
pub(super) fn require_own_docs(
    db: &Connection,
    records: &[Value],
    context: &ImportLoadContext,
) -> Result<(), AppError> {
    let mut shared = db.prepare_cached(
        "SELECT EXISTS (SELECT 1 FROM ideas own JOIN ideas other USING (body_doc_id)
                        WHERE own.idea_id = ?1 AND other.idea_id <> own.idea_id)",
    )?;
    for value in records {
        let id = IdeaRecord::parse(value)?.id;
        if context.copy_origin(id).is_some() && shared.query_row([id.as_bytes()], |r| r.get(0))? {
            return Err(unreadable(format!(
                "Copied Idea {id} shares its body document with another Idea"
            )));
        }
    }
    Ok(())
}

/// Cách ghi một ý. `Replace` sửa tại chỗ vì lượt dùng, mốc gieo thu hoạch trỏ tới các hàng này.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Restore,
    Add,
    Replace,
}

/// Ghi ý, thẻ và vị trí. Nơi dùng ghi riêng ở `load_usage`, sau khi mọi mô-đun đã nạp.
pub(super) fn load(tx: &Transaction<'_>, idea: &IdeaRecord, mode: Mode) -> Result<(), AppError> {
    let scope = idea.owner_scope_id.as_bytes();
    let id = idea.id.as_bytes();
    let owner_exists: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM scopes WHERE scope_id = ?1)",
        [scope],
        |row| row.get(0),
    )?;
    if !owner_exists {
        return Err(AppError::new("db.integrity").with_detail("Missing Idea owner scope"));
    }
    let matches = tx
        .query_row(
            "SELECT kind = ?2 AND owner_scope_id IS ?3 AND presence = 'present'
             AND lifecycle <> 'purged_stub' FROM objects WHERE object_id = ?1",
            params![id, IDEA_KIND, scope],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    match matches {
        Some(true) => {}
        Some(false) => {
            return Err(AppError::new("db.integrity")
                .with_detail("Registered Idea has a different kind or owner scope"));
        }
        None => create_object(
            tx,
            idea.id,
            IDEA_KIND,
            Some(idea.owner_scope_id),
            idea.created_utc_ms,
        )?,
    }
    if let Some(doc) = idea.body_doc_id {
        require_doc(tx, doc)?;
    }
    if mode == Mode::Replace {
        // Trạng thái Lưu trữ nằm ở `objects` nên không bị chạm.
        let changed = tx.execute(
            "UPDATE ideas SET title = ?2, body_doc_id = ?3, lifecycle_code = ?4,
                    created_utc_ms = ?5, updated_utc_ms = ?6
             WHERE idea_id = ?1",
            params![
                id,
                idea.title,
                idea.body_doc_id.as_ref().map(Uuid::as_bytes),
                idea.lifecycle_code,
                idea.created_utc_ms,
                idea.updated_utc_ms
            ],
        )?;
        if changed == 0 {
            return Err(AppError::new("db.integrity").with_detail("Missing Idea row to replace"));
        }
        tx.execute("DELETE FROM idea_tag_links WHERE idea_id = ?1", [id])?;
        replace_placements(tx, idea)?;
    } else {
        tx.execute(
            "INSERT INTO ideas (idea_id, title, body_doc_id, status_code, lifecycle_code,
                                created_utc_ms, updated_utc_ms)
             VALUES (?1, ?2, ?3, 'unused', ?4, ?5, ?6)",
            params![
                id,
                idea.title,
                idea.body_doc_id.as_ref().map(Uuid::as_bytes),
                idea.lifecycle_code,
                idea.created_utc_ms,
                idea.updated_utc_ms
            ],
        )?;
    }
    for tag in &idea.tags {
        let tag_id = tag.tag_id.as_bytes();
        let inserted = tx.execute(
            "INSERT INTO idea_tags (tag_id, scope_id, name, color) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(tag_id) DO NOTHING",
            params![tag_id, scope, tag.name, tag.color],
        )?;
        // Khi nhập, thẻ của máy được giữ dù gói ghi tên hay màu khác.
        if inserted == 0 && mode == Mode::Restore {
            let same: bool = tx.query_row(
                "SELECT scope_id = ?2 AND name = ?3 AND color IS ?4 FROM idea_tags WHERE tag_id = ?1",
                params![tag_id, scope, tag.name, tag.color],
                |row| row.get(0),
            )?;
            if !same {
                return Err(AppError::new("db.integrity").with_detail("Stored Idea tag differs"));
            }
        }
        tx.execute(
            "INSERT INTO idea_tag_links (idea_id, tag_id) VALUES (?1, ?2)",
            params![id, tag_id],
        )?;
    }
    for placement in &idea.placements {
        let inserted = tx.execute(
            "INSERT INTO idea_placements (context_id, idea_id, volume_id)
             SELECT ?1, ?2, ?3
             WHERE EXISTS (SELECT 1 FROM contexts WHERE context_id = ?1 AND scope_id = ?4)
               AND EXISTS (SELECT 1 FROM volumes WHERE volume_id = ?3 AND story_id = ?4)",
            params![
                placement.context_id.as_bytes(),
                id,
                placement.volume_id.as_bytes(),
                scope
            ],
        )?;
        if inserted == 0 {
            return Err(AppError::new("db.integrity").with_detail(
                "Idea placement context and volume must belong to the Idea owner scope",
            ));
        }
    }
    Ok(())
}

/// Thêm một nơi dùng, hoặc sửa tại chỗ nơi dùng cùng ID của chính ý đó. Mốc gieo, thu hoạch
/// trỏ tới hàng này nên không xóa rồi chèn. Khóa ngoại đòi đích đã có trong sổ đối tượng.
pub(super) fn load_usage(tx: &Transaction<'_>, idea: Uuid, usage: &Usage) -> Result<(), AppError> {
    let written = tx
        .prepare_cached(
            "INSERT INTO idea_uses (use_id, idea_id, context_id, target_id, target_kind, use_code,
                                   anchor_id, binding_no, operation_id, created_utc_ms,
                                   detached_utc_ms, was_used)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT (use_id) DO UPDATE SET
                 context_id = excluded.context_id, target_id = excluded.target_id,
                 target_kind = excluded.target_kind, use_code = excluded.use_code,
                 anchor_id = excluded.anchor_id, binding_no = excluded.binding_no,
                 operation_id = excluded.operation_id, created_utc_ms = excluded.created_utc_ms,
                 detached_utc_ms = excluded.detached_utc_ms, was_used = excluded.was_used
             WHERE idea_uses.idea_id = excluded.idea_id",
        )?
        .execute(params![
            usage.use_id.as_bytes(),
            idea.as_bytes(),
            usage.context_id.as_bytes(),
            usage.target_id.as_bytes(),
            usage.target_kind,
            usage.use_code,
            usage.anchor_id.as_ref().map(Uuid::as_bytes),
            usage.binding_no,
            usage.operation_id.as_bytes(),
            usage.created_utc_ms,
            usage.detached_utc_ms,
            usage.was_used,
        ])?;
    if written == 0 {
        return Err(AppError::new("db.integrity").with_detail("Idea usage ID is already taken"));
    }
    Ok(())
}

/// Truyện dùng chung ý của Thư viện vừa gắn vào bài của nó, như khi bài dời vào (P-G75).
pub(super) fn share_with_story(
    tx: &Transaction<'_>,
    idea: &IdeaRecord,
    usage: &Usage,
) -> Result<(), AppError> {
    let (scope, in_library) = context_scope(tx, usage.context_id)?;
    if !in_library && is_library_scope(tx, idea.owner_scope_id)? {
        carry_shared_ref(tx, scope, idea.id, IDEA_KIND, usage.created_utc_ms)?;
    }
    Ok(())
}

// Lượt hoàn tác của Quyển ghi lại chỗ cũ của ý, nên mọi chỗ xếp đổi phải báo như khi dời tay.
fn replace_placements(tx: &Transaction<'_>, idea: &IdeaRecord) -> Result<(), AppError> {
    let mut query =
        tx.prepare_cached("SELECT context_id, volume_id FROM idea_placements WHERE idea_id = ?1")?;
    let local: BTreeSet<(Uuid, Uuid)> = query
        .query_map([idea.id.as_bytes()], |row| {
            Ok((
                row.get(0).map(Uuid::from_bytes)?,
                row.get(1).map(Uuid::from_bytes)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let incoming = idea
        .placements
        .iter()
        .map(|placement| (placement.context_id, placement.volume_id))
        .collect();
    let moved: BTreeSet<Uuid> = local
        .symmetric_difference(&incoming)
        .map(|(context, _)| *context)
        .collect();
    for context in moved {
        invalidate_volume_undo_placement(tx, ContextId(context), idea.id)?;
    }
    tx.execute(
        "DELETE FROM idea_placements WHERE idea_id = ?1",
        [idea.id.as_bytes()],
    )?;
    Ok(())
}
