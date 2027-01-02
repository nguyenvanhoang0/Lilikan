use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    SCENE_KIND, context_scope, invalid, not_found, require_linear_feature, require_present,
    scene_change::with_scene_hooks,
    timeline::{Timeline, TimelineKey, TimelineKind, ensure_timeline, read_timeline_row, scope_id},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId, VolumeId},
    },
    contracts::scene_change::SceneChangeHook,
    foundation::{
        n1_vault::{
            archive::{self, ArchiveOperation},
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n2_library::invalidate_volume_undo_placement,
        n6_framework::configuration::ScopeTarget,
    },
};

/// Cảnh dự kiến với khóa chỉ quyết định thứ tự trong nhóm lập kế hoạch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedScene {
    pub scene_id: Uuid,
    pub title: String,
    pub summary: Option<String>,
    pub type_code: Option<String>,
    pub plan_sort_key: String,
    pub arc_ids: Vec<Uuid>,
}

/// Các trường tác giả có thể sửa trên cảnh dự kiến.
#[derive(Clone, Copy, Debug)]
pub struct SceneFields<'a> {
    pub title: &'a str,
    pub summary: Option<&'a str>,
    pub type_code: Option<&'a str>,
}

/// Chọn nhóm lập kế hoạch và vị trí trước một cảnh trong nhóm. Khi không có
/// Quyển thì nhóm là Chưa phân bổ. Khi không có cảnh đích thì đặt ở cuối nhóm.
#[derive(Clone, Copy, Debug)]
pub struct ScenePosition {
    pub volume_id: Option<VolumeId>,
    pub before_scene_id: Option<Uuid>,
}

pub(super) struct SceneRow {
    timeline_id: Option<Uuid>,
    pub(super) volume_id: Option<VolumeId>,
    lifecycle: String,
    presence: String,
}

/// Tạo đối tượng và cảnh dự kiến cùng giao dịch, dùng lại ID khi gửi lại.
/// Trả `input.invalid` nếu Quyển, loại hoặc vị trí sai phạm vi, `notfound.object`
/// khi thiếu Timeline, `module.off` khi `tl.lin` tắt ở nhóm đích.
pub fn create_scene(
    vault: &Vault,
    key: TimelineKey,
    op_id: OpId,
    fields: SceneFields<'_>,
    position: ScenePosition,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    create_scene_in(
        vault,
        key.context_id,
        op_id,
        fields,
        position,
        now,
        |tx, _| read_timeline_row(tx, key),
    )
}

/// Tạo cảnh theo ngữ cảnh Truyện, có thể khởi tạo Timeline cùng giao dịch.
/// Xét `tl.lin` tại vị trí đích. Trả `module.off` khi tính năng tắt,
/// `input.invalid` khi đích hay loại cảnh sai phạm vi.
pub fn create_story_scene(
    vault: &Vault,
    context_id: ContextId,
    timeline_name: &str,
    op_id: OpId,
    fields: SceneFields<'_>,
    position: ScenePosition,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    create_scene_in(
        vault,
        context_id,
        op_id,
        fields,
        position,
        now,
        |tx, scope| {
            if !matches!(scope, ScopeTarget::Story(_)) {
                return Err(invalid("context_id"));
            }
            ensure_timeline(tx, context_id, scope, Uuid::new_v4(), timeline_name)
        },
    )
}

fn create_scene_in(
    vault: &Vault,
    context_id: ContextId,
    op_id: OpId,
    fields: SceneFields<'_>,
    position: ScenePosition,
    now: UtcMs,
    resolve_timeline: impl FnOnce(&Transaction<'_>, ScopeTarget) -> Result<Timeline, AppError>,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = context_scope(tx, context_id)?;
        require_placement_write(tx, scope, position.volume_id)?;
        let timeline = resolve_timeline(tx, scope)?;
        insert_scene(tx, timeline, scope, op_id, fields, position, now)
    })
}

pub(super) fn insert_scene(
    tx: &Transaction<'_>,
    timeline: Timeline,
    scope: ScopeTarget,
    op_id: OpId,
    fields: SceneFields<'_>,
    position: ScenePosition,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let context_id = timeline.key.context_id;
    let key = timeline.key;
    if let Some(scene) = find_scene(tx, context_id, op_id.0)? {
        return if scene.timeline_id == Some(key.timeline_id) {
            Ok(op_id.0)
        } else {
            Err(AppError::new("conflict.state").with_detail("Scene op_id already used"))
        };
    }
    require_type(tx, scope, fields.type_code)?;
    let sort_key = plan_key(
        tx,
        context_id,
        Some(key.timeline_id),
        timeline.kind == TimelineKind::Story,
        None,
        position,
    )?;
    create_object(tx, op_id.0, SCENE_KIND, Some(scope_id(scope)), now)?;
    tx.execute(
        "INSERT INTO tl_scenes
                (context_id, scene_id, timeline_id, title, summary, planning_code,
                 volume_id, type_code, plan_sort_key, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, 'planned', ?6, ?7, ?8, ?9)",
        params![
            context_id.to_bytes(),
            op_id.to_bytes(),
            key.timeline_id.as_bytes(),
            fields.title,
            fields.summary,
            position.volume_id.map(|id| id.to_bytes()),
            fields.type_code,
            sort_key,
            now,
        ],
    )?;
    Ok(op_id.0)
}

pub(super) fn part_scene(
    conn: &Connection,
    context: ContextId,
    id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let scene = require_scene(conn, context, id)?;
    require_present(&scene.lifecycle, &scene.presence)?;
    require_scene_write(conn, context_scope(conn, context)?, context, id, &scene)?;
    Ok(scene.timeline_id)
}

pub(super) fn split_scene(
    tx: &Transaction,
    key: TimelineKey,
    new: super::parts::NewScene,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let scope = context_scope(tx, key.context_id)?;
    require_placement_write(tx, scope, new.position.volume_id)?;
    if find_scene(tx, key.context_id, new.op_id.0)?.is_some() {
        return Err(AppError::new("conflict.state"));
    }
    let timeline = read_timeline_row(tx, key)?;
    insert_scene(
        tx,
        timeline,
        scope,
        new.op_id,
        SceneFields {
            title: new.title,
            summary: None,
            type_code: None,
        },
        new.position,
        now,
    )
}

/// Sửa nội dung cảnh dự kiến đang hoạt động. Trả `notfound.*` khi cảnh không
/// sửa được, `input.invalid` nếu loại sai phạm vi, `module.off` khi tính năng
/// tắt tại nhóm hiện hành của cảnh.
pub fn update_scene(
    vault: &Vault,
    context_id: ContextId,
    scene_id: Uuid,
    fields: SceneFields<'_>,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = context_scope(tx, context_id)?;
        let scene = require_scene(tx, context_id, scene_id)?;
        require_present(&scene.lifecycle, &scene.presence)?;
        require_scene_write(tx, scope, context_id, scene_id, &scene)?;
        require_type(tx, scope, fields.type_code)?;
        tx.execute(
            "UPDATE tl_scenes SET title = ?3, summary = ?4, type_code = ?5
             WHERE context_id = ?1 AND scene_id = ?2",
            params![
                context_id.to_bytes(),
                scene_id.as_bytes(),
                fields.title,
                fields.summary,
                fields.type_code
            ],
        )?;
        Ok(())
    })
}

/// Dời cảnh trong hoặc giữa các nhóm. Chỗ đến hết khe thì cấp lại khóa cho nhóm đó, không đổi thứ tự.
/// Trả `input.invalid` nếu Quyển hoặc cảnh đích sai nhóm, `notfound.*` khi cảnh
/// không sửa được, `module.off` khi tính năng tắt ở nơi đi hoặc nơi đến.
pub fn move_scene(
    vault: &Vault,
    context_id: ContextId,
    scene_id: Uuid,
    position: ScenePosition,
) -> Result<(), AppError> {
    move_scene_with_hooks(vault, context_id, scene_id, position, 0, &[])
}

/// Như `move_scene`, báo `hooks` trong cùng giao dịch khi mạch kể đổi.
/// Lỗi của điểm nối quay lui lượt dời và trả nguyên cho bên gọi.
pub fn move_scene_with_hooks(
    vault: &Vault,
    context_id: ContextId,
    scene_id: Uuid,
    position: ScenePosition,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        with_scene_hooks(
            tx,
            context_id,
            now,
            hooks,
            |tx| place_scene(tx, context_id, scene_id, position),
            |_, ()| Ok(vec![scene_id]),
        )
    })
}

pub(super) fn place_scene(
    tx: &Transaction<'_>,
    context_id: ContextId,
    scene_id: Uuid,
    position: ScenePosition,
) -> Result<(), AppError> {
    let scope = context_scope(tx, context_id)?;
    let scene = require_scene(tx, context_id, scene_id)?;
    require_present(&scene.lifecycle, &scene.presence)?;
    let home = require_scene_write(tx, scope, context_id, scene_id, &scene)?;
    if position.volume_id != scene.volume_id || home != scene.volume_id {
        require_placement_write(tx, scope, position.volume_id)?;
    }
    if position.before_scene_id == Some(scene_id) {
        return if position.volume_id == scene.volume_id {
            Ok(())
        } else {
            Err(invalid("before_scene_id"))
        };
    }
    let (timeline_id, is_story) = group_timeline(tx, context_id, scope, &scene)?;
    let sort_key = plan_key(
        tx,
        context_id,
        timeline_id,
        is_story,
        Some(scene_id),
        position,
    )?;
    let changed = tx.execute(
        "UPDATE tl_scenes SET volume_id = ?3, plan_sort_key = ?4
         WHERE context_id = ?1 AND scene_id = ?2 AND (volume_id IS NOT ?3 OR plan_sort_key != ?4)",
        params![
            context_id.to_bytes(),
            scene_id.as_bytes(),
            position.volume_id.map(|id| id.to_bytes()),
            sort_key
        ],
    )?;
    // Xếp lại trong «Chưa phân bổ» thì cảnh vẫn đợi Quyển cũ về, theo thứ tự đang thấy.
    if changed != 0 && scene.volume_id.is_none() && position.volume_id.is_some() {
        invalidate_volume_undo_placement(tx, context_id, scene_id)?;
    }
    Ok(())
}

/// Timeline của nhóm chứa cảnh, và nhóm có gồm cảnh chưa mang `timeline_id` hay không. Cảnh cũ của Truyện có thể
/// chưa mang `timeline_id`. Chúng dùng chung nhóm với dòng story duy nhất, còn các dòng standalone của Thư viện
/// tách riêng.
pub(super) fn group_timeline(
    conn: &Connection,
    context_id: ContextId,
    scope: ScopeTarget,
    scene: &SceneRow,
) -> Result<(Option<Uuid>, bool), AppError> {
    let is_story = matches!(scope, ScopeTarget::Story(_));
    if !is_story || scene.timeline_id.is_some() {
        return Ok((scene.timeline_id, is_story));
    }
    let story = conn
        .query_row(
            "SELECT timeline_id FROM tl_timelines WHERE context_id = ?1 AND timeline_kind = 'story'
             ORDER BY timeline_id LIMIT 1",
            [context_id.to_bytes()],
            |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
        )
        .optional()?;
    Ok((story, is_story))
}

/// Lưu trữ cảnh qua N1, giữ vị trí và thành viên Arc để khôi phục.
/// Trả `notfound.*` cho cảnh thiếu/đã lưu trữ và `module.off` khi tính năng
/// tắt tại nhóm hiện hành.
pub fn archive_scene(
    vault: &Vault,
    context_id: ContextId,
    scene_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    archive_scene_with_hooks(vault, context_id, scene_id, op_id, now, &[])
}

/// Như `archive_scene`, báo `hooks` trong cùng giao dịch khi mạch kể đổi.
/// Gửi lại cùng `op_id` không báo thêm. Lỗi của điểm nối quay lui lượt lưu trữ
/// và trả nguyên cho bên gọi.
pub fn archive_scene_with_hooks(
    vault: &Vault,
    context_id: ContextId,
    scene_id: Uuid,
    op_id: OpId,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        with_scene_hooks(
            tx,
            context_id,
            now,
            hooks,
            |tx| {
                let scope = context_scope(tx, context_id)?;
                let scene = require_scene(tx, context_id, scene_id)?;
                require_scene_write(tx, scope, context_id, scene_id, &scene)?;
                archive::archive(
                    tx,
                    &ArchiveOperation {
                        op_id,
                        root_object_id: scene_id,
                        reason: None,
                        now,
                    },
                    &[],
                )
            },
            |_, ()| Ok(vec![scene_id]),
        )
    })
}

/// Khôi phục chính lượt lưu trữ của cảnh qua N1. Trả `notfound.object` khi
/// thiếu cảnh, `conflict.state` khi cảnh không thuộc lượt đó và `module.off` khi tính năng tắt
/// tại vị trí đã lưu.
pub fn restore_scene(
    vault: &Vault,
    context_id: ContextId,
    scene_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    restore_scene_with_hooks(vault, context_id, scene_id, op_id, now, &[])
}

/// Như `restore_scene`, báo `hooks` trong cùng giao dịch khi mạch kể đổi.
/// Gửi lại cùng `op_id` không báo thêm. Lỗi của điểm nối quay lui lượt khôi phục
/// và trả nguyên cho bên gọi.
pub fn restore_scene_with_hooks(
    vault: &Vault,
    context_id: ContextId,
    scene_id: Uuid,
    op_id: OpId,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        with_scene_hooks(
            tx,
            context_id,
            now,
            hooks,
            |tx| {
                let scope = context_scope(tx, context_id)?;
                let scene = require_scene(tx, context_id, scene_id)?;
                require_scene_write(tx, scope, context_id, scene_id, &scene)?;
                archive::restore(
                    tx,
                    &ArchiveOperation {
                        op_id,
                        root_object_id: scene_id,
                        reason: None,
                        now,
                    },
                    |_, items| {
                        if items.len() == 1 && items[0].object_id == scene_id {
                            Ok(())
                        } else {
                            Err(AppError::new("conflict.state")
                                .with_detail("Expected a scene-only archive operation"))
                        }
                    },
                )
            },
            |_, ()| Ok(vec![scene_id]),
        )
    })
}

pub(super) fn find_scene(
    conn: &Connection,
    context_id: ContextId,
    scene_id: Uuid,
) -> Result<Option<SceneRow>, AppError> {
    Ok(conn.query_row(
        "SELECT s.timeline_id, s.volume_id, o.lifecycle, o.presence
         FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
         JOIN contexts c ON c.context_id = s.context_id AND c.scope_id = o.owner_scope_id
         WHERE s.context_id = ?1 AND s.scene_id = ?2 AND o.kind = ?3 AND s.planning_code = 'planned'",
        params![context_id.to_bytes(), scene_id.as_bytes(), SCENE_KIND],
        |row| Ok(SceneRow {
            timeline_id: row.get::<_, Option<[u8; 16]>>(0)?.map(Uuid::from_bytes),
            volume_id: row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
            lifecycle: row.get(2)?,
            presence: row.get(3)?,
        }),
    ).optional()?)
}

pub(super) fn require_scene(
    conn: &Connection,
    context_id: ContextId,
    scene_id: Uuid,
) -> Result<SceneRow, AppError> {
    find_scene(conn, context_id, scene_id)?.ok_or_else(not_found)
}

/// Xét công tắc ở nơi cảnh đang đứng, trả Quyển đã xét: cảnh có bản văn theo Quyển đang chứa Chương
/// của phần đầu, vì `volume_id` không đổi khi Chương dời đi; cảnh dự kiến theo nhóm của nó.
fn require_scene_write(
    conn: &Connection,
    scope: ScopeTarget,
    context_id: ContextId,
    scene_id: Uuid,
    scene: &SceneRow,
) -> Result<Option<VolumeId>, AppError> {
    let Some(home) = written_home(conn, context_id, scene_id)? else {
        require_placement_write(conn, scope, scene.volume_id)?;
        return Ok(scene.volume_id);
    };
    require_linear_feature(conn, home.map_or(scope, ScopeTarget::Volume))?;
    Ok(home)
}

/// Quyển của Chương chứa phần đầu, kể cả Chương ở Lưu trữ. Quyển đã cất không còn đọc được công tắc
/// riêng nên theo Truyện. Trống khi cảnh chưa có bản văn trong Chương nào.
fn written_home(
    conn: &Connection,
    context_id: ContextId,
    scene_id: Uuid,
) -> Result<Option<Option<VolumeId>>, AppError> {
    Ok(conn
        .query_row(
            "SELECT iif(v.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present',
                        p.volume_id, NULL)
             FROM (SELECT prose_anchor_id FROM tl_scene_parts
                   WHERE context_id = ?1 AND scene_id = ?2 AND prose_anchor_id IS NOT NULL
                   ORDER BY part_order, scene_part_id LIMIT 1) first
             JOIN text_anchors a ON a.anchor_id = first.prose_anchor_id
             JOIN chapter_docs d ON d.context_id = ?1 AND d.doc_id = a.doc_id
               AND d.role_code IN ('main', 'part')
             JOIN chapter_placements p ON p.context_id = ?1 AND p.chapter_id = d.chapter_id
             LEFT JOIN volumes v ON v.volume_id = p.volume_id
             LEFT JOIN objects o ON o.object_id = p.volume_id",
            params![context_id.to_bytes(), scene_id.as_bytes()],
            |row| Ok(row.get::<_, Option<[u8; 16]>>(0)?.map(VolumeId::from_bytes)),
        )
        .optional()?)
}

pub(super) fn require_placement_write(
    conn: &Connection,
    scope: ScopeTarget,
    volume_id: Option<VolumeId>,
) -> Result<(), AppError> {
    require_volume(conn, scope, volume_id)?;
    require_linear_feature(conn, volume_id.map_or(scope, ScopeTarget::Volume))
}

pub(super) fn require_volume(
    conn: &Connection,
    scope: ScopeTarget,
    volume_id: Option<VolumeId>,
) -> Result<(), AppError> {
    let Some(volume_id) = volume_id else {
        return Ok(());
    };
    if let ScopeTarget::Story(story_id) = scope
        && conn
            .prepare(
                "SELECT 1 FROM volumes v JOIN objects o ON o.object_id = v.volume_id
             WHERE v.volume_id = ?1 AND v.story_id = ?2 AND v.detached = 0
               AND o.lifecycle = 'active' AND o.presence = 'present'",
            )?
            .exists(params![volume_id.to_bytes(), story_id.to_bytes()])?
    {
        Ok(())
    } else {
        Err(invalid("volume_id"))
    }
}

fn require_type(
    conn: &Connection,
    scope: ScopeTarget,
    type_code: Option<&str>,
) -> Result<(), AppError> {
    if let Some(code) = type_code
        && !conn
            .prepare("SELECT 1 FROM tl_scene_types WHERE scope_id = ?1 AND type_code = ?2")?
            .exists(params![scope_id(scope).as_bytes(), code])?
    {
        return Err(invalid("type_code"));
    }
    Ok(())
}

/// Một chỗ trong nhóm lập kế hoạch.
struct Slot {
    scene_id: Uuid,
    key: String,
    active: bool,
}

/// Khóa cho cảnh sắp đặt vào `position`. Hai cảnh kề nhau hết khe, như khi trùng khóa ở kho cũ, thì
/// cấp lại khóa cho cả nhóm trong cùng giao dịch, giữ nguyên thứ tự đang thấy.
fn plan_key(
    tx: &Transaction<'_>,
    context_id: ContextId,
    timeline_id: Option<Uuid>,
    include_unlinked: bool,
    moving: Option<Uuid>,
    position: ScenePosition,
) -> Result<String, AppError> {
    let mut slots = plan_slots(
        tx,
        context_id,
        timeline_id,
        include_unlinked,
        moving,
        position.volume_id,
    )?;
    let at = match position.before_scene_id {
        None => slots.len(),
        Some(before) => slots
            .iter()
            .position(|slot| slot.scene_id == before && slot.active)
            .ok_or_else(|| invalid("before_scene_id"))?,
    };
    let between = |slots: &[Slot]| {
        let key = |slot: &Slot| slot.key.clone();
        let (lower, upper) = (slots[..at].last().map(key), slots.get(at).map(key));
        key_between(lower.as_deref(), upper.as_deref())
    };
    match between(&slots) {
        Err(error) if error.code == "conflict.state" => {
            renew_keys(tx, context_id, &mut slots)?;
            between(&slots)
        }
        key => key,
    }
}

fn plan_slots(
    conn: &Connection,
    context_id: ContextId,
    timeline_id: Option<Uuid>,
    include_unlinked: bool,
    moving: Option<Uuid>,
    volume_id: Option<VolumeId>,
) -> Result<Vec<Slot>, AppError> {
    // Giữ khe cho cảnh đang Lưu trữ để lượt khôi phục không phải đổi khóa cảnh khác.
    let mut stmt = conn.prepare(
        "SELECT s.scene_id, s.plan_sort_key, o.lifecycle = 'active'
         FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
         JOIN contexts c ON c.context_id = s.context_id AND c.scope_id = o.owner_scope_id
         WHERE s.context_id = ?1 AND (s.timeline_id IS ?2 OR (?3 AND s.timeline_id IS NULL))
           AND s.volume_id IS ?4 AND s.scene_id IS NOT ?5 AND s.planning_code = 'planned'
           AND o.lifecycle IN ('active', 'archived') AND o.presence = 'present'
         ORDER BY s.plan_sort_key, s.created_utc_ms, s.scene_id",
    )?;
    let rows = stmt.query_map(
        params![
            context_id.to_bytes(),
            timeline_id.as_ref().map(Uuid::as_bytes),
            include_unlinked,
            volume_id.map(|id| id.to_bytes()),
            moving.as_ref().map(Uuid::as_bytes),
        ],
        |row| {
            Ok(Slot {
                scene_id: Uuid::from_bytes(row.get(0)?),
                key: row.get(1)?,
                active: row.get(2)?,
            })
        },
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn renew_keys(
    tx: &Transaction<'_>,
    context_id: ContextId,
    slots: &mut [Slot],
) -> Result<(), AppError> {
    let keys = keys_between(None, None, slots.len())?;
    for (slot, key) in slots.iter_mut().zip(keys) {
        set_key(tx, context_id, slot.scene_id, &key)?;
        slot.key = key;
    }
    Ok(())
}

fn set_key(
    tx: &Transaction<'_>,
    context_id: ContextId,
    scene_id: Uuid,
    key: &str,
) -> Result<(), AppError> {
    tx.prepare_cached(
        "UPDATE tl_scenes SET plan_sort_key = ?3 WHERE context_id = ?1 AND scene_id = ?2",
    )?
    .execute(params![context_id.to_bytes(), scene_id.as_bytes(), key])?;
    Ok(())
}

/// Xếp cảnh của Quyển `leaving` sau mọi cảnh «Chưa phân bổ», giữ thứ tự của chúng với nhau. Gọi trước
/// khi bỏ Quyển của cảnh: khóa chỉ so được trong một nhóm.
pub(super) fn queue_after_unallocated(
    tx: &Transaction<'_>,
    context_id: ContextId,
    leaving: VolumeId,
) -> Result<(), AppError> {
    let read = |volume: Option<VolumeId>| -> Result<Vec<Slot>, AppError> {
        // Cả cảnh không còn dự kiến: nó cũng rời Quyển, và có thể trở lại nhóm về sau.
        let mut stmt = tx.prepare(
            "SELECT scene_id, plan_sort_key FROM tl_scenes WHERE context_id = ?1 AND volume_id IS ?2
             ORDER BY plan_sort_key, created_utc_ms, scene_id",
        )?;
        let rows = stmt.query_map(
            params![context_id.to_bytes(), volume.map(|id| id.to_bytes())],
            |row| {
                Ok(Slot {
                    scene_id: Uuid::from_bytes(row.get(0)?),
                    key: row.get(1)?,
                    active: true,
                })
            },
        )?;
        Ok(rows.collect::<Result<_, _>>()?)
    };
    let mut waiting = read(None)?;
    let moved = read(Some(leaving))?;
    // Đã đứng sau sẵn, như khi «Chưa phân bổ» còn trống, thì giữ khóa cũ.
    if let Some(first) = moved.first()
        && waiting.last().is_none_or(|last| last.key < first.key)
    {
        return Ok(());
    }
    let after = |waiting: &[Slot]| {
        keys_between(
            waiting.last().map(|slot| slot.key.as_str()),
            None,
            moved.len(),
        )
    };
    let keys = match after(&waiting) {
        // Khóa cuối của nhóm không đọc được thành khóa, chỉ có ở kho hay gói cũ.
        Err(error) if error.code == "conflict.state" => {
            renew_keys(tx, context_id, &mut waiting)?;
            after(&waiting)?
        }
        keys => keys?,
    };
    for (slot, key) in moved.iter().zip(keys) {
        set_key(tx, context_id, slot.scene_id, &key)?;
    }
    Ok(())
}

/// `count` khóa tăng dần nằm giữa hai đầu, chia đôi dần để khóa ngắn.
fn keys_between(
    lower: Option<&str>,
    upper: Option<&str>,
    count: usize,
) -> Result<Vec<String>, AppError> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let middle = key_between(lower, upper)?;
    let left = (count - 1) / 2;
    let mut keys = keys_between(lower, Some(&middle), left)?;
    let right = keys_between(Some(&middle), upper, count - left - 1)?;
    keys.push(middle);
    keys.extend(right);
    Ok(keys)
}

// Dùng thứ tự byte của SQLite như N2. Khóa luôn có một byte cuối lớn hơn
// cận nhỏ nhất, nên các khóa mới tiếp tục chừa khe mà không đổi khóa lân cận.
fn key_between(lower: Option<&str>, mut upper: Option<&str>) -> Result<String, AppError> {
    const FIRST: u8 = b'!';
    const LAST: u8 = b'~';
    let lower = lower.unwrap_or_default();
    if upper.is_some_and(|key| key <= lower || key.ends_with(char::from(FIRST)))
        || !lower
            .bytes()
            .chain(upper.into_iter().flat_map(str::bytes))
            .all(|byte| (FIRST..=LAST).contains(&byte))
    {
        return Err(AppError::new("conflict.state").with_detail("No gap between scene sort keys"));
    }
    let width = lower.len().max(upper.map_or(0, str::len));
    let mut key = String::new();
    for index in 0..=width {
        let left = lower.as_bytes().get(index).copied().unwrap_or(FIRST);
        let right = upper
            .and_then(|key| key.as_bytes().get(index))
            .copied()
            .unwrap_or(LAST);
        if right > left + 1 {
            key.push(char::from(left + (right - left) / 2));
            return Ok(key);
        }
        key.push(char::from(left));
        if left < right {
            upper = None;
        }
    }
    Err(AppError::new("internal.bug").with_detail("Scene sort key exhausted"))
}
