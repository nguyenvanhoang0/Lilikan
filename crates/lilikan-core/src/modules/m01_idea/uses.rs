//! Lượt dùng của Ý tưởng, giữ riêng trạng thái sử dụng và tình trạng đích.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    idea_target, invalid,
    link_target::{id_list, same_target},
    record_idea_changed, require_active_idea, require_quick, root_context, validate_code,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::shared_refs::add_shared_ref,
    },
};

/// Tình trạng hiện tại của đích, đọc từ đăng ký đối tượng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum IdeaUseTargetState {
    /// Đích đang dùng.
    Available,
    /// Đích ở Lưu trữ.
    Archived,
    /// Đích không còn trong kho.
    Missing,
}

impl IdeaUseTargetState {
    /// Đổi hiện diện và vòng đời của sổ đối tượng sang tình trạng đích.
    pub(super) fn from_registry(presence: Option<&str>, lifecycle: Option<&str>) -> Self {
        match (presence, lifecycle) {
            (Some("present"), Some("active")) => Self::Available,
            (Some("present"), Some("archived")) => Self::Archived,
            _ => Self::Missing,
        }
    }
}

/// Một lượt dùng, gồm cả lượt đã gỡ để tra lịch sử.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdeaUse {
    pub id: Uuid,
    pub target_id: Uuid,
    pub target_kind: String,
    pub use_code: String,
    pub was_used: bool,
    pub target_state: IdeaUseTargetState,
    pub detached_utc_ms: Option<UtcMs>,
}

/// Số đích hiện còn gắn theo từng trạng thái tác giả đã đặt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdeaUseSummary {
    pub reference: i64,
    pub planned: i64,
    pub used: i64,
}

/// Gắn một bản thảo, Chương hoặc cảnh ở ngữ cảnh gốc dưới dạng Tham khảo.
/// Đích sai loại hoặc phạm vi trả `input.invalid`. Ý hay đích Lưu trữ trả `conflict.state`.
/// Ý Thư viện gắn vào Truyện tạo tham chiếu Dùng chung trong cùng giao dịch.
/// Gửi lại cùng thao tác giữ ID và trạng thái lượt đã ghi. Ý đang gắn vào Doc chính của Chương mà gắn
/// vào chính Chương đó, hay ngược lại, thì nhận lượt đang có.
pub fn attach_idea_use(
    vault: &Vault,
    op_id: OpId,
    idea_id: Uuid,
    target_id: Uuid,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let idea = idea_target(tx, idea_id)?;
        let existing = tx
            .query_row(
                "SELECT use_id, idea_id, target_id FROM idea_uses WHERE operation_id = ?1",
                [op_id.to_bytes()],
                |row| {
                    Ok((
                        row.get::<_, [u8; 16]>(0)?,
                        row.get::<_, [u8; 16]>(1)?,
                        row.get::<_, [u8; 16]>(2)?,
                    ))
                },
            )
            .optional()?;
        if let Some((id, saved_idea, saved_target)) = existing {
            if saved_idea == *idea_id.as_bytes() && saved_target == *target_id.as_bytes() {
                return Ok(Uuid::from_bytes(id));
            }
            return Err(AppError::new("conflict.state").with_detail("Idea use op_id already used"));
        }
        require_active_idea(&idea)?;
        require_quick(tx, idea.scope_id)?;
        let (target_kind, scope_id) = target_scope(tx, target_id)?;
        if scope_id != idea.scope_id {
            add_shared_ref(tx, scope_id, idea_id, "idea", now).map_err(|error| {
                if error.code == "input.invalid" {
                    invalid("target_id", "invalid")
                } else {
                    error
                }
            })?;
        }
        let context = root_context(tx, scope_id)?.ok_or_else(|| invalid("target_id", "invalid"))?;
        // Một đích hiện hành có một trạng thái. Lần gắn sau khi gỡ tạo lượt riêng.
        let linked = tx
            .query_row(
                "SELECT use_id FROM idea_uses
             WHERE idea_id = ?1 AND detached_utc_ms IS NULL
               AND target_id IN (SELECT unhex(value) FROM json_each(?2))
             ORDER BY use_id LIMIT 1",
                params![idea_id.as_bytes(), id_list(&same_target(tx, target_id)?)],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .optional()?;
        if let Some(id) = linked {
            return Ok(id);
        }
        insert_use(
            tx,
            &NewUse {
                op_id,
                idea_id,
                idea_scope: idea.scope_id,
                context_id: context,
                target_id,
                target_kind: &target_kind,
                use_code: "reference",
            },
            now,
        )
    })
}

/// Một lượt dùng mới. `op_id` cũng là ID lượt.
pub(super) struct NewUse<'a> {
    pub(super) op_id: OpId,
    pub(super) idea_id: Uuid,
    pub(super) idea_scope: Uuid,
    pub(super) context_id: ContextId,
    pub(super) target_id: Uuid,
    pub(super) target_kind: &'a str,
    pub(super) use_code: &'a str,
}

/// Ghi lượt dùng và sự kiện của ý trong giao dịch của bên gọi. Bên gọi đã kiểm quyền ghi, đích và lượt
/// đang gắn; hàm không tự thêm Truyện vào danh sách dùng chung.
pub(super) fn insert_use(
    tx: &Transaction<'_>,
    new: &NewUse<'_>,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    tx.execute(
        "INSERT INTO idea_uses
            (use_id, idea_id, context_id, target_id, target_kind, use_code,
             operation_id, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?1, ?7)",
        params![
            new.op_id.to_bytes(),
            new.idea_id.as_bytes(),
            new.context_id.to_bytes(),
            new.target_id.as_bytes(),
            new.target_kind,
            new.use_code,
            now
        ],
    )?;
    record_idea_changed(tx, new.idea_id, new.idea_scope, new.op_id, now)?;
    Ok(new.op_id.0)
}

/// Đặt trạng thái một lượt đang gắn. Mã lạ trả `input.invalid`, lượt đã gỡ trả `conflict.state`.
pub fn set_idea_use_code(
    vault: &Vault,
    op_id: OpId,
    id: Uuid,
    use_code: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    validate_code("use_code", use_code, |codes| &codes.use_code)?;
    vault.write(DbFile::Workspace, |tx| {
        let (idea_id, scope_id, detached) = writable_use(tx, id)?;
        if detached {
            return Err(AppError::new("conflict.state").with_detail("Detached idea use"));
        }
        if tx.execute(
            "UPDATE idea_uses SET use_code = ?2, was_used = (was_used OR ?2 = 'used')
             WHERE use_id = ?1 AND use_code <> ?2",
            params![id.as_bytes(), use_code],
        )? != 0
        {
            record_idea_changed(tx, idea_id, scope_id, op_id, now)?;
        }
        Ok(())
    })
}

/// Gỡ một lượt khỏi các đích hiện hành, giữ ID, trạng thái dùng và mốc liên quan.
/// Lượt không tồn tại trả `notfound.object`. Gỡ lại giữ dấu thời gian đầu.
pub fn detach_idea_use(vault: &Vault, op_id: OpId, id: Uuid, now: UtcMs) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (idea_id, scope_id, detached) = writable_use(tx, id)?;
        if !detached {
            tx.execute(
                "UPDATE idea_uses SET detached_utc_ms = ?2 WHERE use_id = ?1",
                params![id.as_bytes(), now],
            )?;
            record_idea_changed(tx, idea_id, scope_id, op_id, now)?;
        }
        Ok(())
    })
}

/// Khôi phục đúng lượt đã gỡ, giữ trạng thái và các mốc kể cả khi mất đích.
/// ID lạ trả `notfound.object`, tính năng tắt trả `module.off`, ý Lưu trữ
/// hoặc đã có lượt thay thế trả `conflict.state`. Gửi lại không phát sự kiện.
pub fn restore_idea_use(vault: &Vault, op_id: OpId, id: Uuid, now: UtcMs) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (idea_id, scope_id, detached) = writable_use(tx, id)?;
        if !detached {
            return Ok(());
        }
        let target_id = tx.query_row(
            "SELECT target_id FROM idea_uses WHERE use_id = ?1",
            [id.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )?;
        let replaced: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM idea_uses
             WHERE idea_id = ?1 AND detached_utc_ms IS NULL
               AND target_id IN (SELECT unhex(value) FROM json_each(?2)))",
            params![idea_id.as_bytes(), id_list(&same_target(tx, target_id)?)],
            |row| row.get(0),
        )?;
        if replaced {
            return Err(AppError::new("conflict.state").with_detail("Idea use already replaced"));
        }

        // Ngữ cảnh của lượt vẫn còn khi đích mất. Truyện đã xóa có thể còn
        // hàng phạm vi và ID giữ chỗ, nhưng không được nhận lại Dùng chung.
        let story = tx
            .query_row(
                "SELECT c.scope_id FROM idea_uses u
             JOIN contexts c ON c.context_id = u.context_id
             JOIN scopes s ON s.scope_id = c.scope_id AND s.scope_kind = 'story'
             JOIN objects o ON o.object_id = s.scope_id AND o.kind = 'story'
             JOIN scopes owner ON owner.scope_id = ?2 AND owner.scope_kind = 'library'
             WHERE u.use_id = ?1 AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
                params![id.as_bytes(), scope_id.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .optional()?;
        if let Some(story_id) = story {
            add_shared_ref(tx, story_id, idea_id, "idea", now)?;
        }
        tx.execute(
            "UPDATE idea_uses SET detached_utc_ms = NULL WHERE use_id = ?1",
            [id.as_bytes()],
        )?;
        record_idea_changed(tx, idea_id, scope_id, op_id, now)
    })
}

/// Đọc các lượt của một ý, kể cả lịch sử và đích không còn khả dụng.
/// Ý không tồn tại trả `notfound.object`.
pub fn list_idea_uses(vault: &Vault, idea_id: Uuid) -> Result<Vec<IdeaUse>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        idea_target(conn, idea_id)?;
        let mut statement = conn.prepare(
            "SELECT u.use_id, u.target_id, u.target_kind, u.use_code,
                    o.presence, o.lifecycle, u.detached_utc_ms, u.was_used
             FROM idea_uses u
             LEFT JOIN objects o ON o.object_id = u.target_id AND o.kind = u.target_kind
             WHERE u.idea_id = ?1 ORDER BY u.created_utc_ms, u.use_id",
        )?;
        Ok(statement
            .query_map([idea_id.as_bytes()], |row| {
                let presence: Option<String> = row.get(4)?;
                let lifecycle: Option<String> = row.get(5)?;
                let target_state =
                    IdeaUseTargetState::from_registry(presence.as_deref(), lifecycle.as_deref());
                Ok(IdeaUse {
                    id: Uuid::from_bytes(row.get(0)?),
                    target_id: Uuid::from_bytes(row.get(1)?),
                    target_kind: row.get(2)?,
                    use_code: row.get(3)?,
                    target_state,
                    detached_utc_ms: row.get(6)?,
                    was_used: row.get(7)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    })
}

/// Tính trạng thái dùng từ các lượt còn gắn, kể cả đích đã Lưu trữ hoặc mất.
/// Ý không tồn tại trả `notfound.object`.
pub fn summarize_idea_uses(vault: &Vault, idea_id: Uuid) -> Result<IdeaUseSummary, AppError> {
    vault.read(DbFile::Workspace, |conn| summarize_on(conn, idea_id))
}

/// Đếm trên cùng ảnh chụp với nội dung và thẻ của ý.
pub(super) fn summarize_on(conn: &Connection, idea_id: Uuid) -> Result<IdeaUseSummary, AppError> {
    idea_target(conn, idea_id)?;
    Ok(conn.query_row(
        "SELECT count(DISTINCT CASE WHEN use_code = 'reference' THEN target_id END),
                    count(DISTINCT CASE WHEN use_code = 'planned' THEN target_id END),
                    count(DISTINCT CASE WHEN use_code = 'used' THEN target_id END)
             FROM idea_uses WHERE idea_id = ?1 AND detached_utc_ms IS NULL",
        [idea_id.as_bytes()],
        |row| {
            Ok(IdeaUseSummary {
                reference: row.get(0)?,
                planned: row.get(1)?,
                used: row.get(2)?,
            })
        },
    )?)
}

fn target_scope(conn: &Connection, id: Uuid) -> Result<(String, Uuid), AppError> {
    let (kind, scope, available) = conn
        .query_row(
            "SELECT o.kind, o.owner_scope_id, o.presence = 'present' AND o.lifecycle = 'active'
         FROM objects o
         WHERE o.object_id = ?1 AND
           (o.kind IN ('chapter', 'tl_scene') OR (o.kind = 'doc' AND EXISTS (
                SELECT 1 FROM docs d WHERE d.doc_id = o.object_id AND d.doc_kind = 'prose'
           )))",
            [id.as_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<[u8; 16]>>(1)?,
                    row.get::<_, bool>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| invalid("target_id", "invalid"))?;
    if !available {
        return Err(AppError::new("conflict.state").with_detail("Idea use target unavailable"));
    }
    Ok((
        kind,
        Uuid::from_bytes(scope.ok_or_else(|| invalid("target_id", "invalid"))?),
    ))
}

fn writable_use(tx: &Transaction<'_>, id: Uuid) -> Result<(Uuid, Uuid, bool), AppError> {
    let (idea_id, detached) = tx
        .query_row(
            "SELECT idea_id, detached_utc_ms IS NOT NULL FROM idea_uses WHERE use_id = ?1",
            [id.as_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    let idea = idea_target(tx, idea_id)?;
    require_active_idea(&idea)?;
    require_quick(tx, idea.scope_id)?;
    Ok((idea_id, idea.scope_id, detached))
}
