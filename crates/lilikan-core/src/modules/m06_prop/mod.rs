//! M6 · Mệnh đề, đáp án có phiên bản và người tham gia.
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, OpId, StoryId},
    },
    contracts::{timeline::v1 as timeline, wiki::v1 as wiki},
    foundation::{
        n1_vault::{
            archive::{self, ArchiveOperation},
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n5_search::fold_accents,
        n6_framework::configuration::{ScopeTarget, read_scope_features},
    },
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

/// Dữ liệu tạo một lần. ID thao tác cũng là ID mệnh đề.
pub struct CreateProposition {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub question: String,
    /// Ghi chú riêng của tác giả, giữ đúng chữ đã gõ. Rỗng là không có.
    pub note: String,
    pub start: NarrativePlace,
    pub answers: Vec<String>,
    pub participants: Vec<(Uuid, String)>,
}

/// Phiên bản hiện hành của một đáp án.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub id: Uuid,
    pub text: String,
    pub version: i64,
    pub is_final: bool,
    /// Hồ sơ mà đáp án lấy tên lúc thêm. Đổi tên hồ sơ không đổi `text`.
    pub profile: Option<Uuid>,
}

/// Mệnh đề cùng các đáp án và vai hiện hành, không lưu Độc giả.
#[derive(Debug, PartialEq, Eq)]
pub struct Proposition {
    pub id: Uuid,
    pub question: String,
    /// Ghi chú riêng của tác giả, rỗng là không có.
    pub note: String,
    /// Chương hiện hành của điểm bắt đầu: Chương đang chứa cảnh bắt đầu, không có thì là
    /// Chương đã lưu. Trống khi mệnh đề chỉ lưu cảnh và cảnh không ở Chương nào.
    pub chapter: Option<ChapterId>,
    pub scene: Option<Uuid>,
    /// Bắt đầu ở «Nền». Khi đó `chapter` và `scene` trống.
    pub before_story: bool,
    pub closed: bool,
    pub answers: Vec<Answer>,
    pub participants: Vec<(Uuid, String)>,
}

/// Một người đang biết đúng, biết một phần hay tin sai so với đáp án cuối, theo tin thật và luật của A8.
/// Người chưa biết, hoặc mệnh đề chưa có đáp án cuối, không thuộc nhóm nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Biết đủ mọi đáp án cuối.
    Correct,
    /// Biết một phần hoặc nghi đúng, cùng nghĩa với `Grade::Partial`.
    Partial,
    /// Tin sai, tin cứng sai hoặc nghi sai, cùng nghĩa với `ClosingState::still_wrong`.
    Wrong,
}

/// Điều kiện kết hợp cho danh sách trong một ngữ cảnh.
#[derive(Default)]
pub struct Filter {
    pub closed: Option<bool>,
    pub subject: Option<Uuid>,
    /// So với Chương hiện hành, cùng giá trị với `Proposition::chapter`.
    pub chapter: Option<ChapterId>,
    /// Xét ở ô sau lượt cuối còn được tính: lượt sau chỗ đóng không tính. Người chưa có hàng
    /// ở bảng câu trả lời của mệnh đề thì không khớp.
    pub standing: Option<(TurnSubject, Standing)>,
}
mod narrative_place;
pub use narrative_place::NarrativePlace;
mod create_full;
pub use create_full::{
    AnswerSource, CreateFull, FirstTurn, NewAnswer, SpokenIndex, create_full_proposition,
};
mod start;
pub use start::set_proposition_start;
mod validation;
use validation::*;

fn uuid(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Uuid> {
    row.get(index).map(Uuid::from_bytes)
}

mod read;
use read::read_one;
pub use read::{get_proposition, list_propositions};

mod reader;
pub use reader::PropositionReader;

mod merge;
pub use merge::PropositionMerge;

mod package;
pub use package::PropositionPackageCodec;

mod turn_types;
use turn_types::ReactionRule;
pub use turn_types::{
    Implication, Reaction, Recipient, RecordedAnswer, SpokenAnswer, Turn, TurnContent, TurnKind,
    TurnSubject,
};
mod answers;
pub use answers::*;
mod closings;
pub use closings::{
    Closing, ClosingKind, ClosingOptions, ClosingPlace, ClosingRecord, ClosingState,
    ClosingSuggestion, Grade, ReopenReason, close_proposition, closing_state, keep_closed,
    reopen_proposition, restore_closing, suggest_closing,
};
mod turn_read;
pub use turn_read::list_turns;
mod places;
mod review_places;
pub use places::{PropositionPlaces, set_orphan_hidden};
pub use review_places::{PropositionReviewNames, PropositionReviewPlaces};
mod turns;
pub use turns::{add_profile_answer, create_turn, reorder_turns, set_turn_hidden, update_turn};
mod text_move;
pub use text_move::PropositionTextMove;
mod turn_removal;
pub use turn_removal::{remove_turn, restore_turn};
mod summaries;
pub use summaries::{LatestTurn, Mark, PropositionSummary, ReadingPlace, list_summaries};
pub mod commands;

fn insert_answer(
    tx: &Transaction,
    ctx: ContextId,
    id: Uuid,
    answer: Uuid,
    text: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    let answer = Answer {
        id: answer,
        text: text.into(),
        version: 1,
        is_final: false,
        profile: None,
    };
    insert_first_version(tx, ctx, id, &answer, now)
}

/// Ghi phiên bản đầu của một đáp án mới, kèm cờ cuối và hồ sơ nguồn. Chữ sai trả `input.invalid`.
fn insert_first_version(
    tx: &Transaction,
    ctx: ContextId,
    id: Uuid,
    answer: &Answer,
    now: UtcMs,
) -> Result<(), AppError> {
    check_answer(&answer.text)?;
    tx.execute(
        "INSERT INTO prop_answers(context_id, proposition_id, answer_id, answer_text,
                 created_utc_ms, is_final, answer_profile_id, answer_profile_kind)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            ctx.to_bytes(),
            id.as_bytes(),
            answer.id.as_bytes(),
            answer.text,
            now,
            answer.is_final,
            answer.profile.map(Uuid::into_bytes),
            answer.profile.map(|_| "wiki_profile"),
        ],
    )?;
    Ok(())
}

fn insert_role(
    tx: &Transaction,
    ctx: ContextId,
    id: Uuid,
    subject: Uuid,
    role: &str,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO prop_participants(context_id, proposition_id, subject_id, subject_kind,
                 role_code)
             VALUES(?1, ?2, ?3, 'wiki_profile', ?4) ON CONFLICT DO NOTHING",
        params![ctx.to_bytes(), id.as_bytes(), subject.as_bytes(), role],
    )?;
    Ok(())
}

/// Tạo trọn bộ trong một giao dịch. Gửi lại khác nội dung trả `conflict.state`.
/// Gửi lại cùng bộ nội dung trả ID cũ. Trùng câu trả `conflict.state` kèm ID.
/// Dữ liệu sai trả `input.invalid`, tắt tính năng trả `module.off`.
pub fn create_proposition(
    v: &Vault,
    wiki: &impl for<'a> wiki::WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    r: &CreateProposition,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let id = r.op_id.0;
    let ctx = r.context_id;
    v.write(DbFile::Workspace, |tx| {
        let story = enabled(tx, ctx)?;
        let exists = known_object(tx, id)?;
        let roles = current_roles(tx, wiki, story, (id, exists), &r.participants)?;
        if exists {
            let p = created_before(tx, ctx, id)?;
            let mut texts: Vec<_> = p.answers.into_iter().map(|a| a.text).collect();
            texts.sort();
            let mut expected = r.answers.clone();
            expected.sort();
            if p.question != r.question
                || p.note != r.note
                || turn_read::start_of(tx, ctx, id)? != r.start
                || texts != expected
                || roles != p.participants
            {
                return Err(conflict(id));
            }
            return Ok(id);
        }
        if r.answers.is_empty() {
            return Err(invalid("answer_text"));
        }
        insert_proposition(
            tx,
            timeline,
            story,
            (ctx, id),
            (&r.question, &r.note),
            r.start,
            now,
        )?;
        for text in &r.answers {
            insert_answer(tx, ctx, id, Uuid::new_v4(), text, now)?;
        }
        for (subject, role) in roles {
            insert_role(tx, ctx, id, subject, &role)?;
        }
        Ok(id)
    })
}

fn known_object(tx: &Transaction, id: Uuid) -> Result<bool, AppError> {
    Ok(tx.query_row(
        "SELECT EXISTS(SELECT 1
             FROM objects
             WHERE object_id=?1)",
        [id.as_bytes()],
        |row| row.get(0),
    )?)
}

/// Vai theo ID hồ sơ hiện hành, xếp ổn định và bỏ trùng.
/// Với ID đã dùng, vai hoặc hồ sơ không hợp lệ không thể thuộc bộ tạo ban đầu nên là xung đột.
/// Giữ nguyên lỗi kho và lỗi cổng đọc để bên gọi còn xử lý được.
fn current_roles<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    story: StoryId,
    (id, exists): (Uuid, bool),
    participants: &[(Uuid, String)],
) -> Result<Vec<(Uuid, String)>, AppError> {
    let mut roles = Vec::new();
    for (subject, role) in participants {
        let resolved = match participant(tx, wiki, story, *subject, role) {
            Err(e) if exists && e.code == "input.invalid" => return Err(conflict(id)),
            result => result?,
        };
        roles.push((resolved, role.clone()));
    }
    roles.sort();
    roles.dedup();
    Ok(roles)
}

/// Mệnh đề mà lượt tạo trước đã ghi. ID thuộc đối tượng khác là gửi nhầm.
fn created_before(tx: &Transaction, ctx: ContextId, id: Uuid) -> Result<Proposition, AppError> {
    read_one(tx, ctx, id).map_err(|e| {
        if e.code == "notfound.object" {
            conflict(id)
        } else {
            e
        }
    })
}

/// Kiểm câu hỏi và chỗ bắt đầu rồi ghi hàng của mệnh đề, chưa có đáp án.
fn insert_proposition<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    story: StoryId,
    (ctx, id): (ContextId, Uuid),
    (question, note): (&str, &str),
    start: NarrativePlace,
    now: UtcMs,
) -> Result<(), AppError> {
    unique(tx, ctx, id, question)?;
    check_start(tx, timeline, story, ctx, start)?;
    create_object(tx, id, "prop_proposition", Some(story.0), now)?;
    tx.execute(
        "INSERT INTO prop_propositions(context_id, proposition_id, question, start_chapter_id,
                 start_scene_id, start_scene_kind, start_before_story, created_utc_ms, note)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            ctx.to_bytes(),
            id.as_bytes(),
            question,
            start.chapter().map(|c| c.to_bytes()),
            start.scene().map(Uuid::into_bytes),
            start.scene().map(|_| "tl_scene"),
            start.is_before_story(),
            now,
            note
        ],
    )?;
    Ok(())
}

fn change<T>(
    v: &Vault,
    ctx: ContextId,
    id: Uuid,
    write: impl FnOnce(&Transaction, StoryId) -> Result<T, AppError>,
) -> Result<T, AppError> {
    v.write(DbFile::Workspace, |tx| {
        let story = enabled(tx, ctx)?;
        if !tx.query_row(
            "SELECT EXISTS(SELECT 1
             FROM prop_propositions p
             JOIN objects o ON p.proposition_id=o.object_id
             WHERE context_id=?1
             AND proposition_id=?2
             AND o.lifecycle='active'
             AND o.presence='present')",
            params![ctx.to_bytes(), id.as_bytes()],
            |r| r.get::<_, bool>(0),
        )? {
            return Err(AppError::new("notfound.object"));
        }
        write(tx, story)
    })
}

/// Sửa câu hỏi, trả `conflict.state` kèm ID nếu trùng.
/// Gửi lại cùng câu giữ nguyên nội dung. Câu rỗng trả `input.invalid`.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn edit_question(v: &Vault, ctx: ContextId, id: Uuid, q: &str) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        unique(tx, ctx, id, q)?;
        tx.execute(
            "UPDATE prop_propositions
             SET question=?3
             WHERE context_id=?1
             AND proposition_id=?2",
            params![ctx.to_bytes(), id.as_bytes(), q],
        )?;
        Ok(())
    })
}

/// Đặt ghi chú đúng như tác giả gõ, chữ rỗng là xóa. Gửi lại cùng chữ giữ nguyên nội dung.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn edit_note(v: &Vault, ctx: ContextId, id: Uuid, note: &str) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        tx.execute(
            "UPDATE prop_propositions
             SET note=?3
             WHERE context_id=?1
             AND proposition_id=?2",
            params![ctx.to_bytes(), id.as_bytes(), note],
        )?;
        Ok(())
    })
}

/// Đóng theo ý tác giả mà không ghi chỗ, hoặc mở lại, giữ nguyên đáp án.
/// Đã đóng thì giữ nguyên bản ghi đóng, mở lại thì bỏ bản ghi.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn set_closed(v: &Vault, ctx: ContextId, id: Uuid, closed: bool) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        if !closed {
            return closings::save_record(tx, ctx, id, None);
        }
        if closings::stored_record(tx, ctx, id)?.is_none() {
            closings::save_record(tx, ctx, id, Some(&ClosingRecord::Unplaced))?;
        }
        Ok(())
    })
}

/// Thêm phiên bản đầu, dùng ID thao tác để tránh tạo hai lần.
/// Cùng ID và chữ trả ID cũ, khác chữ trả `conflict.state`. Chữ sai trả `input.invalid`.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn add_answer(
    v: &Vault,
    ctx: ContextId,
    id: Uuid,
    op: OpId,
    text: &str,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    change(v, ctx, id, |tx, _| {
        if let Some(a) = read_one(tx, ctx, id)?.answers.iter().find(|a| a.id == op.0) {
            return if a.text == text && a.profile.is_none() {
                Ok(a.id)
            } else {
                Err(conflict(id))
            };
        }
        insert_answer(tx, ctx, id, op.0, text, now)?;
        Ok(op.0)
    })
}

/// Sửa chữ bằng phiên bản mới kế thừa cờ cuối. Gửi lại cùng chữ giữ phiên bản.
/// ID đáp án hoặc chữ không hợp lệ trả `input.invalid`.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn revise_answer(
    v: &Vault,
    ctx: ContextId,
    id: Uuid,
    answer: Uuid,
    text: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        check_answer(text)?;
        let a = read_one(tx, ctx, id)?
            .answers
            .into_iter()
            .find(|a| a.id == answer)
            .ok_or_else(|| invalid("answer_id"))?;
        if a.text != text {
            tx.execute(
                "INSERT INTO prop_answers(context_id, proposition_id, answer_id, answer_version,
                 answer_text, group_key, is_final, created_utc_ms, answer_profile_id,
                 answer_profile_kind) SELECT context_id, proposition_id, answer_id,
                 answer_version+1, ?4, group_key, is_final, ?5, answer_profile_id,
                 answer_profile_kind
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3
             AND answer_version=?6",
                params![
                    ctx.to_bytes(),
                    id.as_bytes(),
                    answer.as_bytes(),
                    text,
                    now,
                    a.version
                ],
            )?;
        }
        Ok(())
    })
}

/// Chỉ đổi cờ trên phiên bản hiện hành của đáp án được chọn.
/// Đặt lại cùng cờ giữ nguyên kết quả. ID đáp án sai trả `input.invalid`.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn set_final(
    v: &Vault,
    ctx: ContextId,
    id: Uuid,
    answer: Uuid,
    value: bool,
) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        if tx.execute(
            "UPDATE prop_answers
             SET is_final=?4
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3
             AND answer_version=(SELECT max(answer_version)
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3)",
            params![ctx.to_bytes(), id.as_bytes(), answer.as_bytes(), value],
        )? == 0
        {
            return Err(invalid("answer_id"));
        }
        Ok(())
    })
}

/// Đặt cả tập đáp án cuối trong một giao dịch: đáp án ngoài `answers` thôi là đáp án cuối.
/// Tập rỗng là chưa có đáp án cuối. Đặt lại cùng tập giữ nguyên kết quả.
/// Có ID không phải đáp án của mệnh đề trả `input.invalid` (`answer_ids`), tập cũ giữ nguyên.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn set_final_answers(
    v: &Vault,
    ctx: ContextId,
    id: Uuid,
    answers: &[Uuid],
) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        let current = read_one(tx, ctx, id)?.answers;
        if answers.iter().any(|x| current.iter().all(|a| a.id != *x)) {
            return Err(invalid("answer_ids"));
        }
        let mut update = tx.prepare_cached(
            "UPDATE prop_answers
             SET is_final=?5
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3
             AND answer_version=?4",
        )?;
        for a in current {
            let wanted = answers.contains(&a.id);
            if a.is_final != wanted {
                update.execute(params![
                    ctx.to_bytes(),
                    id.as_bytes(),
                    a.id.as_bytes(),
                    a.version,
                    wanted
                ])?;
            }
        }
        Ok(())
    })
}

/// Bỏ đáp án cùng mọi phiên bản của nó. Đáp án không còn thì vẫn thành công.
/// Còn lượt nhắc tới hay đã thấy, kể cả lượt đang tắt và ngụ ý từ mệnh đề khác, trả
/// `conflict.state`.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn remove_answer(v: &Vault, ctx: ContextId, id: Uuid, answer: Uuid) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        let args = params![ctx.to_bytes(), id.as_bytes(), answer.as_bytes()];
        if tx.query_row(
            "SELECT EXISTS(SELECT 1
             FROM prop_turns
             WHERE context_id=?1
             AND ((proposition_id=?2 AND leans_answer_id=?3)
             OR (implied_proposition_id=?2 AND implied_answer_id=?3)))
             OR EXISTS(SELECT 1
             FROM prop_turn_seen_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3)",
            args,
            |r| r.get::<_, bool>(0),
        )? {
            return Err(conflict(id));
        }
        tx.execute(
            "DELETE
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3",
            args,
        )?;
        Ok(())
    })
}

/// Thêm một vai theo ID hồ sơ hiện hành, sai phạm vi trả `input.invalid`.
/// Vai sai trả `input.invalid`. Thêm lại cùng cặp hồ sơ và vai chỉ giữ một dòng.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn add_participant(
    v: &Vault,
    wiki: &impl for<'a> wiki::WikiProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
    subject: Uuid,
    role: &str,
) -> Result<(), AppError> {
    change(v, ctx, id, |tx, story| {
        insert_role(
            tx,
            ctx,
            id,
            participant(tx, wiki, story, subject, role)?,
            role,
        )
    })
}

/// Bỏ đúng vai đã ghi, kể cả khi hồ sơ hết hoạt động.
/// Vai sai trả `input.invalid`. Bỏ lại một vai đã gỡ vẫn thành công.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn remove_participant(
    v: &Vault,
    ctx: ContextId,
    id: Uuid,
    subject: Uuid,
    role: &str,
) -> Result<(), AppError> {
    change(v, ctx, id, |tx, _| {
        check_role(role)?;
        tx.execute(
            "DELETE
             FROM prop_participants
             WHERE context_id=?1
             AND proposition_id=?2
             AND subject_id=?3
             AND role_code=?4",
            params![ctx.to_bytes(), id.as_bytes(), subject.as_bytes(), role],
        )?;
        Ok(())
    })
}

/// Lưu trữ qua N1. Kiểm trùng trong giao dịch khôi phục trước khi đổi vòng đời.
/// N1 nhận lại cùng thao tác theo `op_id`. Khôi phục trùng câu trả `conflict.state`.
/// Thiếu mệnh đề trả `notfound.object`, tắt tính năng trả `module.off`.
pub fn set_archived(
    v: &Vault,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    op: &ArchiveOperation,
    archived: bool,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        enabled(tx, ctx)?;
        let p = read_one(tx, ctx, op.root_object_id)?;
        if archived {
            archive::archive(tx, op, &[])?;
            crate::foundation::n2_library::review::close_turn_reviews(tx, ctx, p.id, op.now)
        } else {
            archive::restore(tx, op, |tx, _| unique(tx, ctx, p.id, &p.question))?;
            PropositionPlaces {
                timeline,
                hide: None,
            }
            .recalculate(tx, ctx, Some(p.id), op.now)
        }
    })
}

#[cfg(test)]
mod tests;
