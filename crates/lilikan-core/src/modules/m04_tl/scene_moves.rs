//! M4 · dời nhiều cảnh trong một lượt, và nhận ra lượt gửi lại (phiếu P-F82, Phần 2).
use std::collections::{HashMap, HashSet, hash_map::Entry};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    ScenePosition, context_scope, invalid,
    scene::{group_timeline, place_scene, require_placement_write, require_scene},
    scene_change::with_scene_hooks,
    timeline::scope_id,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId, VolumeId},
    },
    contracts::scene_change::SceneChangeHook,
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};

const MOVED: &str = "tl.scenes_moved";
// Bản sao [timeline].canh_doi_moi_luot trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const SCENES_PER_MOVE: usize = 100;

/// Một bước của lượt dời: cảnh và nơi đứng.
#[derive(Clone, Copy, Debug)]
pub struct SceneMove {
    pub scene_id: Uuid,
    pub position: ScenePosition,
}

/// Dời các cảnh theo đúng thứ tự gửi trong một giao dịch, báo `hooks` một lần với mọi cảnh được dời.
/// Trả nơi đứng cũ cùng dạng, xếp theo thứ tự cũ: gửi lại danh sách đó thì mọi cảnh về đúng chỗ.
///
/// Cảnh đứng kế mà cũng nằm trong lượt thì lấy cảnh kế tiếp ngoài lượt, tính theo thứ tự trước khi dời.
/// Gửi lại cùng `op_id` trả kết quả cũ, khác yêu cầu trả `conflict.state`. Danh sách trống, trùng cảnh hoặc quá
/// trần trả `input.invalid` ở `moves`; lỗi khác như `move_scene`. Một cảnh lỗi thì không cảnh nào dời.
pub fn move_scenes_with_hooks(
    vault: &Vault,
    context_id: ContextId,
    op_id: OpId,
    moves: &[SceneMove],
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<Vec<SceneMove>, AppError> {
    let batch: HashSet<_> = moves.iter().map(|step| step.scene_id).collect();
    if batch.is_empty() || batch.len() != moves.len() || batch.len() > SCENES_PER_MOVE {
        return Err(invalid("moves"));
    }
    let request = json!({ "context_id": context_id, "moves": encode(moves) });
    vault.write(DbFile::Workspace, |tx| {
        with_scene_hooks(
            tx,
            context_id,
            now,
            hooks,
            |tx| {
                if let Some(old) = replayed(tx, op_id, &request)? {
                    return Ok(old);
                }
                let plan = plan(tx, context_id, moves, &batch)?;
                for step in &plan.moves {
                    place_scene(tx, context_id, step.scene_id, step.position)?;
                }
                record(tx, context_id, op_id, request, &plan.old, now)?;
                Ok(plan.old)
            },
            |_, _| Ok(moves.iter().map(|step| step.scene_id).collect()),
        )
    })
}

struct Plan {
    /// Các bước đã đổi cảnh đứng kế ra ngoài lượt.
    moves: Vec<SceneMove>,
    old: Vec<SceneMove>,
}

/// Đọc thứ tự trước khi dời một lần cho mỗi nhóm.
fn plan(
    tx: &Transaction<'_>,
    context_id: ContextId,
    moves: &[SceneMove],
    batch: &HashSet<Uuid>,
) -> Result<Plan, AppError> {
    let scope = context_scope(tx, context_id)?;
    let mut orders = HashMap::<(Option<Uuid>, Option<VolumeId>), Vec<Uuid>>::new();
    let mut targets = Vec::with_capacity(moves.len());
    let mut left = Vec::new();
    for &SceneMove { scene_id, position } in moves {
        let scene = require_scene(tx, context_id, scene_id)?;
        // Đọc nhóm đích trước khi biết Quyển còn dùng được thì báo nhầm lỗi ở cảnh đứng kế.
        require_placement_write(tx, scope, position.volume_id)?;
        let (timeline, unlinked) = group_timeline(tx, context_id, scope, &scene)?;
        let from = (timeline, scene.volume_id);
        let to = (timeline, position.volume_id);
        for group in [from, to] {
            if let Entry::Vacant(order) = orders.entry(group) {
                order.insert(active_scenes(tx, context_id, group, unlinked)?);
            }
        }
        let before_scene_id = match position.before_scene_id {
            Some(next) => {
                let order = &orders[&to];
                let at = order
                    .iter()
                    .position(|&id| id == next)
                    .ok_or_else(|| invalid("before_scene_id"))?;
                first_outside(&order[at..], batch)
            }
            None => None,
        };
        targets.push(SceneMove {
            scene_id,
            position: ScenePosition {
                before_scene_id,
                ..position
            },
        });
        if !left.contains(&from) {
            left.push(from);
        }
    }
    let mut old = Vec::with_capacity(moves.len());
    for group in left {
        let order = &orders[&group];
        for (at, &scene_id) in order.iter().enumerate() {
            if batch.contains(&scene_id) {
                old.push(SceneMove {
                    scene_id,
                    position: ScenePosition {
                        volume_id: group.1,
                        before_scene_id: first_outside(&order[at..], batch),
                    },
                });
            }
        }
    }
    Ok(Plan {
        moves: targets,
        old,
    })
}

fn first_outside(order: &[Uuid], batch: &HashSet<Uuid>) -> Option<Uuid> {
    order.iter().find(|id| !batch.contains(id)).copied()
}

/// Cảnh đang dùng của một nhóm, cùng thứ tự với `plan_key`.
fn active_scenes(
    conn: &Connection,
    context_id: ContextId,
    (timeline_id, volume_id): (Option<Uuid>, Option<VolumeId>),
    include_unlinked: bool,
) -> Result<Vec<Uuid>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT s.scene_id FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
         JOIN contexts c ON c.context_id = s.context_id AND c.scope_id = o.owner_scope_id
         WHERE s.context_id = ?1 AND (s.timeline_id IS ?2 OR (?3 AND s.timeline_id IS NULL))
           AND s.volume_id IS ?4 AND s.planning_code = 'planned'
           AND o.lifecycle = 'active' AND o.presence = 'present'
         ORDER BY s.plan_sort_key, s.created_utc_ms, s.scene_id",
    )?;
    let rows = stmt.query_map(
        params![
            context_id.to_bytes(),
            timeline_id.as_ref().map(Uuid::as_bytes),
            include_unlinked,
            volume_id.map(|id| id.to_bytes()),
        ],
        |row| row.get(0).map(Uuid::from_bytes),
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn encode(moves: &[SceneMove]) -> Value {
    moves
        .iter()
        .map(|step| {
            json!([
                step.scene_id,
                step.position.volume_id,
                step.position.before_scene_id
            ])
        })
        .collect()
}

fn broken<E>(_: E) -> AppError {
    AppError::new("internal.bug").with_detail("Invalid recorded scene move")
}

fn replayed(
    tx: &Transaction<'_>,
    op_id: OpId,
    request: &Value,
) -> Result<Option<Vec<SceneMove>>, AppError> {
    let payload: Option<String> = tx
        .query_row(
            "SELECT payload FROM core_events
             WHERE event_kind = ?1 AND json_extract(payload, '$.op_id') = ?2",
            params![MOVED, op_id.0.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let Some(payload) = payload else {
        return Ok(None);
    };
    let mut payload: Value = serde_json::from_str(&payload).map_err(broken)?;
    if payload["request"] != *request {
        return Err(AppError::new("conflict.state").with_detail("operation id reused"));
    }
    let old: Vec<(Uuid, Option<VolumeId>, Option<Uuid>)> =
        serde_json::from_value(payload["old"].take()).map_err(broken)?;
    Ok(Some(
        old.into_iter()
            .map(|(scene_id, volume_id, before_scene_id)| SceneMove {
                scene_id,
                position: ScenePosition {
                    volume_id,
                    before_scene_id,
                },
            })
            .collect(),
    ))
}

fn record(
    tx: &Transaction<'_>,
    context_id: ContextId,
    op_id: OpId,
    request: Value,
    old: &[SceneMove],
    now: UtcMs,
) -> Result<(), AppError> {
    let scope = scope_id(context_scope(tx, context_id)?);
    let payload = json!({ "op_id": op_id.0, "request": request, "old": encode(old) });
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: MOVED,
            scope_id: Some(scope),
            context_id: Some(context_id.0),
            object_id: None,
            object_kind: None,
            payload: Some(&payload),
        },
        now,
    )?;
    Ok(())
}
