//! Luật hòa giải khi nhập: thẻ, lượt dùng và chỗ xếp Quyển đã có ở máy.
//! Nạp, so trước khi nhập và hậu kiểm gọi cùng các hàm này. Phục hồi không dùng.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{
    records::{IdeaRecord, Tag},
    storage,
};
use crate::common::error::AppError;

/// Trỏ thẻ của gói về thẻ ở máy, theo ID rồi theo tên trong phạm vi.
/// Tên và màu ở máy được giữ. Thẻ máy chưa có thì để nguyên cho bước nạp thêm.
pub(super) fn tags(db: &Connection, idea: &mut IdeaRecord) -> Result<(), AppError> {
    let mut query = db.prepare_cached(
        "SELECT tag_id, name, color FROM idea_tags
         WHERE scope_id = ?1 AND (tag_id = ?2 OR name = ?3)
         ORDER BY tag_id = ?2 DESC LIMIT 1",
    )?;
    for tag in &mut idea.tags {
        let local = query
            .query_row(
                params![
                    idea.owner_scope_id.as_bytes(),
                    tag.tag_id.as_bytes(),
                    tag.name
                ],
                |row| {
                    Ok(Tag {
                        tag_id: row.get(0).map(Uuid::from_bytes)?,
                        name: row.get(1)?,
                        color: row.get(2)?,
                    })
                },
            )
            .optional()?;
        if let Some(local) = local {
            *tag = local;
        }
    }
    idea.sort();
    // Hai thẻ của gói có thể cùng về một thẻ ở máy: một theo ID, một theo tên.
    idea.tags.dedup_by_key(|tag| tag.tag_id);
    Ok(())
}

/// Đưa nơi dùng ở một Bản thảo về đúng nơi bài đang đứng: bài dời giữa Thư viện và Truyện sau khi xuất gói
/// thì mọi nơi dùng của nó đã đi theo (P-G75), nên ngữ cảnh trong gói không phải là một khác biệt (P-G90).
/// Ý của Truyện không gắn được vào bài ở Thư viện: lượt đang gắn thì bỏ, lượt đã gỡ thì để nguyên ở lịch sử
/// của Truyện. Trả các lượt đã đổi nơi.
pub(super) fn contexts(db: &Connection, idea: &mut IdeaRecord) -> Result<BTreeSet<Uuid>, AppError> {
    let is_shared = storage::is_library_scope(db, idea.owner_scope_id)?;
    // Bản thảo chỉ có đầu ở một ngữ cảnh. Bài có đầu ở nhiều nhánh thì không phải bài vừa dời.
    let mut heads = db.prepare_cached(
        "SELECT h.context_id, s.scope_kind = 'library' FROM doc_heads h
         JOIN contexts c USING (context_id) JOIN scopes s USING (scope_id) WHERE h.doc_id = ?1",
    )?;
    let mut moved = BTreeSet::new();
    let mut kept = Vec::with_capacity(idea.usages.len());
    for mut usage in idea.usages.drain(..) {
        if usage.target_kind == "doc" {
            let places = heads
                .query_map([usage.target_id.as_bytes()], |row| {
                    Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, bool>(1)?))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            if let [(context, in_library)] = places[..]
                && context != usage.context_id
            {
                if is_shared || !in_library {
                    usage.context_id = context;
                    moved.insert(usage.use_id);
                } else if usage.detached_utc_ms.is_none() {
                    continue;
                }
            }
        }
        kept.push(usage);
    }
    idea.usages = kept;
    Ok(moved)
}

/// Coi hai lượt đang gắn cùng ngữ cảnh, cùng đích là một và dùng ID của máy.
/// Lượt máy có ID nằm trong gói đã có bản ghi riêng nên không nhận thay lượt khác.
pub(super) fn usages(db: &Connection, idea: &mut IdeaRecord) -> Result<(), AppError> {
    let mut taken: BTreeSet<Uuid> = idea.usages.iter().map(|usage| usage.use_id).collect();
    let mut attached = db.prepare_cached(
        "SELECT use_id, operation_id FROM idea_uses
         WHERE idea_id = ?1 AND context_id = ?2 AND target_id = ?3 AND detached_utc_ms IS NULL
         ORDER BY use_id",
    )?;
    for usage in &mut idea.usages {
        if usage.detached_utc_ms.is_some() {
            continue;
        }
        let local = attached
            .query_map(
                params![
                    idea.id.as_bytes(),
                    usage.context_id.as_bytes(),
                    usage.target_id.as_bytes()
                ],
                |row| {
                    Ok((
                        row.get(0).map(Uuid::from_bytes)?,
                        row.get(1).map(Uuid::from_bytes)?,
                    ))
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;
        if local.iter().any(|(id, _)| *id == usage.use_id) {
            continue;
        }
        if let Some((id, operation)) = local.into_iter().find(|(id, _)| !taken.contains(id)) {
            taken.insert(id);
            usage.use_id = id;
            usage.operation_id = operation;
        }
    }
    idea.sort();
    Ok(())
}

/// Bỏ chỗ xếp vào Quyển không có ở máy, vì Truyện được chọn Giữ.
/// Quyển có thật nhưng thuộc Truyện khác vẫn để bước nạp từ chối.
pub(super) fn placements(db: &Connection, idea: &mut IdeaRecord) -> Result<(), AppError> {
    let mut volume = db.prepare_cached("SELECT 1 FROM volumes WHERE volume_id = ?1")?;
    let mut kept = Vec::with_capacity(idea.placements.len());
    for placement in idea.placements.drain(..) {
        if volume.exists([placement.volume_id.as_bytes()])? {
            kept.push(placement);
        }
    }
    idea.placements = kept;
    Ok(())
}

/// Ý ở máy có đúng nội dung đã hòa giải. Lượt dùng chỉ có ở máy không tính là khác.
pub(super) fn is_stored(db: &Connection, mut idea: IdeaRecord) -> Result<bool, AppError> {
    let Some(mut local) = storage::read(db, idea.id)? else {
        return Ok(false);
    };
    let known = std::mem::take(&mut local.usages);
    let usages = std::mem::take(&mut idea.usages);
    Ok(idea == local && usages.iter().all(|usage| known.contains(usage)))
}
