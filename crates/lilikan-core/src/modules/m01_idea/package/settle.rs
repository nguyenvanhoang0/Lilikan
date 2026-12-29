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
