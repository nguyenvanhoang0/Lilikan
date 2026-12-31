//! Đọc mệnh đề trong cùng ảnh chụp của kho.
use super::closings::ClosingMap;
use super::turn_read::{NarrativeOrder, start_of};
use super::*;

/// Đọc hàng như đã lưu: `chapter` ở đây là Chương đã lưu. Đường ghi so nội dung gửi lại
/// bằng giá trị này, nên không đổi theo Timeline (P-M64 Bất biến 6).
pub(super) fn read_one(c: &Connection, ctx: ContextId, id: Uuid) -> Result<Proposition, AppError> {
    let start = start_of(c, ctx, id)?;
    let args = params![ctx.to_bytes(), id.as_bytes()];
    let mut p = c
        .query_row(
            "SELECT question, status, note
             FROM prop_propositions
             WHERE context_id=?1
             AND proposition_id=?2",
            args,
            |r| {
                Ok(Proposition {
                    id,
                    question: r.get(0)?,
                    note: r.get(2)?,
                    chapter: start.chapter(),
                    scene: start.scene(),
                    before_story: start.is_before_story(),
                    closed: r.get::<_, String>(1)? == "closed",
                    answers: vec![],
                    participants: vec![],
                })
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    p.answers = c
        .prepare_cached(
            "SELECT answer_id, answer_text, answer_version, is_final, answer_profile_id
             FROM prop_answers a
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_version=(
             SELECT max(answer_version)
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=a.answer_id)
             ORDER BY created_utc_ms, answer_id",
        )?
        .query_map(args, |r| {
            Ok(Answer {
                id: uuid(r, 0)?,
                text: r.get(1)?,
                version: r.get(2)?,
                is_final: r.get(3)?,
                profile: r.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
            })
        })?
        .collect::<Result<_, _>>()?;
    p.participants = c
        .prepare_cached(
            "SELECT subject_id, role_code
             FROM prop_participants
             WHERE context_id=?1
             AND proposition_id=?2
             ORDER BY subject_id, role_code",
        )?
        .query_map(args, |r| Ok((uuid(r, 0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(p)
}

/// Đổi Chương đã lưu thành Chương hiện hành. Chỉ hỏi Timeline, nhiều nhất một lần, khi có
/// mệnh đề mang cảnh: Truyện chỉ dùng Chương không chịu lỗi đọc của Timeline.
fn apply_current_chapters<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    propositions: &mut [Proposition],
) -> Result<(), AppError> {
    if propositions.iter().all(|p| p.scene.is_none()) {
        return Ok(());
    }
    set_current_chapters(&NarrativeOrder::load(tx, timeline, ctx)?, propositions);
    Ok(())
}

pub(super) fn set_current_chapters(order: &NarrativeOrder, propositions: &mut [Proposition]) {
    for p in propositions {
        p.chapter = order.current_chapter(p.chapter, p.scene);
    }
}

/// Đọc theo ID kể cả khi tắt tính năng. Sai ngữ cảnh trả `notfound.object`.
/// Chạy trong giao dịch của bên gọi vì cổng Timeline cần cùng ảnh chụp; Timeline tắt thì
/// trả Chương đã lưu, lỗi khác của cổng trả nguyên. Không ghi gì.
pub fn get_proposition<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
) -> Result<Proposition, AppError> {
    let mut p = read_one(tx, ctx, id)?;
    apply_current_chapters(tx, timeline, ctx, std::slice::from_mut(&mut p))?;
    Ok(p)
}

/// Đọc các mệnh đề đang hoạt động theo thời gian tạo rồi ID, kể cả khi tắt tính năng.
/// Lọc theo Chương so với Chương hiện hành. Giao dịch và lỗi của cổng như [`get_proposition`].
/// Lọc theo người biết đúng, tin sai xét sau mọi điều kiện khác vì phải tính bảng câu trả lời
/// của từng mệnh đề còn lại. Thứ tự kể và chỗ đóng chỉ đọc một lần cho cả danh sách.
pub fn list_propositions<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    f: Filter,
) -> Result<Vec<Proposition>, AppError> {
    let mut found = filtered(tx, ctx, &f)?;
    let standing = match f.standing {
        Some(wanted) => Some((wanted, ClosingMap::load(tx, timeline, ctx)?)),
        None => None,
    };
    match &standing {
        Some((_, map)) => set_current_chapters(&map.order, &mut found),
        None => apply_current_chapters(tx, timeline, ctx, &mut found)?,
    }
    if f.chapter.is_some() {
        found.retain(|p| p.chapter == f.chapter);
    }
    if let Some(((who, standing), map)) = standing {
        let limits = map.limits(tx, ctx)?;
        let mut kept = Vec::new();
        for p in found {
            if board(tx, ctx, p.id, &map.order, &limits)?.stands(who, standing) {
                kept.push(p);
            }
        }
        found = kept;
    }
    Ok(found)
}

/// Mệnh đề đang hoạt động khớp phần lọc đọc được từ hàng: đóng hay mở, người tham gia.
/// Chương còn là Chương đã lưu.
pub(super) fn filtered(
    tx: &Transaction,
    ctx: ContextId,
    f: &Filter,
) -> Result<Vec<Proposition>, AppError> {
    let mut stmt = tx.prepare(
        "SELECT p.proposition_id
             FROM prop_propositions p
             JOIN objects o ON o.object_id=p.proposition_id
             WHERE p.context_id=?1
             AND o.lifecycle='active'
             AND o.presence='present'
             AND (?2 IS NULL OR (p.status='closed')=?2)
             AND (?3 IS NULL OR EXISTS(SELECT 1
             FROM prop_participants t
             WHERE t.context_id=p.context_id
             AND t.proposition_id=p.proposition_id
             AND t.subject_id=?3))
             ORDER BY p.created_utc_ms, p.proposition_id",
    )?;
    stmt.query_map(
        params![ctx.to_bytes(), f.closed, f.subject.map(|x| x.into_bytes())],
        |r| uuid(r, 0),
    )?
    .map(|id| read_one(tx, ctx, id?))
    .collect()
}
