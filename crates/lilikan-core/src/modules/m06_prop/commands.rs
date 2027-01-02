//! Hợp đồng IPC của Mệnh đề (P-E41). Chỉ đổi kiểu và gọi ca dùng, giữ nguyên lỗi và quy tắc
//! gửi lại của M6. Cổng Wiki, Timeline do adapter đưa vào.
use super as prop;
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId, VolumeId},
    },
    contracts::{timeline::v1::TimelineProvider, wiki::v1::WikiProvider},
    foundation::n1_vault::{
        archive::ArchiveOperation,
        storage::{DbFile, Vault},
    },
};
use rusqlite::Transaction;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

mod answers;
mod closings;
mod turns;
mod values;
pub use answers::*;
pub use closings::*;
pub use turns::*;
pub use values::*;

/// Chỗ tính của danh sách: một cảnh hoặc một Chương.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropReadingPlace {
    /// Chương. Được bỏ trống khi có cảnh.
    pub chapter_id: Option<ChapterId>,
    /// Cảnh, trống là hết Chương.
    pub scene_id: Option<Uuid>,
}

/// Lọc theo một người ở một nhóm.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropStandingFilter {
    /// Người.
    pub subject: PropSubject,
    /// Nhóm.
    pub standing: PropStanding,
}

/// Nhãn của một người tại chỗ tính.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropMark {
    /// Người.
    pub subject: PropSubject,
    /// Nhãn.
    pub verdict: PropVerdict,
}

/// Lượt đứng cuối theo thứ tự kể.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropLatestTurn {
    /// ID lượt.
    pub turn_id: Uuid,
    /// Loại lượt.
    pub kind: PropTurnKind,
    /// Chỗ.
    pub place: PropPlace,
}

/// Một dòng của danh sách. Phần lượt chỉ tính lượt đang bật và không mất cảnh, trong cả truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropListItem {
    /// Nội dung mệnh đề.
    pub proposition: PropProposition,
    /// Mọi người có trong lượt, gồm người nhận.
    pub people: Vec<PropSubject>,
    /// Riêng người nói.
    pub speakers: Vec<PropSubject>,
    /// Số lượt.
    pub turn_count: usize,
    /// Các Chương có lượt, theo thứ tự kể.
    pub chapter_ids: Vec<ChapterId>,
    /// Lượt gần nhất.
    pub latest_turn: Option<PropLatestTurn>,
    /// Nhãn từng người tại chỗ tính, bỏ người chưa biết có câu hỏi. Rỗng khi mệnh đề bắt đầu sau chỗ tính.
    pub marks: Vec<PropMark>,
}

/// Yêu cầu liệt kê mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropListReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Chỉ mệnh đề đang đóng hay đang mở.
    #[ts(optional)]
    pub closed: Option<bool>,
    /// Chỉ mệnh đề có người tham gia này.
    #[ts(optional)]
    pub profile_id: Option<Uuid>,
    /// Chỉ mệnh đề bắt đầu ở Chương này.
    #[ts(optional)]
    pub chapter_id: Option<ChapterId>,
    /// Chỉ mệnh đề mà người này biết đúng hay tin sai tại chỗ tính.
    #[ts(optional)]
    pub standing: Option<PropStandingFilter>,
    /// Chỗ tính nhãn và `standing`, trống là cuối truyện.
    #[ts(optional)]
    pub at: Option<PropReadingPlace>,
}

/// Kết quả liệt kê mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropListRes {
    /// Theo giờ tạo.
    pub propositions: Vec<PropListItem>,
}

/// Liệt kê mệnh đề đang dùng, được cả khi tắt Mệnh đề. Lỗi như `list_summaries`.
pub fn prop_list(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropListReq,
) -> Result<PropListRes, AppError> {
    let filter = prop::Filter {
        closed: req.closed,
        subject: req.profile_id,
        chapter: req.chapter_id,
        standing: req.standing.map(|f| (f.subject.into(), f.standing.into())),
    };
    let at = req
        .at
        .map_or_else(Default::default, |at| prop::ReadingPlace {
            chapter_id: at.chapter_id,
            scene_id: at.scene_id,
        });
    let found = vault.read_transaction(DbFile::Workspace, |tx| {
        prop::list_summaries(tx, timeline, req.context_id, &filter, at)
    })?;
    Ok(PropListRes {
        propositions: found.into_iter().map(list_item).collect::<Result<_, _>>()?,
    })
}

fn list_item(s: prop::PropositionSummary) -> Result<PropListItem, AppError> {
    Ok(PropListItem {
        proposition: s.proposition.try_into()?,
        people: s.people.into_iter().map(Into::into).collect(),
        speakers: s.speakers.into_iter().map(Into::into).collect(),
        turn_count: s.turn_count,
        chapter_ids: s.chapters,
        latest_turn: s.latest.map(|t| PropLatestTurn {
            turn_id: t.id,
            kind: t.kind.into(),
            place: PropPlace {
                before_story: t.before_story,
                chapter_id: t.chapter,
                scene_id: t.scene,
            },
        }),
        marks: s
            .marks
            .into_iter()
            .map(|(who, verdict)| PropMark {
                subject: who.into(),
                verdict: verdict.into(),
            })
            .collect(),
    })
}

/// Yêu cầu đọc một mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả đọc một mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropGetRes {
    /// Nội dung mệnh đề.
    pub proposition: PropProposition,
}

/// Đọc một mệnh đề, kể cả khi tắt Mệnh đề hay đã Lưu trữ. Lỗi như `get_proposition`.
pub fn prop_get(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropGetReq,
) -> Result<PropGetRes, AppError> {
    let found = vault.read_transaction(DbFile::Workspace, |tx| {
        prop::get_proposition(tx, timeline, req.context_id, req.proposition_id)
    })?;
    Ok(PropGetRes {
        proposition: found.try_into()?,
    })
}

/// Đáp án của lệnh tạo. Gửi đúng một trong hai: `text` hoặc `profile_id`.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropNewAnswer {
    /// Chữ.
    #[ts(optional)]
    pub text: Option<String>,
    /// Hồ sơ mà đáp án lấy tên.
    #[ts(optional)]
    pub profile_id: Option<Uuid>,
    /// Là đáp án cuối.
    pub is_final: bool,
}

/// Đáp án mà lượt đầu nói ra.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropFirstAnswer {
    /// Số thứ tự từ 0 trong `answers` của lệnh tạo.
    pub index: usize,
    /// Nói «Không phải X».
    pub negated: bool,
}

/// Lượt đầu, tạo cùng mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropFirstTurn {
    /// ID riêng của lượt, khác `op_id`.
    pub turn_id: Uuid,
    /// Loại lượt.
    pub kind: PropTurnKind,
    /// Chỗ.
    pub place: PropPlace,
    /// Người nói.
    pub from: Vec<PropSubject>,
    /// Người nhận.
    pub to: Vec<PropRecipient>,
    /// Đáp án được nói.
    pub answer: Option<PropFirstAnswer>,
    /// Điều ngụ ý.
    pub implication: Option<PropImplication>,
    /// Câu đã nói, rỗng là không có.
    pub quote: String,
}

/// Yêu cầu tạo mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropCreateReq {
    /// ID lượt ghi, cũng là ID mệnh đề.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Câu hỏi.
    pub question: String,
    /// Ghi chú, rỗng là không có.
    pub note: String,
    /// Điểm bắt đầu.
    pub start: PropPlace,
    /// Đáp án theo thứ tự tác giả gõ, ít nhất một.
    pub answers: Vec<PropNewAnswer>,
    /// Người tham gia.
    pub participants: Vec<PropParticipant>,
    /// Lượt đầu.
    pub first_turn: Option<PropFirstTurn>,
}

/// Kết quả tạo mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropCreateRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Tạo mệnh đề kèm đáp án, người tham gia và lượt đầu trong một giao dịch.
/// Lỗi và quy tắc gửi lại như `create_full_proposition`.
pub fn prop_create(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropCreateReq,
    now: UtcMs,
) -> Result<PropCreateRes, AppError> {
    let answers = req
        .answers
        .into_iter()
        .map(|a| {
            let source = match (a.text, a.profile_id) {
                (Some(text), None) => prop::AnswerSource::Text(text),
                (None, Some(profile)) => prop::AnswerSource::Profile(profile),
                _ => return Err(prop::invalid("answer_text")),
            };
            Ok(prop::NewAnswer {
                source,
                is_final: a.is_final,
            })
        })
        .collect::<Result<_, _>>()?;
    let first_turn = req
        .first_turn
        .map(|t| {
            Ok::<_, AppError>(prop::FirstTurn {
                turn_id: t.turn_id,
                answer: t.answer.map(|a| prop::SpokenIndex {
                    index: a.index,
                    negated: a.negated,
                }),
                content: PropTurnContent {
                    kind: t.kind,
                    place: t.place,
                    sort: None,
                    from: t.from,
                    to: t.to,
                    answer: None,
                    implication: t.implication,
                    quote: t.quote,
                }
                .parse()?,
            })
        })
        .transpose()?;
    let full = prop::CreateFull {
        op_id: req.op_id,
        context_id: req.context_id,
        question: req.question,
        note: req.note,
        start: req.start.parse("start_chapter_id")?,
        answers,
        participants: req
            .participants
            .into_iter()
            .map(|p| (p.profile_id, p.role.code().to_owned()))
            .collect(),
        first_turn,
    };
    let proposition_id = prop::create_full_proposition(vault, wiki, timeline, &full, now)?;
    Ok(PropCreateRes { proposition_id })
}

/// Yêu cầu sửa câu hỏi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropQuestionSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Câu hỏi mới.
    pub question: String,
}

/// Kết quả sửa câu hỏi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropQuestionSetRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Sửa câu hỏi. Lỗi như `edit_question`.
pub fn prop_question_set(
    vault: &Vault,
    req: PropQuestionSetReq,
) -> Result<PropQuestionSetRes, AppError> {
    prop::edit_question(vault, req.context_id, req.proposition_id, &req.question)?;
    Ok(PropQuestionSetRes {
        proposition_id: req.proposition_id,
    })
}

/// Yêu cầu đổi điểm bắt đầu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropStartSetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Chỗ bắt đầu bên gọi đang thấy.
    pub seen: PropPlace,
    /// Chỗ bắt đầu mới.
    pub place: PropPlace,
}

/// Kết quả đổi điểm bắt đầu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropStartSetRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Đổi điểm bắt đầu. Không có `op_id`: gửi lại cho cùng kết quả. Lỗi như `set_proposition_start`.
pub fn prop_start_set(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropStartSetReq,
    now: UtcMs,
) -> Result<PropStartSetRes, AppError> {
    prop::set_proposition_start(
        vault,
        timeline,
        req.context_id,
        req.proposition_id,
        req.seen.parse("seen")?,
        req.place.parse("start")?,
        now,
    )?;
    Ok(PropStartSetRes {
        proposition_id: req.proposition_id,
    })
}

/// Yêu cầu sửa ghi chú.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropNoteSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Ghi chú mới, rỗng là xóa.
    pub note: String,
}

/// Kết quả sửa ghi chú.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropNoteSetRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Sửa ghi chú. Lỗi như `edit_note`.
pub fn prop_note_set(vault: &Vault, req: PropNoteSetReq) -> Result<PropNoteSetRes, AppError> {
    prop::edit_note(vault, req.context_id, req.proposition_id, &req.note)?;
    Ok(PropNoteSetRes {
        proposition_id: req.proposition_id,
    })
}

/// Yêu cầu Lưu trữ mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả Lưu trữ mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropArchiveRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Đưa mệnh đề vào Lưu trữ, đóng việc mất cảnh của nó. Lỗi như `set_archived`.
pub fn prop_archive(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropArchiveReq,
    now: UtcMs,
) -> Result<PropArchiveRes, AppError> {
    let op = ArchiveOperation {
        op_id: req.op_id,
        root_object_id: req.proposition_id,
        reason: None,
        now,
    };
    prop::set_archived(vault, timeline, req.context_id, &op, true)?;
    Ok(PropArchiveRes {
        proposition_id: req.proposition_id,
    })
}

/// Yêu cầu lấy lại mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả lấy lại mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropRestoreRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Lấy lại mệnh đề từ Lưu trữ và tính lại lượt mất cảnh. Lỗi như `set_archived`.
pub fn prop_restore(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropRestoreReq,
    now: UtcMs,
) -> Result<PropRestoreRes, AppError> {
    let op = ArchiveOperation {
        op_id: req.op_id,
        root_object_id: req.proposition_id,
        reason: None,
        now,
    };
    prop::set_archived(vault, timeline, req.context_id, &op, false)?;
    Ok(PropRestoreRes {
        proposition_id: req.proposition_id,
    })
}
