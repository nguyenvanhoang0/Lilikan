//! Kiểu của ca dùng liên kết nguồn M10.

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::common::{
    UtcMs,
    id::{ChapterId, ContextId, DocId, OpId, StoryId},
};

/// Nguồn ngoài do tác giả ghi lại để tham chiếu.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct ExternalSource {
    pub label: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_url"
    )]
    #[ts(optional)]
    pub url: Option<String>,
}

fn read_url<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

/// Mốc bất biến trong kho hoặc thông tin một nguồn ngoài.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SourceReference {
    Revision { doc_id: DocId, revision_id: Uuid },
    External(ExternalSource),
}

/// Yêu cầu gắn nguồn lần đầu hoặc thay nguồn hiện hành có xác nhận.
#[derive(Debug)]
pub struct SetSourceReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub translated_doc_id: DocId,
    pub translated_version_id: Uuid,
    pub source: SourceReference,
    pub confirmed: bool,
}

/// Trạng thái tính tại thời điểm đọc, cùng luật với `TrTranslationStatus`. `Current` là chữ nguồn không đổi:
/// «đã rà» khi có lượt rà, «chưa rà» khi không. `Unreviewed` là bản dịch còn trống mà nguồn đã đổi, nên chưa
/// có gì để rà lại, kể cả khi từng có lượt rà.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SourceStatus {
    Current,
    Unreviewed,
    NeedsReview,
    SourceMissing,
}

/// Phiên bản chứa revision nguồn, kèm số và tên tại thời điểm đọc.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SourceVersion {
    pub version_id: Uuid,
    pub version_no: i64,
    pub label: Option<String>,
}

/// Yêu cầu ghi lượt rà theo đúng hai mốc tác giả đang xem. `op_id` thành ID lượt rà.
#[derive(Debug)]
pub struct RecordReviewReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub translated_version_id: Uuid,
    pub source_revision_id: Uuid,
    pub translated_revision_id: Uuid,
}

/// Lượt rà mới nhất của liên kết đang hiệu lực. `translation_changed` báo riêng việc bản dịch
/// khác chữ so với lúc rà, không làm thành `needs_review`.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SourceReview {
    pub review_id: Uuid,
    pub source_revision_id: Uuid,
    pub translated_revision_id: Uuid,
    pub reviewed_utc_ms: UtcMs,
    pub translation_changed: bool,
}

/// Nguồn hiệu lực trong ngữ cảnh đang đọc. Nguồn ngoài để trống phiên bản nguồn và trạng thái.
/// `status` đem mốc nguồn của lượt rà mới nhất (chưa rà thì mốc đã liên kết) so chữ với đầu của
/// `compared_version`: bản chính của nguồn khi bản dịch gắn phiên bản cũ hơn nó, không thì chính phiên bản
/// đã gắn. Trống khi nguồn mất hoặc là nguồn ngoài.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ActiveSource {
    pub source_binding_id: Uuid,
    pub reference: SourceReference,
    pub version: Option<SourceVersion>,
    pub compared_version: Option<SourceVersion>,
    pub status: Option<SourceStatus>,
    pub review: Option<SourceReview>,
}

/// Một phiên bản của Doc dịch, kể cả khi chưa được gắn nguồn.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VersionSource {
    pub translated_version_id: Uuid,
    pub source: Option<ActiveSource>,
}

impl SourceReference {
    pub(super) fn read(
        row: &rusqlite::Row<'_>,
        start: usize,
    ) -> Result<Self, crate::common::error::AppError> {
        use crate::common::error::AppError;

        match (
            row.get(start)?,
            row.get(start + 1)?,
            row.get::<_, Option<String>>(start + 2)?,
        ) {
            (Some(doc_id), Some(revision_id), None) => Ok(Self::Revision {
                doc_id: DocId::from_bytes(doc_id),
                revision_id: Uuid::from_bytes(revision_id),
            }),
            (None, None, Some(json)) => serde_json::from_str(&json)
                .map(Self::External)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string())),
            _ => {
                Err(AppError::new("db.integrity").with_detail("Invalid stored translation source"))
            }
        }
    }
}

/// Yêu cầu IPC gắn nguồn. Gửi lại cùng nguồn giữ ID liên kết theo MHT-06.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct TrSourceSetReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub translated_doc_id: DocId,
    pub translated_version_id: Uuid,
    pub source: SourceReference,
    pub confirmed: bool,
}

/// Liên kết hiệu lực sau khi gắn hoặc đổi nguồn.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TrSourceSetRes {
    pub source_binding_id: Uuid,
}

/// Doc dịch và ngữ cảnh cần đối chiếu.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct TrSourceListReq {
    pub context_id: ContextId,
    pub doc_id: DocId,
}

/// Mọi phiên bản dịch theo thứ tự, kể cả bản chưa có nguồn.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TrSourceListRes {
    pub versions: Vec<VersionSource>,
}

/// Yêu cầu tạo bản dịch từ một mốc của bản gốc. `op_id` thành ID của Doc dịch.
#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export, rename = "TrTranslationCreateReq")]
pub struct CreateTranslationReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub source_doc_id: DocId,
    pub source_revision_id: Uuid,
    pub language_tag: String,
    pub title: String,
}

/// Doc dịch vừa tạo, phiên bản đầu và liên kết nguồn của nó.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTranslationCreateRes {
    pub doc_id: DocId,
    pub version_id: Uuid,
    pub source_binding_id: Uuid,
}

/// Một bản dịch của Doc gốc ở phiên bản đang viết. `source_saved_utc_ms` là giờ lưu của mốc nguồn mà
/// trạng thái đang so, trống khi mốc không còn.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Translation {
    pub doc_id: DocId,
    pub title: String,
    pub first_line: String,
    pub language_tag: String,
    pub version: SourceVersion,
    pub revision_id: Uuid,
    pub source: ActiveSource,
    pub source_saved_utc_ms: Option<UtcMs>,
}

/// Ngữ cảnh và Doc gốc cần xem bản dịch.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct TrTranslationListReq {
    pub context_id: ContextId,
    pub source_doc_id: DocId,
}

/// Ngôn ngữ của Doc gốc và các bản dịch của nó, xếp theo ngôn ngữ, tên, ID.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTranslationListRes {
    pub source_language_tag: String,
    pub translations: Vec<Translation>,
}

/// Bản thảo chưa gắn nguồn, chọn được ở «Đánh dấu là bản dịch».
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UnlinkedDraft {
    pub doc_id: DocId,
    pub title: String,
    pub first_line: String,
    pub language_tag: String,
}

/// Ngữ cảnh cần tìm Bản thảo chưa gắn nguồn.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct TrDraftListReq {
    pub context_id: ContextId,
}

/// Bản thảo sửa gần nhất đứng trước.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TrDraftListRes {
    pub drafts: Vec<UnlinkedDraft>,
}

/// Yêu cầu IPC ghi lượt rà. `translated_doc_id` để phiên kho nhớ Doc vừa đổi cho lượt sao lưu tự động.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct TrReviewRecordReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub translated_doc_id: DocId,
    pub translated_version_id: Uuid,
    pub source_revision_id: Uuid,
    pub translated_revision_id: Uuid,
}

/// ID lượt rà, dùng để hoàn tác.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TrReviewRecordRes {
    pub review_id: Uuid,
}

/// Lượt rà cần hoàn tác. `review_id` đã chỉ đúng một lượt nên không có `op_id`.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct TrReviewUndoReq {
    pub review_id: Uuid,
}

/// Lượt rà đã được hoàn tác.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct TrReviewUndoRes {
    pub review_id: Uuid,
}

/// Bỏ đánh dấu bản dịch cho cả tài liệu, mọi phiên bản.
#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[ts(export)]
pub struct TrSourceClearReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
}

/// Doc nay là Bản thảo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrSourceClearRes {
    pub doc_id: DocId,
}

/// Hoàn tác lượt `tr_source_clear` mang mã `target_op_id`.
#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[ts(export)]
pub struct TrSourceClearUndoReq {
    pub op_id: OpId,
    pub target_op_id: OpId,
}

/// Doc đã lấy lại các nguồn cũ và chỗ ở Chương.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrSourceClearUndoRes {
    pub doc_id: DocId,
}

/// Truyện cần đọc trạng thái dịch, ở một ngữ cảnh của nó.
#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[ts(export)]
pub struct TrStoryStatusReq {
    pub context_id: ContextId,
    pub story_id: StoryId,
}

/// Trạng thái của phiên bản đang viết. Nguồn ngoài không rà theo mốc được nên luôn là `unreviewed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum TrTranslationStatus {
    Unreviewed,
    Reviewed,
    NeedsReview,
    SourceMissing,
    Unsourced,
}

/// Một bản dịch của Chương. `source_has_newer_version` báo bản gốc đang viết ở phiên bản mới hơn phiên bản
/// mà bản dịch gắn. `translation_changed` báo chữ của bản dịch khác lúc rà, độc lập với `status`; chưa rà thì `false`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrStoryTranslation {
    pub doc_id: DocId,
    pub language_tag: String,
    pub title: String,
    pub status: TrTranslationStatus,
    pub has_text: bool,
    pub source_has_newer_version: bool,
    pub translation_changed: bool,
}

/// Mọi bản dịch của một Chương, theo lúc tạo. Trống là Chương chưa dịch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrChapterTranslations {
    pub chapter_id: ChapterId,
    pub translations: Vec<TrStoryTranslation>,
}

/// Các Chương đang dùng của Truyện, theo thứ tự kể.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrStoryStatusRes {
    pub chapters: Vec<TrChapterTranslations>,
}
