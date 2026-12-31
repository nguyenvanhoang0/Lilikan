//! Lệnh liên kết tên trong bản văn (phiếu P-M93, P-E45).
use super::super::text_links::{
    self, DecideTextLink, DecidedAs, LinkDecision, LinkPlace, PlaceDecision, TextSpan,
};
use super::{AppError, DbFile, Deserialize, OpId, Serialize, TS, UtcMs, Uuid, Vault};
use crate::foundation::n3_editor::{
    DocTarget,
    anchor::{Attachment, Boundary},
};

/// Một biên của vùng chữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextBoundary {
    /// ID đoạn.
    pub paragraph_id: String,
    /// Số Unicode scalar tính từ đầu đoạn.
    #[ts(type = "number")]
    pub offset: i64,
}

impl From<WikiTextBoundary> for Boundary {
    fn from(boundary: WikiTextBoundary) -> Self {
        Self {
            paragraph_id: boundary.paragraph_id,
            offset: boundary.offset,
        }
    }
}

impl From<Boundary> for WikiTextBoundary {
    fn from(boundary: Boundary) -> Self {
        Self {
            paragraph_id: boundary.paragraph_id,
            offset: boundary.offset,
        }
    }
}

/// Vùng chữ trong một đoạn, gồm biên đầu và loại trừ biên cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextSpan {
    /// Biên đầu.
    pub start: WikiTextBoundary,
    /// Biên cuối.
    pub end: WikiTextBoundary,
}

impl From<WikiTextSpan> for TextSpan {
    fn from(span: WikiTextSpan) -> Self {
        Self {
            start: span.start.into(),
            end: span.end.into(),
        }
    }
}

impl From<TextSpan> for WikiTextSpan {
    fn from(span: TextSpan) -> Self {
        Self {
            start: span.start.into(),
            end: span.end.into(),
        }
    }
}

/// Lần gắn của một chỗ còn trong bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum WikiTextAttachment {
    /// Đúng chỗ lúc tạo.
    Exact,
    /// Đã dời theo chữ hoặc được gắn lại.
    Relinked,
    /// Gắn gần đúng.
    Fuzzy,
}

/// Quyết định đang có ở một chỗ, kèm tên hồ sơ hiện hành.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiTextLinkState {
    /// Chỗ này là hồ sơ đó.
    Confirmed { profile_id: Uuid, title: String },
    /// Chỗ này không phải hồ sơ nào được gợi ý.
    Rejected,
}

impl From<PlaceDecision> for WikiTextLinkState {
    fn from(decision: PlaceDecision) -> Self {
        match decision {
            PlaceDecision::Confirmed(profile) => Self::Confirmed {
                profile_id: profile.profile_id,
                title: profile.title,
            },
            PlaceDecision::Rejected => Self::Rejected,
        }
    }
}

/// Một chỗ còn gắn trong bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextLink {
    /// ID neo, dùng để đổi quyết định.
    pub anchor_id: Uuid,
    /// ID liên kết.
    pub link_id: Uuid,
    /// Vùng chữ hiện hành.
    pub span: WikiTextSpan,
    /// Lần gắn hiện hành.
    pub attachment: WikiTextAttachment,
    /// Quyết định đang có.
    pub decision: WikiTextLinkState,
}

/// Một chỗ đã mất, chờ tác giả gắn lại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiLostTextLink {
    /// ID neo, dùng để gắn lại.
    pub anchor_id: Uuid,
    /// ID liên kết.
    pub link_id: Uuid,
    /// Chữ ở chỗ đó lúc còn gắn.
    pub excerpt: String,
    /// Quyết định đang có.
    pub decision: WikiTextLinkState,
}

/// Yêu cầu đọc các chỗ đã quyết định của một bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextLinkListReq {
    /// Bản văn của Truyện.
    #[serde(flatten)]
    pub target: DocTarget,
}

/// Các chỗ đã quyết định của một bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextLinkListRes {
    /// Chỗ còn gắn, theo vị trí trong bản văn, gồm cả chỗ đã từ chối.
    pub links: Vec<WikiTextLink>,
    /// Chỗ đã mất, theo lúc tạo.
    pub lost: Vec<WikiLostTextLink>,
}

/// Đọc các chỗ đã quyết định. Wiki tắt trả `contract.provider_off`; các lỗi khác như
/// [`text_links::list_text_links`].
pub fn wiki_text_link_list(
    vault: &Vault,
    req: WikiTextLinkListReq,
) -> Result<WikiTextLinkListRes, AppError> {
    let found = vault.read(DbFile::Workspace, |conn| {
        text_links::list_text_links(conn, req.target)
    })?;
    let links = found
        .links
        .into_iter()
        .map(|link| {
            Ok(WikiTextLink {
                anchor_id: link.anchor_id,
                link_id: link.link_id,
                span: link.span.into(),
                attachment: match link.attachment {
                    Attachment::Exact => WikiTextAttachment::Exact,
                    Attachment::Relinked => WikiTextAttachment::Relinked,
                    Attachment::Fuzzy => WikiTextAttachment::Fuzzy,
                    Attachment::Lost => {
                        return Err(AppError::new("internal.bug")
                            .with_detail("Lost text link listed as attached"));
                    }
                },
                decision: link.decision.into(),
            })
        })
        .collect::<Result<_, AppError>>()?;
    let lost = found
        .lost
        .into_iter()
        .map(|link| WikiLostTextLink {
            anchor_id: link.anchor_id,
            link_id: link.link_id,
            excerpt: link.excerpt,
            decision: link.decision.into(),
        })
        .collect();
    Ok(WikiTextLinkListRes { links, lost })
}

/// Chỗ được quyết định.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiTextLinkPlace {
    /// Vùng tác giả vừa chọn.
    Span { span: WikiTextSpan },
    /// Chỗ đã có trong danh sách.
    Anchor { anchor_id: Uuid },
}

impl From<WikiTextLinkPlace> for LinkPlace {
    fn from(place: WikiTextLinkPlace) -> Self {
        match place {
            WikiTextLinkPlace::Span { span } => Self::New(span.into()),
            WikiTextLinkPlace::Anchor { anchor_id } => Self::Anchor(anchor_id),
        }
    }
}

/// Quyết định của tác giả.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiTextLinkDecision {
    /// Chỗ này là hồ sơ đó.
    Confirm { profile_id: Uuid },
    /// Chỗ này không phải.
    Reject,
    /// Đưa về lúc chưa quyết định.
    Clear,
}

/// Quyết định có trước lượt này.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiPreviousTextLink {
    /// Đã xác nhận là hồ sơ đó.
    Confirmed { profile_id: Uuid },
    /// Đã từ chối.
    Rejected,
}

impl From<DecidedAs> for WikiPreviousTextLink {
    fn from(previous: DecidedAs) -> Self {
        match previous {
            DecidedAs::Confirmed { profile_id } => Self::Confirmed { profile_id },
            DecidedAs::Rejected => Self::Rejected,
        }
    }
}

/// Yêu cầu ghi quyết định cho một chỗ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextLinkDecideReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Bản văn của Truyện.
    #[serde(flatten)]
    pub target: DocTarget,
    /// Mốc bản văn đang xem.
    pub expected_rev: Uuid,
    /// Chỗ được quyết định.
    pub place: WikiTextLinkPlace,
    /// Quyết định.
    pub decision: WikiTextLinkDecision,
}

/// Kết quả ghi quyết định.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextLinkDecideRes {
    /// ID neo của chỗ đó.
    pub anchor_id: Uuid,
    /// ID liên kết, trống sau khi xóa quyết định.
    pub link_id: Option<Uuid>,
    /// Quyết định trước đó để hoàn tác, trống khi chưa có.
    pub previous: Option<WikiPreviousTextLink>,
}

/// Ghi quyết định. Giữ nguyên lỗi của [`text_links::decide_text_link_in`]. Gửi lại lượt đã tạo liên
/// kết với nội dung khác trả `conflict.state`; lượt sửa tại chỗ chỉ bảo đảm trạng thái cuối.
pub fn wiki_text_link_decide(
    vault: &Vault,
    req: WikiTextLinkDecideReq,
    now: UtcMs,
) -> Result<WikiTextLinkDecideRes, AppError> {
    let decided = text_links::decide_text_link(
        vault,
        &DecideTextLink {
            op_id: req.op_id,
            target: req.target,
            expected_rev: req.expected_rev,
            place: req.place.into(),
            decision: match req.decision {
                WikiTextLinkDecision::Confirm { profile_id } => {
                    LinkDecision::Confirm { profile_id }
                }
                WikiTextLinkDecision::Reject => LinkDecision::Reject,
                WikiTextLinkDecision::Clear => LinkDecision::Clear,
            },
        },
        now,
    )?;
    Ok(WikiTextLinkDecideRes {
        anchor_id: decided.anchor_id,
        link_id: decided.link_id,
        previous: decided.previous.map(Into::into),
    })
}

/// Yêu cầu gắn lại một chỗ đã mất.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextLinkRelinkReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID neo đã mất chỗ.
    pub anchor_id: Uuid,
    /// Vùng mới.
    pub span: WikiTextSpan,
    /// Mốc bản văn đang xem.
    pub expected_rev: Uuid,
}

/// Kết quả gắn lại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTextLinkRelinkRes {}

/// Gắn lại chỗ đã mất, giữ quyết định cũ. Giữ nguyên lỗi của [`text_links::relink_text_link`].
pub fn wiki_text_link_relink(
    vault: &Vault,
    req: WikiTextLinkRelinkReq,
    now: UtcMs,
) -> Result<WikiTextLinkRelinkRes, AppError> {
    text_links::relink_text_link(
        vault,
        req.op_id,
        req.anchor_id,
        &req.span.into(),
        req.expected_rev,
        now,
    )?;
    Ok(WikiTextLinkRelinkRes {})
}
