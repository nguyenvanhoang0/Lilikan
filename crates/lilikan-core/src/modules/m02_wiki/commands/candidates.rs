//! Lệnh duyệt Wiki sau Chương: tìm tên hồ sơ có thể có và ghi quyết định cả lượt (phiếu P-K05).
use super::super::candidates::{
    self, CandidateItem, ChapterReviewState, DecideCandidates, Doubt, ProfileCandidates,
    RestoreBefore, ReviewedAt,
};
use super::{
    AppError, Deserialize, OpId, Serialize, TS, UtcMs, Uuid, Vault, WikiPreviousTextLink,
    WikiTextLinkPlace, WikiTextSpan,
};
use crate::{
    common::id::{ChapterId, ContextId, DocId},
    contracts::profile_merge::ProfileMergeHook,
    foundation::n3_editor::DocTarget,
};

/// Vì sao một chỗ chưa chắc là hồ sơ đó.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum WikiCandidateDoubt {
    /// Tên viết hoa mà bài viết thường.
    Lowercase,
    /// Tiếng liền sau cũng viết hoa, có thể là một tên dài hơn.
    LongerName,
    /// Tên một tiếng đứng đầu câu.
    SentenceStart,
}

/// Một chỗ chưa có quyết định.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "certainty", rename_all = "snake_case")]
pub enum WikiCandidatePlace {
    /// Khớp chắc.
    Exact { span: WikiTextSpan },
    /// Khớp mơ hồ, kèm lý do.
    Ambiguous {
        span: WikiTextSpan,
        reason: WikiCandidateDoubt,
    },
}

/// Các chỗ của một hồ sơ, theo vị trí trong bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCandidateProfile {
    /// Hồ sơ hiện hành.
    pub profile_id: Uuid,
    /// Tên chính.
    pub title: String,
    /// Các chỗ, trống khi hồ sơ đang để sau mà chữ đã sửa.
    pub places: Vec<WikiCandidatePlace>,
}

impl From<ProfileCandidates> for WikiCandidateProfile {
    fn from(profile: ProfileCandidates) -> Self {
        Self {
            profile_id: profile.profile_id,
            title: profile.title,
            places: profile
                .places
                .into_iter()
                .map(|place| {
                    let span = place.span.into();
                    let reason = match place.doubt {
                        None => return WikiCandidatePlace::Exact { span },
                        Some(Doubt::Lowercase) => WikiCandidateDoubt::Lowercase,
                        Some(Doubt::LongerName) => WikiCandidateDoubt::LongerName,
                        Some(Doubt::SentenceStart) => WikiCandidateDoubt::SentenceStart,
                    };
                    WikiCandidatePlace::Ambiguous { span, reason }
                })
                .collect(),
        }
    }
}

/// Chương đã được duyệt tới đâu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiChapterReviewState {
    /// Chưa duyệt.
    NotReviewed,
    /// Đã ghi một lượt trên đúng chữ hiện hành.
    Reviewed {
        #[ts(type = "number")]
        at: UtcMs,
    },
    /// Chữ đã sửa sau lượt duyệt gần nhất.
    EditedSince {
        #[ts(type = "number")]
        at: UtcMs,
    },
}

/// Mốc đã duyệt, gửi lại nguyên vẹn khi hoàn tác.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiChapterReviewed {
    /// Mốc bản văn.
    pub revision_id: Uuid,
    /// Giờ duyệt.
    #[ts(type = "number")]
    pub reviewed_at: UtcMs,
}

impl From<ReviewedAt> for WikiChapterReviewed {
    fn from(reviewed: ReviewedAt) -> Self {
        Self {
            revision_id: reviewed.revision_id,
            reviewed_at: reviewed.reviewed_at,
        }
    }
}

/// Yêu cầu tìm ứng viên trong một bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCandidateListReq {
    /// Bản văn của Truyện.
    #[serde(flatten)]
    pub target: DocTarget,
    /// Mốc bản văn đang xem.
    pub revision_id: Uuid,
}

/// Ứng viên của một bản văn. Mỗi phần xếp theo chỗ đầu tiên của hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCandidateListRes {
    /// Trống khi bản văn không thuộc Chương nào.
    pub review: Option<WikiChapterReviewState>,
    /// Mốc đã duyệt gần nhất, để màn giữ cho Hoàn tác.
    pub reviewed: Option<WikiChapterReviewed>,
    /// Hồ sơ chờ tác giả trả lời.
    pub profiles: Vec<WikiCandidateProfile>,
    /// Chỗ tên viết hoa mà bài viết thường, không tính là chờ trả lời.
    pub lowercase: Vec<WikiCandidateProfile>,
    /// Hồ sơ đang để sau.
    pub later: Vec<WikiCandidateProfile>,
}

/// Tìm ứng viên, không ghi gì. Giữ nguyên lỗi của [`candidates::find_candidates`].
pub fn wiki_candidate_list(
    vault: &Vault,
    req: WikiCandidateListReq,
) -> Result<WikiCandidateListRes, AppError> {
    let found = candidates::find_candidates(vault, req.target, req.revision_id)?;
    let profiles = |list: Vec<ProfileCandidates>| list.into_iter().map(Into::into).collect();
    Ok(WikiCandidateListRes {
        review: found.review.map(|state| match state {
            ChapterReviewState::NotReviewed => WikiChapterReviewState::NotReviewed,
            ChapterReviewState::Reviewed { at } => WikiChapterReviewState::Reviewed { at },
            ChapterReviewState::EditedSince { at } => WikiChapterReviewState::EditedSince { at },
        }),
        reviewed: found.reviewed.map(Into::into),
        profiles: profiles(found.profiles),
        lowercase: profiles(found.lowercase),
        later: profiles(found.later),
    })
}

/// Một quyết định trong lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiCandidateItem {
    /// Chỗ này là hồ sơ đó.
    Confirm {
        place: WikiTextLinkPlace,
        profile_id: Uuid,
    },
    /// Chỗ này không phải.
    Reject { place: WikiTextLinkPlace },
    /// Đưa một chỗ đã có neo về lúc chưa quyết định.
    Clear { place: WikiTextLinkPlace },
    /// Để hồ sơ này lại sau trong cả Chương.
    Later { profile_id: Uuid },
    /// Tạo hồ sơ mới rồi xác nhận mọi vùng là hồ sơ đó.
    Create {
        title: String,
        type_codes: Vec<String>,
        places: Vec<WikiTextSpan>,
    },
}

/// Trạng thái có trước lượt đang hoàn tác, đúng như lượt đó đã trả.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCandidateRestore {
    /// Hồ sơ đang để sau.
    pub later: Vec<Uuid>,
    /// Mốc đã duyệt, trống khi Chương chưa duyệt.
    pub reviewed: Option<WikiChapterReviewed>,
    /// Hồ sơ lượt đó đã tạo, sẽ vào Lưu trữ.
    pub created: Vec<Uuid>,
}

/// Yêu cầu ghi một lượt duyệt. Danh sách rỗng chỉ ghi Chương đã duyệt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCandidateDecideReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Bản văn của Truyện.
    #[serde(flatten)]
    pub target: DocTarget,
    /// Mốc bản văn đang xem.
    pub expected_rev: Uuid,
    /// Các quyết định. Gửi lại phải giữ nguyên thứ tự.
    pub items: Vec<WikiCandidateItem>,
    /// Có thì đây là lượt hoàn tác.
    pub restore: Option<WikiCandidateRestore>,
}

/// Quyết định trước đó của một chỗ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiDecidedPlace {
    /// ID neo, dùng để hoàn tác.
    pub anchor_id: Uuid,
    /// Quyết định trước đó, trống khi chưa có.
    pub previous: Option<WikiPreviousTextLink>,
}

/// Kết quả của một mục, cùng thứ tự với yêu cầu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiDecidedCandidate {
    /// Hồ sơ vừa tạo, chỉ có ở mục tạo mới.
    pub created: Option<Uuid>,
    /// Các chỗ đã ghi, trống ở mục để sau.
    pub places: Vec<WikiDecidedPlace>,
}

/// Kết quả ghi một lượt duyệt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCandidateDecideRes {
    /// Kết quả từng mục.
    pub items: Vec<WikiDecidedCandidate>,
    /// Hồ sơ đang để sau ngay trước lượt này.
    pub later_before: Vec<Uuid>,
    /// Mốc đã duyệt ngay trước lượt này.
    pub reviewed_before: Option<WikiChapterReviewed>,
    /// Hồ sơ trong `restore.created` phải giữ vì đã có thứ khác trỏ tới.
    pub kept: Vec<Uuid>,
}

/// Ghi cả lượt trong một giao dịch. Giữ nguyên lỗi của [`candidates::decide_candidates`].
pub fn wiki_candidate_decide(
    vault: &Vault,
    req: WikiCandidateDecideReq,
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<WikiCandidateDecideRes, AppError> {
    let items = req
        .items
        .into_iter()
        .map(|item| match item {
            WikiCandidateItem::Confirm { place, profile_id } => CandidateItem::Confirm {
                place: place.into(),
                profile_id,
            },
            WikiCandidateItem::Reject { place } => CandidateItem::Reject {
                place: place.into(),
            },
            WikiCandidateItem::Clear { place } => CandidateItem::Clear {
                place: place.into(),
            },
            WikiCandidateItem::Later { profile_id } => CandidateItem::Later { profile_id },
            WikiCandidateItem::Create {
                title,
                type_codes,
                places,
            } => CandidateItem::Create {
                title,
                type_codes,
                places: places.into_iter().map(Into::into).collect(),
            },
        })
        .collect();
    let done = candidates::decide_candidates(
        vault,
        &DecideCandidates {
            op_id: req.op_id,
            target: req.target,
            expected_rev: req.expected_rev,
            items,
            restore: req.restore.map(|before| RestoreBefore {
                later: before.later,
                reviewed: before.reviewed.map(|reviewed| ReviewedAt {
                    revision_id: reviewed.revision_id,
                    reviewed_at: reviewed.reviewed_at,
                }),
                created: before.created,
            }),
        },
        now,
        hooks,
    )?;
    Ok(WikiCandidateDecideRes {
        items: done
            .items
            .into_iter()
            .map(|item| WikiDecidedCandidate {
                created: item.created,
                places: item
                    .places
                    .into_iter()
                    .map(|place| WikiDecidedPlace {
                        anchor_id: place.anchor_id,
                        previous: place.previous.map(Into::into),
                    })
                    .collect(),
            })
            .collect(),
        later_before: done.later_before,
        reviewed_before: done.reviewed_before.map(Into::into),
        kept: done.kept,
    })
}

/// Yêu cầu tìm Chương kế cần duyệt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiReviewNextReq {
    /// Mạch chính của Truyện.
    pub context_id: ContextId,
    /// Chương đang mở.
    pub chapter_id: ChapterId,
    /// Có thì tìm Chương còn chỗ chưa quyết định của hồ sơ này.
    pub profile_id: Option<Uuid>,
}

/// Một Chương cần duyệt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiReviewChapter {
    /// ID Chương.
    pub chapter_id: ChapterId,
    /// Bản văn chính của Chương.
    pub doc_id: DocId,
    /// Tên Chương.
    pub title: String,
}

/// Chương kế cần duyệt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiReviewNextRes {
    /// Trống khi không còn. Là chính Chương đang mở khi chỉ còn nó.
    pub chapter: Option<WikiReviewChapter>,
    /// Số Chương còn chỗ chưa quyết định, chỉ có khi hỏi theo hồ sơ.
    pub chapters_left: Option<u32>,
}

/// Tìm Chương kế theo thứ tự kể, vòng về đầu khi hết. Không ghi gì, không tạo việc.
pub fn wiki_review_next(
    vault: &Vault,
    req: WikiReviewNextReq,
) -> Result<WikiReviewNextRes, AppError> {
    let next = candidates::next_review(vault, req.context_id, req.chapter_id, req.profile_id)?;
    Ok(WikiReviewNextRes {
        chapter: next.chapter.map(|chapter| WikiReviewChapter {
            chapter_id: chapter.chapter_id,
            doc_id: chapter.doc_id,
            title: chapter.title,
        }),
        chapters_left: next.chapters_left,
    })
}
