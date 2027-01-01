//! M4 chuyển phần cảnh, lượt nhắc và thành viên Arc theo chữ khi bài được chia (P-A99).
//!
//! Không dùng `splitting.rs`: lượt tách ở đó từ chối khi Timeline tắt, cảnh ở Lưu trữ hay đang cần gắn
//! lại, và đặt hai phần vào cùng một bản văn.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::*;
use crate::contracts::text_move::{
    AnchorColumn, CutAnchor, OldReference, SplitCounts, SplitPreview, TextMove, TextMoveHook,
    count, id_list, read_log, write_log,
};

/// Điểm nối của M4, chạy cả khi Timeline tắt.
pub struct TimelineTextMove;

const PARTS: [(Role, AnchorColumn); 2] = [
    (
        Role::Outline,
        AnchorColumn {
            table: "tl_scene_parts",
            key: "scene_part_id",
            anchor: "outline_anchor_id",
            binding: Some("outline_binding_no"),
        },
    ),
    (
        Role::Prose,
        AnchorColumn {
            table: "tl_scene_parts",
            key: "scene_part_id",
            anchor: "prose_anchor_id",
            binding: Some("prose_binding_no"),
        },
    ),
];
const MENTIONS: AnchorColumn = AnchorColumn {
    table: "tl_mentions",
    key: "mention_id",
    anchor: "anchor_id",
    binding: Some("binding_no"),
};

/// Chỗ cũ của một lượt nhắc đã sang Chương sau hoặc sang phần thứ hai của cảnh.
#[derive(Serialize, Deserialize)]
struct OldMention {
    mention_id: Uuid,
    chapter_id: Option<Uuid>,
    scene_part_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize)]
struct Log {
    context: ContextId,
    outline: Vec<OldReference>,
    prose: Vec<OldReference>,
    mentions: Vec<OldReference>,
    places: Vec<OldMention>,
    /// Phần thứ hai của cảnh bị chia, theo thứ tự tạo.
    parts: Vec<Uuid>,
    /// Thành viên Arc và lượt nhắc cả Chương chép cho Chương sau.
    members: Vec<Uuid>,
    copies: Vec<Uuid>,
}

impl TextMoveHook for TimelineTextMove {
    fn part(&self) -> &'static str {
        OWNER
    }

    fn continuing_roles(&self) -> &'static [&'static str] {
        &anchor_save::STORED_ROLES
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let [moved, cut, lost] = [preview.moved, preview.cut, preview.lost]
            .map(|anchors| id_list(&anchors.iter().collect::<Vec<_>>()));
        let context = preview.context_id.to_bytes();
        // Cảnh có phần ở cả hai nửa cũng là cảnh vắt qua, dù không phần nào bị cắt.
        let (scenes_moved, scenes_cut): (i64, i64) = conn.query_row(
            "WITH links AS (
                 SELECT scene_id, outline_anchor_id AS anchor_id FROM tl_scene_parts
                 WHERE context_id = ?1 AND outline_anchor_id IS NOT NULL
                 UNION ALL
                 SELECT scene_id, prose_anchor_id FROM tl_scene_parts
                 WHERE context_id = ?1 AND prose_anchor_id IS NOT NULL
             ), halves AS (
                 SELECT l.scene_id,
                        max(l.anchor_id IN (SELECT unhex(value) FROM json_each(?3))) AS moves,
                        max(l.anchor_id IN (SELECT unhex(value) FROM json_each(?4))) AS is_cut,
                        min(l.anchor_id IN (SELECT unhex(value) FROM json_each(?3))) AS all_move
                 FROM links l JOIN text_anchors a ON a.anchor_id = l.anchor_id
                 WHERE a.doc_id = ?2 GROUP BY l.scene_id
             )
             SELECT count(*) FILTER (WHERE all_move AND NOT is_cut),
                    count(*) FILTER (WHERE is_cut OR (moves AND NOT all_move)) FROM halves",
            params![context, preview.source.doc_id.to_bytes(), moved, cut],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let (lost, shared): (i64, i64) = conn.query_row(
            "SELECT (SELECT count(DISTINCT scene_id) FROM tl_scene_parts WHERE context_id = ?1
                       AND (outline_anchor_id IN (SELECT unhex(value) FROM json_each(?3))
                            OR prose_anchor_id IN (SELECT unhex(value) FROM json_each(?3)))),
                    (SELECT count(*) FROM tl_arc_members WHERE context_id = ?1 AND chapter_id = ?2)
                  + (SELECT count(*) FROM tl_mentions
                     WHERE context_id = ?1 AND chapter_id = ?2 AND anchor_id IS NULL)",
            params![context, preview.source.chapter_id.to_bytes(), lost],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        counts.scenes_moved += count(scenes_moved)?;
        counts.scenes_cut += count(scenes_cut)?;
        counts.already_lost += count(lost)?;
        counts.shared_by_both += count(shared)?;
        Ok(())
    }

    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        let [(_, outline), (_, prose)] = PARTS;
        let (outline, prose) = (change.repoint(tx, outline)?, change.repoint(tx, prose)?);
        let mut log = Log {
            context: change.context_id,
            outline,
            prose,
            mentions: change.repoint(tx, MENTIONS)?,
            places: Vec::new(),
            parts: Vec::new(),
            members: Vec::new(),
            copies: Vec::new(),
        };
        let mut seconds = Vec::new();
        for cut in change.cut {
            if let Some(tail) = cut.tail {
                seconds.extend(add_second_parts(tx, change.context_id, cut, tail)?);
            }
        }
        log.parts = seconds.iter().map(|(_, second)| *second).collect();
        for mention in log.mentions.iter().filter(|mention| mention.moved) {
            log.places
                .extend(follow_text(tx, change, &seconds, mention.key)?);
        }
        copy_for_both(tx, change, &mut log)?;
        write_log(&log)
    }

    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        let log: Log = read_log(log)?;
        for id in &log.copies {
            tx.prepare_cached("DELETE FROM tl_mentions WHERE mention_id = ?1")?
                .execute([id.as_bytes()])?;
        }
        for id in &log.members {
            tx.prepare_cached("DELETE FROM tl_arc_members WHERE member_id = ?1")?
                .execute([id.as_bytes()])?;
        }
        for place in &log.places {
            tx.prepare_cached(
                "UPDATE tl_mentions SET chapter_id = ?2, scene_part_id = ?3 WHERE mention_id = ?1",
            )?
            .execute(params![
                place.mention_id.as_bytes(),
                place.chapter_id.as_ref().map(Uuid::as_bytes),
                place.scene_part_id.as_ref().map(Uuid::as_bytes),
            ])?;
        }
        MENTIONS.restore(tx, &log.mentions)?;
        for part_id in log.parts.iter().rev() {
            let key = PartKey {
                context_id: log.context,
                part_id: *part_id,
            };
            let part = get(tx, key)?;
            tx.prepare_cached(
                "DELETE FROM tl_scene_parts WHERE context_id = ?1 AND scene_part_id = ?2",
            )?
            .execute(params![log.context.to_bytes(), part_id.as_bytes()])?;
            shift_order(tx, &part, -1)?;
        }
        let [(_, outline), (_, prose)] = PARTS;
        outline.restore(tx, &log.outline)?;
        prose.restore(tx, &log.prose)
    }
}

/// Dời số thứ tự của các phần đứng sau `part` trong cùng cảnh.
fn shift_order(tx: &Transaction<'_>, part: &ScenePart, step: i64) -> Result<(), AppError> {
    tx.prepare_cached(
        "UPDATE tl_scene_parts SET part_order = part_order + ?4
         WHERE context_id = ?1 AND scene_id = ?2 AND part_order > ?3",
    )?
    .execute(params![
        part.key.context_id.to_bytes(),
        part.scene_id.as_bytes(),
        part.order,
        step
    ])?;
    Ok(())
}

/// Phần thứ hai của mỗi cảnh đang giữ neo bị cắt, đứng ngay sau phần đầu. Trả từng cặp phần đầu, phần sau.
fn add_second_parts(
    tx: &Transaction<'_>,
    context: ContextId,
    cut: &CutAnchor,
    tail: Uuid,
) -> Result<Vec<(Uuid, Uuid)>, AppError> {
    let mut created = Vec::new();
    for (role, column) in PARTS {
        for reference in column.read(tx, &[&cut.anchor_id])? {
            // Đọc lại từng phần vì lượt thêm trước có thể đã dời số thứ tự.
            let part = get(
                tx,
                PartKey {
                    context_id: context,
                    part_id: reference.key,
                },
            )?;
            shift_order(tx, &part, 1)?;
            let second = PartKey {
                context_id: context,
                part_id: Uuid::new_v4(),
            };
            tx.prepare_cached(
                "INSERT INTO tl_scene_parts (context_id, scene_id, scene_part_id, part_order)
                 VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute(params![
                context.to_bytes(),
                part.scene_id.as_bytes(),
                second.part_id.as_bytes(),
                part.order + 1
            ])?;
            set_link(tx, second, role, Some((tail, 1)))?;
            created.push((part.key.part_id, second.part_id));
        }
    }
    Ok(created)
}

/// Lượt nhắc có chữ sang Chương sau: gắn cả Chương thì theo Chương sau, gắn cảnh bị chia thì theo phần
/// thứ hai. Trả chỗ cũ khi có đổi.
fn follow_text(
    tx: &Transaction<'_>,
    change: &TextMove<'_>,
    seconds: &[(Uuid, Uuid)],
    mention_id: Uuid,
) -> Result<Option<OldMention>, AppError> {
    let old = tx
        .prepare_cached("SELECT chapter_id, scene_part_id FROM tl_mentions WHERE mention_id = ?1")?
        .query_row([mention_id.as_bytes()], |row| {
            Ok(OldMention {
                mention_id,
                chapter_id: row.get::<_, Option<[u8; 16]>>(0)?.map(Uuid::from_bytes),
                scene_part_id: row.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
            })
        })?;
    let chapter = old.chapter_id.map(|chapter| {
        if chapter == change.source.chapter_id.0 {
            change.destination.chapter_id.0
        } else {
            chapter
        }
    });
    let part = old.scene_part_id.map(|part| {
        seconds
            .iter()
            .find(|(first, _)| *first == part)
            .map_or(part, |(_, second)| *second)
    });
    if (chapter, part) == (old.chapter_id, old.scene_part_id) {
        return Ok(None);
    }
    tx.prepare_cached(
        "UPDATE tl_mentions SET chapter_id = ?2, scene_part_id = ?3 WHERE mention_id = ?1",
    )?
    .execute(params![
        mention_id.as_bytes(),
        chapter.as_ref().map(Uuid::as_bytes),
        part.as_ref().map(Uuid::as_bytes),
    ])?;
    Ok(Some(old))
}

/// Điều ghi cho cả Chương, không gắn chữ nào, đúng cho cả hai nửa: Arc, góc nhìn, có mặt (ca 6e).
fn copy_for_both(
    tx: &Transaction<'_>,
    change: &TextMove<'_>,
    log: &mut Log,
) -> Result<(), AppError> {
    let source = params![
        change.context_id.to_bytes(),
        change.source.chapter_id.to_bytes()
    ];
    let read = |sql: &str| -> Result<Vec<Uuid>, AppError> {
        Ok(tx
            .prepare(sql)?
            .query_map(source, |row| row.get(0).map(Uuid::from_bytes))?
            .collect::<Result<_, _>>()?)
    };
    let destination = change.destination.chapter_id.to_bytes();
    for member in read(
        "SELECT member_id FROM tl_arc_members WHERE context_id = ?1 AND chapter_id = ?2
         ORDER BY member_id",
    )? {
        let copy = Uuid::new_v4();
        tx.prepare_cached(
            "INSERT INTO tl_arc_members (member_id, context_id, arc_id, chapter_id, sort)
             SELECT ?2, context_id, arc_id, ?3, sort FROM tl_arc_members WHERE member_id = ?1",
        )?
        .execute(params![member.as_bytes(), copy.as_bytes(), destination])?;
        log.members.push(copy);
    }
    for mention in read(
        "SELECT mention_id FROM tl_mentions
         WHERE context_id = ?1 AND chapter_id = ?2 AND anchor_id IS NULL ORDER BY mention_id",
    )? {
        let copy = Uuid::new_v4();
        tx.prepare_cached(
            "INSERT INTO tl_mentions (mention_id, context_id, subject_id, subject_kind, mention_code,
                 chapter_id, confirm_code)
             SELECT ?2, context_id, subject_id, subject_kind, mention_code, ?3, confirm_code
             FROM tl_mentions WHERE mention_id = ?1",
        )?
        .execute(params![mention.as_bytes(), copy.as_bytes(), destination])?;
        log.copies.push(copy);
    }
    Ok(())
}
