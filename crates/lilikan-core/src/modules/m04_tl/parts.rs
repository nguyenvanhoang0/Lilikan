//! M4 · Phần cảnh trong giao dịch Workspace của bên gọi.
use super::{AppError, ContextId, ScenePosition, invalid, not_found};
use crate::{
    common::{UtcMs, breakpoint::breakpoint, id::OpId},
    foundation::n3_editor::{
        DocTarget,
        anchor::{self, AnchorRange, Attachment, Boundary},
    },
};
use rusqlite::{Connection, Transaction, params};
use uuid::Uuid;
const OWNER: &str = "m04_tl";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Hai vai độc lập của phần cảnh.
pub enum Role {
    Outline,
    Prose,
}
impl Role {
    // N3 đã lưu cả scene_prose. Khóa việc của M4 vẫn chỉ dùng prose.
    fn accepts_anchor(self, stored: &str) -> bool {
        stored == self.code() || (self == Self::Prose && stored == "scene_prose")
    }

    fn code(self) -> &'static str {
        match self {
            Self::Outline => "outline",
            Self::Prose => "prose",
        }
    }
}
/// Nguyên nhân do bên dò neo báo về.
#[derive(Clone, Copy)]
pub enum Problem {
    Lost,
    Ambiguous,
}

impl Problem {
    fn code(self) -> &'static str {
        match self {
            Self::Lost => "lost",
            Self::Ambiguous => "ambiguous",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Định danh phần trong ngữ cảnh.
pub struct PartKey {
    pub context_id: ContextId,
    pub part_id: Uuid,
}
#[derive(Debug, PartialEq, Eq)]
/// Phần theo thứ tự kế hoạch, ghim từng neo bằng ID và số lần gắn.
pub struct ScenePart {
    pub key: PartKey,
    pub scene_id: Uuid,
    pub order: i64,
    pub outline: Option<(Uuid, i64)>,
    pub prose: Option<(Uuid, i64)>,
    pub description: Option<String>,
}
/// Đích tùy chọn khi tách phần thành cảnh riêng.
pub struct NewScene<'a> {
    pub op_id: OpId,
    pub title: &'a str,
    pub position: ScenePosition,
}

fn row(r: &rusqlite::Row) -> rusqlite::Result<ScenePart> {
    let link = |i: usize| -> rusqlite::Result<_> {
        Ok(r.get::<_, Option<[u8; 16]>>(i)?
            .map(Uuid::from_bytes)
            .zip(r.get(i + 1)?))
    };
    Ok(ScenePart {
        key: PartKey {
            context_id: ContextId::from_bytes(r.get(0)?),
            part_id: Uuid::from_bytes(r.get(1)?),
        },
        scene_id: Uuid::from_bytes(r.get(2)?),
        order: r.get(3)?,
        outline: link(4)?,
        prose: link(6)?,
        description: r.get(8)?,
    })
}
const SELECT: &str = "SELECT context_id, scene_part_id, scene_id, part_order, outline_anchor_id,
            outline_binding_no, prose_anchor_id, prose_binding_no, description
            FROM tl_scene_parts WHERE context_id=?1";
/// Đọc theo thứ tự kể cả khi Timeline tắt. Cảnh không có phần trả danh sách rỗng.
pub fn list(
    conn: &Connection,
    context: ContextId,
    scene: Uuid,
) -> Result<Vec<ScenePart>, AppError> {
    Ok(conn
        .prepare(&format!("{SELECT} AND scene_id=?2 ORDER BY part_order"))?
        .query_map(params![context.to_bytes(), scene.as_bytes()], row)?
        .collect::<Result<_, _>>()?)
}

fn get(tx: &Transaction, k: PartKey) -> Result<ScenePart, AppError> {
    use rusqlite::OptionalExtension;
    tx.query_row(
        &format!("{SELECT} AND scene_part_id=?2"),
        params![k.context_id.to_bytes(), k.part_id.as_bytes()],
        row,
    )
    .optional()?
    .ok_or_else(not_found)
}

fn binding(
    tx: &Transaction,
    p: &ScenePart,
    role: Role,
) -> Result<(Uuid, anchor::AnchorBinding), AppError> {
    let (id, n) = p.link(role).ok_or_else(|| invalid("anchor_role"))?;
    let b = anchor::read_binding(tx, id, n)?.ok_or_else(not_found)?;
    if b.owner_part != OWNER
        || !role.accepts_anchor(&b.anchor_role)
        || b.target.context_id != p.key.context_id
        || b.attachment == Attachment::Lost
    {
        return Err(AppError::new("conflict.state"));
    }
    Ok((id, b))
}

pub(super) fn atomic<T>(
    tx: &Transaction,
    action: impl FnOnce() -> Result<T, AppError>,
) -> Result<T, AppError> {
    tx.execute_batch("SAVEPOINT m4_parts")?;
    let result = action().and_then(|value| {
        tx.execute_batch("RELEASE m4_parts")?;
        Ok(value)
    });
    // SQLite có thể đã hủy cả giao dịch khi hết chỗ. Giữ lỗi gốc trong trường hợp đó.
    if result.is_err()
        && !tx.is_autocommit()
        && let Err(err) = tx.execute_batch("ROLLBACK TO m4_parts; RELEASE m4_parts")
    {
        if !tx.is_autocommit() {
            tx.execute_batch("ROLLBACK")?;
        }
        return Err(err.into());
    }
    result
}

fn set_link(
    tx: &Transaction,
    k: PartKey,
    role: Role,
    link: Option<(Uuid, i64)>,
) -> Result<(), AppError> {
    let name = role.code();
    tx.execute(
        &format!(
            "UPDATE tl_scene_parts SET {name}_anchor_id=?3, {name}_binding_no=?4 WHERE
            context_id=?1 AND scene_part_id=?2"
        ),
        params![
            k.context_id.to_bytes(),
            k.part_id.as_bytes(),
            link.map(|(id, _)| *id.as_bytes()),
            link.map(|(_, n)| n)
        ],
    )?;
    Ok(())
}

pub(super) fn require_closed(tx: &Transaction, k: PartKey) -> Result<(), AppError> {
    if tx
        .prepare(
            "SELECT 1 FROM tl_anchor_issues WHERE context_id=?1 AND scene_part_id=?2 AND
            resolved_utc_ms IS NULL",
        )?
        .exists(params![k.context_id.to_bytes(), k.part_id.as_bytes()])?
    {
        return Err(AppError::new("conflict.state"));
    }
    Ok(())
}
use super::{TimelineKey, scene::part_scene};
mod anchor_save;
mod splitting;
mod text_move;
pub use anchor_save::TimelineAnchorSave;
pub use splitting::split;
pub use text_move::TimelineTextMove;

fn editable(tx: &Transaction, k: PartKey) -> Result<ScenePart, AppError> {
    let p = get(tx, k)?;
    part_scene(tx, k.context_id, p.scene_id)?;
    Ok(p)
}

/// Thêm phần cuối cảnh. Vùng hoặc ngữ cảnh sai trả input.invalid, tắt tính năng trả module.off.
pub fn append(
    tx: &Transaction,
    context: ContextId,
    scene: Uuid,
    description: Option<&str>,
    source: Option<(Role, DocTarget, AnchorRange)>,
    now: UtcMs,
) -> Result<PartKey, AppError> {
    part_scene(tx, context, scene)?;
    atomic(tx, || {
        let k = PartKey {
            context_id: context,
            part_id: Uuid::new_v4(),
        };
        let link = if let Some((role, target, range)) = source {
            if target.context_id != context {
                return Err(invalid("context_id"));
            }
            Some((
                role,
                anchor::create(tx, target, role.code(), OWNER, &range, now)?,
            ))
        } else {
            None
        };
        tx.execute(
            "INSERT INTO tl_scene_parts(context_id, scene_id, scene_part_id, description,
            part_order) SELECT ?1, ?2, ?3, ?4, count(*)+1 FROM tl_scene_parts
            WHERE context_id=?1 AND scene_id=?2",
            params![
                context.to_bytes(),
                scene.as_bytes(),
                k.part_id.as_bytes(),
                description
            ],
        )?;
        if let Some((role, id)) = link {
            set_link(tx, k, role, Some((id, 1)))?;
        }
        Ok(k)
    })
}

/// Gắn một vai còn trống. Không ghi đè neo đang dùng (conflict.state).
pub fn attach(
    tx: &Transaction,
    k: PartKey,
    role: Role,
    target: DocTarget,
    range: &AnchorRange,
    now: UtcMs,
) -> Result<(), AppError> {
    let p = editable(tx, k)?;
    if target.context_id != k.context_id {
        return Err(invalid("context_id"));
    }
    if p.link(role).is_some() {
        return Err(AppError::new("conflict.state"));
    }
    atomic(tx, || {
        let id = anchor::create(tx, target, role.code(), OWNER, range, now)?;
        set_link(tx, k, role, Some((id, 1)))
    })
}

impl ScenePart {
    fn link(&self, role: Role) -> Option<(Uuid, i64)> {
        match role {
            Role::Outline => self.outline,
            Role::Prose => self.prose,
        }
    }
}

/// Dời phần trong cảnh theo số thứ tự từ 1. Ngoài danh sách trả input.invalid.
pub fn reorder(tx: &Transaction, k: PartKey, order: i64) -> Result<(), AppError> {
    let p = editable(tx, k)?;
    let mut positions = tx.prepare(
        "SELECT 1 FROM tl_scene_parts
        WHERE context_id=?1 AND scene_id=?2 AND part_order=?3",
    )?;
    if order < 1
        || !positions.exists(params![
            k.context_id.to_bytes(),
            p.scene_id.as_bytes(),
            order
        ])?
    {
        return Err(invalid("part_order"));
    }
    tx.execute(
        "UPDATE tl_scene_parts
         SET part_order=CASE WHEN scene_part_id=?3 THEN ?4
                             WHEN part_order<?5 THEN part_order+1
                             ELSE part_order-1 END
         WHERE context_id=?1 AND scene_id=?2
           AND part_order BETWEEN min(?4, ?5) AND max(?4, ?5)",
        params![
            k.context_id.to_bytes(),
            p.scene_id.as_bytes(),
            k.part_id.as_bytes(),
            order,
            p.order
        ],
    )?;
    Ok(())
}

/// Xóa phần, giữ neo của các lượt nhắc trên cảnh. Việc chưa đóng trả conflict.state.
pub fn remove(tx: &Transaction, k: PartKey) -> Result<(), AppError> {
    let p = editable(tx, k)?;
    require_closed(tx, k)?;
    atomic(tx, || {
        let context = k.context_id.to_bytes();
        let args = params![context, k.part_id.as_bytes()];
        tx.execute(
            "UPDATE tl_mentions SET scene_part_id=NULL WHERE context_id=?1 AND scene_part_id=?2",
            args,
        )?;
        tx.execute(
            "DELETE FROM tl_anchor_issues WHERE context_id=?1 AND scene_part_id=?2",
            args,
        )?;
        tx.execute(
            "DELETE FROM tl_scene_parts WHERE context_id=?1 AND scene_part_id=?2",
            args,
        )?;
        tx.execute(
            "UPDATE tl_scene_parts SET part_order=part_order-1 WHERE context_id=?1 AND
            scene_id=?2 AND part_order>?3",
            params![context, p.scene_id.as_bytes(), p.order],
        )?;
        Ok(())
    })
}
mod issues;
pub use issues::{relink, report, unlink};
