//! Hợp đồng IPC của Duyệt nhanh. Màn phân biệt «hết thẻ» với «chỉ mục đang cập nhật» theo `kind`.
use super::super::{Idea, ReviewFilter, ReviewOutcome, ReviewStep};
use super::*;

/// Thẻ đang dừng. `index_pending` không phải hết thẻ: gọi lại cùng op_id khi chỉ mục kịp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IdeaReviewCard {
    /// Còn thẻ để chấm.
    Card {
        /// Ý và nội dung đã lưu.
        idea: IdeaDetail,
        /// Thẻ đã gắn.
        tags: Vec<IdeaTag>,
    },
    /// Hết thẻ, vẫn hoàn tác được.
    Done,
    /// Lượt lọc chữ đang chờ chỉ mục tìm kiếm.
    IndexPending,
}

impl From<ReviewOutcome<Option<Idea>>> for IdeaReviewCard {
    fn from(outcome: ReviewOutcome<Option<Idea>>) -> Self {
        match outcome {
            ReviewOutcome::Ready(Some(mut idea)) => Self::Card {
                tags: std::mem::take(&mut idea.tags)
                    .into_iter()
                    .map(Into::into)
                    .collect(),
                idea: idea.into(),
            },
            ReviewOutcome::Ready(None) => Self::Done,
            ReviewOutcome::IndexPending => Self::IndexPending,
        }
    }
}

/// Bước hoàn tác được gần nhất, đủ để màn ghép câu mà không đọc `detail` của lỗi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewStep {
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Tiêu đề lưu trong kho, trống khi ý đã mất.
    pub title: Option<String>,
    /// Mã hành động đã chấm.
    pub action: String,
    /// Vòng đời của ý sau khi hoàn tác, trống khi hoàn tác không đổi ý nào.
    pub returns_to: Option<String>,
}

impl From<ReviewStep> for IdeaReviewStep {
    fn from(step: ReviewStep) -> Self {
        Self {
            idea_id: step.idea_id,
            title: step.title,
            action: step.action,
            returns_to: step.returns_to,
        }
    }
}

/// Lượt duyệt đang dở trong một ảnh chụp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewSession {
    /// ID lượt duyệt.
    pub session_id: Uuid,
    /// Vòng đời đang lọc.
    pub lifecycle_code: String,
    /// Thẻ đang lọc.
    pub tag_id: Option<Uuid>,
    /// Chữ đang lọc.
    pub text: Option<String>,
    /// Vị trí của `card` tính từ 0. Hết thẻ thì bằng `total`, chỉ mục chưa kịp thì là vị trí đang lưu.
    pub position: i64,
    /// Số thẻ chốt lúc mở lượt.
    pub total: i64,
    /// Số bước đã chấm còn hoàn tác được, gồm cả Bỏ qua.
    pub rated_count: i64,
    /// Thẻ đang dừng.
    pub card: IdeaReviewCard,
    /// Trống khi không còn gì để hoàn tác.
    pub last_step: Option<IdeaReviewStep>,
}

/// Yêu cầu đọc lượt duyệt đang dở.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewOpenReq {
    /// Phạm vi Thư viện hoặc Truyện.
    pub scope_id: Uuid,
}

/// Kết quả đọc lượt duyệt đang dở.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewOpenRes {
    /// Trống khi phạm vi không có lượt đang dở.
    pub session: Option<IdeaReviewSession>,
}

/// Đọc lượt duyệt đang dở, không ghi vị trí. Giữ nguyên lỗi từ M1.
/// Màn làm tiếp từ đây phải gọi `idea_review_next` trước khi chấm: thẻ đang dừng có thể
/// đã nhảy qua ý bị mất hoặc ra khỏi bộ lọc, chấm ngay thì nhận `conflict.state`.
pub fn idea_review_open(
    vault: &Vault,
    req: IdeaReviewOpenReq,
) -> Result<IdeaReviewOpenRes, AppError> {
    let session = super::super::view_review(vault, req.scope_id)?.map(|view| IdeaReviewSession {
        session_id: view.session.id,
        lifecycle_code: view.session.lifecycle_code,
        tag_id: view.session.tag_id,
        text: view.session.text,
        position: view.session.position,
        total: view.session.total,
        rated_count: view.rated_count,
        card: view.card.into(),
        last_step: view.last_step.map(Into::into),
    });
    Ok(IdeaReviewOpenRes { session })
}

/// Yêu cầu mở lượt duyệt mới, thay lượt trước của phạm vi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewBeginReq {
    /// ID lượt ghi, cũng là ID lượt duyệt.
    pub op_id: OpId,
    /// Phạm vi Thư viện hoặc Truyện.
    pub scope_id: Uuid,
    /// Lọc vòng đời, bỏ trống là ý Mới.
    #[ts(optional)]
    pub lifecycle_code: Option<String>,
    /// Lọc theo một thẻ.
    #[ts(optional)]
    pub tag_id: Option<Uuid>,
    /// Lọc theo chữ.
    #[ts(optional)]
    pub text: Option<String>,
}

/// Kết quả mở lượt duyệt mới.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IdeaReviewBeginRes {
    /// Đã chốt danh sách thẻ.
    Ready {
        /// ID lượt duyệt.
        session_id: Uuid,
    },
    /// Chỉ mục đang cập nhật, lượt trước còn nguyên.
    IndexPending,
}

/// Mở lượt duyệt mới. Giữ nguyên lỗi từ M1.
pub fn idea_review_begin(
    vault: &Vault,
    req: IdeaReviewBeginReq,
) -> Result<IdeaReviewBeginRes, AppError> {
    let filter = ReviewFilter {
        lifecycle_code: req.lifecycle_code.as_deref(),
        tag_id: req.tag_id,
        text: req.text.as_deref(),
    };
    Ok(
        match super::super::begin_review(vault, req.op_id, req.scope_id, filter)? {
            ReviewOutcome::Ready(session_id) => IdeaReviewBeginRes::Ready { session_id },
            ReviewOutcome::IndexPending => IdeaReviewBeginRes::IndexPending,
        },
    )
}

/// Yêu cầu tới thẻ kế.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewNextReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lượt duyệt.
    pub session_id: Uuid,
}

/// Kết quả tới thẻ kế.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewNextRes {
    /// Thẻ đang dừng.
    pub card: IdeaReviewCard,
    /// Vị trí của `card`, cùng luật với `idea_review_open`.
    pub position: i64,
    /// Số thẻ chốt lúc mở lượt.
    pub total: i64,
}

/// Tới thẻ kế còn khớp bộ lọc. Giữ nguyên lỗi từ M1.
pub fn idea_review_next(
    vault: &Vault,
    req: IdeaReviewNextReq,
) -> Result<IdeaReviewNextRes, AppError> {
    let card = super::super::next_card(vault, req.op_id, req.session_id)?;
    let (position, total) = super::super::card_position(vault, req.session_id, &card)?;
    Ok(IdeaReviewNextRes {
        card: card.into(),
        position,
        total,
    })
}

/// Yêu cầu chấm thẻ đang hiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewRateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lượt duyệt.
    pub session_id: Uuid,
    /// Ý trên thẻ đang hiện.
    pub idea_id: Uuid,
    /// Mã hành động.
    pub action: String,
}

/// Kết quả chấm thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IdeaReviewRateRes {
    /// Đã chấm.
    Ready,
    /// Chỉ mục đang cập nhật, chưa chấm.
    IndexPending,
}

/// Chấm thẻ đang hiện. Giữ nguyên lỗi từ M1.
pub fn idea_review_rate(
    vault: &Vault,
    req: IdeaReviewRateReq,
    now: UtcMs,
) -> Result<IdeaReviewRateRes, AppError> {
    Ok(
        match super::super::rate_card(
            vault,
            req.op_id,
            req.session_id,
            req.idea_id,
            &req.action,
            now,
        )? {
            ReviewOutcome::Ready(()) => IdeaReviewRateRes::Ready,
            ReviewOutcome::IndexPending => IdeaReviewRateRes::IndexPending,
        },
    )
}

/// Yêu cầu hoàn tác bước cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewUndoReq {
    /// ID lượt ghi. Gửi lại phải xong trước mọi lệnh ghi khác của lượt duyệt, kể cả tới thẻ kế.
    pub op_id: OpId,
    /// ID lượt duyệt.
    pub session_id: Uuid,
    /// Vẫn hoàn tác khi ý đã đổi hoặc mất.
    pub force: bool,
}

/// Kết quả hoàn tác bước cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewUndoRes {}

/// Hoàn tác bước cuối. Giữ nguyên lỗi từ M1.
pub fn idea_review_undo(
    vault: &Vault,
    req: IdeaReviewUndoReq,
    now: UtcMs,
) -> Result<IdeaReviewUndoRes, AppError> {
    super::super::undo_review(vault, req.op_id, req.session_id, req.force, now)?;
    Ok(IdeaReviewUndoRes {})
}

/// Yêu cầu bỏ hẳn lượt duyệt. Dừng để làm tiếp thì không gọi lệnh nào.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewCloseReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lượt duyệt.
    pub session_id: Uuid,
}

/// Kết quả bỏ hẳn lượt duyệt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaReviewCloseRes {}

/// Bỏ hẳn lượt duyệt, cùng vị trí và hoàn tác. Giữ nguyên lỗi từ M1.
pub fn idea_review_close(
    vault: &Vault,
    req: IdeaReviewCloseReq,
) -> Result<IdeaReviewCloseRes, AppError> {
    super::super::close_review(vault, req.op_id, req.session_id)?;
    Ok(IdeaReviewCloseRes {})
}
