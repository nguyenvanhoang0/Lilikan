use std::collections::{BTreeMap, HashMap};

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{
    arc::{ACTIVE_ARC, Arc},
    context_scope,
    scene::PlannedScene,
    timeline::{
        SceneType, Timeline, TimelineKey, TimelineKind, read_scene_types, read_timeline_row,
    },
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::ScopeTarget,
    },
};

/// Chiếu Chương của N2 trong thứ tự kể, có thể nằm ngoài Quyển.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineChapter {
    pub chapter_id: ChapterId,
    pub volume_id: Option<VolumeId>,
    pub title: String,
    pub arc_ids: Vec<Uuid>,
}

/// Quyển thuộc Truyện và nhóm cảnh được lập kế hoạch tại Quyển đó.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineVolume {
    pub volume_id: VolumeId,
    pub title: String,
    pub planned_scenes: Vec<PlannedScene>,
}

/// Dữ liệu tuyến kể ở cùng một ảnh chụp Workspace. Chương giữ thứ tự toàn
/// Truyện và trỏ về Quyển cha qua `volume_id`, kể cả khi hai Quyển xen kẽ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineView {
    pub timeline: Timeline,
    pub volumes: Vec<TimelineVolume>,
    pub chapters: Vec<TimelineChapter>,
    pub unallocated: Vec<PlannedScene>,
    pub arcs: Vec<Arc>,
    pub scene_types: Vec<SceneType>,
}

/// Đọc thứ tự kể, các nhóm cảnh dự kiến và lớp phủ Arc, kể cả khi `tl.lin` tắt.
/// Trả `notfound.*` khi ngữ cảnh hoặc Timeline không đọc được.
pub fn read_timeline(vault: &Vault, key: TimelineKey) -> Result<TimelineView, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let scope = context_scope(conn, key.context_id)?;
        let timeline = read_timeline_row(conn, key)?;
        let mut member_arcs = read_member_arcs(conn, key.context_id)?;
        let mut planned = read_planned(conn, &timeline, &mut member_arcs)?;
        let (volumes, chapters) = match scope {
            ScopeTarget::Story(story_id) => (
                read_volumes(conn, story_id, &mut planned)?,
                read_chapters(conn, key.context_id, &mut member_arcs)?,
            ),
            _ => (Vec::new(), Vec::new()),
        };
        Ok(TimelineView {
            timeline,
            volumes,
            chapters,
            unallocated: planned.remove(&None).unwrap_or_default(),
            arcs: read_arcs(conn, key.context_id)?,
            scene_types: read_scene_types(conn, scope)?,
        })
    })
}

pub(super) fn read_member_arcs(
    conn: &Connection,
    context: ContextId,
) -> Result<HashMap<Uuid, Vec<Uuid>>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT coalesce(m.scene_id, m.chapter_id), m.arc_id
         FROM tl_arc_members m LEFT JOIN objects o ON o.object_id = m.arc_id
         WHERE m.context_id = ?1 AND {ACTIVE_ARC} ORDER BY m.arc_id",
    ))?;
    let mut rows = stmt.query([context.to_bytes()])?;
    let mut targets = HashMap::<Uuid, Vec<Uuid>>::new();
    while let Some(row) = rows.next()? {
        targets
            .entry(Uuid::from_bytes(row.get(0)?))
            .or_default()
            .push(Uuid::from_bytes(row.get(1)?));
    }
    Ok(targets)
}

fn read_arcs(conn: &Connection, context: ContextId) -> Result<Vec<Arc>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT a.arc_id, a.title, a.color
         FROM tl_arcs a LEFT JOIN objects o ON o.object_id = a.arc_id
         WHERE a.context_id = ?1 AND {ACTIVE_ARC} ORDER BY a.arc_id",
    ))?;
    Ok(stmt
        .query_map([context.to_bytes()], |row| {
            Ok(Arc {
                arc_id: Uuid::from_bytes(row.get(0)?),
                title: row.get(1)?,
                color: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}

pub(super) fn read_planned(
    conn: &Connection,
    timeline: &Timeline,
    member_arcs: &mut HashMap<Uuid, Vec<Uuid>>,
) -> Result<BTreeMap<Option<VolumeId>, Vec<PlannedScene>>, AppError> {
    // Cảnh của Truyện đã có bản văn thuộc về Chương, đọc qua `tl_narrative_list` (phiếu P-F26). Timeline độc lập
    // không có Chương nên giữ đủ cảnh.
    let mut stmt = conn.prepare(
        "SELECT s.volume_id, s.scene_id, s.title, s.summary, s.type_code, s.plan_sort_key
         FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
         JOIN contexts c ON c.context_id = s.context_id AND c.scope_id = o.owner_scope_id
         WHERE s.context_id = ?1 AND (s.timeline_id = ?2 OR (?3 AND s.timeline_id IS NULL))
           AND s.planning_code = 'planned' AND o.lifecycle = 'active' AND o.presence = 'present'
           AND NOT (?3 AND EXISTS (
               SELECT 1 FROM tl_scene_parts p
               WHERE p.context_id = s.context_id AND p.scene_id = s.scene_id
                 AND p.prose_anchor_id IS NOT NULL))
         ORDER BY s.plan_sort_key, s.created_utc_ms, s.scene_id",
    )?;
    let mut rows = stmt.query(params![
        timeline.key.context_id.to_bytes(),
        timeline.key.timeline_id.as_bytes(),
        timeline.kind == TimelineKind::Story,
    ])?;
    let mut groups = BTreeMap::<Option<VolumeId>, Vec<PlannedScene>>::new();
    while let Some(row) = rows.next()? {
        let volume = row.get::<_, Option<[u8; 16]>>(0)?.map(VolumeId::from_bytes);
        let scene_id = Uuid::from_bytes(row.get(1)?);
        groups.entry(volume).or_default().push(PlannedScene {
            scene_id,
            title: row.get(2)?,
            summary: row.get(3)?,
            type_code: row.get(4)?,
            plan_sort_key: row.get(5)?,
            arc_ids: member_arcs.remove(&scene_id).unwrap_or_default(),
        });
    }
    Ok(groups)
}

fn read_volumes(
    conn: &Connection,
    story_id: StoryId,
    planned: &mut BTreeMap<Option<VolumeId>, Vec<PlannedScene>>,
) -> Result<Vec<TimelineVolume>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT v.volume_id, v.title FROM volumes v JOIN objects o ON o.object_id = v.volume_id
         WHERE v.story_id = ?1 AND v.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
         ORDER BY v.sort_key, v.volume_id",
    )?;
    Ok(stmt
        .query_map([story_id.to_bytes()], |row| {
            let volume_id = VolumeId::from_bytes(row.get(0)?);
            Ok(TimelineVolume {
                volume_id,
                title: row.get(1)?,
                planned_scenes: planned.remove(&Some(volume_id)).unwrap_or_default(),
            })
        })?
        .collect::<Result<_, _>>()?)
}

fn read_chapters(
    conn: &Connection,
    context: ContextId,
    member_arcs: &mut HashMap<Uuid, Vec<Uuid>>,
) -> Result<Vec<TimelineChapter>, AppError> {
    // Chiếu vị trí do N2 sở hữu theo cùng khóa và điều kiện hiện diện của
    // n2_library/chapter.rs. Dùng cùng kết nối với cảnh và Arc để tránh lệch mốc đọc.
    let mut stmt = conn.prepare(
        "SELECT p.chapter_id, p.volume_id, c.title FROM chapter_placements p
         JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN objects o ON o.object_id = p.chapter_id
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         LEFT JOIN objects vo ON vo.object_id = v.volume_id
         WHERE p.context_id = ?1 AND c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
           AND (p.volume_id IS NULL OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
         ORDER BY p.sort_key, p.chapter_id",
    )?;
    Ok(stmt
        .query_map([context.to_bytes()], |row| {
            let chapter_id = ChapterId::from_bytes(row.get(0)?);
            Ok(TimelineChapter {
                chapter_id,
                volume_id: row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
                title: row.get(2)?,
                arc_ids: member_arcs.remove(&chapter_id.0).unwrap_or_default(),
            })
        })?
        .collect::<Result<_, _>>()?)
}
