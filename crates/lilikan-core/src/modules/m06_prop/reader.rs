//! Bên cung cấp hợp đồng đọc `prop.v1` (phiếu P-M92).
use super::places::active_chapters;
use super::turn_read::NarrativeOrder;
use super::*;
use crate::{
    contracts::{prop::v1 as prop, validate_id_batch},
    foundation::n5_search::keep_accents,
};
use std::collections::{HashMap, HashSet};

/// Đọc mệnh đề theo thứ tự kể của Timeline và chuyển hướng của Wiki do bên gọi nối vào.
pub struct PropositionReader<'a, T, W> {
    /// Nguồn thứ tự kể.
    pub timeline: &'a T,
    /// Nguồn chuyển hướng gộp hồ sơ.
    pub wiki: &'a W,
}

impl<'tx, T, W> prop::PropositionProvider<Transaction<'tx>> for PropositionReader<'_, T, W>
where
    T: timeline::TimelineProvider<Transaction<'tx>>,
    W: wiki::WikiProvider<Transaction<'tx>>,
{
    fn propositions_get(
        &self,
        tx: &Transaction<'tx>,
        request: prop::PropositionsGetRequest,
    ) -> Result<prop::PropositionsGetResult, AppError> {
        let ctx = request.context_id;
        readable(tx, ctx)?;
        validate_id_batch("ids", request.ids.len())?;
        let mut cards = cards(tx, self.timeline, ctx, &request.ids)?;
        let mut result = prop::PropositionsGetResult {
            propositions: vec![],
            missing: vec![],
        };
        let mut seen = HashSet::new();
        for id in request.ids.into_iter().filter(|id| seen.insert(*id)) {
            match cards.remove(&id) {
                Some(card) => result.propositions.push(card),
                None => result.missing.push(id),
            }
        }
        Ok(result)
    }

    fn propositions_query(
        &self,
        tx: &Transaction<'tx>,
        request: prop::PropositionsQueryRequest,
    ) -> Result<prop::PropositionPage, AppError> {
        let ctx = request.context_id;
        readable(tx, ctx)?;
        prop::validate_page_limit(request.limit)?;
        let needle = request.text.as_deref().map(Needle::new).transpose()?;
        let after = request
            .after
            .as_deref()
            .map(|after| serde_json::from_str(after).map_err(|_| invalid("after")))
            .transpose()?;
        let subject = request
            .profile_id
            .map(|id| self.wiki.resolve(tx, wiki::ResolveRequest { id }))
            .transpose()?;

        let mut found = candidates(tx, ctx, request.status, subject, after)?;
        if request.from_chapter_id.is_some() || request.to_chapter_id.is_some() {
            let told = told_between(
                tx,
                self.timeline,
                ctx,
                request.from_chapter_id,
                request.to_chapter_id,
            )?;
            found.retain(|candidate| told.contains(&candidate.hit.id));
        }
        if let Some(needle) = needle {
            let ids: Vec<_> = found.iter().map(|candidate| candidate.hit.id).collect();
            let mut answers = current_answers(tx, ctx, &ids)?;
            for Candidate { hit, .. } in &mut found {
                hit.matches
                    .extend(needle.find(prop::MatchField::Question, None, &hit.question));
                for answer in answers.remove(&hit.id).unwrap_or_default() {
                    hit.matches.extend(needle.find(
                        prop::MatchField::Answer,
                        Some(answer.answer_id),
                        &answer.text,
                    ));
                }
            }
            found.retain(|candidate| !candidate.hit.matches.is_empty());
        }

        let limit = request.limit as usize;
        let next = (found.len() > limit).then(|| {
            let last = &found[limit - 1];
            serde_json::json!([last.created, last.hit.id]).to_string()
        });
        found.truncate(limit);
        Ok(prop::PropositionPage {
            hits: found.into_iter().map(|candidate| candidate.hit).collect(),
            next,
        })
    }

    fn answers_at(
        &self,
        tx: &Transaction<'tx>,
        request: prop::AnswersAtRequest,
    ) -> Result<Vec<prop::AnswerAt>, AppError> {
        let story = readable(tx, request.context_id)?;
        let board = closings::board_until(
            tx,
            self.timeline,
            story,
            (request.context_id, request.proposition_id),
            (request.chapter_id, request.scene_id),
        )?;
        Ok(board
            .table
            .people
            .iter()
            .zip(&board.standing)
            .filter_map(|(who, cell)| answer_at(*who, cell))
            .collect())
    }
}

/// Tắt tính năng thì bên đọc nhận mã của hợp đồng, không nhận mã của lệnh ghi.
fn readable(tx: &Transaction, ctx: ContextId) -> Result<StoryId, AppError> {
    enabled(tx, ctx).map_err(|mut error| {
        if error.code == "module.off" {
            error.code = "contract.provider_off".into();
        }
        error
    })
}

/// Lô ID dạng JSON để câu SQL không đổi theo số ID.
fn batch(ids: &[Uuid]) -> String {
    let ids: Vec<_> = ids.iter().map(|id| id.simple().to_string()).collect();
    serde_json::json!(ids).to_string()
}

fn cards<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, prop::PropositionCard>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT p.proposition_id, p.question, p.status='closed', p.start_chapter_id,
                 p.start_scene_id, p.start_before_story, o.lifecycle='archived',
                 (SELECT count(*)
             FROM prop_turns t
             WHERE t.context_id=p.context_id
             AND t.proposition_id=p.proposition_id
             AND t.hidden=0
             AND t.orphan_code='none')
             FROM prop_propositions p
             JOIN objects o ON o.object_id=p.proposition_id
             WHERE p.context_id=?1
             AND p.proposition_id IN (SELECT unhex(value) FROM json_each(?2))
             AND o.presence='present'
             AND o.lifecycle<>'purged_stub'",
    )?;
    let mut cards = stmt
        .query_map(params![ctx.to_bytes(), batch(ids)], |r| {
            let optional =
                |i| -> rusqlite::Result<_> { Ok(r.get::<_, Option<_>>(i)?.map(Uuid::from_bytes)) };
            let id = uuid(r, 0)?;
            let card = prop::PropositionCard {
                id,
                question: r.get(1)?,
                status: if r.get(2)? {
                    prop::Status::Closed
                } else {
                    prop::Status::Open
                },
                start_kind: if r.get(5)? {
                    prop::StartKind::BeforeStory
                } else {
                    prop::StartKind::Chapter
                },
                start: prop::Start {
                    chapter_id: optional(3)?.map(ChapterId),
                    scene_id: optional(4)?,
                },
                answers: vec![],
                participants: vec![],
                turn_count: r.get(7)?,
                lifecycle: if r.get(6)? {
                    prop::Lifecycle::Archived
                } else {
                    prop::Lifecycle::Active
                },
            };
            Ok((id, card))
        })?
        .collect::<Result<HashMap<_, _>, _>>()?;

    let mut people = tx.prepare_cached(
        "SELECT proposition_id, subject_id, role_code
             FROM prop_participants
             WHERE context_id=?1
             AND proposition_id IN (SELECT unhex(value) FROM json_each(?2))
             ORDER BY subject_id, role_code",
    )?;
    let mut rows = people.query(params![ctx.to_bytes(), batch(ids)])?;
    while let Some(r) = rows.next()? {
        if let Some(card) = cards.get_mut(&uuid(r, 0)?) {
            card.participants.push(prop::Participant {
                profile_id: uuid(r, 1)?,
                role: r.get(2)?,
            });
        }
    }
    for (id, answers) in current_answers(tx, ctx, ids)? {
        if let Some(card) = cards.get_mut(&id) {
            card.answers = answers;
        }
    }
    // Truyện chỉ dùng Chương không chịu lỗi đọc của Timeline (P-M64).
    if cards.values().any(|card| card.start.scene_id.is_some()) {
        let order = NarrativeOrder::load(tx, timeline, ctx)?;
        for card in cards.values_mut() {
            place_start(&order, card);
        }
    }
    Ok(cards)
}

/// Đổi chỗ bắt đầu đã lưu thành chỗ kể hiện hành. Timeline tắt thì chỉ còn Chương.
fn place_start(order: &NarrativeOrder, card: &mut prop::PropositionCard) {
    let start = &mut card.start;
    if start.scene_id.is_none() {
        return;
    }
    if order.scenes.is_none() {
        start.scene_id = None;
        if start.chapter_id.is_none() {
            card.start_kind = prop::StartKind::Unplaced;
        }
        return;
    }
    card.start_kind = if order.placed(start.scene_id).is_some() {
        prop::StartKind::Scene
    } else {
        prop::StartKind::Unplaced
    };
    start.chapter_id = order.current_chapter(start.chapter_id, start.scene_id);
}

/// Phiên bản hiện hành của mọi đáp án trong lô, theo thứ tự của [`read_one`].
fn current_answers(
    tx: &Transaction,
    ctx: ContextId,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<prop::Answer>>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT proposition_id, answer_id, answer_text, is_final, answer_profile_id
             FROM prop_answers a
             WHERE context_id=?1
             AND proposition_id IN (SELECT unhex(value) FROM json_each(?2))
             AND answer_version=(SELECT max(b.answer_version)
             FROM prop_answers b
             WHERE b.context_id=a.context_id
             AND b.proposition_id=a.proposition_id
             AND b.answer_id=a.answer_id)
             ORDER BY created_utc_ms, answer_id",
    )?;
    let mut rows = stmt.query(params![ctx.to_bytes(), batch(ids)])?;
    let mut answers = HashMap::<_, Vec<_>>::new();
    while let Some(r) = rows.next()? {
        answers.entry(uuid(r, 0)?).or_default().push(prop::Answer {
            answer_id: uuid(r, 1)?,
            text: r.get(2)?,
            is_final: r.get(3)?,
            profile_id: r.get::<_, Option<_>>(4)?.map(Uuid::from_bytes),
        });
    }
    Ok(answers)
}

struct Candidate {
    created: UtcMs,
    hit: prop::PropositionHit,
}

/// Mệnh đề đang dùng sau con trỏ, đã xếp theo giờ tạo rồi ID.
fn candidates(
    tx: &Transaction,
    ctx: ContextId,
    status: Option<prop::Status>,
    subject: Option<Uuid>,
    after: Option<(UtcMs, Uuid)>,
) -> Result<Vec<Candidate>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT p.proposition_id, p.question, p.created_utc_ms
             FROM prop_propositions p
             JOIN objects o ON o.object_id=p.proposition_id
             WHERE p.context_id=?1
             AND o.lifecycle='active'
             AND o.presence='present'
             AND (?2 IS NULL OR (p.status='closed')=?2)
             AND (?3 IS NULL OR (p.created_utc_ms, p.proposition_id)>(?3, ?4))
             AND (?5 IS NULL
             OR EXISTS(SELECT 1
             FROM prop_participants s
             WHERE s.context_id=p.context_id
             AND s.proposition_id=p.proposition_id
             AND s.subject_id=?5)
             OR EXISTS(SELECT 1
             FROM prop_answers a
             WHERE a.context_id=p.context_id
             AND a.proposition_id=p.proposition_id
             AND a.answer_profile_id=?5
             AND a.answer_version=(SELECT max(b.answer_version)
             FROM prop_answers b
             WHERE b.context_id=a.context_id
             AND b.proposition_id=a.proposition_id
             AND b.answer_id=a.answer_id))
             OR p.proposition_id IN (SELECT t.proposition_id
             FROM prop_turn_people h
             JOIN prop_turns t ON t.turn_id=h.turn_id
             WHERE h.subject_id=?5
             AND t.context_id=?1
             AND t.hidden=0
             AND t.orphan_code='none'))
             ORDER BY p.created_utc_ms, p.proposition_id",
    )?;
    let args = params![
        ctx.to_bytes(),
        status.map(|status| status == prop::Status::Closed),
        after.map(|(created, _)| created),
        after.map(|(_, id)| id.into_bytes()),
        subject.map(Uuid::into_bytes),
    ];
    let found = stmt
        .query_map(args, |r| {
            Ok(Candidate {
                created: r.get(2)?,
                hit: prop::PropositionHit {
                    id: uuid(r, 0)?,
                    question: r.get(1)?,
                    matches: vec![],
                },
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(found)
}

/// Mệnh đề có lượt đang bật trong khoảng Chương, tính cả hai đầu. Lượt ở Nền đứng trước mọi
/// Chương nên chỉ thuộc khoảng không có đầu dưới.
fn told_between<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    from: Option<ChapterId>,
    to: Option<ChapterId>,
) -> Result<HashSet<Uuid>, AppError> {
    let order = NarrativeOrder::load(tx, timeline, ctx)?;
    let active = active_chapters(tx, ctx)?;
    let rank = |chapter: ChapterId| {
        let position = order.position(Some(chapter), None)?;
        active.contains(&chapter).then_some(position.0)
    };
    let bound = |chapter: Option<ChapterId>| {
        chapter
            .map(|chapter| rank(chapter).ok_or_else(|| AppError::new("notfound.object")))
            .transpose()
    };
    let (from, to) = (bound(from)?, bound(to)?);
    if from.zip(to).is_some_and(|(from, to)| to < from) {
        return Err(invalid("to_chapter_id"));
    }

    let mut stmt = tx.prepare_cached(
        "SELECT DISTINCT proposition_id, before_story, chapter_id, scene_id
             FROM prop_turns
             WHERE context_id=?1
             AND hidden=0
             AND orphan_code='none'",
    )?;
    let mut rows = stmt.query([ctx.to_bytes()])?;
    let mut told = HashSet::new();
    while let Some(r) = rows.next()? {
        let place = NarrativePlace::read(r, 1)?;
        let inside = if place.is_before_story() {
            from.is_none()
        } else {
            order
                .current_chapter(place.chapter(), place.scene())
                .and_then(rank)
                .is_some_and(|at| {
                    from.is_none_or(|from| from <= at) && to.is_none_or(|to| at <= to)
                })
        };
        if inside {
            told.insert(uuid(r, 0)?);
        }
    }
    Ok(told)
}

/// Chữ cần tìm ở hai dạng: bỏ dấu để khớp, giữ dấu để nêu `exact`.
struct Needle {
    folded: String,
    kept: String,
}

impl Needle {
    fn new(text: &str) -> Result<Self, AppError> {
        let folded = fold_accents(text.trim());
        // Chuỗi chỉ có dấu kết hợp cũng thành rỗng và sẽ khớp mọi câu.
        if folded.is_empty() {
            return Err(invalid("text"));
        }
        Ok(Self {
            folded,
            kept: keep_accents(text.trim()).to_lowercase(),
        })
    }

    fn find(
        &self,
        field: prop::MatchField,
        answer_id: Option<Uuid>,
        text: &str,
    ) -> Option<prop::TextMatch> {
        fold_accents(text)
            .contains(&self.folded)
            .then(|| prop::TextMatch {
                field,
                answer_id,
                text: text.into(),
                exact: keep_accents(text).to_lowercase().contains(&self.kept),
            })
    }
}

/// Dòng của một người, trống khi người đó chưa biết có câu hỏi.
fn answer_at(who: TurnSubject, cell: &Cell) -> Option<prop::AnswerAt> {
    use prop::{HeldKind, Label};
    let label = match cell.verdict {
        Verdict::Unaware => return None,
        Verdict::Unknown => Label::Unknown,
        Verdict::Doubt(Some(true)) => Label::DoubtRight,
        Verdict::Doubt(Some(false)) => Label::DoubtWrong,
        Verdict::Doubt(None) => Label::DoubtUndetermined,
        Verdict::Undetermined => Label::Undetermined,
        Verdict::RightForWrongReason => Label::RightForWrongReason,
        Verdict::Partial => Label::Partial,
        Verdict::Known => Label::Known,
        Verdict::HardWrong => Label::HardWrong,
        Verdict::Wrong => Label::Wrong,
    };
    let (held, spoken) = match cell.held {
        Held::Unknown => (HeldKind::None, None),
        Held::Answer(spoken) => (HeldKind::Answer, Some(spoken)),
        Held::Truth => (HeldKind::Truth, None),
    };
    Some(prop::AnswerAt {
        profile_id: match who {
            TurnSubject::Profile(id) => Some(id),
            TurnSubject::Reader => None,
        },
        label,
        held,
        answer_id: spoken.map(|spoken| spoken.answer_id),
        negated: spoken.map(|spoken| spoken.negated),
    })
}
