//! Hợp đồng IPC của Tiến độ và đăng kỳ. Kiểu truyền tách khỏi kiểu của ca dùng.
use super::{
    BatchOutcome, BatchPublication, NewPublication, ProgressSummary, Publication, PublicationBatch,
    PublicationEdit, PublicationPick, PublicationScope, PublicationTarget, PublishedRevision,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId},
    },
    foundation::n1_vault::storage::Vault,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Đích đăng cùng nhãn do tác giả đặt.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTarget {
    pub target_id: Uuid,
    pub name: String,
}

/// Một Doc và đúng mốc nội dung đã đăng.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRevision {
    pub doc_id: DocId,
    pub revision_id: Uuid,
}

/// Lần đăng đã ghi. `revisions` là `null` khi chưa gắn bản.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecord {
    pub publication_id: Uuid,
    pub published_utc_ms: UtcMs,
    pub recorded_utc_ms: Option<UtcMs>,
    pub tz_offset_min: Option<i32>,
    pub published_link: Option<String>,
    pub revisions: Option<Vec<PubRevision>>,
    /// Dãy của số Chương lúc ghi: `main`, hoặc mã loại Chương của dãy riêng. Trống khi không biết số.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_series: Option<String>,
    /// Số của Chương lúc ghi, không đổi theo số hiện nay.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_chapter_no: Option<i64>,
    /// Tên đang dùng của loại ở dãy riêng. Trống với dãy chính và loại đã xóa.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_series_name: Option<String>,
}

/// Tiến độ ở một đích. Kho và bản cập nhật chờ đăng theo thứ tự kể.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubProgressSummary {
    pub draft_done: i64,
    pub edited: i64,
    pub published: i64,
    pub backlog: Vec<ChapterId>,
    pub pending_updates: Vec<ChapterId>,
    pub unbound_publications: Vec<Uuid>,
}

/// Tạo đích; `op_id` là ID đích.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetCreateReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub name: String,
}
/// ID đích, bằng `op_id`.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetCreateRes {
    pub target_id: Uuid,
}

/// Đổi tên đích, giữ ID.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetRenameReq {
    pub op_id: OpId,
    pub target_id: Uuid,
    pub name: String,
}
/// Đã đổi tên.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetRenameRes {}

/// Truyện cần đọc đích mặc định.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetDefaultGetReq {
    pub story_id: StoryId,
}
/// Đích mặc định, `null` khi Truyện chưa có đích.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetDefaultGetRes {
    pub target: Option<PubTarget>,
}

/// Chọn đích mặc định của Truyện chứa đích.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetDefaultSetReq {
    pub op_id: OpId,
    pub target_id: Uuid,
}
/// Đã đặt đích mặc định.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubTargetDefaultSetRes {}

/// Xác nhận sẵn sàng đăng ở một revision; `op_id` là ID mốc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubReadinessConfirmReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: String,
    pub target_id: Uuid,
    pub doc_id: DocId,
    pub revision_id: Uuid,
}
/// ID mốc sẵn sàng, bằng `op_id`.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubReadinessConfirmRes {
    pub progress_id: Uuid,
}

/// Thu hồi một mốc sẵn sàng.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubReadinessRevokeReq {
    pub op_id: OpId,
    pub progress_id: Uuid,
}
/// Đã thu hồi, lịch sử còn nguyên.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubReadinessRevokeRes {}

/// Ghi lần đăng; `op_id` là ID lần đăng, `revisions` rỗng là chưa gắn bản.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordAddReq {
    pub tz_offset_min: i32,
    pub op_id: OpId,
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: String,
    pub target_id: Uuid,
    pub revisions: Vec<PubRevision>,
    pub published_utc_ms: UtcMs,
    pub published_link: Option<String>,
}
/// ID lần đăng, bằng `op_id`.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordAddRes {
    pub publication_id: Uuid,
}

/// Gắn revision cho lần đăng chưa gắn bản.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordBindReq {
    pub op_id: OpId,
    pub publication_id: Uuid,
    pub revisions: Vec<PubRevision>,
}
/// Đã gắn bản.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordBindRes {}

/// Ngày đăng mới. Độ lệch là số phút cộng vào UTC (UTC+07:00 là 420).
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordDate {
    pub published_utc_ms: UtcMs,
    pub tz_offset_min: i32,
}

/// Sửa một lần đăng. `date`, `revisions` trống là giữ nguyên; `published_link` luôn là giá trị mới,
/// trống là không có liên kết; `revisions` rỗng là chưa rõ bản.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordUpdateReq {
    pub op_id: OpId,
    pub publication_id: Uuid,
    #[ts(optional)]
    pub date: Option<PubRecordDate>,
    pub published_link: Option<String>,
    #[ts(optional)]
    pub revisions: Option<Vec<PubRevision>>,
}
/// Đã sửa.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordUpdateRes {}

/// Một lần đăng, hoặc cả lượt ghi nhiều Chương theo mã lượt.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
#[ts(export)]
pub enum PubRecordPick {
    Publication(Uuid),
    Batch(Uuid),
}

/// Bỏ lần ghi nhầm trong một nhánh.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordVoidReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub pick: PubRecordPick,
}
/// Đã bỏ, lịch sử còn nguyên.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordVoidRes {}

/// Trả lại lần đã bỏ trong một nhánh.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordRestoreReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub pick: PubRecordPick,
}
/// Đã trả lại.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordRestoreRes {}

/// Lần đăng của một Chương trong lượt ghi nhiều. `revisions` rỗng là chưa rõ bản.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordItem {
    pub chapter_id: ChapterId,
    pub revisions: Vec<PubRevision>,
    pub date: PubRecordDate,
}
/// Ghi lần đăng của nhiều Chương vào một đích; `op_id` là mã lượt.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordAddManyReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub language_tag: String,
    pub target_id: Uuid,
    pub items: Vec<PubRecordItem>,
    /// Bản cập nhật của các Chương **đã có** lần đăng ở đích. Vắng hoặc `false` là lượt đăng Chương mới.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_update: Option<bool>,
}
/// Chương vướng: đã có lần đăng ở đích, hoặc chưa có lần nào khi ghi bản cập nhật.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubBlockedChapter {
    pub chapter_id: ChapterId,
    pub title: String,
}
/// Đã ghi cả lượt, hoặc vướng và không ghi gì.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum PubRecordAddManyRes {
    Recorded { batch_id: Uuid },
    Blocked { chapters: Vec<PubBlockedChapter> },
}

/// Một Chương ở một đích.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordListReq {
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: String,
    pub target_id: Uuid,
}
/// Các lần đăng, mới nhất trước.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubRecordListRes {
    pub publications: Vec<PubRecord>,
}

/// Nhánh, ngôn ngữ và đích cần tổng hợp.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubProgressGetReq {
    pub context_id: ContextId,
    pub language_tag: String,
    pub target_id: Uuid,
}
/// Bản tổng hợp tiến độ.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PubProgressGetRes {
    pub summary: PubProgressSummary,
}

impl From<PublicationTarget> for PubTarget {
    fn from(target: PublicationTarget) -> Self {
        Self {
            target_id: target.target_id,
            name: target.name,
        }
    }
}

impl From<PublishedRevision> for PubRevision {
    fn from(revision: PublishedRevision) -> Self {
        Self {
            doc_id: revision.doc_id,
            revision_id: revision.revision_id,
        }
    }
}

impl From<Publication> for PubRecord {
    fn from(publication: Publication) -> Self {
        Self {
            publication_id: publication.publication_id,
            published_utc_ms: publication.published_utc_ms,
            recorded_utc_ms: publication.recorded_utc_ms,
            tz_offset_min: publication.tz_offset_min,
            published_link: publication.published_link,
            revisions: publication
                .revisions
                .map(|revisions| revisions.into_iter().map(Into::into).collect()),
            recorded_series: publication.number.series,
            recorded_chapter_no: publication.number.chapter_no,
            recorded_series_name: publication.number.series_name,
        }
    }
}

impl From<ProgressSummary> for PubProgressSummary {
    fn from(summary: ProgressSummary) -> Self {
        Self {
            draft_done: summary.draft_done,
            edited: summary.edited,
            published: summary.published,
            backlog: summary.backlog,
            pending_updates: summary.pending_updates,
            unbound_publications: summary.unbound_publications,
        }
    }
}

fn published_revisions(revisions: Vec<PubRevision>) -> Vec<PublishedRevision> {
    revisions
        .into_iter()
        .map(|revision| PublishedRevision {
            doc_id: revision.doc_id,
            revision_id: revision.revision_id,
        })
        .collect()
}

/// Tạo đích cho Truyện, đích đầu tiên làm mặc định. Lỗi theo `create_target`.
pub fn pub_target_create(
    vault: &Vault,
    req: PubTargetCreateReq,
    now: UtcMs,
) -> Result<PubTargetCreateRes, AppError> {
    let target_id = super::create_target(vault, req.op_id, req.story_id, &req.name, now)?;
    Ok(PubTargetCreateRes { target_id })
}

/// Đổi tên đích. Lỗi theo `rename_target`.
pub fn pub_target_rename(
    vault: &Vault,
    req: PubTargetRenameReq,
) -> Result<PubTargetRenameRes, AppError> {
    super::rename_target(vault, req.target_id, &req.name)?;
    Ok(PubTargetRenameRes {})
}

/// Đọc đích mặc định. Truyện lạ hoặc chưa có đích trả `null`.
pub fn pub_target_default_get(
    vault: &Vault,
    req: PubTargetDefaultGetReq,
) -> Result<PubTargetDefaultGetRes, AppError> {
    let target = super::default_target(vault, req.story_id)?.map(Into::into);
    Ok(PubTargetDefaultGetRes { target })
}

/// Đặt đích mặc định. Lỗi theo `set_default_target`.
pub fn pub_target_default_set(
    vault: &Vault,
    req: PubTargetDefaultSetReq,
) -> Result<PubTargetDefaultSetRes, AppError> {
    super::set_default_target(vault, req.target_id)?;
    Ok(PubTargetDefaultSetRes {})
}

/// Xác nhận sẵn sàng đăng. Lỗi theo `confirm_readiness`.
pub fn pub_readiness_confirm(
    vault: &Vault,
    req: PubReadinessConfirmReq,
    now: UtcMs,
) -> Result<PubReadinessConfirmRes, AppError> {
    let progress_id = super::confirm_readiness(
        vault,
        req.op_id,
        PublicationScope {
            context_id: req.context_id,
            chapter_id: req.chapter_id,
            language_tag: &req.language_tag,
            target_id: req.target_id,
        },
        PublishedRevision {
            doc_id: req.doc_id,
            revision_id: req.revision_id,
        },
        now,
    )?;
    Ok(PubReadinessConfirmRes { progress_id })
}

/// Thu hồi mốc sẵn sàng. Lỗi theo `revoke_readiness`, kể cả khi gọi lại.
pub fn pub_readiness_revoke(
    vault: &Vault,
    req: PubReadinessRevokeReq,
    now: UtcMs,
) -> Result<PubReadinessRevokeRes, AppError> {
    super::revoke_readiness(vault, req.progress_id, now)?;
    Ok(PubReadinessRevokeRes {})
}

/// Ghi lần đăng với ngày và liên kết do tác giả nhập. Lỗi theo `record_publication`.
pub fn pub_record_add(
    vault: &Vault,
    req: PubRecordAddReq,
    now: UtcMs,
) -> Result<PubRecordAddRes, AppError> {
    let publication_id = super::record_publication(
        vault,
        req.op_id,
        &NewPublication {
            scope: PublicationScope {
                context_id: req.context_id,
                chapter_id: req.chapter_id,
                language_tag: &req.language_tag,
                target_id: req.target_id,
            },
            revisions: &published_revisions(req.revisions),
            published_utc_ms: req.published_utc_ms,
            tz_offset_min: req.tz_offset_min,
            published_link: req.published_link.as_deref(),
        },
        now,
    )?;
    Ok(PubRecordAddRes { publication_id })
}

/// Gắn bản cho lần đăng. Lỗi theo `bind_publication`, kể cả khi gọi lại.
pub fn pub_record_bind(
    vault: &Vault,
    req: PubRecordBindReq,
    now: UtcMs,
) -> Result<PubRecordBindRes, AppError> {
    super::bind_publication(
        vault,
        req.publication_id,
        &published_revisions(req.revisions),
        now,
    )?;
    Ok(PubRecordBindRes {})
}

impl From<PubRecordPick> for PublicationPick {
    fn from(pick: PubRecordPick) -> Self {
        match pick {
            PubRecordPick::Publication(id) => Self::Publication(id),
            PubRecordPick::Batch(id) => Self::Batch(id),
        }
    }
}

/// Sửa ngày, liên kết, bản của một lần đăng. Lỗi theo `update_publication`.
pub fn pub_record_update(
    vault: &Vault,
    req: PubRecordUpdateReq,
    now: UtcMs,
) -> Result<PubRecordUpdateRes, AppError> {
    let revisions = req.revisions.map(published_revisions);
    super::update_publication(
        vault,
        req.publication_id,
        &PublicationEdit {
            published: req
                .date
                .map(|date| (date.published_utc_ms, date.tz_offset_min)),
            published_link: req.published_link.as_deref(),
            revisions: revisions.as_deref(),
        },
        now,
    )?;
    Ok(PubRecordUpdateRes {})
}

/// Bỏ lần ghi nhầm hoặc cả lượt. Lỗi theo `void_publications`.
pub fn pub_record_void(
    vault: &Vault,
    req: PubRecordVoidReq,
    now: UtcMs,
) -> Result<PubRecordVoidRes, AppError> {
    super::void_publications(vault, req.context_id, req.pick.into(), now)?;
    Ok(PubRecordVoidRes {})
}

/// Trả lại lần đã bỏ hoặc cả lượt. Lỗi theo `restore_publications`.
pub fn pub_record_restore(
    vault: &Vault,
    req: PubRecordRestoreReq,
    now: UtcMs,
) -> Result<PubRecordRestoreRes, AppError> {
    super::restore_publications(vault, req.context_id, req.pick.into(), now)?;
    Ok(PubRecordRestoreRes {})
}

/// Ghi lần đăng của nhiều Chương. Lỗi theo `record_publications`.
pub fn pub_record_add_many(
    vault: &Vault,
    req: PubRecordAddManyReq,
    now: UtcMs,
) -> Result<PubRecordAddManyRes, AppError> {
    let rows: Vec<_> = req
        .items
        .into_iter()
        .map(|item| {
            (
                item.chapter_id,
                item.date,
                published_revisions(item.revisions),
            )
        })
        .collect();
    let items: Vec<_> = rows
        .iter()
        .map(|(chapter_id, date, revisions)| BatchPublication {
            chapter_id: *chapter_id,
            revisions,
            published_utc_ms: date.published_utc_ms,
            tz_offset_min: date.tz_offset_min,
        })
        .collect();
    let outcome = super::record_publications(
        vault,
        req.op_id,
        &PublicationBatch {
            context_id: req.context_id,
            language_tag: &req.language_tag,
            target_id: req.target_id,
            items: &items,
            is_update: req.is_update.unwrap_or_default(),
        },
        now,
    )?;
    Ok(match outcome {
        BatchOutcome::Recorded(batch_id) => PubRecordAddManyRes::Recorded { batch_id },
        BatchOutcome::Blocked(chapters) => PubRecordAddManyRes::Blocked {
            chapters: chapters
                .into_iter()
                .map(|chapter| PubBlockedChapter {
                    chapter_id: chapter.chapter_id,
                    title: chapter.title,
                })
                .collect(),
        },
    })
}

/// Đọc các lần đăng của một Chương, cả khi tính năng tắt. Lỗi theo `list_publications`.
pub fn pub_record_list(vault: &Vault, req: PubRecordListReq) -> Result<PubRecordListRes, AppError> {
    let publications = super::list_publications(
        vault,
        PublicationScope {
            context_id: req.context_id,
            chapter_id: req.chapter_id,
            language_tag: &req.language_tag,
            target_id: req.target_id,
        },
    )?
    .into_iter()
    .map(Into::into)
    .collect();
    Ok(PubRecordListRes { publications })
}

/// Đọc tiến độ ở một đích, cả khi tính năng tắt. Lỗi theo `summarize_progress`.
pub fn pub_progress_get(
    vault: &Vault,
    req: PubProgressGetReq,
) -> Result<PubProgressGetRes, AppError> {
    let summary =
        super::summarize_progress(vault, req.context_id, &req.language_tag, req.target_id)?.into();
    Ok(PubProgressGetRes { summary })
}
pub use super::snapshot::*;
