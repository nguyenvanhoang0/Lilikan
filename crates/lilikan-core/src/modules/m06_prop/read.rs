//! Đọc mệnh đề trong cùng ảnh chụp của kho.
use super::turn_read::start_of;
use super::*;

pub(super) fn read_one(c: &Connection, ctx: ContextId, id: Uuid) -> Result<Proposition, AppError> {
    let (chapter, scene) = start_of(c, ctx, id)?;
    let args = params![ctx.to_bytes(), id.as_bytes()];
    let mut p = c
        .query_row(
            "SELECT question, status
             FROM prop_propositions
             WHERE context_id=?1
             AND proposition_id=?2",
            args,
            |r| {
                Ok(Proposition {
                    id,
                    question: r.get(0)?,
                    chapter,
                    scene,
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

/// Đọc theo ID kể cả khi tắt tính năng. Sai ngữ cảnh trả `notfound.object`.
pub fn get_proposition(v: &Vault, ctx: ContextId, id: Uuid) -> Result<Proposition, AppError> {
    v.read(DbFile::Workspace, |c| read_one(c, ctx, id))
}

/// Đọc các mệnh đề đang hoạt động theo thời gian tạo rồi ID, kể cả khi tắt tính năng.
/// Lọc theo Chương so với Chương đã lưu, nên bỏ qua mệnh đề chỉ lưu cảnh bắt đầu.
pub fn list_propositions(
    v: &Vault,
    ctx: ContextId,
    f: Filter,
) -> Result<Vec<Proposition>, AppError> {
    v.read(DbFile::Workspace, |c| {
        let mut stmt = c.prepare(
            "SELECT p.proposition_id
             FROM prop_propositions p
             JOIN objects o ON o.object_id=p.proposition_id
             WHERE p.context_id=?1
             AND o.lifecycle='active'
             AND o.presence='present'
             AND (?2 IS NULL OR (p.status='closed')=?2)
             AND (?3 IS NULL OR p.start_chapter_id=?3)
             AND (?4 IS NULL OR EXISTS(SELECT 1
             FROM prop_participants t
             WHERE t.context_id=p.context_id
             AND t.proposition_id=p.proposition_id
             AND t.subject_id=?4))
             ORDER BY p.created_utc_ms, p.proposition_id",
        )?;
        stmt.query_map(
            params![
                ctx.to_bytes(),
                f.closed,
                f.chapter.map(|x| x.to_bytes()),
                f.subject.map(|x| x.into_bytes())
            ],
            |r| uuid(r, 0),
        )?
        .map(|id| read_one(c, ctx, id?))
        .collect()
    })
}
