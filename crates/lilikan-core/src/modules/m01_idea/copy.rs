//! Dùng chung và sao chép Ý tưởng qua ca dùng nền của N1, N2.

use rusqlite::{OptionalExtension, params};
use uuid::Uuid;

use super::{
    idea_target,
    ideas::{create_idea_body, insert_idea},
    invalid, require_active_idea, require_quick, root_context,
    tags::copy_tags,
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::{
        n1_vault::{
            provenance::{NewProvenance, ProvenanceOperation, list_provenance, record_provenance},
            storage::{DbFile, Vault},
        },
        n2_library::shared_refs::{add_shared_ref, remove_shared_ref},
        n3_editor::{DocTarget, body},
    },
};

/// Cho Truyện đọc bản gốc Ý tưởng ở Thư viện qua quan hệ của N2.
/// Ý tưởng tắt ở Truyện đích trả `module.off`. Sai phạm vi trả `input.invalid`.
/// Bản gốc Lưu trữ chặn việc thêm quan hệ.
pub fn share_idea(
    vault: &Vault,
    idea_id: Uuid,
    story_scope_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_quick(tx, story_scope_id)?;
        add_shared_ref(tx, story_scope_id, idea_id, "idea", now)
    })
}

/// Gỡ quyền đọc qua quan hệ của N2, giữ bản gốc và các lượt dùng đã ghi.
pub fn unshare_idea(vault: &Vault, idea_id: Uuid, story_scope_id: Uuid) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        idea_target(tx, idea_id)?;
        remove_shared_ref(tx, story_scope_id, idea_id)
    })
}

/// Sao chép Doc và tag sang phạm vi khác, ghi dấu nguồn cùng giao dịch với bản mới.
/// Đích cùng phạm vi trả `input.invalid`, ý đã cất riêng trả `conflict.state` như hồ sơ Wiki; ý của Truyện đang ở
/// Lưu trữ vẫn sao chép được (P-G31). Mã thao tác đã dùng cho đích khác trả `conflict.state`.
pub fn copy_idea(
    vault: &Vault,
    op_id: OpId,
    source_id: Uuid,
    scope_id: Uuid,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_quick(tx, scope_id)?;
        let id = op_id.0;
        let existing = tx
            .query_row(
                "SELECT owner_scope_id IS ?2 AND kind = 'idea' FROM objects WHERE object_id = ?1",
                params![id.as_bytes(), scope_id.as_bytes()],
                |row| row.get::<_, bool>(0),
            )
            .optional()?;
        if let Some(matches_destination) = existing {
            if matches_destination
                && list_provenance(tx, id)?.iter().any(|entry| {
                    entry.operation_kind == "copy"
                        && entry.operation_id == Some(op_id)
                        && entry.source_object_id == Some(source_id)
                })
            {
                return Ok(id);
            }
            return Err(AppError::new("conflict.state").with_detail("Idea copy op_id already used"));
        }

        let source = idea_target(tx, source_id)?;
        if source.scope_id == scope_id {
            return Err(invalid("scope_id", "invalid"));
        }
        require_active_idea(&source)?;
        let title: String = tx.query_row(
            "SELECT title FROM ideas WHERE idea_id = ?1",
            params![source_id.as_bytes()],
            |row| row.get(0),
        )?;
        let (doc_id, revision_id) = if let Some(source_doc) = source.doc_id {
            let context_id = root_context(tx, source.scope_id)?.ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Idea scope has no root context")
            })?;
            let revision = body::read(
                tx,
                DocTarget {
                    context_id,
                    doc_id: source_doc,
                },
            )?;
            let doc_id = create_idea_body(vault, tx, scope_id, op_id, now, |_| revision.content)?;
            (Some(doc_id), Some(revision.revision_id))
        } else {
            (None, None)
        };
        insert_idea(tx, id, scope_id, &title, doc_id, now)?;
        copy_tags(tx, source_id, id, scope_id)?;
        record_provenance(
            tx,
            &NewProvenance {
                dest_object_id: id,
                source_object_id: source_id,
                source_kind: "idea",
                source_vault_id: None,
                source_revision_id: revision_id,
                operation_kind: ProvenanceOperation::Copy,
                operation_id: op_id,
                recorded_utc_ms: now,
            },
        )?;
        Ok(id)
    })
}
