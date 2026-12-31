//! Hợp đồng IPC đáp án và người tham gia.
use super::*;

/// Yêu cầu thêm đáp án.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerAddReq {
    /// ID lượt ghi, cũng là ID đáp án.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Chữ của đáp án. Gửi đúng một trong hai: `text` hoặc `profile_id`.
    #[ts(optional)]
    pub text: Option<String>,
    /// Hồ sơ mà đáp án lấy tên.
    #[ts(optional)]
    pub profile_id: Option<Uuid>,
}

/// Kết quả thêm đáp án.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerAddRes {
    /// ID đáp án.
    pub answer_id: Uuid,
}

/// Thêm đáp án. Gửi cả hai nguồn hoặc không gửi trả `input.invalid` (`answer_text`).
/// Lỗi và quy tắc gửi lại như `add_answer`, `add_profile_answer`.
pub fn prop_answer_add(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    req: PropAnswerAddReq,
    now: UtcMs,
) -> Result<PropAnswerAddRes, AppError> {
    let (ctx, id) = (req.context_id, req.proposition_id);
    let answer_id = match (&req.text, req.profile_id) {
        (Some(text), None) => prop::add_answer(vault, ctx, id, req.op_id, text, now)?,
        (None, Some(profile)) => {
            prop::add_profile_answer(vault, wiki, ctx, id, req.op_id, profile, now)?
        }
        _ => return Err(prop::invalid("answer_text")),
    };
    Ok(PropAnswerAddRes { answer_id })
}

/// Yêu cầu sửa chữ đáp án.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerReviseReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// ID đáp án.
    pub answer_id: Uuid,
    /// Chữ mới.
    pub text: String,
}

/// Kết quả sửa chữ đáp án.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerReviseRes {
    /// ID đáp án.
    pub answer_id: Uuid,
}

/// Sửa chữ bằng một phiên bản mới, lượt cũ giữ câu đã nói. Lỗi như `revise_answer`.
pub fn prop_answer_revise(
    vault: &Vault,
    req: PropAnswerReviseReq,
    now: UtcMs,
) -> Result<PropAnswerReviseRes, AppError> {
    prop::revise_answer(
        vault,
        req.context_id,
        req.proposition_id,
        req.answer_id,
        &req.text,
        now,
    )?;
    Ok(PropAnswerReviseRes {
        answer_id: req.answer_id,
    })
}

/// Yêu cầu đặt tập đáp án cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerFinalSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Trọn tập đáp án cuối, rỗng là chưa có.
    pub answer_ids: Vec<Uuid>,
}

/// Kết quả đặt tập đáp án cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerFinalSetRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Đổi cả tập đáp án cuối trong một giao dịch. Lỗi như `set_final_answers`.
pub fn prop_answer_final_set(
    vault: &Vault,
    req: PropAnswerFinalSetReq,
) -> Result<PropAnswerFinalSetRes, AppError> {
    prop::set_final_answers(vault, req.context_id, req.proposition_id, &req.answer_ids)?;
    Ok(PropAnswerFinalSetRes {
        proposition_id: req.proposition_id,
    })
}

/// Yêu cầu bỏ đáp án.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// ID đáp án.
    pub answer_id: Uuid,
}

/// Kết quả bỏ đáp án.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswerRemoveRes {
    /// ID đáp án.
    pub answer_id: Uuid,
}

/// Bỏ đáp án mà không lượt nào nhắc tới. Lỗi như `remove_answer`.
pub fn prop_answer_remove(
    vault: &Vault,
    req: PropAnswerRemoveReq,
) -> Result<PropAnswerRemoveRes, AppError> {
    prop::remove_answer(vault, req.context_id, req.proposition_id, req.answer_id)?;
    Ok(PropAnswerRemoveRes {
        answer_id: req.answer_id,
    })
}

/// Yêu cầu thêm người tham gia.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropParticipantAddReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Người và vai.
    pub participant: PropParticipant,
}

/// Kết quả thêm người tham gia.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropParticipantAddRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Thêm một người ở một vai. Lỗi như `add_participant`.
pub fn prop_participant_add(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    req: PropParticipantAddReq,
) -> Result<PropParticipantAddRes, AppError> {
    let who = req.participant;
    prop::add_participant(
        vault,
        wiki,
        req.context_id,
        req.proposition_id,
        who.profile_id,
        who.role.code(),
    )?;
    Ok(PropParticipantAddRes {
        proposition_id: req.proposition_id,
    })
}

/// Yêu cầu bỏ người tham gia.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropParticipantRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Người và vai.
    pub participant: PropParticipant,
}

/// Kết quả bỏ người tham gia.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropParticipantRemoveRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Bỏ đúng một vai của một người. Lỗi như `remove_participant`.
pub fn prop_participant_remove(
    vault: &Vault,
    req: PropParticipantRemoveReq,
) -> Result<PropParticipantRemoveRes, AppError> {
    let who = req.participant;
    prop::remove_participant(
        vault,
        req.context_id,
        req.proposition_id,
        who.profile_id,
        who.role.code(),
    )?;
    Ok(PropParticipantRemoveRes {
        proposition_id: req.proposition_id,
    })
}
