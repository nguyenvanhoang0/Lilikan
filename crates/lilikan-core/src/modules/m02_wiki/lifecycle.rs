//! Gộp hồ sơ, đích `ref` của Wiki và hoàn tác theo các vị trí đã ghi bền.

use crate::contracts::profile_merge::{
    ProfileMerge, ProfileMergeHook, ProfileMergeLog, ReviewItem, ReviewKind,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

use super::{
    PROFILE_KIND, candidates::sync_reviews, invalid, profile::emit_profile_changed,
    require_wiki_enabled,
};
use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError, id::OpId},
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};

mod bodies;
mod fields;
mod preview;
pub(super) use preview::has_incoming_uses;
pub use preview::{
    MergeBlock, MergeEntry, MergePreview, MergeSide, MergeTotals, list_merges, preview_merge,
};
mod purge;
pub use bodies::{HiddenBodies, HiddenSection};
pub(super) use bodies::{MovedBody, displaced_bodies, displaced_in};
use bodies::{Pair, covered_bodies, hidden_bodies};
use fields::{ChoiceLog, CopiedRefs, Plan, self_fields};
pub(super) use fields::{Dropped, MovedProfile, NOT_COPIED, ShownFields};
pub use fields::{MergeAddition, MergeChoice, MergeConflict, MergeContent, MergeField, MergePick};
#[cfg(test)]
pub(super) use purge::AFTER_PURGE_REVIEWS;
pub use purge::{clean_purged_profiles, purge_profile};

pub(super) const PROFILE_MERGED: &str = "wiki.profile_merged";

#[cfg(test)]
pub(super) const AFTER_MOVING_REFS: &str = "m02_wiki.after_moving_refs";

#[derive(Serialize, Deserialize)]
pub(super) struct MovedLinks {
    #[serde(default)]
    parts: BTreeMap<String, Value>,
    #[serde(default)]
    order: Vec<String>,
    #[serde(default)]
    needs_review: Vec<LoggedReview>,
    wiki_attribute_refs: Vec<(Uuid, i64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replaced_attribute: Option<Uuid>,
    /// Trống ở nhật ký trước P-K09: hoàn tác không đụng mục nào.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) moved_bodies: Vec<MovedBody>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    added_sections: Vec<String>,
    /// Trống ở nhật ký trước P-K22: hoàn tác không đụng trường nào.
    #[serde(default, skip_serializing_if = "MovedProfile::is_empty")]
    profile: MovedProfile,
    /// Trống ở nhật ký ghi trước P-G32 và ở bản sao Truyện: lượt đó không có ai gửi lại.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    totals: Option<MergeTotals>,
}

/// Nhật ký trước P-K12 chỉ ghi ID. Dạng đó chỉ để đọc, lượt gộp mới luôn ghi kèm loại.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum LoggedReview {
    Item(ReviewItem),
    Id(Uuid),
}

struct MergeLog {
    source: Uuid,
    destination: Uuid,
    moved_links: String,
    dropped: String,
    undone_at: Option<UtcMs>,
}

/// Gộp đích `ref` trong một giao dịch và dùng `op_id` làm ID nhật ký chống lặp.
/// Tự gộp trả `input.invalid`; hồ sơ đã gộp đi trả `conflict.state`. Không gộp được vì một lý do
/// của [`MergeBlock`] cũng trả `conflict.state`, `detail` là `{"reason": mã}`.
/// Bài của nguồn sang đích, đủ mọi bài có chữ. Có trường hai bên ghi khác nhau thì trả `input.invalid`
/// vì lượt này không mang lựa chọn nào.
pub fn merge_profiles(
    vault: &Vault,
    op_id: OpId,
    source: Uuid,
    destination: Uuid,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    Ok(merge_profiles_with_hooks(vault, op_id, source, destination, now, &[])?.merge_id)
}

/// Kết quả giữ nguyên khi gửi lại cùng lượt.
#[derive(Debug, PartialEq, Eq)]
pub struct MergeOutcome {
    pub merge_id: Uuid,
    pub needs_review: Vec<ReviewItem>,
    /// Bài vốn đang hiện nay khuất vì mục ở đích đang ẩn, gom theo các mục phải hiện lại.
    pub hidden_bodies: Vec<HiddenBodies>,
    pub totals: MergeTotals,
}

fn decode(raw: &str) -> Result<MovedLinks, AppError> {
    serde_json::from_str(raw).map_err(|e| AppError::new("db.integrity").with_detail(e.to_string()))
}

/// M2 không đọc bảng của mô-đun khác, nên hỏi từng chủ về các ID chưa có loại.
fn name_reviews(
    tx: &Transaction<'_>,
    logged: Vec<LoggedReview>,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<Vec<ReviewItem>, AppError> {
    let mut items = Vec::with_capacity(logged.len());
    for entry in logged {
        let id = match entry {
            LoggedReview::Item(item) => {
                items.push(item);
                continue;
            }
            LoggedReview::Id(id) => id,
        };
        let mut kind = ReviewKind::Unknown;
        for hook in hooks {
            if let Some(found) = hook.review_kind(tx, id)? {
                kind = found;
                break;
            }
        }
        items.push(ReviewItem { kind, id });
    }
    Ok(items)
}

/// Gộp trong một giao dịch. Lỗi điểm nối hủy cả thay đổi tham chiếu và Lưu trữ.
pub fn merge_profiles_with_hooks(
    vault: &Vault,
    op_id: OpId,
    source: Uuid,
    destination: Uuid,
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<MergeOutcome, AppError> {
    merge(vault, op_id, source, destination, None, &[], now, hooks)
}

/// Gộp đúng điều tác giả đã xem ở [`preview_merge`]. Hai hồ sơ hoặc chỗ dùng đã đổi từ lúc đó trả
/// `conflict.stale`, không ghi gì. `choices` phải nêu đúng mọi trường khác nhau ở bản xem trước, thiếu hay
/// thừa trả `input.invalid`. Gửi lại lượt đã gộp trả kết quả cũ, không so dấu và lựa chọn.
#[allow(clippy::too_many_arguments)]
pub fn merge_previewed(
    vault: &Vault,
    op_id: OpId,
    source: Uuid,
    destination: Uuid,
    stamp: &str,
    choices: &[MergeChoice],
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<MergeOutcome, AppError> {
    merge(
        vault,
        op_id,
        source,
        destination,
        Some(stamp),
        choices,
        now,
        hooks,
    )
}

#[allow(clippy::too_many_arguments)]
fn merge(
    vault: &Vault,
    op_id: OpId,
    source: Uuid,
    destination: Uuid,
    stamp: Option<&str>,
    choices: &[MergeChoice],
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<MergeOutcome, AppError> {
    if source == destination {
        return Err(invalid("destination"));
    }
    vault.write(DbFile::Workspace, |tx| {
        let merge_id = op_id.0;
        if let Some(previous) = read_merge(tx, merge_id)? {
            if previous.source == source
                && previous.destination == destination
                && previous.undone_at.is_none()
            {
                let log = decode(&previous.moved_links)?;
                let (scope, _) = profile_state(tx, destination)?;
                return Ok(MergeOutcome {
                    merge_id,
                    hidden_bodies: hidden_bodies(tx, scope, destination, &log.moved_bodies)?,
                    needs_review: name_reviews(tx, log.needs_review, hooks)?,
                    totals: log.totals.unwrap_or_default(),
                });
            }
            return Err(state_conflict("Merge operation already used"));
        }
        let (scope_id, totals, plan) = preview::check(tx, source, destination, stamp, hooks)?;

        // Thứ tự phải theo nhật ký qua phục hồi và nhập gói, kể cả khi đồng hồ lùi.
        // Giữ cả mốc đã hoàn tác. Giờ sự kiện và điểm nối vẫn dùng now. Tính cả các lượt vào nguồn
        // để danh sách xếp lượt đưa nguồn đi tiếp lên trước chúng.
        let latest: Option<UtcMs> = tx.query_row(
            "SELECT MAX(merged_utc_ms) FROM wiki_merges WHERE kept_profile_id IN (?1, ?2)",
            [destination.as_bytes(), source.as_bytes()],
            |row| row.get(0),
        )?;
        let merged_at = match latest {
            Some(last) if last >= now => last
                .checked_add(1)
                .ok_or_else(|| state_conflict("Wiki merge timestamp exhausted"))?,
            _ => now,
        };

        let pair = Pair {
            merge_id,
            scope: scope_id,
            source,
            destination,
        };
        pair.add_types(tx, &plan)?;
        let mut moved = tx.prepare(
            "UPDATE wiki_attribute_refs SET target_id = ?2
             WHERE target_id = ?1 AND target_kind = ?3 RETURNING attribute_id, position",
        )?;
        let mut positions = moved
            .query_map(
                params![source.as_bytes(), destination.as_bytes(), PROFILE_KIND],
                |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
            )?
            .collect::<Result<Vec<_>, _>>()?;
        positions.sort_unstable();
        let (moved_bodies, mut added_sections) = pair.move_bodies(tx)?;
        // Sau khi mọi chỗ trỏ tới nguồn đã sang đích, để nối danh sách không thành trùng.
        let (profile, dropped) = pair.move_fields(tx, plan, choices, &mut added_sections, now)?;
        breakpoint!(AFTER_MOVING_REFS);

        let op = ProfileMerge {
            op_id,
            scope_id,
            source,
            destination,
            now,
        };
        let mut parts = BTreeMap::new();
        let mut order = Vec::new();
        let changed = positions.iter().map(|(id, _)| *id).chain(profile.written());
        let mut needs_review: Vec<_> = self_fields(tx, destination, &changed.collect())?
            .into_iter()
            .map(|id| ReviewItem {
                kind: ReviewKind::SelfField,
                id,
            })
            .collect();
        let mut duplicates = vec![];
        for hook in hooks {
            let part = hook.merge(tx, &op)?;
            needs_review.extend(part.needs_review);
            duplicates.extend(part.duplicates);
            if !part.log.is_null() {
                if parts.insert(hook.part().to_owned(), part.log).is_some() {
                    return Err(state_conflict("Duplicate merge part"));
                }
                order.push(hook.part().to_owned());
            }
        }
        if !duplicates.is_empty() {
            for hook in hooks {
                let mut fresh = Value::Null;
                let log = parts.get_mut(hook.part()).unwrap_or(&mut fresh);
                needs_review.extend(hook.merge_relations(tx, &op, &duplicates, log)?);
                // Có thể chỉ chuyển giá trị quan hệ mà không chuyển dữ kiện hồ sơ.
                if !fresh.is_null() {
                    order.push(hook.part().to_owned());
                    parts.insert(hook.part().to_owned(), fresh);
                }
            }
            let mut seen = std::collections::BTreeSet::new();
            needs_review.retain(|item: &ReviewItem| seen.insert(item.id));
        }
        let hidden_bodies = hidden_bodies(tx, scope_id, destination, &moved_bodies)?;
        let moved_links = encode(&MovedLinks {
            parts,
            order,
            needs_review: needs_review
                .iter()
                .copied()
                .map(LoggedReview::Item)
                .collect(),
            wiki_attribute_refs: positions,
            replaced_attribute: None,
            moved_bodies,
            added_sections,
            profile,
            totals: Some(totals.clone()),
        })?;
        tx.execute(
            "INSERT INTO wiki_merges (merge_id, kept_profile_id, merged_profile_id,
                                      field_choices, moved_links, dropped, merged_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                merge_id.as_bytes(),
                destination.as_bytes(),
                source.as_bytes(),
                encode(&ChoiceLog { choices })?,
                moved_links,
                encode(&dropped)?,
                merged_at
            ],
        )?;
        tx.execute(
            "INSERT INTO wiki_redirects (from_profile_id, to_profile_id, merge_id)
             VALUES (?1, ?2, ?3)",
            params![
                source.as_bytes(),
                destination.as_bytes(),
                merge_id.as_bytes()
            ],
        )?;
        sync_reviews(tx, &BTreeSet::new(), now)?;
        append_core_event(
            tx,
            &NewCoreEvent {
                event_kind: PROFILE_MERGED,
                scope_id: Some(scope_id),
                context_id: None,
                object_id: Some(source),
                object_kind: Some(PROFILE_KIND),
                payload: Some(&json!({"op_id": merge_id, "items": [source, destination]})),
            },
            now,
        )?;
        Ok(MergeOutcome {
            merge_id,
            needs_review,
            hidden_bodies,
            totals,
        })
    })
}

fn encode(log: &impl Serialize) -> Result<String, AppError> {
    serde_json::to_string(log)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

/// Ghi giá trị đầu tiên tác giả thay hay xóa vào mỗi nhật ký gộp còn hiệu lực đã chuyển một đích của
/// nó, hoặc đã chép hay nối thêm vào nó.
pub(super) fn record_replacement(tx: &Transaction<'_>, attribute_id: Uuid) -> Result<(), AppError> {
    // Cùng giao dịch với lần sửa vì vị trí và UUID đích có thể được tác giả tạo lại y hệt.
    tx.execute(
        "UPDATE wiki_merges SET moved_links = json_set(moved_links, '$.replaced_attribute', ?1)
         WHERE undone_utc_ms IS NULL AND instr(moved_links, ?1) > 0
           AND json_extract(moved_links, '$.replaced_attribute') IS NULL
           AND (EXISTS (
             SELECT 1 FROM json_each(wiki_merges.moved_links, '$.wiki_attribute_refs') AS moved
             WHERE json_extract(moved.value, '$[0]') = ?1
           ) OR EXISTS (
             SELECT 1 FROM json_each(wiki_merges.moved_links, '$.profile.fields') AS field
             WHERE json_extract(field.value, '$.to') = ?1
               AND coalesce(json_extract(field.value, '$.added'),
                            json_type(field.value, '$.refs') IS NOT NULL)
           ))",
        [attribute_id.to_string()],
    )?;
    Ok(())
}

/// Hoàn tác các vị trí đã ghi và bỏ chuyển hướng cùng giao dịch.
/// Trả `conflict.state` nếu vị trí đã đổi hoặc hồ sơ không còn dùng được để hoàn tác.
pub fn undo_merge(vault: &Vault, merge_id: Uuid, now: UtcMs) -> Result<(), AppError> {
    undo_merge_with_hooks(vault, merge_id, now, &[])
}

/// Chỉ gỡ lượt mới nhất còn hiệu lực ở đích. Sai thứ tự trả `conflict.state`
/// kèm ID lượt phải gỡ trước. Thiếu điểm nối hoặc hàng đã đổi cũng trả `conflict.state`.
pub fn undo_merge_with_hooks(
    vault: &Vault,
    merge_id: Uuid,
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let log = read_merge(tx, merge_id)?
            .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki merge not found"))?;
        if log.undone_at.is_some() {
            return Ok(());
        }
        let scope_id = active_scope(tx, log.source)?;
        active_scope(tx, log.destination)?;
        // Các lượt có thể cùng giữ một hàng trùng. Chỉ gỡ lượt cuối còn hiệu lực, nên nêu lượt
        // phải gỡ trước, kể cả lượt đã đưa hồ sơ đích đi tiếp.
        if let Some(blocker) = preview::blocker(tx, merge_id)? {
            return Err(state_conflict(&blocker.to_string()));
        }
        require_wiki_enabled(tx, scope_id)?;
        let mut moved = decode(&log.moved_links)?;
        let op = ProfileMerge {
            op_id: OpId(merge_id),
            scope_id,
            source: log.source,
            destination: log.destination,
            now,
        };
        // Thứ tự truyền điểm nối có thể khác sau khi mở lại kho.
        for key in moved.order.iter().rev() {
            let part = moved
                .parts
                .remove(key)
                .ok_or_else(|| state_conflict("Missing merge log"))?;
            let hook = hooks
                .iter()
                .find(|h| h.part() == key)
                .ok_or_else(|| state_conflict("Missing merge hook"))?;
            hook.undo(tx, &op, &part)?;
        }
        if !moved.parts.is_empty() {
            return Err(state_conflict("Incomplete merge order"));
        }
        if moved.replaced_attribute.is_some() {
            return Err(state_conflict(
                "Moved Wiki reference was replaced after merge",
            ));
        }
        let pair = Pair {
            merge_id,
            scope: scope_id,
            source: log.source,
            destination: log.destination,
        };
        if !pair.unchanged(tx, &moved.profile)? {
            return Err(state_conflict("Merged Wiki field changed after merge"));
        }
        let dropped: Vec<Dropped> = serde_json::from_str(&log.dropped)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
        pair.return_fields(tx, &moved.profile, &dropped, hooks)?;
        let copied = CopiedRefs::read(tx, merge_id)?;
        let mut restore = tx.prepare(
            "UPDATE wiki_attribute_refs SET target_id = ?1
             WHERE attribute_id = ?2 AND position = ?3 AND target_id = ?4 AND target_kind = ?5",
        )?;
        let mut restore = |(attribute_id, position): (Uuid, i64)| {
            restore.execute(params![
                log.source.as_bytes(),
                attribute_id.as_bytes(),
                position,
                log.destination.as_bytes(),
                PROFILE_KIND,
            ])
        };
        for place in moved.wiki_attribute_refs {
            if restore(place)? != 1 && !copied.taken_back(place) {
                return Err(state_conflict("Moved Wiki reference changed after merge"));
            }
            // Lượt gộp khác có thể đã chép chỗ này sang hồ sơ giữ lại của nó.
            for copy in copied.copies(place) {
                restore(copy)?;
            }
        }
        pair.return_bodies(tx, &moved.moved_bodies, &moved.added_sections)?;
        pair.remove_types(tx, &moved.profile)?;
        if tx.execute(
            "DELETE FROM wiki_redirects
             WHERE from_profile_id = ?1 AND to_profile_id = ?2 AND merge_id = ?3",
            params![
                log.source.as_bytes(),
                log.destination.as_bytes(),
                merge_id.as_bytes()
            ],
        )? != 1
        {
            return Err(state_conflict("Wiki merge redirect changed"));
        }
        tx.execute(
            "UPDATE wiki_merges SET undone_utc_ms = ?2 WHERE merge_id = ?1",
            params![merge_id.as_bytes(), now],
        )?;
        sync_reviews(tx, &BTreeSet::new(), now)?;
        // Cả hai đích tìm kiếm đổi: tên nguồn về ID cũ và rời khỏi hồ sơ từng giữ nó.
        emit_profile_changed(tx, OpId(merge_id), scope_id, log.source, now)?;
        emit_profile_changed(tx, OpId(merge_id), scope_id, log.destination, now)
    })
}

/// Phân giải ID Wiki hiện hành, kể cả khi đích là `purged_stub`.
/// Vòng chuyển hướng trong dữ liệu trả `db.integrity`.
pub fn resolve_profile(vault: &Vault, id: Uuid) -> Result<Uuid, AppError> {
    vault.read(DbFile::Workspace, |conn| resolve_profile_in(conn, id))
}

pub(super) fn resolve_profile_in(conn: &Connection, id: Uuid) -> Result<Uuid, AppError> {
    // UNION chỉ giữ mỗi ID một lần để dừng được nếu dữ liệu có vòng chuyển hướng.
    conn.query_row(
        "WITH RECURSIVE path(id) AS (
           SELECT ?1 UNION
           SELECT r.to_profile_id FROM path JOIN wiki_redirects AS r ON r.from_profile_id = path.id
         )
         SELECT path.id FROM path
         WHERE NOT EXISTS (SELECT 1 FROM wiki_redirects AS r WHERE r.from_profile_id = path.id)",
        [id.as_bytes()],
        |row| row.get(0).map(Uuid::from_bytes),
    )
    .optional()?
    .ok_or_else(|| AppError::new("db.integrity").with_detail("Wiki redirect cycle"))
}

/// Đếm giá trị M2 đang trỏ tới đích, tính mỗi giá trị một lần dù có nhiều vị trí.
pub fn count_ref_uses(vault: &Vault, target: Uuid) -> Result<i64, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        Ok(conn.query_row(
            &format!(
                "SELECT count(DISTINCT a.attribute_id) FROM wiki_attribute_refs r
                 JOIN wiki_attributes a ON a.attribute_id = r.attribute_id
                 WHERE r.target_id = ?1 AND r.target_kind = ?2 AND {NOT_COPIED}"
            ),
            params![target.as_bytes(), PROFILE_KIND],
            |row| row.get(0),
        )?)
    })
}

/// Phạm vi sở hữu và vòng đời. Hồ sơ không còn hiện diện đọc như đã xóa.
fn profile_state(conn: &Connection, id: Uuid) -> Result<(Uuid, String), AppError> {
    conn.query_row(
        "SELECT o.owner_scope_id, iif(o.presence = 'present', o.lifecycle, 'purged_stub')
         FROM wiki_profiles AS p JOIN objects AS o ON o.object_id = p.profile_id
         WHERE p.profile_id = ?1 AND o.kind = ?2",
        params![id.as_bytes(), PROFILE_KIND],
        |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki profile not found"))
}

pub(super) fn active_scope(conn: &Connection, id: Uuid) -> Result<Uuid, AppError> {
    let (scope_id, lifecycle) = profile_state(conn, id)?;
    if lifecycle != "active" {
        return Err(state_conflict("Wiki profile is not active"));
    }
    Ok(scope_id)
}

fn read_merge(conn: &Connection, id: Uuid) -> Result<Option<MergeLog>, AppError> {
    Ok(conn
        .query_row(
            "SELECT merged_profile_id, kept_profile_id, moved_links, undone_utc_ms, dropped
         FROM wiki_merges WHERE merge_id = ?1",
            [id.as_bytes()],
            |row| {
                Ok(MergeLog {
                    source: Uuid::from_bytes(row.get(0)?),
                    destination: Uuid::from_bytes(row.get(1)?),
                    moved_links: row.get(2)?,
                    undone_at: row.get(3)?,
                    dropped: row.get(4)?,
                })
            },
        )
        .optional()?)
}

fn state_conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}

impl ProfileMergeLog for super::WikiReadProvider {
    fn merge_ids(&self, tx: &Transaction<'_>, scope_id: Uuid) -> Result<Vec<Uuid>, AppError> {
        Ok(tx
            .prepare(
                "SELECT m.merge_id FROM wiki_merges m
                 JOIN objects o ON o.object_id = m.kept_profile_id
                 WHERE o.owner_scope_id = ?1 ORDER BY m.merge_id",
            )?
            .query_map([scope_id.as_bytes()], |row| {
                row.get(0).map(Uuid::from_bytes)
            })?
            .collect::<rusqlite::Result<_>>()?)
    }
}
