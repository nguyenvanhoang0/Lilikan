//! Lệnh nguồn của hồ sơ (phiếu P-K20).
use super::super::citations::{
    self, AddCitation, CitationPlace, CitationTarget, CitedText, list_citations,
};
use super::{AppError, DbFile, Deserialize, OpId, Serialize, TS, UtcMs, Uuid, Vault, WikiTextSpan};
use crate::{common::id::StoryId, foundation::n3_editor::DocTarget};

/// Điều được gắn nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiCitationTarget {
    /// Cả hồ sơ.
    Profile { profile_id: Uuid },
    /// Một trường của hồ sơ.
    Attribute {
        profile_id: Uuid,
        attribute_id: Uuid,
    },
}

impl From<WikiCitationTarget> for CitationTarget {
    fn from(target: WikiCitationTarget) -> Self {
        match target {
            WikiCitationTarget::Profile { profile_id } => Self::Profile { profile_id },
            WikiCitationTarget::Attribute {
                profile_id,
                attribute_id,
            } => Self::Attribute {
                profile_id,
                attribute_id,
            },
        }
    }
}

impl From<CitationTarget> for WikiCitationTarget {
    fn from(target: CitationTarget) -> Self {
        match target {
            CitationTarget::Profile { profile_id } => Self::Profile { profile_id },
            CitationTarget::Attribute {
                profile_id,
                attribute_id,
            } => Self::Attribute {
                profile_id,
                attribute_id,
            },
        }
    }
}

/// Đoạn làm nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiCitationPlace {
    /// Vùng tác giả vừa chọn trong bản văn của Truyện, có thể qua nhiều đoạn.
    Span {
        doc: DocTarget,
        span: WikiTextSpan,
        /// Mốc bản văn đang xem.
        expected_rev: Uuid,
    },
    /// Neo của nguồn vừa gỡ, để Hoàn tác. Nhận cả neo đang mất chỗ.
    Anchor { anchor_id: Uuid },
}

/// Yêu cầu gắn nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationAddReq {
    /// ID lượt ghi, cũng là ID nguồn mới.
    pub op_id: OpId,
    /// Điều được gắn nguồn.
    pub target: WikiCitationTarget,
    /// Đoạn làm nguồn.
    pub place: WikiCitationPlace,
}

/// Kết quả gắn nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationAddRes {
    /// ID nguồn. Khác `op_id` khi chỗ này đã là nguồn từ trước.
    pub citation_id: Uuid,
    /// ID neo, dùng để gắn lại khi Hoàn tác.
    pub anchor_id: Uuid,
}

/// Gắn nguồn. Giữ nguyên lỗi của [`citations::add_citation`].
pub fn wiki_citation_add(
    vault: &Vault,
    req: WikiCitationAddReq,
    now: UtcMs,
) -> Result<WikiCitationAddRes, AppError> {
    let added = citations::add_citation(
        vault,
        &AddCitation {
            op_id: req.op_id,
            target: req.target.into(),
            place: match req.place {
                WikiCitationPlace::Span {
                    doc,
                    span,
                    expected_rev,
                } => CitationPlace::New {
                    doc,
                    span: span.into(),
                    expected_rev,
                },
                WikiCitationPlace::Anchor { anchor_id } => CitationPlace::Anchor(anchor_id),
            },
        },
        now,
    )?;
    Ok(WikiCitationAddRes {
        citation_id: added.citation_id,
        anchor_id: added.anchor_id,
    })
}

/// Yêu cầu gỡ một nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID nguồn.
    pub citation_id: Uuid,
}

/// Kết quả gỡ nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationRemoveRes {}

/// Gỡ nguồn, giữ hồ sơ và bản văn. Giữ nguyên lỗi của [`citations::remove_citation`].
pub fn wiki_citation_remove(
    vault: &Vault,
    req: WikiCitationRemoveReq,
) -> Result<WikiCitationRemoveRes, AppError> {
    citations::remove_citation(vault, req.op_id, req.citation_id)?;
    Ok(WikiCitationRemoveRes {})
}

/// Yêu cầu đọc nguồn của một hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationListReq {
    /// ID hồ sơ, kể cả hồ sơ đã gộp.
    pub profile_id: Uuid,
}

/// Chương chứa đoạn nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationChapter {
    /// ID Chương.
    pub chapter_id: Uuid,
    /// Số của Chương lúc đọc, trống khi Chương không đánh số hoặc ở Lưu trữ.
    #[ts(type = "number | null")]
    pub number: Option<i64>,
}

/// Chỗ hiện hành của đoạn nguồn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationSpot {
    /// Số thứ tự của đoạn đầu trong bản văn, đếm từ 1.
    #[ts(type = "number")]
    pub paragraph_no: usize,
    /// Vùng chữ hiện hành.
    pub span: WikiTextSpan,
}

/// Một nguồn từ đoạn văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitation {
    /// ID nguồn.
    pub citation_id: Uuid,
    /// Điều được gắn nguồn. Nguồn của trường ở hồ sơ đã gộp thì trả ở cấp hồ sơ.
    pub target: WikiCitationTarget,
    /// ID neo, dùng để gắn lại khi Hoàn tác.
    pub anchor_id: Uuid,
    /// Bản văn chứa đoạn.
    pub doc: DocTarget,
    /// Tên Chương hoặc bản thảo.
    pub doc_title: String,
    /// Truyện chứa đoạn.
    pub story_id: StoryId,
    /// Tên Truyện.
    pub story_title: String,
    /// Trống khi là bản thảo của Truyện.
    pub chapter: Option<WikiCitationChapter>,
    /// Truyện, Chương hoặc bản văn đang ở Lưu trữ.
    pub archived: bool,
    /// Chữ trích. Đã mất chỗ thì là chữ lúc còn gắn.
    pub excerpt: String,
    /// Trống khi đoạn này đã đổi.
    pub place: Option<WikiCitationSpot>,
}

impl From<CitedText> for WikiCitation {
    fn from(text: CitedText) -> Self {
        Self {
            citation_id: text.citation_id,
            target: text.target.into(),
            anchor_id: text.anchor_id,
            doc: text.doc,
            doc_title: text.doc_title,
            story_id: text.story_id,
            story_title: text.story_title,
            chapter: text.chapter.map(|chapter| WikiCitationChapter {
                chapter_id: chapter.chapter_id,
                number: chapter.number,
            }),
            archived: text.archived,
            excerpt: text.excerpt,
            place: text.place.map(|place| WikiCitationSpot {
                paragraph_no: place.paragraph_no,
                span: place.span.into(),
            }),
        }
    }
}

/// Một nguồn từ ý tưởng đã đưa vào hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationIdea {
    /// ID lượt đưa vào.
    pub adoption_id: Uuid,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Giờ đưa vào.
    pub adopted_utc_ms: UtcMs,
    /// Câu đã đưa vào, trống khi đưa cả ý.
    pub excerpt: Option<String>,
}

/// Nguồn của một hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiCitationListRes {
    /// Nguồn từ đoạn văn, theo lúc gắn.
    pub texts: Vec<WikiCitation>,
    /// Nguồn từ ý tưởng, theo giờ đưa vào.
    pub ideas: Vec<WikiCitationIdea>,
}

/// Đọc nguồn của hồ sơ, kể cả khi Wiki tắt. Giữ nguyên lỗi của [`citations::list_citations`].
pub fn wiki_citation_list(
    vault: &Vault,
    req: &WikiCitationListReq,
) -> Result<WikiCitationListRes, AppError> {
    let found = vault.read(DbFile::Workspace, |conn| {
        list_citations(conn, req.profile_id)
    })?;
    Ok(WikiCitationListRes {
        texts: found.texts.into_iter().map(Into::into).collect(),
        ideas: found
            .ideas
            .into_iter()
            .map(|idea| WikiCitationIdea {
                adoption_id: idea.adoption_id,
                idea_id: idea.idea_id,
                adopted_utc_ms: idea.adopted_utc_ms,
                excerpt: idea.excerpt,
            })
            .collect(),
    })
}
