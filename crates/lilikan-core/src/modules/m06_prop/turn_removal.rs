//! Xóa hẳn một lượt và đặt lại nguyên hàng để Hoàn tác (P-E41).
use super::turn_read::{NarrativeOrder, ORPHAN_CODES, stored_turn};
use super::turns::{insert_people, insert_seen, is_safe, writable};
use super::*;
use crate::foundation::n2_library::review::{self, TurnReview};

/// Xóa lượt cùng người trong lượt và đóng việc mất cảnh đang mở của nó. Trả trọn lượt đã xóa để
/// [`restore_turn`] đặt lại, trống khi lượt không còn (gửi lại). Việc tác giả đã tự đóng giữ nguyên.
/// Lượt của mệnh đề khác trả `notfound.object`. Lỗi tính năng và mệnh đề như [`create_turn`].
pub fn remove_turn(
    v: &Vault,
    ctx: ContextId,
    proposition: Uuid,
    id: Uuid,
    now: UtcMs,
) -> Result<Option<Turn>, AppError> {
    v.write(DbFile::Workspace, |tx| {
        let story = writable(tx, ctx, proposition)?;
        let Some(old) = stored_turn(tx, id)? else {
            return Ok(None);
        };
        if old.context != ctx || old.proposition != proposition {
            return Err(AppError::new("notfound.object"));
        }
        tx.execute(
            "DELETE FROM prop_turn_people WHERE turn_id=?1",
            [id.as_bytes()],
        )?;
        tx.execute(
            "DELETE FROM prop_turn_seen_answers WHERE turn_id=?1",
            [id.as_bytes()],
        )?;
        tx.execute("DELETE FROM prop_turns WHERE turn_id=?1", [id.as_bytes()])?;
        review::sync_turn_review(
            tx,
            TurnReview {
                scope: story.0,
                context: ctx,
                proposition,
                turn: id,
                code: &old.turn.orphan,
                visible: false,
                enabled: true,
            },
            now,
        )?;
        Ok(Some(old.turn))
    })
}

/// Đặt lại nguyên hàng của lượt đã xóa: cùng ID, `sort`, cờ tắt, phiên bản đáp án, mất cảnh và
/// người. Chỗ đó có việc khác vẫn đặt lại được. Người đã gộp hồ sơ thì theo hồ sơ hiện hành.
/// Ghi xong thì tính lại tình trạng mất cảnh, phòng khi cảnh đã đổi chỗ trong lúc đó.
/// Gửi lại thì thành công. ID đang thuộc lượt khác nội dung hay đối tượng khác, hoặc đáp án đã bị
/// bỏ, trả `conflict.state`. Lượt không thể có thật trả `input.invalid` theo trường.
/// Lỗi tính năng và mệnh đề như [`create_turn`].
pub fn restore_turn(
    v: &Vault,
    wiki: &impl for<'a> wiki::WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    proposition: Uuid,
    removed: &Turn,
    now: UtcMs,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        let story = writable(tx, ctx, proposition)?;
        let turn = checked(tx, wiki, story, removed)?;
        if let Some(old) = stored_turn(tx, turn.id)? {
            return if old.context == ctx
                && old.proposition == proposition
                && same_row(&old.turn, &turn)
            {
                Ok(())
            } else {
                Err(conflict(turn.id))
            };
        }
        if known_object(tx, turn.id)? {
            return Err(conflict(turn.id));
        }
        insert(tx, ctx, proposition, &turn)?;
        let order = NarrativeOrder::load(tx, timeline, ctx)?;
        PropositionPlaces {
            timeline,
            hide: None,
        }
        .refresh_turn(tx, ctx, turn.id, &order, now)
    })
}

/// Kiểm lượt gửi lên từ màn: hàng phải có thể do [`create_turn`] ghi ra, trừ cảnh hay Chương nay
/// đã Lưu trữ. Trả lượt với người theo ID hiện hành.
fn checked<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    story: StoryId,
    removed: &Turn,
) -> Result<Turn, AppError> {
    let mut turn = removed.clone();
    let place = turn.place().ok_or_else(|| invalid("location"))?;
    if let Some(chapter) = place.chapter() {
        owned(tx, story, chapter.0, "chapter", "chapter_id")?;
    }
    if let Some(scene) = place.scene() {
        owned(tx, story, scene, "tl_scene", "scene_id")?;
    }
    if !ORPHAN_CODES.contains(&turn.orphan.as_str()) {
        return Err(invalid("orphan_code"));
    }
    if !is_safe(turn.sort) {
        return Err(invalid("sort"));
    }
    turns::check_fields(&TurnContent {
        kind: turn.kind,
        place,
        sort: Some(turn.sort),
        from: turn.from.clone(),
        to: turn.to.clone(),
        answer: turn.answer.as_ref().map(|a| SpokenAnswer {
            answer_id: a.id,
            negated: turn.answer_negated,
        }),
        implication: turn.implication.as_ref().map(|(id, a)| Implication {
            proposition_id: *id,
            answer_id: a.id,
        }),
        seen: turn.seen.iter().map(|a| a.id).collect(),
        quote: String::new(),
    })?;
    let current = |subject: &mut TurnSubject, field| {
        if let TurnSubject::Profile(id) = subject {
            *id = wiki.resolve(tx, wiki::ResolveRequest { id: *id })?;
            if !kind_is(tx, *id, "wiki_profile")? {
                return Err(invalid(field));
            }
        }
        Ok::<_, AppError>(())
    };
    for subject in &mut turn.from {
        current(subject, "from")?;
    }
    for to in &mut turn.to {
        current(&mut to.subject, "to")?;
    }
    turn.seen.sort_by_key(|a| a.id);
    turn.from.sort();
    turn.from.dedup();
    turn.to.sort();
    // Hai người nhận gộp thành một thì chỉ giữ một phản ứng, bảng không nhận hai hàng cùng vai.
    turn.to.dedup_by_key(|to| to.subject);
    Ok(turn)
}

fn kind_is(tx: &Transaction, id: Uuid, kind: &str) -> Result<bool, AppError> {
    Ok(tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1 AND kind=?2)",
        params![id.as_bytes(), kind],
        |r| r.get(0),
    )?)
}

/// Như [`active`] nhưng nhận cả đối tượng đã Lưu trữ.
fn owned(
    tx: &Transaction,
    story: StoryId,
    id: Uuid,
    kind: &str,
    field: &str,
) -> Result<(), AppError> {
    if !tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1 AND owner_scope_id=?2 AND kind=?3)",
        params![id.as_bytes(), story.to_bytes(), kind],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(invalid(field));
    }
    Ok(())
}

/// So phần tác giả ghi. Bỏ chữ của đáp án, tình trạng mất cảnh và Chương suy từ cảnh, vì ba thứ
/// này app tự tính lại.
fn same_row(old: &Turn, new: &Turn) -> bool {
    let version = |a: &RecordedAnswer| (a.id, a.version);
    let implied = |t: &Turn| t.implication.as_ref().map(|(id, a)| (*id, version(a)));
    old.kind == new.kind
        && old
            .place()
            .zip(new.place())
            .is_some_and(|(old, new)| old.same(new))
        && old.sort == new.sort
        && old.from == new.from
        && old.to == new.to
        && old.answer.as_ref().map(version) == new.answer.as_ref().map(version)
        && old.answer_negated == new.answer_negated
        && implied(old) == implied(new)
        && old
            .seen
            .iter()
            .map(version)
            .eq(new.seen.iter().map(version))
        && old.quote == new.quote
        && old.hidden == new.hidden
}

fn insert(
    tx: &Transaction,
    ctx: ContextId,
    proposition: Uuid,
    turn: &Turn,
) -> Result<(), AppError> {
    let spoken = turn.answer.as_ref().map(|a| (proposition, a));
    let implied = turn.implication.as_ref().map(|(id, a)| (*id, a));
    let seen = turn.seen.iter().map(|a| (proposition, a));
    for (owner, answer) in spoken.into_iter().chain(implied).chain(seen) {
        if !tx.query_row(
            "SELECT EXISTS(SELECT 1
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3
             AND answer_version=?4)",
            params![
                ctx.to_bytes(),
                owner.as_bytes(),
                answer.id.as_bytes(),
                answer.version
            ],
            |r| r.get::<_, bool>(0),
        )? {
            return Err(conflict(proposition));
        }
    }
    tx.execute(
        "INSERT INTO prop_turns(turn_id, context_id, proposition_id, turn_kind, chapter_id, scene_id,
                 scene_kind, sort, leans_answer_id, leans_version, answer_negated,
                 implied_proposition_id, implied_answer_id, implied_answer_version, before_story,
                 quote, hidden, orphan_code, orphan_hidden)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                 ?18, ?19)",
        params![
            turn.id.as_bytes(),
            ctx.to_bytes(),
            proposition.as_bytes(),
            turn.kind.code(),
            turn.chapter.map(|c| c.to_bytes()),
            turn.stored_scene.map(Uuid::into_bytes),
            turn.stored_scene.map(|_| "tl_scene"),
            turn.sort,
            turn.answer.as_ref().map(|a| a.id.into_bytes()),
            turn.answer.as_ref().map(|a| a.version),
            turn.answer_negated,
            implied.map(|(id, _)| id.into_bytes()),
            implied.map(|(_, a)| a.id.into_bytes()),
            implied.map(|(_, a)| a.version),
            turn.before_story,
            turn.quote,
            turn.hidden,
            turn.orphan,
            turn.orphan_hidden,
        ],
    )?;
    insert_people(tx, turn.id, &turn.from, &turn.to)?;
    insert_seen(
        tx,
        (ctx, proposition, turn.id),
        turn.seen.iter().map(|a| (a.id, a.version)),
    )
}
