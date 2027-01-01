//! Chuyển người, đáp án và ghim của M6 khi gộp hồ sơ (phiếu P-M65).
//! Không đọc công tắc tính năng hay vòng đời, để bật lại hoặc khôi phục không còn hồ sơ đã gộp.
use super::*;
use crate::contracts::profile_merge::{
    MergePart, MergeSurvey, ProfileMerge, ProfileMergeHook, ReviewItem, ReviewKind, held_kinds,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// Điểm nối của M6. M2 đã kiểm hai hồ sơ nên không cần cổng Wiki.
pub struct PropositionMerge;

/// `kept` đúng khi đích đã có hàng cùng chỗ: hàng nguồn bị xóa, hàng của đích ở lại.
#[derive(Serialize, Deserialize)]
struct Participant {
    context: ContextId,
    proposition: Uuid,
    role: String,
    kept: bool,
}

#[derive(Serialize, Deserialize)]
struct TurnPerson {
    /// Trống ở nhật ký ghi trước P-M86. ID lượt của bản sao suy từ ID mệnh đề nên cần trường này.
    #[serde(default)]
    proposition: Option<Uuid>,
    turn: Uuid,
    role: String,
    reaction: Option<String>,
    kept: Option<KeptPerson>,
}

/// Kiểu riêng vì JSON không phân biệt «không có hàng» với «hàng có phản ứng trống».
#[derive(Serialize, Deserialize)]
struct KeptPerson {
    reaction: Option<String>,
}

/// Không ghi phiên bản, để hoàn tác trả cả phiên bản sinh sau khi gộp.
#[derive(Serialize, Deserialize)]
struct MovedAnswer {
    context: ContextId,
    proposition: Uuid,
    answer: Uuid,
}

#[derive(Serialize, Deserialize)]
struct Pin {
    context: ContextId,
    proposition: Uuid,
    sort: i64,
    kept: bool,
}

#[derive(Serialize, Deserialize)]
struct Log {
    participants: Vec<Participant>,
    turn_people: Vec<TurnPerson>,
    answers: Vec<MovedAnswer>,
    pins: Vec<Pin>,
}

fn context(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<ContextId> {
    row.get(index).map(ContextId::from_bytes)
}

/// Hàng trong nhật ký không còn như lúc gộp xong thì từ chối cả lượt hoàn tác.
fn unchanged(same: bool) -> Result<(), AppError> {
    if same {
        Ok(())
    } else {
        Err(AppError::new("conflict.state").with_detail("Merged proposition row changed"))
    }
}

fn merge_participants(tx: &Transaction, op: &ProfileMerge) -> Result<Vec<Participant>, AppError> {
    let rows = tx
        .prepare(
            "SELECT s.context_id, s.proposition_id, s.role_code, d.subject_id IS NOT NULL
             FROM prop_participants s
             LEFT JOIN prop_participants d ON d.context_id=s.context_id
             AND d.proposition_id=s.proposition_id
             AND d.role_code=s.role_code
             AND d.subject_id=?2
             WHERE s.subject_id=?1
             ORDER BY 1, 2, 3",
        )?
        .query_map(
            params![op.source.as_bytes(), op.destination.as_bytes()],
            |r| {
                Ok(Participant {
                    context: context(r, 0)?,
                    proposition: uuid(r, 1)?,
                    role: r.get(2)?,
                    kept: r.get(3)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    // Xóa hàng trùng trước thì phần còn lại chuyển được trong một câu.
    let mut delete = tx.prepare(
        "DELETE FROM prop_participants
             WHERE context_id=?1
             AND proposition_id=?2
             AND role_code=?3
             AND subject_id=?4",
    )?;
    for row in rows.iter().filter(|row| row.kept) {
        delete.execute(params![
            row.context.to_bytes(),
            row.proposition.as_bytes(),
            row.role,
            op.source.as_bytes()
        ])?;
    }
    tx.execute(
        "UPDATE prop_participants
             SET subject_id=?2
             WHERE subject_id=?1",
        params![op.source.as_bytes(), op.destination.as_bytes()],
    )?;
    Ok(rows)
}

fn merge_turn_people(
    tx: &Transaction,
    op: &ProfileMerge,
    review: &mut BTreeSet<Uuid>,
) -> Result<Vec<TurnPerson>, AppError> {
    let rows = tx
        .prepare(
            "SELECT s.turn_id, s.role_code, s.reaction_code, d.subject_id IS NOT NULL,
                 d.reaction_code, t.proposition_id
             FROM prop_turn_people s
             JOIN prop_turns t ON t.turn_id=s.turn_id
             LEFT JOIN prop_turn_people d ON d.turn_id=s.turn_id
             AND d.role_code=s.role_code
             AND d.subject_id=?2
             WHERE s.subject_id=?1
             ORDER BY 1, 2",
        )?
        .query_map(
            params![op.source.as_bytes(), op.destination.as_bytes()],
            |r| {
                let kept = if r.get(3)? {
                    Some(KeptPerson {
                        reaction: r.get(4)?,
                    })
                } else {
                    None
                };
                Ok(TurnPerson {
                    proposition: Some(uuid(r, 5)?),
                    turn: uuid(r, 0)?,
                    role: r.get(1)?,
                    reaction: r.get(2)?,
                    kept,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let mut delete = tx.prepare(
        "DELETE FROM prop_turn_people
             WHERE turn_id=?1
             AND role_code=?2
             AND subject_id=?3",
    )?;
    for row in &rows {
        if let Some(kept) = &row.kept {
            if kept.reaction != row.reaction {
                review.extend(row.proposition);
            }
            delete.execute(params![row.turn.as_bytes(), row.role, op.source.as_bytes()])?;
        }
    }
    tx.execute(
        "UPDATE prop_turn_people
             SET subject_id=?2
             WHERE subject_id=?1",
        params![op.source.as_bytes(), op.destination.as_bytes()],
    )?;
    Ok(rows)
}

fn merge_answers(
    tx: &Transaction,
    op: &ProfileMerge,
    review: &mut BTreeSet<Uuid>,
) -> Result<Vec<MovedAnswer>, AppError> {
    // Tra đáp án có sẵn của đích trước khi chuyển, sau đó hai bên không còn phân biệt được.
    let rows = tx
        .prepare(
            "SELECT DISTINCT s.context_id, s.proposition_id, s.answer_id,
                 EXISTS(SELECT 1
                     FROM prop_answers d
                     WHERE d.context_id=s.context_id
                     AND d.proposition_id=s.proposition_id
                     AND d.answer_profile_id=?2)
             FROM prop_answers s
             WHERE s.answer_profile_id=?1
             ORDER BY 1, 2, 3",
        )?
        .query_map(
            params![op.source.as_bytes(), op.destination.as_bytes()],
            |r| {
                Ok((
                    MovedAnswer {
                        context: context(r, 0)?,
                        proposition: uuid(r, 1)?,
                        answer: uuid(r, 2)?,
                    },
                    r.get(3)?,
                ))
            },
        )?
        .collect::<Result<Vec<(_, bool)>, _>>()?;
    review.extend(
        rows.iter()
            .filter(|(_, shared)| *shared)
            .map(|(row, _)| row.proposition),
    );
    tx.execute(
        "UPDATE prop_answers
             SET answer_profile_id=?2
             WHERE answer_profile_id=?1",
        params![op.source.as_bytes(), op.destination.as_bytes()],
    )?;
    Ok(rows.into_iter().map(|(row, _)| row).collect())
}

fn merge_pins(tx: &Transaction, op: &ProfileMerge) -> Result<Vec<Pin>, AppError> {
    let rows = tx
        .prepare(
            "SELECT s.context_id, s.proposition_id, s.sort, d.profile_id IS NOT NULL
             FROM prop_pins s
             LEFT JOIN prop_pins d ON d.context_id=s.context_id
             AND d.proposition_id=s.proposition_id
             AND d.profile_id=?2
             WHERE s.profile_id=?1
             ORDER BY 1, 2",
        )?
        .query_map(
            params![op.source.as_bytes(), op.destination.as_bytes()],
            |r| {
                Ok(Pin {
                    context: context(r, 0)?,
                    proposition: uuid(r, 1)?,
                    sort: r.get(2)?,
                    kept: r.get(3)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let mut delete = tx.prepare(
        "DELETE FROM prop_pins
             WHERE context_id=?1
             AND proposition_id=?2
             AND profile_id=?3",
    )?;
    for row in rows.iter().filter(|row| row.kept) {
        delete.execute(params![
            row.context.to_bytes(),
            row.proposition.as_bytes(),
            op.source.as_bytes()
        ])?;
    }
    tx.execute(
        "UPDATE prop_pins
             SET profile_id=?2
             WHERE profile_id=?1",
        params![op.source.as_bytes(), op.destination.as_bytes()],
    )?;
    Ok(rows)
}

fn undo_participants(
    tx: &Transaction,
    op: &ProfileMerge,
    rows: &[Participant],
) -> Result<(), AppError> {
    let mut kept = tx.prepare(
        "SELECT 1
             FROM prop_participants
             WHERE context_id=?1
             AND proposition_id=?2
             AND role_code=?3
             AND subject_id=?4",
    )?;
    let mut restore = tx.prepare(
        "UPDATE prop_participants
             SET subject_id=?5
             WHERE context_id=?1
             AND proposition_id=?2
             AND role_code=?3
             AND subject_id=?4",
    )?;
    for row in rows {
        let ctx = row.context.to_bytes();
        let id = row.proposition.as_bytes();
        let destination = op.destination.as_bytes();
        if row.kept {
            unchanged(kept.exists(params![ctx, id, row.role, destination])?)?;
            insert_role(tx, row.context, row.proposition, op.source, &row.role)?;
        } else {
            let moved = restore.execute(params![
                ctx,
                id,
                row.role,
                destination,
                op.source.as_bytes()
            ])?;
            unchanged(moved == 1)?;
        }
    }
    Ok(())
}

fn undo_turn_people(
    tx: &Transaction,
    op: &ProfileMerge,
    rows: &[TurnPerson],
) -> Result<(), AppError> {
    let mut kept = tx.prepare(
        "SELECT turn_kind
             FROM prop_turn_people
             JOIN prop_turns USING(turn_id)
             WHERE turn_id=?1
             AND role_code=?2
             AND subject_id=?3
             AND reaction_code IS ?4",
    )?;
    let mut insert = tx.prepare(
        "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, role_code,
                 reaction_code)
             VALUES(?1, ?2, 'wiki_profile', ?3, ?4)",
    )?;
    let mut restore = tx.prepare(
        "UPDATE prop_turn_people
             SET subject_id=?5
             WHERE turn_id=?1
             AND role_code=?2
             AND subject_id=?3
             AND reaction_code IS ?4",
    )?;
    for row in rows {
        let turn = row.turn.as_bytes();
        let destination = op.destination.as_bytes();
        if let Some(person) = &row.kept {
            let kind = kept
                .query_row(params![turn, row.role, destination, person.reaction], |r| {
                    r.get::<_, String>(0)
                })
                .optional()?;
            unchanged(kind.is_some())?;
            // Hàng của đích có thể vẫn y nguyên trong khi loại lượt mới không nhận phản ứng cũ.
            if let Some(kind) = kind.filter(|_| row.role == "to") {
                unchanged(match TurnKind::from_code(&kind)?.rules().reaction {
                    ReactionRule::Required => row.reaction.is_some(),
                    ReactionRule::Forbidden => row.reaction.is_none(),
                    ReactionRule::Optional => true,
                })?;
            }
            insert.execute(params![turn, op.source.as_bytes(), row.role, row.reaction])?;
        } else {
            let moved = restore.execute(params![
                turn,
                row.role,
                destination,
                row.reaction,
                op.source.as_bytes()
            ])?;
            unchanged(moved == 1)?;
        }
    }
    Ok(())
}

fn undo_answers(tx: &Transaction, op: &ProfileMerge, rows: &[MovedAnswer]) -> Result<(), AppError> {
    // Trống khi đáp án đã mất, sai khi có phiên bản trỏ hồ sơ khác.
    let mut intact = tx.prepare(
        "SELECT min(answer_profile_id IS ?4)
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3",
    )?;
    let mut restore = tx.prepare(
        "UPDATE prop_answers
             SET answer_profile_id=?4
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3",
    )?;
    for row in rows {
        let ctx = row.context.to_bytes();
        let id = row.proposition.as_bytes();
        let answer = row.answer.as_bytes();
        let same = intact.query_row(params![ctx, id, answer, op.destination.as_bytes()], |r| {
            r.get::<_, Option<bool>>(0)
        })?;
        unchanged(same == Some(true))?;
        restore.execute(params![ctx, id, answer, op.source.as_bytes()])?;
    }
    Ok(())
}

/// Đổi thứ tự ghim không cản hoàn tác: `sort` không phải người, vai hay phản ứng.
fn undo_pins(tx: &Transaction, op: &ProfileMerge, rows: &[Pin]) -> Result<(), AppError> {
    let mut kept = tx.prepare(
        "SELECT 1
             FROM prop_pins
             WHERE context_id=?1
             AND proposition_id=?2
             AND profile_id=?3",
    )?;
    let mut insert = tx.prepare(
        "INSERT INTO prop_pins(context_id, proposition_id, profile_id, profile_kind, sort)
             VALUES(?1, ?2, ?3, 'wiki_profile', ?4)",
    )?;
    let mut restore = tx.prepare(
        "UPDATE prop_pins
             SET profile_id=?4
             WHERE context_id=?1
             AND proposition_id=?2
             AND profile_id=?3",
    )?;
    for row in rows {
        let ctx = row.context.to_bytes();
        let id = row.proposition.as_bytes();
        let source = op.source.as_bytes();
        let destination = op.destination.as_bytes();
        if row.kept {
            unchanged(kept.exists(params![ctx, id, destination])?)?;
            insert.execute(params![ctx, id, source, row.sort])?;
        } else {
            unchanged(restore.execute(params![ctx, id, destination, source])? == 1)?;
        }
    }
    Ok(())
}

/// Đổi ID trong nhật ký cho bản sao. Hàng của mệnh đề không được chép ở lại nhật ký gốc.
/// `None` khi không còn hàng nào, hoặc khi nhật ký cũ không ghi mệnh đề của lượt.
pub(super) fn remap_log(
    log: &Value,
    ids: &dyn Fn(Uuid) -> Option<Uuid>,
) -> Result<Option<Value>, AppError> {
    if log.is_null() {
        return Ok(None);
    }
    let mut log = Log::deserialize(log)
        .map_err(|e| AppError::new("io.unreadable").with_detail(e.to_string()))?;
    if log.turn_people.iter().any(|row| row.proposition.is_none()) {
        return Ok(None);
    }
    let place = |context: &mut ContextId, proposition: &mut Uuid| {
        let Some(id) = ids(*proposition) else {
            return false;
        };
        *proposition = id;
        context.0 = ids(context.0).unwrap_or(context.0);
        true
    };
    log.participants
        .retain_mut(|row| place(&mut row.context, &mut row.proposition));
    log.answers
        .retain_mut(|row| place(&mut row.context, &mut row.proposition));
    log.pins
        .retain_mut(|row| place(&mut row.context, &mut row.proposition));
    log.turn_people.retain_mut(|row| {
        let Some(id) = row.proposition.and_then(ids) else {
            return false;
        };
        row.turn = package::copied_turn(id, row.turn);
        row.proposition = Some(id);
        true
    });
    if log.is_empty() {
        return Ok(None);
    }
    serde_json::to_value(log)
        .map(Some)
        .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))
}

impl Log {
    fn is_empty(&self) -> bool {
        self.participants.is_empty()
            && self.turn_people.is_empty()
            && self.answers.is_empty()
            && self.pins.is_empty()
    }
}

impl ProfileMergeHook for PropositionMerge {
    fn part(&self) -> &'static str {
        "m06_prop"
    }

    fn holdings(&self, tx: &Transaction<'_>, profile: Uuid) -> Result<Vec<&'static str>, AppError> {
        held_kinds(
            tx,
            profile,
            &[(
                "propositions",
                "SELECT 1 FROM prop_participants WHERE subject_id=?1
                 UNION ALL SELECT 1 FROM prop_turn_people WHERE subject_id=?1
                 UNION ALL SELECT 1 FROM prop_answers WHERE answer_profile_id=?1
                 UNION ALL SELECT 1 FROM prop_pins WHERE profile_id=?1",
            )],
        )
    }

    fn survey(
        &self,
        tx: &Transaction<'_>,
        source: Uuid,
        destination: Uuid,
        survey: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        survey.counts.propositions = tx.query_row(
            "SELECT count(*)
             FROM (SELECT proposition_id
                 FROM prop_participants
                 WHERE subject_id=?1
                 UNION
                 SELECT t.proposition_id
                 FROM prop_turn_people s
                 JOIN prop_turns t ON t.turn_id=s.turn_id
                 WHERE s.subject_id=?1
                 UNION
                 SELECT proposition_id
                 FROM prop_answers
                 WHERE answer_profile_id=?1
                 UNION
                 SELECT proposition_id
                 FROM prop_pins
                 WHERE profile_id=?1)",
            [source.as_bytes()],
            |r| r.get(0),
        )?;
        for sql in [
            "SELECT subject_id, context_id, proposition_id, role_code
             FROM prop_participants
             WHERE subject_id IN (?1, ?2)
             ORDER BY 1, 2, 3, 4",
            "SELECT s.subject_id, t.proposition_id, s.turn_id, s.role_code, s.reaction_code
             FROM prop_turn_people s
             JOIN prop_turns t ON t.turn_id=s.turn_id
             WHERE s.subject_id IN (?1, ?2)
             ORDER BY 1, 2, 3, 4",
            "SELECT DISTINCT answer_profile_id, context_id, proposition_id, answer_id
             FROM prop_answers
             WHERE answer_profile_id IN (?1, ?2)
             ORDER BY 1, 2, 3, 4",
            "SELECT profile_id, context_id, proposition_id
             FROM prop_pins
             WHERE profile_id IN (?1, ?2)
             ORDER BY 1, 2, 3",
        ] {
            survey.stamp_rows(tx, sql, params![source.as_bytes(), destination.as_bytes()])?;
        }
        Ok(())
    }

    fn merge(&self, tx: &Transaction<'_>, op: &ProfileMerge) -> Result<MergePart, AppError> {
        let mut review = BTreeSet::new();
        let log = Log {
            participants: merge_participants(tx, op)?,
            turn_people: merge_turn_people(tx, op, &mut review)?,
            answers: merge_answers(tx, op, &mut review)?,
            pins: merge_pins(tx, op)?,
        };
        let log = if log.is_empty() {
            Value::Null
        } else {
            serde_json::to_value(log)
                .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))?
        };
        Ok(MergePart {
            duplicates: vec![],
            log,
            needs_review: review
                .into_iter()
                .map(|id| ReviewItem {
                    kind: ReviewKind::Proposition,
                    id,
                })
                .collect(),
        })
    }

    fn review_kind(&self, tx: &Transaction<'_>, id: Uuid) -> Result<Option<ReviewKind>, AppError> {
        let known = tx
            .prepare("SELECT 1 FROM prop_propositions WHERE proposition_id=?")?
            .exists([id.as_bytes()])?;
        Ok(known.then_some(ReviewKind::Proposition))
    }

    fn undo(&self, tx: &Transaction<'_>, op: &ProfileMerge, log: &Value) -> Result<(), AppError> {
        let log = Log::deserialize(log)
            .map_err(|e| AppError::new("db.integrity").with_detail(e.to_string()))?;
        undo_participants(tx, op, &log.participants)?;
        undo_turn_people(tx, op, &log.turn_people)?;
        undo_answers(tx, op, &log.answers)?;
        undo_pins(tx, op, &log.pins)
    }
}
