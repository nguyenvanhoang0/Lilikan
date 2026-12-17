use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{SCENE_KIND, invalid, not_found, write_scope};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, OpId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Arc trong ngữ cảnh; thứ tự kể do vị trí Chương quyết định.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arc {
    pub arc_id: Uuid,
    pub title: String,
    pub color: Option<String>,
}

/// Thành viên Arc chỉ có một đích.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArcTarget {
    Scene(Uuid),
    Chapter(ChapterId),
}

impl ArcTarget {
    fn columns(self) -> (Option<[u8; 16]>, Option<[u8; 16]>) {
        match self {
            Self::Scene(id) => (Some(*id.as_bytes()), None),
            Self::Chapter(id) => (None, Some(id.to_bytes())),
        }
    }
}

/// Tạo Arc. Gửi lại cùng `op_id` trả ID đã cấp. Trả `conflict.state`
/// khi `tl.lin` tắt.
pub fn create_arc(
    vault: &Vault,
    context_id: ContextId,
    op_id: OpId,
    title: &str,
    color: Option<&str>,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        write_scope(tx, context_id)?;
        tx.execute(
            "INSERT INTO tl_arcs (context_id, arc_id, title, color)
             VALUES (?1, ?2, ?3, ?4) ON CONFLICT(context_id, arc_id) DO NOTHING",
            params![context_id.to_bytes(), op_id.to_bytes(), title, color],
        )?;
        Ok(op_id.0)
    })
}

/// Đổi tên và màu Arc trong ngữ cảnh. Trả `notfound.object` khi thiếu Arc,
/// `conflict.state` khi `tl.lin` tắt.
pub fn update_arc(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    title: &str,
    color: Option<&str>,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        write_scope(tx, context_id)?;
        let changed = tx.execute(
            "UPDATE tl_arcs SET title = ?3, color = ?4 WHERE context_id = ?1 AND arc_id = ?2",
            params![context_id.to_bytes(), arc_id.as_bytes(), title, color],
        )?;
        if changed == 0 {
            Err(not_found())
        } else {
            Ok(())
        }
    })
}

/// Gắn cảnh hoặc Chương cùng ngữ cảnh, bỏ qua cặp đã có.
/// Trả `input.invalid` khi đích sai ngữ cảnh hoặc không còn hiện diện,
/// `notfound.object` khi thiếu Arc, `conflict.state` khi `tl.lin` tắt.
pub fn add_arc_member(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    op_id: OpId,
    target: ArcTarget,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        write_scope(tx, context_id)?;
        require_arc(tx, context_id, arc_id)?;
        let (scene, chapter) = target.columns();
        if !tx
            .prepare(
                "SELECT 1 FROM tl_arc_members WHERE context_id = ?1 AND arc_id = ?2
             AND scene_id IS ?3 AND chapter_id IS ?4",
            )?
            .exists(params![
                context_id.to_bytes(),
                arc_id.as_bytes(),
                scene,
                chapter
            ])?
        {
            require_member_target(tx, context_id, target)?;
            tx.execute(
                "INSERT INTO tl_arc_members (member_id, context_id, arc_id, scene_id, chapter_id)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    op_id.to_bytes(),
                    context_id.to_bytes(),
                    arc_id.as_bytes(),
                    scene,
                    chapter
                ],
            )?;
        }
        Ok(())
    })
}

/// Gỡ cặp thành viên khỏi Arc, kể cả sau khi đích vào Lưu trữ.
/// Trả `notfound.object` khi thiếu Arc, `conflict.state` khi `tl.lin` tắt.
pub fn remove_arc_member(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    target: ArcTarget,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        write_scope(tx, context_id)?;
        require_arc(tx, context_id, arc_id)?;
        let (scene, chapter) = target.columns();
        tx.execute(
            "DELETE FROM tl_arc_members WHERE context_id = ?1 AND arc_id = ?2
             AND scene_id IS ?3 AND chapter_id IS ?4",
            params![context_id.to_bytes(), arc_id.as_bytes(), scene, chapter],
        )?;
        Ok(())
    })
}

fn require_arc(conn: &Connection, context_id: ContextId, arc_id: Uuid) -> Result<(), AppError> {
    conn.query_row(
        "SELECT 1 FROM tl_arcs WHERE context_id = ?1 AND arc_id = ?2",
        params![context_id.to_bytes(), arc_id.as_bytes()],
        |_| Ok(()),
    )
    .optional()?
    .ok_or_else(not_found)
}

fn require_member_target(
    conn: &Connection,
    context_id: ContextId,
    target: ArcTarget,
) -> Result<(), AppError> {
    let (field, exists) = match target {
        ArcTarget::Scene(scene_id) => (
            "scene_id",
            conn.prepare(
                "SELECT 1 FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
             JOIN contexts c ON c.context_id = s.context_id AND c.scope_id = o.owner_scope_id
             WHERE s.context_id = ?1 AND s.scene_id = ?2 AND o.kind = ?3
               AND o.lifecycle = 'active' AND o.presence = 'present'",
            )?
            .exists(params![
                context_id.to_bytes(),
                scene_id.as_bytes(),
                SCENE_KIND
            ])?,
        ),
        ArcTarget::Chapter(chapter_id) => (
            "chapter_id",
            conn.prepare(
                "SELECT 1 FROM chapter_placements p JOIN objects o ON o.object_id = p.chapter_id
             WHERE p.context_id = ?1 AND p.chapter_id = ?2
               AND o.lifecycle = 'active' AND o.presence = 'present'",
            )?
            .exists(params![context_id.to_bytes(), chapter_id.to_bytes()])?,
        ),
    };
    if exists { Ok(()) } else { Err(invalid(field)) }
}
