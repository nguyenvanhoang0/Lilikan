//! Tham chiếu Wiki Dùng chung. Chỉ N2 ghi quan hệ.
use super::{
    PROFILE_KIND, invalid, lifecycle::resolve_profile_in, require_wiki_enabled, scope_target,
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::shared_refs::{add_shared_ref, remove_shared_ref},
        n6_framework::configuration::ScopeTarget,
    },
};
use rusqlite::{Connection, Transaction, params};
use uuid::Uuid;

pub(super) fn require_story(c: &Connection, story: Uuid) -> Result<(), AppError> {
    if !matches!(scope_target(c, story)?, ScopeTarget::Story(_)) {
        return Err(invalid("scope_id"));
    }
    require_wiki_enabled(c, story)
}

/// Thêm một lần cho mỗi cặp. Sai nguồn trả `input.invalid`, Wiki tắt trả `module.off`.
pub fn reference_profile(vault: &Vault, story: Uuid, id: Uuid, now: UtcMs) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_story(tx, story)?;
        add_shared_ref(tx, story, id, PROFILE_KIND, now)
    })
}

/// Bảo đảm Truyện có quan hệ với hồ sơ Dùng chung trong giao dịch của bên gọi. Quan hệ đã có qua
/// một ID cũ trước khi gộp cũng được tính, để không thêm cặp thứ hai cho cùng hồ sơ.
pub(super) fn ensure_reference(
    tx: &Transaction<'_>,
    story: Uuid,
    current: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    let present = tx
        .prepare(&format!(
            "{TARGETS} SELECT 1 FROM scope_shared_refs
             WHERE using_scope_id = ?1 AND object_id IN targets AND object_kind = ?3"
        ))?
        .exists(params![story.as_bytes(), current.as_bytes(), PROFILE_KIND])?;
    if !present {
        add_shared_ref(tx, story, current, PROFILE_KIND, now)?;
    }
    Ok(())
}

/// Gỡ mọi cặp của Truyện cùng trỏ tới hồ sơ hiện hành. Wiki tắt trả `module.off`, còn chỗ dùng trả `conflict.state` theo loại.
pub fn unreference_profile(vault: &Vault, story: Uuid, id: Uuid) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_story(tx, story)?;
        let current = resolve_profile_in(tx, id)?;
        // N2 giữ ID lúc thêm, còn bên gọi có thể chỉ biết ID sau nhiều lần gộp.
        let stored = tx
            .prepare(&format!(
                "{TARGETS}
            SELECT object_id FROM scope_shared_refs
            WHERE using_scope_id = ?1 AND object_id IN targets AND object_kind = ?3"
            ))?
            .query_map(
                params![story.as_bytes(), current.as_bytes(), PROFILE_KIND],
                |row| row.get(0).map(Uuid::from_bytes),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if stored.is_empty() {
            return Ok(());
        }
        let (links, refs): (i64, i64) = tx.query_row(
            &format!("{TARGETS} {USAGE}"),
            params![story.as_bytes(), current.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if links + refs > 0 {
            let mut e = AppError::new("conflict.state")
                .with_detail(format!("text_link={links}, attribute_ref={refs}"));
            e.fields = Some(
                [("text_link", links), ("attribute_ref", refs)]
                    .into_iter()
                    .filter(|(_, n)| *n > 0)
                    .map(|(key, _)| FieldError {
                        field: key.into(),
                        reason_key: "in_use".into(),
                    })
                    .collect(),
            );
            return Err(e);
        }
        for original in stored {
            remove_shared_ref(tx, story, original)?;
        }
        Ok(())
    })
}

const TARGETS: &str = "WITH RECURSIVE targets(id) AS (
     SELECT ?2 UNION SELECT r.from_profile_id FROM wiki_redirects r
     JOIN targets t ON r.to_profile_id = t.id
     )";

// Chọn quyết định mới nhất trước khi kiểm xác nhận như linked_profiles.
// Hồ sơ Lưu trữ có thể khôi phục nên vẫn giữ chỗ dùng.
const USAGE: &str = "SELECT (SELECT count(*) FROM contexts c
     JOIN text_anchors a ON a.context_id = c.context_id
     JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
     AND b.binding_no = a.current_binding_no
     JOIN wiki_text_links l ON l.anchor_id = a.anchor_id AND l.context_id = a.context_id
     WHERE c.scope_id = ?1 AND b.attachment_code<>'lost' AND l.profile_id IN targets
     AND l.confirm_code = 'confirmed' AND l.binding_no=(
     SELECT max(d.binding_no) FROM wiki_text_links d WHERE d.anchor_id = a.anchor_id
     AND d.context_id = a.context_id AND d.binding_no<=a.current_binding_no)),
     (SELECT count(*) FROM wiki_attribute_refs r JOIN wiki_attributes a USING(attribute_id)
     JOIN objects o ON a.profile_id = o.object_id WHERE o.owner_scope_id = ?1
     AND o.lifecycle<>'purged_stub' AND r.target_id IN targets)";
