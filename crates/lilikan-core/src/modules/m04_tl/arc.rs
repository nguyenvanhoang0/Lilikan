use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    SCENE_KIND, context_scope, invalid, not_found, require_present, timeline::scope_id, write_scope,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{self, ArchiveOperation},
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::ScopeTarget,
    },
};

pub(super) const ARC_KIND: &str = "tl_arc";

/// Điều kiện Arc đang dùng trên `LEFT JOIN objects o`. Arc có trước P-M49 chưa có
/// dòng `objects` và đọc như đang dùng.
pub(super) const ACTIVE_ARC: &str =
    "(o.object_id IS NULL OR (o.lifecycle = 'active' AND o.presence = 'present'))";

/// Arc trong ngữ cảnh; thứ tự kể do vị trí Chương quyết định.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arc {
    pub arc_id: Uuid,
    pub title: String,
    pub color: Option<String>,
}

/// Thành viên Arc chỉ có một đích.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

    /// ID thành viên dẫn xuất từ lượt lưu, để lượt gửi lại nhận ra hàng do lượt đầu thêm.
    fn member_id(self, op_id: OpId) -> Uuid {
        let id = match self {
            Self::Scene(id) => id,
            Self::Chapter(id) => id.0,
        };
        Uuid::new_v5(&op_id.0, id.as_bytes())
    }
}

/// Số đích tối đa một lượt lưu Arc, tính cả phần thêm và phần gỡ (phiếu P-E19).
const MAX_SAVE_TARGETS: usize = 3000;

/// Nội dung một lượt lưu Arc: cả tên, màu, phần thêm và phần gỡ.
#[derive(Clone, Copy, Debug)]
pub struct ArcChange<'a> {
    /// Trống là tạo mới, khi đó `op_id` là ID Arc.
    pub arc_id: Option<Uuid>,
    pub title: &'a str,
    pub color: Option<&'a str>,
    pub add: &'a [ArcTarget],
    pub remove: &'a [ArcTarget],
}

/// Phần thật sự đã ghi của một lượt lưu Arc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcSaved {
    pub arc_id: Uuid,
    pub added: Vec<ArcTarget>,
    pub removed: Vec<ArcTarget>,
}

/// Arc có mặt trong một Quyển, kèm đúng các thành viên thuộc Quyển đó.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeArc {
    pub arc: Arc,
    pub members: Vec<ArcTarget>,
}

/// Tạo Arc và đăng ký đối tượng N1 trong cùng giao dịch. Gửi lại cùng `op_id`
/// trả ID đã cấp, không đăng ký lần hai. Trả `module.off` khi `tl.lin` tắt.
pub fn create_arc(
    vault: &Vault,
    context_id: ContextId,
    op_id: OpId,
    title: &str,
    color: Option<&str>,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        insert_arc(tx, scope, context_id, op_id, title, color, now)?;
        Ok(op_id.0)
    })
}

/// Trả `false` khi ID đã có trong ngữ cảnh, không ghi gì.
fn insert_arc(
    tx: &Transaction<'_>,
    scope: ScopeTarget,
    context_id: ContextId,
    op_id: OpId,
    title: &str,
    color: Option<&str>,
    now: UtcMs,
) -> Result<bool, AppError> {
    let created = tx.execute(
        "INSERT INTO tl_arcs (context_id, arc_id, title, color)
         VALUES (?1, ?2, ?3, ?4) ON CONFLICT(context_id, arc_id) DO NOTHING",
        params![context_id.to_bytes(), op_id.to_bytes(), title, color],
    )? == 1;
    if created {
        create_object(tx, op_id.0, ARC_KIND, Some(scope_id(scope)), now)?;
    }
    Ok(created)
}

/// Đổi tên và màu Arc trong ngữ cảnh. Trả `notfound.object` khi thiếu Arc,
/// `notfound.archived` khi Arc ở Lưu trữ, `module.off` khi `tl.lin` tắt.
pub fn update_arc(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    title: &str,
    color: Option<&str>,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        require_active_arc(tx, scope, context_id, arc_id)?;
        write_arc(tx, context_id, arc_id, title, color)
    })
}

fn write_arc(
    tx: &Transaction<'_>,
    context_id: ContextId,
    arc_id: Uuid,
    title: &str,
    color: Option<&str>,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE tl_arcs SET title = ?3, color = ?4 WHERE context_id = ?1 AND arc_id = ?2",
        params![context_id.to_bytes(), arc_id.as_bytes(), title, color],
    )?;
    Ok(())
}

/// Gắn cảnh hoặc Chương cùng ngữ cảnh, bỏ qua cặp đã có.
/// Trả `input.invalid` khi đích sai ngữ cảnh hoặc không còn hiện diện,
/// `notfound.object` khi thiếu Arc, `notfound.archived` khi Arc ở Lưu trữ,
/// `module.off` khi `tl.lin` tắt.
pub fn add_arc_member(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    op_id: OpId,
    target: ArcTarget,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        require_active_arc(tx, scope, context_id, arc_id)?;
        insert_member(tx, context_id, arc_id, op_id.0, target)?;
        Ok(())
    })
}

/// Trả ID hàng thành viên đang giữ đích. Đích đã là thành viên thì không kiểm lại, vì nó có thể đang ở Lưu trữ.
fn insert_member(
    tx: &Transaction<'_>,
    context_id: ContextId,
    arc_id: Uuid,
    member_id: Uuid,
    target: ArcTarget,
) -> Result<Uuid, AppError> {
    let (scene, chapter) = target.columns();
    let current = tx
        .prepare_cached(
            "SELECT member_id FROM tl_arc_members WHERE context_id = ?1 AND arc_id = ?2
             AND scene_id IS ?3 AND chapter_id IS ?4",
        )?
        .query_row(
            params![context_id.to_bytes(), arc_id.as_bytes(), scene, chapter],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(current) = current {
        return Ok(Uuid::from_bytes(current));
    }
    require_member_target(tx, context_id, target)?;
    tx.prepare_cached(
        "INSERT INTO tl_arc_members (member_id, context_id, arc_id, scene_id, chapter_id)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?
    .execute(params![
        member_id.as_bytes(),
        context_id.to_bytes(),
        arc_id.as_bytes(),
        scene,
        chapter
    ])?;
    Ok(member_id)
}

/// Gỡ cặp thành viên khỏi Arc, kể cả sau khi đích vào Lưu trữ.
/// Trả `notfound.object` khi thiếu Arc, `notfound.archived` khi Arc ở Lưu trữ,
/// `module.off` khi `tl.lin` tắt.
pub fn remove_arc_member(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    target: ArcTarget,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        require_active_arc(tx, scope, context_id, arc_id)?;
        delete_member(tx, context_id, arc_id, target)?;
        Ok(())
    })
}

/// Trả `false` khi đích không phải thành viên.
fn delete_member(
    tx: &Transaction<'_>,
    context_id: ContextId,
    arc_id: Uuid,
    target: ArcTarget,
) -> Result<bool, AppError> {
    let (scene, chapter) = target.columns();
    let deleted = tx
        .prepare_cached(
            "DELETE FROM tl_arc_members WHERE context_id = ?1 AND arc_id = ?2
             AND scene_id IS ?3 AND chapter_id IS ?4",
        )?
        .execute(params![
            context_id.to_bytes(),
            arc_id.as_bytes(),
            scene,
            chapter
        ])?;
    Ok(deleted > 0)
}

/// Lưu cả tên, màu, phần thêm và phần gỡ của Arc trong một giao dịch; một đích lỗi thì không ghi gì.
/// Tạo mới thì `op_id` là ID Arc, gửi lại cùng nội dung trả lại đúng phần đã thêm. Thêm thành viên đã có
/// và gỡ thành viên không có thì bỏ qua. Trả `input.invalid` khi tên trống, quá số đích, một đích ở cả hai
/// danh sách hoặc đích không dùng được; `conflict.state` khi gửi lại lượt tạo với tên hoặc màu khác;
/// `notfound.object` khi thiếu Arc, `notfound.archived` khi Arc ở Lưu trữ, `module.off` khi `tl.lin` tắt.
pub fn save_arc(
    vault: &Vault,
    context_id: ContextId,
    op_id: OpId,
    change: ArcChange<'_>,
    now: UtcMs,
) -> Result<ArcSaved, AppError> {
    let ArcChange {
        title,
        color,
        add,
        remove,
        ..
    } = change;
    if add.len() + remove.len() > MAX_SAVE_TARGETS {
        return Err(invalid("add"));
    }
    let dropped: HashSet<_> = remove.iter().collect();
    if add.iter().any(|target| dropped.contains(target)) {
        return Err(invalid("remove"));
    }
    let blank = title.trim().is_empty();
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        let arc_id = change.arc_id.unwrap_or(op_id.0);
        let created = change.arc_id.is_none()
            && !blank
            && insert_arc(tx, scope, context_id, op_id, title, color, now)?;
        if !created {
            if change.arc_id.is_none() && blank {
                return Err(invalid("title"));
            }
            require_active_arc(tx, scope, context_id, arc_id)?;
            let (old_title, old_color): (String, Option<String>) = tx.query_row(
                "SELECT title, color FROM tl_arcs WHERE context_id = ?1 AND arc_id = ?2",
                params![context_id.to_bytes(), arc_id.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if change.arc_id.is_none() {
                if old_title != title || old_color.as_deref() != color {
                    return Err(AppError::new("conflict.state"));
                }
            } else if blank && !old_title.trim().is_empty() {
                return Err(invalid("title"));
            } else {
                write_arc(tx, context_id, arc_id, title, color)?;
            }
        }
        let mut saved = ArcSaved {
            arc_id,
            added: Vec::new(),
            removed: Vec::new(),
        };
        let mut seen = HashSet::new();
        for &target in add {
            let member_id = target.member_id(op_id);
            if seen.insert(target)
                && insert_member(tx, context_id, arc_id, member_id, target)? == member_id
            {
                saved.added.push(target);
            }
        }
        for &target in remove {
            if delete_member(tx, context_id, arc_id, target)? {
                saved.removed.push(target);
            }
        }
        Ok(saved)
    })
}

/// Lưu trữ riêng Arc qua N1, giữ nguyên thành viên để khôi phục.
/// Trả `notfound.*` khi thiếu Arc hoặc Arc đã ở Lưu trữ, `module.off` khi `tl.lin` tắt.
pub fn archive_arc(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        ensure_registered(tx, scope, context_id, arc_id, now)?;
        archive::archive(tx, &operation(arc_id, op_id, now), &[])
    })
}

/// Khôi phục chính lượt lưu trữ của Arc qua N1. Trả `notfound.object` khi thiếu Arc,
/// `conflict.state` khi Arc không ở Lưu trữ, `module.off` khi `tl.lin` tắt.
pub fn restore_arc(
    vault: &Vault,
    context_id: ContextId,
    arc_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        ensure_registered(tx, scope, context_id, arc_id, now)?;
        archive::restore(tx, &operation(arc_id, op_id, now), |_, items| {
            if items.len() == 1 && items[0].object_id == arc_id {
                Ok(())
            } else {
                Err(AppError::new("conflict.state")
                    .with_detail("Expected an arc-only archive operation"))
            }
        })
    })
}

/// Đọc Arc đang dùng có thành viên đang dùng thuộc Quyển, kể cả khi `tl.lin` tắt.
/// Trả `notfound.object` khi Quyển không thuộc Truyện của ngữ cảnh,
/// `notfound.archived` khi Quyển ở Lưu trữ.
pub fn list_volume_arcs(
    vault: &Vault,
    context_id: ContextId,
    volume_id: VolumeId,
) -> Result<Vec<VolumeArc>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let scope = context_scope(conn, context_id)?;
        require_readable_volume(conn, scope, volume_id)?;
        // Cảnh đã viết đi theo mọi Chương chứa neo Bản văn. Chương bị ẩn vẫn nằm trong
        // `written` để cảnh của nó không quay về Quyển dự kiến, cùng quy tắc với reader.rs.
        let mut stmt = conn.prepare(&format!(
            "WITH visible AS (
                 SELECT p.chapter_id FROM chapter_placements p
                 JOIN chapters c ON c.chapter_id = p.chapter_id
                 JOIN objects o ON o.object_id = p.chapter_id
                 WHERE p.context_id = ?1 AND p.volume_id = ?2 AND c.detached = 0
                   AND o.lifecycle = 'active' AND o.presence = 'present'),
             written AS (
                 SELECT p.scene_id, d.chapter_id FROM tl_scene_parts p
                 JOIN text_anchors t ON t.anchor_id = p.prose_anchor_id
                 JOIN chapter_docs d ON d.context_id = p.context_id AND d.doc_id = t.doc_id
                   AND d.role_code IN ('main', 'part')
                 WHERE p.context_id = ?1),
             present AS (
                 SELECT s.scene_id FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
                 WHERE s.context_id = ?1 AND s.planning_code <> 'cut'
                   AND o.lifecycle = 'active' AND o.presence = 'present'
                   AND (s.scene_id IN (SELECT scene_id FROM written
                                       WHERE chapter_id IN (SELECT chapter_id FROM visible))
                     OR (s.volume_id = ?2 AND s.scene_id NOT IN (SELECT scene_id FROM written))))
             SELECT a.arc_id, a.title, a.color, m.scene_id, m.chapter_id
             FROM tl_arcs a LEFT JOIN objects o ON o.object_id = a.arc_id
             JOIN tl_arc_members m ON m.context_id = a.context_id AND m.arc_id = a.arc_id
             WHERE a.context_id = ?1 AND {ACTIVE_ARC}
               AND (m.chapter_id IN (SELECT chapter_id FROM visible)
                 OR m.scene_id IN (SELECT scene_id FROM present))
             ORDER BY a.arc_id, coalesce(m.scene_id, m.chapter_id)",
        ))?;
        let mut rows = stmt.query(params![context_id.to_bytes(), volume_id.to_bytes()])?;
        let mut arcs = Vec::<VolumeArc>::new();
        while let Some(row) = rows.next()? {
            let arc_id = Uuid::from_bytes(row.get(0)?);
            let member = match row.get::<_, Option<[u8; 16]>>(3)? {
                Some(scene) => ArcTarget::Scene(Uuid::from_bytes(scene)),
                None => ArcTarget::Chapter(ChapterId::from_bytes(row.get(4)?)),
            };
            match arcs.last_mut().filter(|last| last.arc.arc_id == arc_id) {
                Some(last) => last.members.push(member),
                None => arcs.push(VolumeArc {
                    arc: Arc {
                        arc_id,
                        title: row.get(1)?,
                        color: row.get(2)?,
                    },
                    members: vec![member],
                }),
            }
        }
        Ok(arcs)
    })
}

fn operation(arc_id: Uuid, op_id: OpId, now: UtcMs) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id,
        root_object_id: arc_id,
        reason: None,
        now,
    }
}

/// Vòng đời và hiện diện của Arc. `None` khi Arc có trước P-M49 nên chưa có dòng
/// `objects`. Trả `notfound.object` khi thiếu Arc hoặc dòng đó thuộc loại, phạm vi khác.
fn arc_state(
    conn: &Connection,
    scope: ScopeTarget,
    context_id: ContextId,
    arc_id: Uuid,
) -> Result<Option<(String, String)>, AppError> {
    let (registered, matches, state) = conn
        .query_row(
            "SELECT o.object_id IS NOT NULL, o.kind = ?3 AND o.owner_scope_id = ?4,
                    o.lifecycle, o.presence
             FROM tl_arcs a LEFT JOIN objects o ON o.object_id = a.arc_id
             WHERE a.context_id = ?1 AND a.arc_id = ?2",
            params![
                context_id.to_bytes(),
                arc_id.as_bytes(),
                ARC_KIND,
                scope_id(scope).as_bytes()
            ],
            |row| {
                Ok((
                    row.get::<_, bool>(0)?,
                    row.get::<_, Option<bool>>(1)?.unwrap_or(false),
                    row.get::<_, Option<String>>(2)?
                        .zip(row.get::<_, Option<String>>(3)?),
                ))
            },
        )
        .optional()?
        .ok_or_else(not_found)?;
    if registered && !matches {
        return Err(not_found());
    }
    Ok(state)
}

fn require_active_arc(
    conn: &Connection,
    scope: ScopeTarget,
    context_id: ContextId,
    arc_id: Uuid,
) -> Result<(), AppError> {
    match arc_state(conn, scope, context_id, arc_id)? {
        Some((lifecycle, presence)) => require_present(&lifecycle, &presence),
        None => Ok(()),
    }
}

/// N1 chỉ nhận đối tượng có trong sổ, nên Arc cũ được đăng ký ở lượt Lưu trữ đầu tiên.
fn ensure_registered(
    tx: &Transaction<'_>,
    scope: ScopeTarget,
    context_id: ContextId,
    arc_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    if arc_state(tx, scope, context_id, arc_id)?.is_none() {
        create_object(tx, arc_id, ARC_KIND, Some(scope_id(scope)), now)?;
    }
    Ok(())
}

fn require_readable_volume(
    conn: &Connection,
    scope: ScopeTarget,
    volume_id: VolumeId,
) -> Result<(), AppError> {
    let ScopeTarget::Story(story_id) = scope else {
        return Err(not_found());
    };
    let (lifecycle, presence): (String, String) = conn
        .query_row(
            "SELECT o.lifecycle, o.presence FROM volumes v
             JOIN objects o ON o.object_id = v.volume_id
             WHERE v.volume_id = ?1 AND v.story_id = ?2 AND v.detached = 0",
            params![volume_id.to_bytes(), story_id.to_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(not_found)?;
    require_present(&lifecycle, &presence)
}

fn require_member_target(
    conn: &Connection,
    context_id: ContextId,
    target: ArcTarget,
) -> Result<(), AppError> {
    let (field, exists) = match target {
        ArcTarget::Scene(scene_id) => (
            "scene_id",
            conn.prepare_cached(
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
            conn.prepare_cached(
                "SELECT 1 FROM chapter_placements p JOIN objects o ON o.object_id = p.chapter_id
             WHERE p.context_id = ?1 AND p.chapter_id = ?2
               AND o.lifecycle = 'active' AND o.presence = 'present'",
            )?
            .exists(params![context_id.to_bytes(), chapter_id.to_bytes()])?,
        ),
    };
    if exists { Ok(()) } else { Err(invalid(field)) }
}
