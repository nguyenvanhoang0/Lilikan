//! M4 · Cảnh của Chương đang viết và tạo cảnh từ vùng đang chọn.

use std::collections::{BTreeMap, HashMap, HashSet, hash_map::Entry};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    context_scope, invalid, linear_enabled, not_found, parts,
    reader::{Orders, narrative_rows},
    require_present,
    scene::{
        PlannedScene, SceneFields, ScenePosition, find_scene, insert_scene, require_placement_write,
    },
    scene_change::with_scene_hooks,
    timeline::{SceneType, Timeline, ensure_timeline, find_story_timeline, read_scene_types},
    view::{read_member_arcs, read_planned},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, VolumeId},
    },
    contracts::{scene_change::SceneChangeHook, timeline::v1::NarrativeUnitsRequest},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{Chapter, read_chapters},
        n3_editor::{
            DocTarget,
            anchor::{self, AnchorRange},
        },
        n4_versions::find_visible_revision,
        n6_framework::configuration::ScopeTarget,
    },
};

/// Cảnh của một Chương và cảnh dự kiến cùng Quyển, đọc ở một ảnh chụp Workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChapterScenes {
    /// `tl.lin` tại Quyển của Chương, hoặc tại Truyện khi Chương ở ngoài Quyển.
    pub enabled: bool,
    /// Trống khi Truyện chưa có Timeline.
    pub timeline: Option<Timeline>,
    pub scene_types: Vec<SceneType>,
    /// Theo thứ tự đơn vị kể của `timeline.v1`.
    pub scenes: Vec<ChapterScene>,
    /// Cảnh bắt đầu ở Chương khác mà còn phần ở Chương này (phiếu P-K46). Không tính vào `scenes`.
    pub continued: Vec<ContinuedChapterScene>,
    /// Cảnh dự kiến chưa có phần bản văn. Hai Chương cùng Quyển thấy cùng nhóm.
    pub planned: Vec<PlannedScene>,
}

/// Cảnh có phần bản văn đầu tiên nằm trong Chương.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChapterScene {
    pub scene_id: Uuid,
    pub title: String,
    pub summary: Option<String>,
    pub type_code: Option<String>,
    /// Chỉ gồm phần nằm trong Chương này, theo thứ tự phần của cảnh.
    pub parts: Vec<ChapterScenePart>,
}

/// Cảnh có phần ở Chương này nhưng phần đầu ở Chương khác.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContinuedChapterScene {
    pub scene: ChapterScene,
    /// Chương có phần đầu. Trống khi Chương đó không còn trong mạch kể: nó hoặc Quyển của nó ở Lưu trữ.
    pub first_chapter: Option<FirstChapter>,
    /// Phần đầu ở Chương đứng trước. Sai khi phần đầu đã sang Chương đứng sau.
    pub follows: bool,
}

/// Chương có phần đầu của một cảnh, đủ để ghi tên.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstChapter {
    pub chapter_id: ChapterId,
    pub kind_id: String,
    pub number: Option<i64>,
    pub title: String,
}

impl From<&Chapter> for FirstChapter {
    fn from(chapter: &Chapter) -> Self {
        Self {
            chapter_id: chapter.chapter_id,
            kind_id: chapter.kind_id.clone(),
            number: chapter.chapter_no,
            title: chapter.title.clone(),
        }
    }
}

/// Phần bản văn của cảnh trong Chương.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChapterScenePart {
    pub part_id: Uuid,
    pub doc_id: DocId,
    /// Trống khi neo mất hoặc một biên không còn trên bản đang làm việc.
    pub place: Option<PartPlace>,
}

/// ID đoạn đầu và đoạn cuối của phần trên bản đang làm việc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartPlace {
    pub first_paragraph: String,
    pub last_paragraph: String,
}

/// Đọc cảnh của Chương kèm ID đoạn, rồi cảnh dự kiến cùng Quyển, kể cả khi `tl.lin` tắt.
/// Nhánh phụ và Thư viện trả `input.invalid` (`context_id`), Chương thiếu hoặc
/// đang Lưu trữ trả `notfound.*`.
pub fn read_chapter_scenes(
    vault: &Vault,
    context: ContextId,
    chapter: ChapterId,
) -> Result<ChapterScenes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let scope = story_scope(conn, context)?;
        let volume = chapter_volume(conn, context, chapter)?;
        let timeline = find_story_timeline(conn, context)?;
        let planned = match &timeline {
            Some(timeline) => read_unwritten(conn, timeline, volume)?,
            None => Vec::new(),
        };
        let (scenes, continued) = read_scenes(conn, context, chapter)?;
        Ok(ChapterScenes {
            enabled: linear_enabled(conn, volume.map_or(scope, ScopeTarget::Volume))?,
            timeline,
            scene_types: read_scene_types(conn, scope)?,
            scenes,
            continued,
            planned,
        })
    })
}

/// Tạo cảnh từ vùng chọn trong bản văn của Chương: Timeline nếu chưa có, cảnh ở cuối
/// nhóm Quyển của Chương, một phần và neo, trong cùng giao dịch.
///
/// Gửi lại cùng `op_id` trả cảnh đã tạo, `op_id` của cảnh khác trả `conflict.state`.
/// Trả `conflict.stale` khi `range.revision_id` không còn là đầu làm việc,
/// `input.invalid` khi Doc, vùng hoặc loại cảnh sai, `module.off` khi `tl.lin` tắt
/// ở nhóm đích, `notfound.*` khi Doc hoặc Chương không ghi được.
#[expect(
    clippy::too_many_arguments,
    reason = "contract fixed by P-M72, same shape as create_story_scene"
)]
pub fn create_scene_from_text(
    vault: &Vault,
    context: ContextId,
    op_id: OpId,
    timeline_name: &str,
    fields: SceneFields<'_>,
    target: DocTarget,
    range: AnchorRange,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    create_scene_from_text_with_hooks(
        vault,
        context,
        op_id,
        timeline_name,
        fields,
        target,
        range,
        now,
        &[],
    )
}

/// Như `create_scene_from_text`, báo `hooks` trong cùng giao dịch khi mạch kể đổi.
/// Gửi lại cùng `op_id` không báo thêm. Lỗi của điểm nối quay lui cả lượt tạo
/// và trả nguyên cho bên gọi.
#[expect(
    clippy::too_many_arguments,
    reason = "create_scene_from_text plus hooks, same shape as archive_scene_with_hooks"
)]
pub fn create_scene_from_text_with_hooks(
    vault: &Vault,
    context: ContextId,
    op_id: OpId,
    timeline_name: &str,
    fields: SceneFields<'_>,
    target: DocTarget,
    range: AnchorRange,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = story_scope(tx, context)?;
        if target.context_id != context {
            return Err(invalid("context_id"));
        }
        // Tự lưu giữa hai lần gửi có thể đã sinh bản mới, nên nhận ra lượt gửi lại trước khi so bản.
        if find_scene(tx, context, op_id.0)?.is_some() {
            return if first_prose_doc(tx, context, op_id.0)? == Some(target.doc_id) {
                Ok(op_id.0)
            } else {
                Err(AppError::new("conflict.state").with_detail("Scene op_id already used"))
            };
        }
        let volume_id = writable_doc_volume(tx, target)?;
        require_placement_write(tx, scope, volume_id)?;
        require_working_revision(tx, target, range.revision_id)?;

        with_scene_hooks(
            tx,
            context,
            now,
            hooks,
            |tx| {
                let timeline = ensure_timeline(tx, context, scope, Uuid::new_v4(), timeline_name)?;
                let position = ScenePosition {
                    volume_id,
                    before_scene_id: None,
                };
                let scene = insert_scene(tx, timeline, scope, op_id, fields, position, now)?;
                let source = Some((parts::Role::Prose, target, range));
                parts::append(tx, context, scene, None, source, now)?;
                require_text(tx, context, scene)?;
                Ok(scene)
            },
            |_, &scene| Ok(vec![scene]),
        )
    })
}

pub(super) fn story_scope(conn: &Connection, context: ContextId) -> Result<ScopeTarget, AppError> {
    match context_scope(conn, context)? {
        scope @ ScopeTarget::Story(_) => Ok(scope),
        _ => Err(invalid("context_id")),
    }
}

/// Quyển của Chương đang hoạt động. Chương trong Quyển đã Lưu trữ cũng bị từ chối,
/// vì `narrative` bỏ qua Chương đó.
pub(super) fn chapter_volume(
    conn: &Connection,
    context: ContextId,
    chapter: ChapterId,
) -> Result<Option<VolumeId>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT o.lifecycle, o.presence, c.detached, p.volume_id,
                vo.lifecycle, vo.presence, v.detached
         FROM chapter_placements p JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN objects o ON o.object_id = p.chapter_id
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         LEFT JOIN objects vo ON vo.object_id = p.volume_id
         WHERE p.context_id = ?1 AND p.chapter_id = ?2",
    )?;
    let mut rows = stmt.query(params![context.to_bytes(), chapter.to_bytes()])?;
    let row = rows.next()?.ok_or_else(not_found)?;
    let require_attached = |first: usize, detached: usize| {
        require_present(
            &row.get::<_, String>(first)?,
            &row.get::<_, String>(first + 1)?,
        )?;
        if row.get(detached)? {
            return Err(not_found());
        }
        Ok(())
    };
    require_attached(0, 2)?;
    let volume = row.get::<_, Option<[u8; 16]>>(3)?.map(VolumeId::from_bytes);
    if volume.is_some() {
        require_attached(4, 6)?;
    }
    Ok(volume)
}

/// Cảnh `planned` của nhóm Quyển chưa có phần bản văn nào.
fn read_unwritten(
    conn: &Connection,
    timeline: &Timeline,
    volume: Option<VolumeId>,
) -> Result<Vec<PlannedScene>, AppError> {
    let context = timeline.key.context_id;
    let mut member_arcs = read_member_arcs(conn, context)?;
    let mut planned = read_planned(conn, timeline, &mut member_arcs)?
        .remove(&volume)
        .unwrap_or_default();
    let written = conn
        .prepare(
            "SELECT DISTINCT scene_id FROM tl_scene_parts
             WHERE context_id = ?1 AND prose_anchor_id IS NOT NULL",
        )?
        .query_map([context.to_bytes()], |row| row.get(0).map(Uuid::from_bytes))?
        .collect::<Result<HashSet<_>, _>>()?;
    planned.retain(|scene| !written.contains(&scene.scene_id));
    Ok(planned)
}

/// Thành viên và thứ tự lấy từ phép xếp của mạch kể, để chỉ có một luật với `timeline.v1`.
fn read_scenes(
    conn: &Connection,
    context: ContextId,
    chapter: ChapterId,
) -> Result<(Vec<ChapterScene>, Vec<ContinuedChapterScene>), AppError> {
    let rows = narrative_rows(
        conn,
        NarrativeUnitsRequest {
            context_id: context,
            from_chapter_id: Some(chapter),
            to_chapter_id: Some(chapter),
        },
    )?;
    let mut orders = Orders::new();
    let placed = rows.placed(conn, context, chapter, &mut orders)?;
    let continued = rows.continued(conn, context, chapter, &mut orders)?;
    let mut parts = read_parts(conn, context, chapter, &mut orders)?;
    let mut stmt = conn.prepare(
        "SELECT title, summary, type_code FROM tl_scenes WHERE context_id = ?1 AND scene_id = ?2",
    )?;
    let mut read = |scene_id: Uuid| -> Result<ChapterScene, AppError> {
        Ok(
            stmt.query_row(params![context.to_bytes(), scene_id.as_bytes()], |row| {
                Ok(ChapterScene {
                    scene_id,
                    title: row.get(0)?,
                    summary: row.get(1)?,
                    type_code: row.get(2)?,
                    parts: parts.remove(&scene_id).unwrap_or_default(),
                })
            })?,
        )
    };
    let scenes = placed
        .into_iter()
        .map(|placed| read(placed.scene))
        .collect::<Result<_, _>>()?;
    // Chỉ cần danh sách Chương khi có cảnh để ghi tên Chương có phần đầu.
    let chapters = if continued.is_empty() {
        Vec::new()
    } else {
        read_chapters(conn, context)?
    };
    let continued = continued
        .into_iter()
        .map(|found| {
            Ok(ContinuedChapterScene {
                scene: read(found.scene)?,
                first_chapter: chapters
                    .iter()
                    .find(|chapter| Some(chapter.chapter_id) == found.first_chapter)
                    .map(Into::into),
                follows: found.follows,
            })
        })
        .collect::<Result<_, AppError>>()?;
    Ok((scenes, continued))
}

fn read_parts(
    conn: &Connection,
    context: ContextId,
    chapter: ChapterId,
    orders: &mut Orders,
) -> Result<HashMap<Uuid, Vec<ChapterScenePart>>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT p.scene_id, p.scene_part_id, a.doc_id, b.attachment_code,
                b.start_paragraph_id, b.end_paragraph_id, b.end_offset
         FROM tl_scene_parts p JOIN text_anchors a ON a.anchor_id = p.prose_anchor_id
         JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = a.current_binding_no
         JOIN chapter_docs d ON d.context_id = p.context_id AND d.doc_id = a.doc_id
           AND d.role_code IN ('main', 'part')
         WHERE p.context_id = ?1 AND d.chapter_id = ?2
         ORDER BY p.part_order, p.scene_part_id",
    )?;
    let mut rows = stmt.query(params![context.to_bytes(), chapter.to_bytes()])?;
    let mut parts = HashMap::<_, Vec<_>>::new();
    while let Some(row) = rows.next()? {
        let doc_id = DocId::from_bytes(row.get(2)?);
        let place = if row.get::<_, String>(3)? == "lost" {
            None
        } else {
            // Mỗi Doc chỉ giải nén một lần cho mọi phần.
            let order = match orders.entry(doc_id) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => entry.insert(anchor::paragraph_order(
                    conn,
                    DocTarget {
                        doc_id,
                        context_id: context,
                    },
                )?),
            };
            locate(order, row.get(4)?, row.get(5)?, row.get(6)?)
        };
        parts
            .entry(Uuid::from_bytes(row.get(0)?))
            .or_default()
            .push(ChapterScenePart {
                part_id: Uuid::from_bytes(row.get(1)?),
                doc_id,
                place,
            });
    }
    Ok(parts)
}

/// Biên cuối bị loại trừ, nên ở đầu một đoạn thì đoạn cuối là đoạn ngay trước.
/// Hai biên đã đổi chỗ cho nhau thì không còn là vùng, coi như mất.
fn locate(
    order: &BTreeMap<String, usize>,
    first_paragraph: String,
    end_paragraph: String,
    end_offset: i64,
) -> Option<PartPlace> {
    let first = *order.get(&first_paragraph)?;
    let end = *order.get(&end_paragraph)?;
    let last_paragraph = match end.checked_sub(first)? {
        1.. if end_offset == 0 => order
            .iter()
            .find_map(|(id, &index)| (index + 1 == end).then(|| id.clone()))?,
        _ => end_paragraph,
    };
    Some(PartPlace {
        first_paragraph,
        last_paragraph,
    })
}

fn first_prose_doc(
    conn: &Connection,
    context: ContextId,
    scene: Uuid,
) -> Result<Option<DocId>, AppError> {
    Ok(conn
        .query_row(
            "SELECT a.doc_id FROM tl_scene_parts p
             JOIN text_anchors a ON a.anchor_id = p.prose_anchor_id
             WHERE p.context_id = ?1 AND p.scene_id = ?2
             ORDER BY p.part_order, p.scene_part_id LIMIT 1",
            params![context.to_bytes(), scene.as_bytes()],
            |row| row.get(0).map(DocId::from_bytes),
        )
        .optional()?)
}

/// Quyển của Chương chứa Doc. Bản thảo độc lập, bản dịch và Doc của phần khác trả
/// `input.invalid` (`doc_id`), Doc không có trong ngữ cảnh trả `notfound.object`.
fn writable_doc_volume(conn: &Connection, target: DocTarget) -> Result<Option<VolumeId>, AppError> {
    let (lifecycle, presence, chapter) = conn
        .query_row(
            "SELECT o.lifecycle, o.presence, d.chapter_id
             FROM doc_heads h JOIN objects o ON o.object_id = h.doc_id
             LEFT JOIN chapter_docs d ON d.context_id = h.context_id AND d.doc_id = h.doc_id
               AND d.role_code IN ('main', 'part')
             WHERE h.context_id = ?1 AND h.doc_id = ?2",
            params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<[u8; 16]>>(2)?
                        .map(ChapterId::from_bytes),
                ))
            },
        )
        .optional()?
        .ok_or_else(not_found)?;
    require_present(&lifecycle, &presence)?;
    chapter_volume(
        conn,
        target.context_id,
        chapter.ok_or_else(|| invalid("doc_id"))?,
    )
}

/// N3 nhận mọi bản còn đọc được, nên M4 tự so với đầu làm việc.
fn require_working_revision(
    conn: &Connection,
    target: DocTarget,
    revision_id: Uuid,
) -> Result<(), AppError> {
    let working: [u8; 16] = conn.query_row(
        "SELECT working_revision_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
        params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
        |row| row.get(0),
    )?;
    if Uuid::from_bytes(working) == revision_id {
        return Ok(());
    }
    find_visible_revision(conn, target.context_id, target.doc_id, revision_id)?
        .ok_or_else(|| invalid("revision_id"))?;
    Err(AppError::new("conflict.stale"))
}

/// Dùng đoạn trích N3 vừa ghi để không tính lại vùng. Lỗi ở đây bỏ cả giao dịch.
fn require_text(tx: &Transaction<'_>, context: ContextId, scene: Uuid) -> Result<(), AppError> {
    let blank = tx.query_row(
        "SELECT b.boundary_excerpt FROM tl_scene_parts p
         JOIN anchor_revisions b ON b.anchor_id = p.prose_anchor_id
           AND b.binding_no = p.prose_binding_no
         WHERE p.context_id = ?1 AND p.scene_id = ?2",
        params![context.to_bytes(), scene.as_bytes()],
        |row| Ok(row.get::<_, String>(0)?.trim().is_empty()),
    )?;
    if blank { Err(invalid("range")) } else { Ok(()) }
}
