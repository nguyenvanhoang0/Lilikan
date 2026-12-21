//! M4 · đọc Timeline v1 trong snapshot của bên gọi.
use super::{
    AppError, ContextId, LINEAR_FEATURE, OptionalExtension, ScopeTarget, StoryId, invalid,
    not_found, read_scope_features,
};
use crate::{
    common::id::{ChapterId, DocId},
    contracts::timeline::v1::*,
    foundation::n3_editor::{DocTarget, anchor},
};
use rusqlite::{Transaction, params};
use std::collections::{HashMap, HashSet, hash_map::Entry};
use uuid::Uuid;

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
    fn narrative_units(
        &self,
        tx: &Transaction,
        request: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        require_reader(tx, request.context_id)?;
        narrative(tx, request)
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
// Khi một đoạn có neo gắn ở nhiều revision khác nhau, start_offset không còn cùng hệ tọa độ
// nên đưa về None để cả nhóm đoạn đó xếp theo plan_sort_key rồi scene_id, giữ tính bắc cầu.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum Position {
    Located(i64, DocId, usize, Option<i64>),
    Lost,
}
enum RawPosition {
    Located {
        doc_position: i64,
        doc_id: DocId,
        paragraph: usize,
        offset: i64,
        revision_id: Uuid,
    },
    Lost,
}
type RawScene = (RawPosition, String, Uuid);
type OrderedScene = (Position, String, Uuid);

fn sort_chapter_scenes(raw: Vec<RawScene>) -> Vec<OrderedScene> {
    let mut seen_revs: HashMap<(DocId, usize), Uuid> = HashMap::new();
    let mut mixed_paragraphs: HashSet<(DocId, usize)> = HashSet::new();
    for (position, _, _) in &raw {
        if let RawPosition::Located {
            doc_id,
            paragraph,
            revision_id,
            ..
        } = *position
        {
            match seen_revs.entry((doc_id, paragraph)) {
                Entry::Vacant(entry) => {
                    entry.insert(revision_id);
                }
                Entry::Occupied(entry) if *entry.get() != revision_id => {
                    mixed_paragraphs.insert((doc_id, paragraph));
                }
                Entry::Occupied(_) => {}
            }
        }
    }
    let mut ordered: Vec<OrderedScene> = raw
        .into_iter()
        .map(|(position, key, scene)| {
            let normalized = match position {
                RawPosition::Located {
                    doc_position,
                    doc_id,
                    paragraph,
                    offset,
                    ..
                } => {
                    let comparable_offset =
                        (!mixed_paragraphs.contains(&(doc_id, paragraph))).then_some(offset);
                    Position::Located(doc_position, doc_id, paragraph, comparable_offset)
                }
                RawPosition::Lost => Position::Lost,
            };
            (normalized, key, scene)
        })
        .collect();
    ordered.sort_unstable();
    ordered
}

fn narrative(tx: &Transaction, q: NarrativeUnitsRequest) -> Result<Vec<NarrativeUnit>, AppError> {
    // Giữ cả vị trí bị ẩn để kiểm cận theo tư cách thành viên nhánh.
    let mut stmt = tx.prepare(
        "SELECT p.chapter_id,
         c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
         AND (p.volume_id IS NULL OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
         FROM chapter_placements p JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN objects o ON o.object_id = p.chapter_id
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         LEFT JOIN objects vo ON vo.object_id = p.volume_id
         WHERE p.context_id = ?1 ORDER BY p.sort_key, p.chapter_id",
    )?;
    let chapters = stmt
        .query_map([q.context_id.to_bytes()], |r| {
            Ok((ChapterId::from_bytes(r.get(0)?), r.get::<_, bool>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let bound = |id, field| {
        chapters
            .iter()
            .position(|(c, _)| *c == id)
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
        return Ok(Vec::new());
    }
    let visible: Vec<_> = chapters[start..end]
        .iter()
        .filter_map(|&(id, show)| show.then_some(id))
        .collect();
    let mut grouped: HashMap<_, Vec<RawScene>> =
        visible.iter().map(|&id| (id, Vec::new())).collect();
    let mut tail = Vec::new();
    let mut orders = HashMap::new();
    // Chọn phần trước khi nối với Chương để không biến cảnh của Chương bị ẩn thành cảnh dự kiến.
    let mut stmt = tx.prepare(
        "WITH prose AS (
             SELECT scene_id, prose_anchor_id, row_number() OVER (PARTITION BY scene_id ORDER BY part_order, scene_part_id) AS n
             FROM tl_scene_parts WHERE context_id = ?1 AND prose_anchor_id IS NOT NULL)
         SELECT s.scene_id, s.plan_sort_key, d.chapter_id, d.position, d.doc_id,
         b.attachment_code, b.start_paragraph_id, b.start_offset, b.revision_id
         FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id
         LEFT JOIN prose p ON p.scene_id = s.scene_id AND p.n = 1
         LEFT JOIN text_anchors a ON a.anchor_id = p.prose_anchor_id
         LEFT JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = a.current_binding_no
         LEFT JOIN chapter_docs d ON d.context_id = s.context_id AND d.doc_id = a.doc_id AND d.role_code IN ('main', 'part')
         WHERE s.context_id = ?1 AND s.planning_code != 'cut' AND o.lifecycle = 'active' AND o.presence = 'present'",
    )?;
    let mut rows = stmt.query([q.context_id.to_bytes()])?;
    while let Some(r) = rows.next()? {
        let scene = Uuid::from_bytes(r.get(0)?);
        let key: String = r.get(1)?;
        let Some(chapter) = r.get::<_, Option<[u8; 16]>>(2)?.map(ChapterId::from_bytes) else {
            if q.from_chapter_id.is_none() && q.to_chapter_id.is_none() {
                tail.push((key, scene));
            }
            continue;
        };
        let Some(list) = grouped.get_mut(&chapter) else {
            continue;
        };
        let mut position = RawPosition::Lost;
        if r.get::<_, String>(5)? != "lost" {
            let doc_id = DocId::from_bytes(r.get(4)?);
            // Mỗi Doc chỉ giải nén một lần, kể cả khi các neo thuộc nhiều revision.
            let order = match orders.entry(doc_id) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => entry.insert(anchor::paragraph_order(
                    tx,
                    DocTarget {
                        doc_id,
                        context_id: q.context_id,
                    },
                )?),
            };
            if let Some(&paragraph) = order.get(&r.get::<_, String>(6)?) {
                position = RawPosition::Located {
                    doc_position: r.get(3)?,
                    doc_id,
                    paragraph,
                    offset: r.get(7)?,
                    revision_id: Uuid::from_bytes(r.get(8)?),
                };
            }
        }
        list.push((position, key, scene));
    }
    let mut units = Vec::new();
    let mut push = |chapter_id, scene_id: Option<Uuid>| {
        units.push(NarrativeUnit {
            index: std::num::NonZeroU64::MIN.saturating_add(units.len() as u64),
            kind: if scene_id.is_some() {
                NarrativeUnitKind::Scene
            } else {
                NarrativeUnitKind::Chapter
            },
            chapter_id,
            scene_id,
        });
    };
    for c in visible {
        let list = grouped.remove(&c).unwrap_or_default();
        if list.is_empty() {
            push(Some(c), None);
        }
        for (_, _, s) in sort_chapter_scenes(list) {
            push(Some(c), Some(s));
        }
    }
    tail.sort_unstable();
    for (_, s) in tail {
        push(None, Some(s));
    }
    Ok(units)
}
