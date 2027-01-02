//! Gỡ một lượt đưa ý khi đưa nhầm hồ sơ, và lấy lại (phiếu P-K50).

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::super::{
    PROFILE_KIND, invalid,
    profile::{ProfileHead, editable_head, finish_edit},
    require_wiki_enabled,
};
use super::{IdeaScope, read_idea_scope};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Một lượt đưa ý cần gỡ hoặc lấy lại. `context_id` là nơi tác giả đang đứng: Truyện đang mở hoặc
/// Thư viện, không nhất thiết là nơi của ý, vì hồ sơ Dùng chung hiện nguồn của mọi Truyện.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdoptionRef {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub adoption_id: Uuid,
}

/// Gỡ lượt đưa ý khỏi danh sách nguồn của hồ sơ và khỏi ý. Chữ của trường, bí danh và ý nguồn
/// không đổi; hàng và neo ở lại để [`restore_adoption`] trả đủ.
///
/// Lượt đã gỡ từ trước cho cùng kết quả và không ghi gì, nên gửi lại là an toàn. Không có lượt này
/// hay ngữ cảnh này trả `notfound.object`; hồ sơ hoặc ý ở Lưu trữ trả `notfound.archived`; ngữ
/// cảnh không thấy được hồ sơ trả `input.invalid`; Wiki tắt trả `module.off`.
pub fn remove_adoption(vault: &Vault, req: &AdoptionRef, now: UtcMs) -> Result<(), AppError> {
    set_removed(vault, req, Some(now), now)
}

/// Lấy lại lượt đã gỡ, kể cả chỗ trích. Lỗi như [`remove_adoption`].
pub fn restore_adoption(vault: &Vault, req: &AdoptionRef, now: UtcMs) -> Result<(), AppError> {
    set_removed(vault, req, None, now)
}

fn set_removed(
    vault: &Vault,
    req: &AdoptionRef,
    removed: Option<UtcMs>,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (idea_id, profile_id, was_removed) = tx
            .query_row(
                "SELECT idea_id, profile_id, removed_utc_ms IS NOT NULL
                 FROM wiki_adoptions WHERE adoption_id = ?1",
                [req.adoption_id.as_bytes()],
                |row| {
                    Ok((
                        Uuid::from_bytes(row.get(0)?),
                        Uuid::from_bytes(row.get(1)?),
                        row.get::<_, bool>(2)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object").with_detail("Adoption not found"))?;
        if was_removed == removed.is_some() {
            return Ok(());
        }
        let head = open_both(tx, req.context_id, idea_id, profile_id)?;
        tx.execute(
            "UPDATE wiki_adoptions SET removed_utc_ms = ?2 WHERE adoption_id = ?1",
            params![req.adoption_id.as_bytes(), removed],
        )?;
        // Như lúc đưa vào: nguồn đổi là hồ sơ đổi. Mốc sửa còn làm lượt nhập gói hỏi về hồ sơ này.
        finish_edit(tx, req.op_id, &head, now)
    })
}

fn open_both(
    tx: &Transaction<'_>,
    context_id: ContextId,
    idea_id: Uuid,
    profile_id: Uuid,
) -> Result<ProfileHead, AppError> {
    let scope = tx
        .query_row(
            "SELECT scope_id FROM contexts WHERE context_id = ?1",
            [context_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Context not found"))?;
    require_wiki_enabled(tx, scope)?;
    let idea = read_idea_scope(tx, idea_id)?;
    let head = editable_head(tx, profile_id)?;
    if !is_visible(tx, scope, &idea, &head)? {
        return Err(invalid("context_id"));
    }
    if idea.archived {
        return Err(AppError::new("notfound.archived"));
    }
    Ok(head)
}

/// Lượt này hiện ở nơi của ý, nơi của hồ sơ, và ở mọi Truyện dùng hồ sơ Dùng chung đó.
fn is_visible(
    conn: &Connection,
    scope: Uuid,
    idea: &IdeaScope,
    head: &ProfileHead,
) -> Result<bool, AppError> {
    if scope == idea.scope_id || scope == head.scope {
        return Ok(true);
    }
    Ok(conn
        .prepare_cached(
            "SELECT 1 FROM scope_shared_refs
             WHERE using_scope_id = ?1 AND object_id = ?2 AND object_kind = ?3",
        )?
        .exists(params![scope.as_bytes(), head.id.as_bytes(), PROFILE_KIND])?)
}
