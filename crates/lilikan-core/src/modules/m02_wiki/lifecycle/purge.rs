//! Bộ dọn Wiki tham gia giao dịch xóa vĩnh viễn của N1.

use std::collections::BTreeSet;

use rusqlite::{Transaction, params};
use uuid::Uuid;

use super::{
    super::{
        PROFILE_KIND,
        candidates::{purge_marks, sync_reviews},
    },
    NOT_COPIED,
};
use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, purge},
            object_registry::Object,
            storage::{DbFile, Vault},
        },
        n2_library::review::{WikiRefReview, enqueue_wiki_ref_review},
    },
};

#[cfg(test)]
pub(in crate::modules::m02_wiki) const AFTER_PURGE_REVIEWS: &str = "m02_wiki.after_purge_reviews";

/// Dọn hồ sơ đã lưu trữ qua N1, kể cả khi Wiki đang tắt, giữ ID cho liên kết đến.
/// Truyền lỗi N1 hoặc bộ dọn để kho hoàn tác cả lượt.
pub fn purge_profile(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        // N1 nhận lại cùng op_id sau khi hàng hồ sơ đã thành stub.
        if !tx
            .prepare("SELECT 1 FROM objects WHERE object_id = ?1 AND kind = ?2")?
            .exists(params![request.root_object_id.as_bytes(), PROFILE_KIND])?
        {
            return Err(AppError::new("notfound.object").with_detail("Wiki profile not found"));
        }
        let clean_wiki =
            |tx: &Transaction<'_>, items: &[Object]| clean_purged_profiles(tx, items, request.now);
        purge(tx, request, &[&clean_wiki])
    })
}

/// Dọn nội dung Wiki của các mục do N1 giao và gửi việc cho chủ giá trị còn trỏ tới.
/// Chạy trong giao dịch của N1 để lỗi dọn hoặc ghi việc hoàn tác cùng dấu `purged_stub`.
pub fn clean_purged_profiles(
    tx: &Transaction<'_>,
    items: &[Object],
    now: UtcMs,
) -> Result<(), AppError> {
    let profiles: Vec<_> = items
        .iter()
        .filter(|item| item.kind == PROFILE_KIND)
        .map(|item| item.object_id)
        .collect();
    // Dọn cả lô trước khi đếm các giá trị sống sót, kể cả khi hai hồ sơ trong lô trỏ nhau.
    for &profile in &profiles {
        clear_profile_content(tx, profile)?;
    }
    for &profile in &profiles {
        enqueue_ref_reviews(tx, profile, now)?;
    }
    if !profiles.is_empty() {
        sync_reviews(tx, &BTreeSet::new(), now)?;
        breakpoint!(AFTER_PURGE_REVIEWS);
    }
    Ok(())
}

fn clear_profile_content(tx: &Transaction<'_>, profile: Uuid) -> Result<(), AppError> {
    let id = [profile.as_bytes()];
    // Các hàng trỏ vào trường và tên phải được tháo trước khi xóa trường và tên.
    tx.execute(
        "DELETE FROM wiki_citations WHERE profile_id = ?1 OR attribute_id IN
             (SELECT attribute_id FROM wiki_attributes WHERE profile_id = ?1)",
        id,
    )?;
    // Quyết định đang hiệu lực mất theo hồ sơ thì các quyết định cũ hơn của neo cũng phải mất,
    // nếu không đích đã bị thay từ trước sẽ sống lại.
    tx.execute(
        "DELETE FROM wiki_text_links WHERE anchor_id IN (
             SELECT l.anchor_id FROM wiki_text_links l WHERE l.profile_id = ?1
             AND NOT EXISTS (SELECT 1 FROM wiki_text_links n
                             WHERE n.anchor_id = l.anchor_id AND n.binding_no > l.binding_no))",
        id,
    )?;
    tx.execute("DELETE FROM wiki_text_links WHERE profile_id = ?1", id)?;
    tx.execute(
        "UPDATE wiki_text_links SET name_id = NULL
         WHERE name_id IN (SELECT name_id FROM wiki_names WHERE profile_id = ?1)",
        id,
    )?;
    tx.execute(
        "DELETE FROM wiki_attribute_refs WHERE attribute_id IN
             (SELECT attribute_id FROM wiki_attributes WHERE profile_id = ?1)",
        id,
    )?;
    tx.execute("DELETE FROM wiki_attributes WHERE profile_id = ?1", id)?;
    tx.execute("DELETE FROM wiki_sections WHERE profile_id = ?1", id)?;
    tx.execute("DELETE FROM wiki_names WHERE profile_id = ?1", id)?;
    tx.execute("DELETE FROM wiki_profile_types WHERE profile_id = ?1", id)?;
    tx.execute("DELETE FROM wiki_tag_links WHERE profile_id = ?1", id)?;
    tx.execute("DELETE FROM wiki_placements WHERE profile_id = ?1", id)?;
    tx.execute("DELETE FROM wiki_adoptions WHERE profile_id = ?1", id)?;
    purge_marks(tx, profile)?;
    // Giá trị không được chọn lúc gộp là nội dung của hồ sơ; hồ sơ đã xóa thì lượt đó hết hoàn tác được.
    tx.execute(
        "UPDATE wiki_merges SET dropped = '[]' WHERE kept_profile_id = ?1 OR merged_profile_id = ?1",
        id,
    )?;
    // Nhật ký gộp và chuyển hướng vẫn cần hàng hồ sơ làm đích khóa ngoại.
    tx.execute(
        "UPDATE wiki_profiles SET title = '', summary = NULL, body_doc_id = NULL, cover_asset_id = NULL
         WHERE profile_id = ?1", id,
    )?;
    Ok(())
}

fn enqueue_ref_reviews(tx: &Transaction<'_>, profile: Uuid, now: UtcMs) -> Result<(), AppError> {
    let mut uses = tx.prepare(&format!(
        "SELECT DISTINCT a.attribute_id, a.profile_id, o.owner_scope_id
         FROM wiki_attribute_refs AS r
         JOIN wiki_attributes AS a ON a.attribute_id = r.attribute_id
         JOIN objects AS o ON o.object_id = a.profile_id
         WHERE r.target_id = ?1 AND r.target_kind = ?2 AND o.lifecycle <> 'purged_stub'
           AND {NOT_COPIED}",
    ))?;
    let rows = uses.query_map(params![profile.as_bytes(), PROFILE_KIND], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            Uuid::from_bytes(row.get(1)?),
            Uuid::from_bytes(row.get(2)?),
        ))
    })?;
    let mut targets = tx.prepare(
        "SELECT target_id FROM wiki_attribute_refs WHERE attribute_id = ?1 AND target_kind = ?2",
    )?;
    for row in rows {
        let (attribute_id, owner, scope_id) = row?;
        let referenced_profiles = targets
            .query_map(params![attribute_id.as_bytes(), PROFILE_KIND], |row| {
                row.get(0).map(Uuid::from_bytes)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        enqueue_wiki_ref_review(
            tx,
            &WikiRefReview {
                scope_id,
                owner_id: owner,
                attribute_id,
                purged_profile_id: profile,
                referenced_profiles: &referenced_profiles,
            },
            now,
        )?;
    }
    Ok(())
}
