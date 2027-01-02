//! M4 · đọc Timeline v1 trong snapshot của bên gọi.
use super::{
    AppError, ContextId, LINEAR_FEATURE, OptionalExtension, ScopeTarget, StoryId, invalid,
    not_found, read_scope_features,
};
use crate::{
    common::{
        breakpoint::breakpoint,
        id::{ChapterId, DocId},
    },
    contracts::timeline::v1::*,
    foundation::n3_editor::{DocTarget, anchor},
};
use rusqlite::{Connection, Transaction, params};
use std::collections::{HashMap, HashSet, hash_map::Entry};
use uuid::Uuid;

mod continued;

/// Đọc Timeline ở nhánh chính hoặc nhánh phụ. Phạm vi Thư viện trả
/// `input.invalid`, Truyện tắt tl.lin trả `contract.provider_off`.
pub struct TimelineReadProvider;

fn require_reader(tx: &Transaction, context: ContextId) -> Result<(), AppError> {
    let (scope, kind) = tx
        .query_row(
            "SELECT scope_id,context_kind FROM contexts WHERE context_id=?1",
            [context.to_bytes()],
            |r| Ok((StoryId::from_bytes(r.get(0)?), r.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or_else(not_found)?;
    if !matches!(kind.as_str(), "main" | "branch") {
        return Err(invalid("context_id"));
    }
    if !read_scope_features(tx, ScopeTarget::Story(scope))?
        .get(LINEAR_FEATURE)
        .is_some_and(|feature| feature.value)
    {
        return Err(AppError::new("contract.provider_off"));
    }
    Ok(())
}

impl TimelineProvider<Transaction<'_>> for TimelineReadProvider {
    fn scenes_of_chapters(
        &self,
        tx: &Transaction,
        context: ContextId,
        chapters: &[ChapterId],
    ) -> Result<Vec<Uuid>, AppError> {
        require_reader(tx, context)?;
        let mut scenes = HashSet::new();
        for batch in chapters.chunks(500) {
            let ids = std::iter::repeat_n("?", batch.len())
                .collect::<Vec<_>>()
                .join(",");
            // Lọc Chương sau khi chọn phần đầu, tránh nhận cả cảnh chỉ có phần sau ở đây.
            let mut stmt=tx.prepare_cached(&format!("WITH prose AS (
                SELECT scene_id,prose_anchor_id,row_number() OVER (PARTITION BY scene_id ORDER BY part_order,scene_part_id) AS n
                FROM tl_scene_parts WHERE context_id=?1 AND prose_anchor_id IS NOT NULL)
                SELECT p.scene_id FROM prose p JOIN text_anchors a ON a.anchor_id=p.prose_anchor_id
                JOIN chapter_docs d ON d.context_id=?1 AND d.doc_id=a.doc_id AND d.role_code IN ('main','part')
                WHERE p.n=1 AND d.chapter_id IN ({ids})"))?;
            let values =
                std::iter::once(context.to_bytes()).chain(batch.iter().map(|c| c.to_bytes()));
            for id in stmt.query_map(rusqlite::params_from_iter(values), |r| {
                r.get(0).map(Uuid::from_bytes)
            })? {
                scenes.insert(id?);
            }
        }
        Ok(scenes.into_iter().collect())
    }
    fn narrative_units(
        &self,
        tx: &Transaction,
        request: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        require_reader(tx, request.context_id)?;
        narrative(tx, request)
    }

    fn unit_places(
        &self,
        tx: &Transaction,
        request: UnitPlacesRequest,
    ) -> Result<Vec<UnitPlace>, AppError> {
        let context_id = request.context_id;
        require_reader(tx, context_id)?;
        let request = NarrativeUnitsRequest {
            context_id,
            from_chapter_id: None,
            to_chapter_id: None,
        };
        read_rows(tx, request, true)?.places(tx, context_id)
    }

    fn scene_get(
        &self,
        tx: &Transaction,
        request: SceneGetRequest,
    ) -> Result<SceneGetResult, AppError> {
        require_reader(tx, request.context_id)?;
        if !(1..=500).contains(&request.ids.len()) {
            return Err(invalid("ids"));
        }
        let mut stmt = tx.prepare(
            "SELECT s.title, s.summary, s.planning_code, s.type_code, s.lane_id
             FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
             WHERE s.context_id = ?1 AND s.scene_id = ?2 AND o.presence = 'present'
              AND o.lifecycle IN ('active', 'archived')",
        )?;
        let mut result = SceneGetResult {
            scenes: Vec::new(),
            missing: Vec::new(),
        };
        let mut seen = HashSet::new();
        for id in request.ids.into_iter().filter(|id| seen.insert(*id)) {
            let mut rows = stmt.query(params![request.context_id.to_bytes(), id.as_bytes()])?;
            if let Some(r) = rows.next()? {
                let planning = match r.get::<_, String>(2)?.as_str() {
                    "planned" => ScenePlanning::Planned,
                    "drafted" => ScenePlanning::Drafted,
                    "written" => ScenePlanning::Written,
                    "cut" => ScenePlanning::Cut,
                    _ => return Err(AppError::new("db.integrity")),
                };
                result.scenes.push(Scene {
                    id,
                    title: r.get(0)?,
                    summary: r.get(1)?,
                    planning,
                    type_code: r.get(3)?,
                    lane_id: r.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
                });
            } else {
                result.missing.push(id);
            }
        }
        Ok(result)
    }

    fn presence(
        &self,
        tx: &Transaction,
        request: PresenceRequest,
    ) -> Result<Vec<Presence>, AppError> {
        require_reader(tx, request.context_id)?;
        let units = narrative(
            tx,
            NarrativeUnitsRequest {
                context_id: request.context_id,
                from_chapter_id: None,
                to_chapter_id: None,
            },
        )?;
        let mut chapters = HashMap::new();
        let mut scenes = HashMap::new();
        for unit in units {
            if let Some(c) = unit.chapter_id {
                chapters.entry(c).or_insert(unit.index);
            }
            if let Some(s) = unit.scene_id {
                scenes.insert(s, (unit.index, unit.chapter_id));
            }
        }
        let mut stmt = tx.prepare(
            "SELECT DISTINCT mention_code, chapter_id, scene_id FROM tl_mentions
             WHERE context_id = ?1 AND subject_id = ?2 AND confirm_code = 'confirmed'",
        )?;
        let mut rows = stmt.query(params![
            request.context_id.to_bytes(),
            request.subject_id.as_bytes()
        ])?;
        let mut result = Vec::new();
        while let Some(r) = rows.next()? {
            let raw: String = r.get(0)?;
            let code = match raw.as_str() {
                "mentioned" => PresenceCode::Mentioned,
                "pov" => PresenceCode::Pov,
                "present" => PresenceCode::Present,
                _ => return Err(AppError::new("db.integrity")),
            };
            let scene_id = r.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes);
            // Liên kết cả Chương đứng ngay trước cảnh đầu tiên của Chương.
            let (index, chapter_id) = if let Some(s) = scene_id {
                let Some(&position) = scenes.get(&s) else {
                    continue;
                };
                position
            } else {
                let c = ChapterId::from_bytes(r.get(1)?);
                let Some(&index) = chapters.get(&c) else {
                    continue;
                };
                (index, Some(c))
            };
            result.push((
                (index, scene_id.is_some(), raw),
                Presence {
                    code,
                    chapter_id,
                    scene_id,
                },
            ));
        }
        result.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Ok(result.into_iter().map(|(_, item)| item).collect())
    }
}

// Thứ tự biến thể bảo đảm neo mất đứng sau mọi Doc của Chương.
// P-A47 dò và gắn lại neo mỗi lượt lưu nên start_offset của mọi neo còn sống
// đều so được trên chữ hiện hành bất kể revision_id; bằng nhau mới xếp plan_sort_key rồi scene_id.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum Position {
    Located(i64, DocId, usize, i64),
    Lost,
}
// Thứ tự này chỉ để so hai ảnh SQL, không phải thứ tự kể.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct NarrativeSceneRow {
    scene: Uuid,
    archived: bool,
    key: String,
    position: i64,
    doc: DocId,
    attachment: String,
    paragraph: String,
    offset: i64,
}

#[derive(Default)]
pub(super) struct NarrativeRows {
    chapters: Vec<ChapterId>,
    /// Chương trong `chapters` mà nó hay Quyển của nó ở Lưu trữ. Chỉ có khi đọc kèm Lưu trữ.
    archived: HashSet<ChapterId>,
    groups: HashMap<ChapterId, Vec<NarrativeSceneRow>>,
    tail: Vec<(String, Uuid)>,
    /// Cảnh bắt đầu ở Chương khác mà còn phần ở Chương này (phiếu P-K46).
    continued: HashMap<ChapterId, Vec<continued::ContinuedRow>>,
}

/// Cảnh đã xếp trong một Chương.
pub(super) struct PlacedScene {
    pub scene: Uuid,
    /// Phần bản văn đầu tiên mất chỗ, nên cảnh đứng cuối Chương.
    pub lost: bool,
}

type Groups = HashSet<Option<ChapterId>>;
pub(super) type Orders = HashMap<DocId, std::collections::BTreeMap<String, usize>>;

pub(super) fn narrative(
    tx: &Connection,
    q: NarrativeUnitsRequest,
) -> Result<Vec<NarrativeUnit>, AppError> {
    let context = q.context_id;
    narrative_rows(tx, q)?.units(tx, context, None, &mut Orders::new())
}

pub(super) fn narrative_rows(
    tx: &Connection,
    q: NarrativeUnitsRequest,
) -> Result<NarrativeRows, AppError> {
    read_rows(tx, q, false)
}

// `keep_archived` giữ thêm Chương, cảnh ở Lưu trữ còn chỗ trong mạch.
fn read_rows(
    tx: &Connection,
    q: NarrativeUnitsRequest,
    keep_archived: bool,
) -> Result<NarrativeRows, AppError> {
    breakpoint!("m4.narrative.read");
    // Giữ cả vị trí bị ẩn để kiểm cận theo tư cách thành viên nhánh.
    let mut stmt = tx.prepare(
        "SELECT p.chapter_id,
         c.detached = 0 AND o.lifecycle IN ('active', 'archived') AND o.presence = 'present'
         AND (p.volume_id IS NULL OR (v.detached = 0 AND vo.lifecycle IN ('active', 'archived') AND vo.presence = 'present')),
         o.lifecycle = 'archived' OR coalesce(vo.lifecycle = 'archived', 0)
         FROM chapter_placements p JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN objects o ON o.object_id = p.chapter_id
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         LEFT JOIN objects vo ON vo.object_id = p.volume_id
         WHERE p.context_id = ?1 ORDER BY p.sort_key, p.chapter_id",
    )?;
    let chapters = stmt
        .query_map([q.context_id.to_bytes()], |r| {
            let (placed, archived): (bool, bool) = (r.get(1)?, r.get(2)?);
            let show = placed && (keep_archived || !archived);
            Ok((ChapterId::from_bytes(r.get(0)?), show, archived))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let bound = |id, field| {
        chapters
            .iter()
            .position(|(c, ..)| *c == id)
            .ok_or_else(|| invalid(field))
    };
    let start = q
        .from_chapter_id
        .map(|id| bound(id, "from_chapter_id"))
        .transpose()?
        .unwrap_or(0);
    let end = q
        .to_chapter_id
        .map(|id| bound(id, "to_chapter_id").map(|i| i + 1))
        .transpose()?
        .unwrap_or(chapters.len());
    if start > end {
        return Ok(NarrativeRows::default());
    }
    let visible: Vec<_> = chapters[start..end]
        .iter()
        .filter_map(|&(id, show, _)| show.then_some(id))
        .collect();
    let archived = chapters[start..end]
        .iter()
        .filter_map(|&(id, show, archived)| (show && archived).then_some(id))
        .collect();
    let mut grouped: HashMap<_, Vec<NarrativeSceneRow>> =
        visible.iter().map(|&id| (id, Vec::new())).collect();
    let mut tail = Vec::new();

    // Chọn phần trước khi nối với Chương để không biến cảnh của Chương bị ẩn thành cảnh dự kiến.
    let mut stmt = tx.prepare(
        "WITH prose AS (
             SELECT scene_id, prose_anchor_id, row_number() OVER (PARTITION BY scene_id ORDER BY part_order, scene_part_id) AS n
             FROM tl_scene_parts WHERE context_id = ?1 AND prose_anchor_id IS NOT NULL)
         SELECT s.scene_id, s.plan_sort_key, d.chapter_id, d.position, d.doc_id,
         b.attachment_code, b.start_paragraph_id, b.start_offset, o.lifecycle = 'archived'
         FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
         LEFT JOIN prose p ON p.scene_id = s.scene_id AND p.n = 1
         LEFT JOIN text_anchors a ON a.anchor_id = p.prose_anchor_id
         LEFT JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = a.current_binding_no
         LEFT JOIN chapter_docs d ON d.context_id = s.context_id AND d.doc_id = a.doc_id AND d.role_code IN ('main', 'part')
         WHERE s.context_id = ?1 AND s.planning_code != 'cut' AND o.presence = 'present'
           AND (o.lifecycle = 'active' OR (?2 AND o.lifecycle = 'archived'))",
    )?;
    let mut rows = stmt.query(params![q.context_id.to_bytes(), keep_archived])?;
    while let Some(r) = rows.next()? {
        let scene = Uuid::from_bytes(r.get(0)?);
        let key: String = r.get(1)?;
        let scene_archived: bool = r.get(8)?;
        let Some(chapter) = r.get::<_, Option<[u8; 16]>>(2)?.map(ChapterId::from_bytes) else {
            // Cảnh dự kiến ở Lưu trữ chưa có chỗ nào trong bản văn để giữ.
            if q.from_chapter_id.is_none() && q.to_chapter_id.is_none() && !scene_archived {
                tail.push((key, scene));
            }
            continue;
        };
        let Some(list) = grouped.get_mut(&chapter) else {
            continue;
        };
        list.push(NarrativeSceneRow {
            scene,
            archived: scene_archived,
            key,
            position: r.get(3)?,
            doc: DocId::from_bytes(r.get(4)?),
            attachment: r.get(5)?,
            paragraph: r.get(6)?,
            offset: r.get(7)?,
        });
    }
    for rows in grouped.values_mut() {
        rows.sort_unstable();
    }
    tail.sort_unstable();
    Ok(NarrativeRows {
        continued: continued::read(tx, q.context_id, &visible)?,
        chapters: visible,
        archived,
        groups: grouped,
        tail,
    })
}

fn narrative_unit(
    index: std::num::NonZeroU64,
    chapter_id: Option<ChapterId>,
    scene_id: Option<Uuid>,
) -> NarrativeUnit {
    NarrativeUnit {
        index,
        kind: if scene_id.is_some() {
            NarrativeUnitKind::Scene
        } else {
            NarrativeUnitKind::Chapter
        },
        chapter_id,
        scene_id,
        continued_scene_id: None,
    }
}

impl NarrativeRows {
    pub(super) fn changed(&self, after: &Self) -> Groups {
        let mut groups = Groups::new();
        if self.chapters != after.chapters {
            groups.extend(
                self.chapters
                    .iter()
                    .chain(&after.chapters)
                    .copied()
                    .map(Some),
            );
        } else {
            groups.extend(
                self.chapters
                    .iter()
                    .filter(|id| self.groups[id] != after.groups[id])
                    .copied()
                    .map(Some),
            );
        }
        if self.tail != after.tail {
            groups.insert(None);
        }
        groups
    }

    // Khi tách, hàng của cảnh gốc có thể không đổi dù thao tác chạm cảnh đó.
    pub(super) fn include_scenes(&self, scenes: &[Uuid], groups: &mut Groups) {
        for (&id, rows) in &self.groups {
            if rows.iter().any(|row| scenes.contains(&row.scene)) {
                groups.insert(Some(id));
            }
        }
        if self.tail.iter().any(|(_, scene)| scenes.contains(scene)) {
            groups.insert(None);
        }
    }

    /// Chương theo thứ tự kể.
    pub(super) fn chapters(&self) -> &[ChapterId] {
        &self.chapters
    }

    /// Cảnh không thuộc Chương nào, theo thứ tự dự kiến.
    pub(super) fn tail(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.tail.iter().map(|&(_, scene)| scene)
    }

    /// Cảnh của một Chương trong dãy, theo thứ tự kể. Một cảnh thì không có gì để so nên không đọc
    /// bản văn; khi đó chỉ biết mất chỗ qua dấu của neo, dấu này lượt lưu nào cũng cập nhật.
    pub(super) fn placed(
        &self,
        tx: &Connection,
        context_id: ContextId,
        chapter: ChapterId,
        orders: &mut Orders,
    ) -> Result<Vec<PlacedScene>, AppError> {
        let rows = &self.groups[&chapter];
        if let [row] = rows.as_slice() {
            return Ok(vec![PlacedScene {
                scene: row.scene,
                lost: row.attachment == "lost",
            }]);
        }
        let mut ordered = Vec::with_capacity(rows.len());
        for row in rows {
            ordered.push((row.locate(tx, context_id, orders)?, &row.key, row.scene));
        }
        ordered.sort_unstable();
        Ok(ordered
            .into_iter()
            .map(|(position, _, scene)| PlacedScene {
                scene,
                lost: position == Position::Lost,
            })
            .collect())
    }

    // Hàng đọc kèm Lưu trữ. Mục ở Lưu trữ mang chỉ số của đơn vị còn lại ngay sau nó.
    fn places(&self, tx: &Connection, context_id: ContextId) -> Result<Vec<UnitPlace>, AppError> {
        let mut places = Vec::new();
        let mut index = std::num::NonZeroU64::MIN;
        let mut push = |chapter_id, scene_id: Option<Uuid>, continued_scene_id, archived: bool| {
            places.push(UnitPlace {
                unit: NarrativeUnit {
                    continued_scene_id,
                    ..narrative_unit(index, chapter_id, scene_id)
                },
                archived,
            });
            if !archived {
                index = index.saturating_add(1);
            }
        };
        let mut orders = Orders::new();
        for &chapter in &self.chapters {
            let hidden = self.archived.contains(&chapter);
            let rows = &self.groups[&chapter];
            let kept: HashSet<_> = rows
                .iter()
                .filter(|r| r.archived)
                .map(|r| r.scene)
                .collect();
            for placed in self.placed(tx, context_id, chapter, &mut orders)? {
                let archived = hidden || kept.contains(&placed.scene);
                push(Some(chapter), Some(placed.scene), None, archived);
            }
            // Chương không còn cảnh nào đang dùng là một đơn vị, như `units`.
            if rows.is_empty() || (!hidden && kept.len() == rows.len()) {
                let continued = self.first_continued(tx, context_id, chapter, &mut orders)?;
                push(Some(chapter), None, continued, hidden);
            }
        }
        for &(_, scene) in &self.tail {
            push(None, Some(scene), None, false);
        }
        Ok(places)
    }

    pub(super) fn units(
        &self,
        tx: &Connection,
        context_id: ContextId,
        selected: Option<&Groups>,
        orders: &mut Orders,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        let mut units = Vec::new();
        let mut index = std::num::NonZeroU64::MIN;
        let mut push = |index, chapter_id, scene_id: Option<Uuid>, continued_scene_id| {
            units.push(NarrativeUnit {
                continued_scene_id,
                ..narrative_unit(index, chapter_id, scene_id)
            });
        };
        for &chapter in &self.chapters {
            let rows = &self.groups[&chapter];
            // Chương trống vẫn chiếm một đơn vị, kể cả khi bị lược khỏi lời báo.
            if selected.is_some_and(|set| !set.contains(&Some(chapter))) {
                index = index.saturating_add(rows.len().max(1) as u64);
                continue;
            }
            if rows.is_empty() {
                let continued = self.first_continued(tx, context_id, chapter, orders)?;
                push(index, Some(chapter), None, continued);
                index = index.saturating_add(1);
                continue;
            }
            for placed in self.placed(tx, context_id, chapter, orders)? {
                push(index, Some(chapter), Some(placed.scene), None);
                index = index.saturating_add(1);
            }
        }
        if selected.is_none_or(|set| set.contains(&None)) {
            for &(_, scene) in &self.tail {
                push(index, None, Some(scene), None);
                index = index.saturating_add(1);
            }
        }
        Ok(units)
    }
}

impl NarrativeSceneRow {
    fn locate(
        &self,
        tx: &Connection,
        context_id: ContextId,
        orders: &mut Orders,
    ) -> Result<Position, AppError> {
        if self.attachment == "lost" {
            return Ok(Position::Lost);
        }
        let order = match orders.entry(self.doc) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                breakpoint!("m4.narrative.doc");
                entry.insert(anchor::paragraph_order(
                    tx,
                    DocTarget {
                        doc_id: self.doc,
                        context_id,
                    },
                )?)
            }
        };
        Ok(match order.get(&self.paragraph) {
            Some(&paragraph) => Position::Located(self.position, self.doc, paragraph, self.offset),
            None => Position::Lost,
        })
    }
}
