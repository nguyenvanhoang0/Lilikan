//! M4 · Cảnh có phần bản văn ở một Chương nhưng bắt đầu ở Chương khác (phiếu P-K46).
//!
//! Danh sách này đứng riêng: `groups` chỉ giữ cảnh ở Chương có phần đầu, nên số cảnh và thứ tự kể không đổi.
use super::*;

/// Cảnh còn tiếp ở một Chương. `row` là phần đầu tiên của cảnh nằm trong Chương đó.
pub(super) struct ContinuedRow {
    row: NarrativeSceneRow,
    first_chapter: Option<ChapterId>,
    follows: bool,
}

/// Cảnh còn tiếp đã xếp trong một Chương.
pub(in super::super) struct ContinuedScene {
    pub scene: Uuid,
    /// Chương có phần đầu của cảnh, kể cả khi Chương đó ở Lưu trữ.
    pub first_chapter: Option<ChapterId>,
    /// Phần đầu ở Chương đứng trước. Sai khi phần đầu đã sang Chương đứng sau.
    pub follows: bool,
    /// Phần đầu tiên ở Chương này mất chỗ trong bài.
    pub lost: bool,
}

/// Mỗi cảnh một hàng ở mỗi Chương trong `visible`, đọc bằng một câu cho cả ngữ cảnh.
pub(super) fn read(
    tx: &Connection,
    context: ContextId,
    visible: &[ChapterId],
) -> Result<HashMap<ChapterId, Vec<ContinuedRow>>, AppError> {
    let visible: HashSet<_> = visible.iter().collect();
    let mut stmt = tx.prepare(
        "WITH prose AS (
             SELECT scene_id, prose_anchor_id, row_number() OVER own AS n,
                    first_value(prose_anchor_id) OVER own AS first_anchor_id
             FROM tl_scene_parts WHERE context_id = ?1 AND prose_anchor_id IS NOT NULL
             WINDOW own AS (PARTITION BY scene_id ORDER BY part_order, scene_part_id))
         SELECT s.scene_id, s.plan_sort_key, d.chapter_id, d.position, d.doc_id,
                b.attachment_code, b.start_paragraph_id, b.start_offset, fd.chapter_id,
                coalesce((fp.sort_key, fp.chapter_id) < (cp.sort_key, cp.chapter_id), 1)
         FROM prose p JOIN tl_scenes s ON s.context_id = ?1 AND s.scene_id = p.scene_id
         JOIN objects o ON o.object_id = s.scene_id
         JOIN text_anchors a ON a.anchor_id = p.prose_anchor_id
         JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = a.current_binding_no
         JOIN chapter_docs d ON d.context_id = ?1 AND d.doc_id = a.doc_id AND d.role_code IN ('main', 'part')
         JOIN chapter_placements cp ON cp.context_id = ?1 AND cp.chapter_id = d.chapter_id
         JOIN text_anchors fa ON fa.anchor_id = p.first_anchor_id
         LEFT JOIN chapter_docs fd ON fd.context_id = ?1 AND fd.doc_id = fa.doc_id AND fd.role_code IN ('main', 'part')
         LEFT JOIN chapter_placements fp ON fp.context_id = ?1 AND fp.chapter_id = fd.chapter_id
         WHERE p.n > 1 AND d.chapter_id IS NOT fd.chapter_id AND s.planning_code != 'cut'
           AND o.presence = 'present' AND o.lifecycle = 'active'
         ORDER BY s.scene_id, p.n",
    )?;
    let mut rows = stmt.query([context.to_bytes()])?;
    let mut continued = HashMap::<_, Vec<ContinuedRow>>::new();
    while let Some(r) = rows.next()? {
        let scene = Uuid::from_bytes(r.get(0)?);
        let chapter = ChapterId::from_bytes(r.get(2)?);
        if !visible.contains(&chapter) {
            continue;
        }
        let list = continued.entry(chapter).or_default();
        // Các phần của một cảnh đi liền nhau, nên phần đầu tiên ở Chương là hàng gặp trước.
        if list.last().is_some_and(|last| last.row.scene == scene) {
            continue;
        }
        list.push(ContinuedRow {
            row: NarrativeSceneRow {
                scene,
                archived: false,
                key: r.get(1)?,
                position: r.get(3)?,
                doc: DocId::from_bytes(r.get(4)?),
                attachment: r.get(5)?,
                paragraph: r.get(6)?,
                offset: r.get(7)?,
            },
            first_chapter: r.get::<_, Option<[u8; 16]>>(8)?.map(ChapterId::from_bytes),
            follows: r.get(9)?,
        });
    }
    Ok(continued)
}

impl NarrativeRows {
    /// Cảnh còn tiếp ở một Chương: cảnh từ Chương trước đứng trước, rồi theo chỗ trong bài. Như
    /// [`Self::placed`], chỉ có một cảnh thì không đọc bản văn.
    pub(in super::super) fn continued(
        &self,
        tx: &Connection,
        context_id: ContextId,
        chapter: ChapterId,
        orders: &mut Orders,
    ) -> Result<Vec<ContinuedScene>, AppError> {
        let rows = self.continued.get(&chapter).map_or(&[][..], Vec::as_slice);
        let mut ordered = Vec::with_capacity(rows.len());
        for found in rows {
            let place = if rows.len() == 1 {
                None
            } else {
                Some(found.row.locate(tx, context_id, orders)?)
            };
            let lost = match &place {
                Some(place) => *place == Position::Lost,
                None => found.row.attachment == "lost",
            };
            let scene = ContinuedScene {
                scene: found.row.scene,
                first_chapter: found.first_chapter,
                follows: found.follows,
                lost,
            };
            ordered.push((
                (!found.follows, place, &found.row.key, found.row.scene),
                scene,
            ));
        }
        ordered.sort_unstable_by(|(a, _), (b, _)| a.cmp(b));
        Ok(ordered.into_iter().map(|(_, scene)| scene).collect())
    }

    /// Cảnh ghi vào đơn vị kể của một Chương không có cảnh nào bắt đầu.
    pub(super) fn first_continued(
        &self,
        tx: &Connection,
        context_id: ContextId,
        chapter: ChapterId,
        orders: &mut Orders,
    ) -> Result<Option<Uuid>, AppError> {
        Ok(self
            .continued(tx, context_id, chapter, orders)?
            .first()
            .map(|continued| continued.scene))
    }
}
