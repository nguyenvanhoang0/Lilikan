//! Tạo mệnh đề kèm đáp án, người tham gia và lượt đầu trong một giao dịch (P-E41).
use super::*;

/// Nguồn chữ của một đáp án mới.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerSource {
    Text(String),
    /// Lấy tên hiện hành của hồ sơ và giữ liên kết, như [`add_profile_answer`].
    Profile(Uuid),
}

/// Một đáp án của bộ tạo, theo đúng thứ tự tác giả gõ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewAnswer {
    pub source: AnswerSource,
    pub is_final: bool,
}

/// Đáp án mà lượt đầu nói ra, trỏ bằng số thứ tự từ 0 vì bên gọi chưa biết ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpokenIndex {
    pub index: usize,
    pub negated: bool,
}

/// Lượt đầu. `content.answer` và `content.seen` luôn để trống, đáp án đi ở `answer` và `seen`.
pub struct FirstTurn {
    pub turn_id: Uuid,
    pub answer: Option<SpokenIndex>,
    /// Các đáp án đã thấy, theo số thứ tự. Trống là thấy đủ.
    pub seen: Vec<usize>,
    pub content: TurnContent,
}

/// Bộ tạo đầy đủ. ID thao tác cũng là ID mệnh đề.
pub struct CreateFull {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub question: String,
    pub note: String,
    pub start: NarrativePlace,
    pub answers: Vec<NewAnswer>,
    pub participants: Vec<(Uuid, String)>,
    pub first_turn: Option<FirstTurn>,
}

/// Suy từ `op_id` để lượt gửi lại trỏ đúng đáp án đã ghi.
fn answer_id(op: Uuid, index: usize) -> Uuid {
    Uuid::new_v5(&op, format!("answer_id:{index}").as_bytes())
}

/// Tạo trọn bộ, hoặc không ghi gì. Đáp án thứ n ghi giờ tạo `now + n` nên đọc lại đúng thứ tự gõ.
/// Gửi lại cùng bộ trả ID cũ, khác nội dung trả `conflict.state` kèm ID mệnh đề hoặc ID lượt.
/// Trùng câu hỏi trả `conflict.state` kèm ID mệnh đề đã có. Số thứ tự đáp án ngoài danh sách trả
/// `input.invalid` (`answer`, `seen_answer_ids`), ID lượt trùng ID mệnh đề trả `input.invalid` (`turn_id`).
/// Lỗi khác như [`create_proposition`] và [`create_turn`].
pub fn create_full_proposition(
    v: &Vault,
    wiki: &impl for<'a> wiki::WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    r: &CreateFull,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let id = r.op_id.0;
    let ctx = r.context_id;
    let first = r
        .first_turn
        .as_ref()
        .map(|f| spoken(id, f, r))
        .transpose()?;
    v.write(DbFile::Workspace, |tx| {
        let story = enabled(tx, ctx)?;
        let exists = known_object(tx, id)?;
        let roles = current_roles(tx, wiki, story, (id, exists), &r.participants)?;
        let answers = answers(tx, wiki, story, (id, exists), &r.answers)?;
        if exists {
            let p = created_before(tx, ctx, id)?;
            // Chữ của đáp án lấy từ hồ sơ là tên lúc tạo, hồ sơ có thể đã đổi tên.
            let same = |(old, new): (&Answer, &Answer)| {
                old.id == new.id
                    && old.is_final == new.is_final
                    && old.profile == new.profile
                    && (old.profile.is_some() || old.text == new.text)
            };
            if p.question != r.question
                || p.note != r.note
                || turn_read::start_of(tx, ctx, id)? != r.start
                || p.answers.len() != answers.len()
                || !p.answers.iter().zip(&answers).all(same)
                || roles != p.participants
            {
                return Err(conflict(id));
            }
        } else {
            if answers.is_empty() {
                return Err(invalid("answer_text"));
            }
            let text = (r.question.as_str(), r.note.as_str());
            insert_proposition(tx, timeline, story, (ctx, id), text, r.start, now)?;
            for (answer, created) in answers.iter().zip(now..) {
                insert_first_version(tx, ctx, id, answer, created)?;
            }
            for (subject, role) in roles {
                insert_role(tx, ctx, id, subject, &role)?;
            }
        }
        if let Some((turn, content)) = &first {
            // Mệnh đề đã có mà thiếu lượt nghĩa là bộ trước không có nó, hoặc tác giả đã xóa.
            if exists && turn_read::stored_turn(tx, *turn)?.is_none() {
                return Err(conflict(id));
            }
            turns::create_turn_in(tx, wiki, timeline, ctx, id, *turn, content)?;
        }
        Ok(id)
    })
}

/// Lượt đầu với ID đáp án thật.
fn spoken(id: Uuid, first: &FirstTurn, r: &CreateFull) -> Result<(Uuid, TurnContent), AppError> {
    if first.turn_id == id {
        return Err(invalid("turn_id"));
    }
    if first.answer.is_some_and(|a| a.index >= r.answers.len()) {
        return Err(invalid("answer"));
    }
    if first.seen.iter().any(|&index| index >= r.answers.len()) {
        return Err(invalid("seen_answer_ids"));
    }
    let content = TurnContent {
        answer: first.answer.map(|a| SpokenAnswer {
            answer_id: answer_id(id, a.index),
            negated: a.negated,
        }),
        seen: first.seen.iter().map(|&i| answer_id(id, i)).collect(),
        ..first.content.clone()
    };
    Ok((first.turn_id, content))
}

/// Đáp án theo ID suy ra và tên hiện hành của hồ sơ nguồn.
fn answers<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    story: StoryId,
    (id, exists): (Uuid, bool),
    new: &[NewAnswer],
) -> Result<Vec<Answer>, AppError> {
    new.iter()
        .enumerate()
        .map(|(index, answer)| {
            let (text, source) = match &answer.source {
                AnswerSource::Text(text) => (text.clone(), None),
                AnswerSource::Profile(profile_id) => {
                    match profile(tx, wiki, story, *profile_id, "answer_profile_id") {
                        Err(e) if exists && e.code == "input.invalid" => {
                            return Err(conflict(id));
                        }
                        card => card.map(|card| (card.title, Some(card.id)))?,
                    }
                }
            };
            Ok(Answer {
                id: answer_id(id, index),
                text,
                version: 1,
                is_final: answer.is_final,
                profile: source,
            })
        })
        .collect()
}
