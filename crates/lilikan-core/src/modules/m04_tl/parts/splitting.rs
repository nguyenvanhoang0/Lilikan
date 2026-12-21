//! Tách đúng một vai, giữ lịch sử và chuyển các lượt nhắc theo biên đầu.
use super::super::scene::split_scene;
use super::*;

/// Tách bên trong vùng đang gắn. Biên sai trả input.invalid, việc mở trả `conflict.state`, tắt tính năng trả module.off.
pub fn split(
    tx: &Transaction,
    k: PartKey,
    role: Role,
    point: Boundary,
    new: Option<NewScene>,
    now: UtcMs,
) -> Result<PartKey, AppError> {
    let p = get(tx, k)?;
    let timeline = part_scene(tx, k.context_id, p.scene_id)?;
    require_closed(tx, k)?;
    let (_, b) = binding(tx, &p, role)?;
    if point == b.range.start || point == b.range.end {
        return Err(invalid("split"));
    }
    let left = AnchorRange {
        end: point.clone(),
        ..b.range.clone()
    };
    let right = AnchorRange {
        start: point,
        ..b.range.clone()
    };
    atomic(tx, || {
        // N3 kiểm thứ tự đoạn và offset scalar ở cả hai nửa trong đúng revision.
        let a = anchor::create(tx, b.target, role.code(), OWNER, &left, now)?;
        let z = anchor::create(tx, b.target, role.code(), OWNER, &right, now)?;
        breakpoint!("m4.split.before_part");
        let dest = if let Some(new) = new {
            let key = TimelineKey {
                context_id: k.context_id,
                timeline_id: timeline.ok_or_else(not_found)?,
            };
            split_scene(tx, key, new, now)?
        } else {
            p.scene_id
        };
        set_link(tx, k, role, Some((a, 1)))?;
        let second = append(tx, k.context_id, dest, None, None, now)?;
        set_link(tx, second, role, Some((z, 1)))?;
        if dest == p.scene_id {
            reorder(tx, second, p.order + 1)?;
        }
        transfer(tx, k, dest, second, &b, &right.start, now)?;
        Ok(second)
    })
}

fn transfer(
    tx: &Transaction,
    k: PartKey,
    dest: Uuid,
    second: PartKey,
    source: &anchor::AnchorBinding,
    point: &Boundary,
    now: UtcMs,
) -> Result<(), AppError> {
    let mut stmt = tx.prepare(
        "SELECT mention_id, anchor_id, binding_no FROM tl_mentions WHERE context_id=?1 AND
            scene_part_id=?2 AND anchor_id IS NOT NULL",
    )?;
    // Chốt danh sách trước khi đổi khóa trên chính bảng đang duyệt.
    let mentions = stmt
        .query_map(
            params![k.context_id.to_bytes(), k.part_id.as_bytes()],
            |r| {
                Ok((
                    r.get::<_, [u8; 16]>(0)?,
                    Uuid::from_bytes(r.get(1)?),
                    r.get::<_, i64>(2)?,
                ))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    for (id, anchor_id, n) in mentions {
        let m = anchor::read_binding(tx, anchor_id, n)?.ok_or_else(not_found)?;
        if m.target == source.target
            && m.range.revision_id == source.range.revision_id
            && starts_after(tx, source, point, &m.range.start, now)?
        {
            tx.execute(
                "UPDATE tl_mentions SET scene_id=?2,scene_part_id=?3 WHERE mention_id=?1",
                params![id, dest.as_bytes(), second.part_id.as_bytes()],
            )?;
        }
    }
    Ok(())
}

// Hai biên đều đã hợp lệ trên cùng revision. Khác đoạn thì nhờ N3 kiểm chiều
// của vùng thử, luôn lùi điểm lưu. Không suy thứ tự từ ID hay tự giải mã blob N4.
fn starts_after(
    tx: &Transaction,
    source: &anchor::AnchorBinding,
    point: &Boundary,
    start: &Boundary,
    now: UtcMs,
) -> Result<bool, AppError> {
    if point.paragraph_id == start.paragraph_id {
        return Ok(start.offset >= point.offset);
    }
    let range = AnchorRange {
        revision_id: source.range.revision_id,
        start: point.clone(),
        end: start.clone(),
    };
    tx.execute_batch("SAVEPOINT m4_compare")?;
    let result = anchor::create(tx, source.target, &source.anchor_role, OWNER, &range, now);
    if !tx.is_autocommit() {
        tx.execute_batch("ROLLBACK TO m4_compare; RELEASE m4_compare")?;
    }
    match result {
        Ok(_) => Ok(true),
        Err(e) if e.code == "input.invalid" => Ok(false),
        Err(e) => Err(e),
    }
}
