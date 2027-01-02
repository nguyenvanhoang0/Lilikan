//! Đọc các lượt đưa vào Wiki theo ý, cho phương thức `idea_adoptions` của `wiki.v1`.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, params};
use serde_json::json;
use uuid::Uuid;

use super::{IDEA_KIND, invalid, resolve_profile_in};
use crate::{
    common::error::AppError,
    contracts::{
        validate_id_batch,
        wiki::v1::{
            AdoptionAnchor, AnchorAttachment, AnchorPoint, AnchorSpan, IdeaAdoption,
            IdeaAdoptionsRequest,
        },
    },
    foundation::n3_editor::anchor::{self, Attachment, Boundary},
    modules::m02_wiki::PROFILE_KIND,
};

/// Mọi lượt đưa vào còn hiệu lực của lô ý, xếp theo ý, giờ đưa vào rồi ID lượt. Không xét công tắc Wiki.
/// Lô rỗng, quá 500 ID hoặc lẫn hai phạm vi trả `input.invalid`; ID không phải ý được bỏ qua.
pub(in crate::modules::m02_wiki) fn read_idea_adoptions(
    conn: &Connection,
    request: &IdeaAdoptionsRequest,
) -> Result<Vec<IdeaAdoption>, AppError> {
    validate_id_batch("idea_ids", request.idea_ids.len())?;
    let ids = json!(
        request
            .idea_ids
            .iter()
            .map(|id| id.simple().to_string())
            .collect::<BTreeSet<_>>()
    )
    .to_string();
    let scopes: i64 = conn.query_row(
        "SELECT count(DISTINCT owner_scope_id) FROM objects
         WHERE object_id IN (SELECT unhex(value) FROM json_each(?1))
           AND kind = ?2 AND lifecycle <> 'purged_stub'",
        params![ids, IDEA_KIND],
        |row| row.get(0),
    )?;
    if scopes > 1 {
        return Err(invalid("idea_ids"));
    }

    let mut query = conn.prepare(
        "SELECT a.idea_id, a.adoption_id, a.profile_id, a.adopted_utc_ms, a.source_anchor_id
         FROM wiki_adoptions a JOIN objects o ON o.object_id = a.idea_id AND o.kind = a.idea_kind
         WHERE a.idea_id IN (SELECT unhex(value) FROM json_each(?1)) AND a.idea_kind = ?2
           AND a.removed_utc_ms IS NULL AND o.lifecycle <> 'purged_stub'
         ORDER BY a.idea_id, a.adopted_utc_ms, a.adoption_id",
    )?;
    let rows = query.query_map(params![ids, IDEA_KIND], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            Uuid::from_bytes(row.get(1)?),
            Uuid::from_bytes(row.get(2)?),
            row.get(3)?,
            row.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
        ))
    })?;

    let mut profiles = BTreeMap::new();
    let mut result = Vec::new();
    for row in rows {
        let (idea_id, adoption_id, stored_profile, adopted_utc_ms, anchor_id) = row?;
        let profile = match profiles.get(&stored_profile) {
            Some(profile) => *profile,
            None => {
                let profile = current_profile(conn, stored_profile)?;
                profiles.insert(stored_profile, profile);
                profile
            }
        };
        // Lượt đưa vào hồ sơ đã gộp còn hàng cả khi hồ sơ đích bị xóa vĩnh viễn.
        let Some(profile_id) = profile else {
            continue;
        };
        result.push(IdeaAdoption {
            idea_id,
            adoption_id,
            profile_id,
            adopted_utc_ms,
            anchor: anchor_id.map(|id| read_anchor(conn, id)).transpose()?,
        });
    }
    Ok(result)
}

fn current_profile(conn: &Connection, id: Uuid) -> Result<Option<Uuid>, AppError> {
    let current = resolve_profile_in(conn, id)?;
    let available = conn
        .prepare(
            "SELECT 1 FROM objects
             WHERE object_id = ?1 AND kind = ?2 AND lifecycle <> 'purged_stub'",
        )?
        .exists(params![current.as_bytes(), PROFILE_KIND])?;
    Ok(available.then_some(current))
}

fn read_anchor(conn: &Connection, anchor_id: Uuid) -> Result<AdoptionAnchor, AppError> {
    let binding = anchor::read_current(conn, anchor_id)?
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Adoption anchor is missing"))?;
    let attachment = match binding.attachment {
        Attachment::Exact => AnchorAttachment::Exact,
        Attachment::Relinked => AnchorAttachment::Relinked,
        Attachment::Fuzzy => AnchorAttachment::Fuzzy,
        Attachment::Lost => AnchorAttachment::Lost,
    };
    let point = |boundary: Boundary| AnchorPoint {
        paragraph_id: boundary.paragraph_id,
        offset: boundary.offset,
    };
    // Lần `lost` giữ vùng cũ làm dấu vết; trả ra thì màn sẽ tô nhầm chỗ.
    let span = (attachment != AnchorAttachment::Lost).then(|| AnchorSpan {
        revision_id: binding.range.revision_id,
        start: point(binding.range.start),
        end: point(binding.range.end),
    });
    Ok(AdoptionAnchor {
        anchor_id,
        attachment,
        span,
    })
}
