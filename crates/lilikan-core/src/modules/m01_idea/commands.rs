//! Hợp đồng IPC của Ý tưởng. Ca dùng M1 kiểm quyền ghi và xử lý gửi lại.
use super::{CreateIdea, EditIdea, ideas, link_target::ListTarget, uses};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    contracts::timeline::v1::TimelineProvider,
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n3_editor::anchor::AnchorSaveHook,
    },
};
use rusqlite::Transaction;
use serde::{Deserialize, Serialize};

use ts_rs::TS;
use uuid::Uuid;

mod use_links;
pub use use_links::*;
mod review;
pub use review::*;
mod scene_counts;
pub use scene_counts::*;
mod sharing;
pub use sharing::*;
mod new_draft;
pub use new_draft::*;

/// Thẻ của một phạm vi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTag {
    /// Định danh.
    pub id: Uuid,
    /// Tên thẻ.
    pub name: String,
}

impl From<super::Tag> for IdeaTag {
    fn from(tag: super::Tag) -> Self {
        Self {
            id: tag.id,
            name: tag.name,
        }
    }
}
/// Chi tiết ý để sửa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaDetail {
    /// Định danh.
    pub id: Uuid,
    /// Phạm vi Thư viện hoặc Truyện.
    pub scope_id: Uuid,
    /// Tiêu đề lưu trong kho.
    pub title: String,
    /// Nội dung ý.
    pub body: String,
    /// Mốc nội dung, có thể thiếu với ý cũ không có Doc.
    pub revision_id: Option<Uuid>,
    /// Mã vòng đời.
    pub lifecycle_code: String,
    /// Chọn trạng thái Lưu trữ.
    pub archived: bool,
}

impl From<super::Idea> for IdeaDetail {
    fn from(idea: super::Idea) -> Self {
        Self {
            id: idea.id,
            scope_id: idea.scope_id,
            title: idea.title,
            body: idea.body,
            revision_id: idea.revision_id,
            lifecycle_code: idea.lifecycle_code,
            archived: idea.archived,
        }
    }
}

/// Số đích còn liên kết.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseSummary {
    /// Số đích tham khảo.
    pub reference: i64,
    /// Số đích dự kiến.
    pub planned: i64,
    /// Số đích đã dùng.
    pub used: i64,
}

/// Khóa trang khi nhiều ý trùng thời điểm sửa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaCursor {
    /// Thời điểm sửa theo mili giây UTC.
    pub updated_utc_ms: UtcMs,
    /// Định danh.
    pub id: Uuid,
}

/// Nguồn ý trong danh sách.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum IdeaSource {
    /// Thuộc phạm vi.
    Owned,
    /// Được dùng chung.
    Shared,
}
/// Một dòng danh sách.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaSummary {
    /// Phạm vi sở hữu, kể cả ý Dùng chung.
    pub scope_id: Uuid,
    /// Tên Truyện, trống với Thư viện.
    pub story_title: Option<String>,
    /// Vòng đời của ý.
    pub lifecycle_code: String,
    /// Thẻ đã gắn.
    pub tags: Vec<IdeaTag>,
    /// Lượt dùng theo loại.
    pub use_summary: IdeaUseSummary,
    /// Đầu nội dung theo cụm tự vị.
    pub excerpt: String,

    /// Định danh.
    pub id: Uuid,
    /// Tên hiển thị trong danh sách.
    pub display_title: String,
    /// Nguồn trong phạm vi đang đọc.
    pub source: IdeaSource,
    /// Thời điểm sửa theo mili giây UTC.
    pub updated_utc_ms: UtcMs,
    /// Khi lọc theo Chương: tên cảnh đưa ý vào danh sách. Trống khi ý gắn thẳng vào Chương.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub via_scene_title: Option<String>,
}

/// Yêu cầu ghi nhanh ý tưởng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaCreateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Phạm vi Thư viện hoặc Truyện.
    pub scope_id: Uuid,
    /// Tiêu đề lưu trong kho.
    #[ts(optional)]
    pub title: Option<String>,
    /// Nội dung ý.
    pub body: String,
}

/// Kết quả ghi nhanh ý tưởng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaCreateRes {
    /// ID ý tưởng.
    pub idea_id: Uuid,
}

/// Ghi nhanh ý tưởng. Giữ nguyên lỗi từ M1.
pub fn idea_create(
    vault: &Vault,
    req: IdeaCreateReq,
    now: UtcMs,
) -> Result<IdeaCreateRes, AppError> {
    let idea_id = super::create_idea(
        vault,
        CreateIdea {
            op_id: req.op_id,
            scope_id: req.scope_id,
            title: req.title.as_deref(),
            body: &req.body,
        },
        now,
    )?;
    Ok(IdeaCreateRes { idea_id })
}

/// Yêu cầu sửa ý theo mốc và tiêu đề đã đọc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Mốc nội dung đã đọc.
    pub expected_rev: Uuid,
    /// Tiêu đề đã đọc, giữ nguyên khoảng trắng.
    pub expected_title: String,
    /// Tiêu đề lưu trong kho.
    #[ts(optional)]
    pub title: Option<String>,
    /// Nội dung ý.
    pub body: String,
}

/// Kết quả sửa ý theo mốc và tiêu đề đã đọc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUpdateRes {
    /// Mốc nội dung, có thể thiếu với ý cũ không có Doc.
    pub revision_id: Uuid,
}

/// Sửa ý theo mốc và tiêu đề đã đọc. Giữ nguyên lỗi từ M1.
/// `hooks` là danh sách điểm nối neo đã đăng ký ở Soạn thảo.
pub fn idea_update(
    vault: &Vault,
    req: IdeaUpdateReq,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<IdeaUpdateRes, AppError> {
    let revision_id = super::edit_idea(
        vault,
        EditIdea {
            op_id: req.op_id,
            id: req.idea_id,
            expected_rev: req.expected_rev,
            expected_title: &req.expected_title,
            title: req.title.as_deref(),
            body: &req.body,
        },
        hooks,
        now,
    )?;
    Ok(IdeaUpdateRes { revision_id })
}

/// Yêu cầu đọc ý, thẻ và lượt dùng trong cùng một lượt đọc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaGetReq {
    /// ID ý tưởng.
    pub idea_id: Uuid,
}

/// Kết quả đọc ý, thẻ và lượt dùng trong cùng một lượt đọc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaGetRes {
    /// Ý và nội dung đã lưu.
    pub idea: IdeaDetail,
    /// Danh sách thẻ.
    pub tags: Vec<IdeaTag>,
    /// Số đích theo cách dùng.
    pub use_summary: IdeaUseSummary,
    /// Ý nguồn khi đây là bản sao.
    pub copied_from: Option<IdeaOrigin>,
    /// Các Truyện đang dùng chung ý này, trừ Truyện ở Lưu trữ.
    pub used_in: Vec<IdeaUsingStory>,
}

/// Đọc ý, thẻ và lượt dùng trong cùng một lượt đọc. Giữ nguyên lỗi từ M1.
pub fn idea_get(vault: &Vault, req: IdeaGetReq) -> Result<IdeaGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |conn| {
        let mut idea = ideas::read_record(conn, req.idea_id)?;
        let counts = uses::summarize_on(conn, req.idea_id)?;
        Ok(IdeaGetRes {
            tags: std::mem::take(&mut idea.tags)
                .into_iter()
                .map(Into::into)
                .collect(),
            idea: idea.into(),
            use_summary: IdeaUseSummary {
                reference: counts.reference,
                planned: counts.planned,
                used: counts.used,
            },
            copied_from: sharing::copied_from(conn, req.idea_id)?,
            used_in: sharing::used_in(conn, req.idea_id)?,
        })
    })
}

/// Yêu cầu liệt kê hoặc tìm ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaListReq {
    /// Phạm vi Thư viện hoặc Truyện.
    #[ts(optional)]
    pub scope_id: Option<Uuid>,
    /// Lọc vòng đời.
    #[ts(optional)]
    pub lifecycle_code: Option<String>,
    /// Chỉ lấy ý đang gắn vào Chương, Doc bản thảo hoặc cảnh này. Không hợp loại thì ra trống.
    /// Chương gồm cả Doc chính và các cảnh có phần văn đầu tiên ở đó.
    #[ts(optional)]
    pub target_id: Option<Uuid>,
    /// Lọc lượt dùng. Có đích thì xét trên đúng đích đó. `none` là chưa gắn vào đâu; `unused` là không
    /// có lượt Đã dùng nào ở đích hoặc Truyện đang lọc, ở Thư viện hay mọi nơi thì xét mọi lượt.
    #[ts(optional)]
    pub use_code: Option<String>,
    /// Tên thẻ có dấu, không dùng cùng ID.
    #[ts(optional)]
    pub tag_name: Option<String>,
    /// ID thẻ.
    #[ts(optional)]
    pub tag_id: Option<Uuid>,
    /// Chọn trạng thái Lưu trữ.
    pub archived: bool,
    /// Khóa cuối trang trước.
    #[ts(optional)]
    pub cursor: Option<IdeaCursor>,
    /// Số dòng tối đa, phải dương.
    pub limit: u32,
    /// Chữ tìm, bỏ trống để liệt kê. Ý phải có đủ mọi từ, tính trên cả tiêu đề, thẻ và thân; chữ trong
    /// `"…"` tìm nguyên cụm.
    #[ts(optional)]
    pub text: Option<String>,
}

/// Kết quả liệt kê hoặc tìm ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaListRes {
    /// Khóa sau dòng cuối nếu còn trang.
    pub next: Option<IdeaCursor>,
    /// Tổng sau lọc ở trang đầu.
    pub total: Option<u32>,
    /// Thư viện của kho ở trang đầu.
    pub library_id: Option<Uuid>,
    /// Tên thẻ gộp ở trang đầu.
    pub tag_names: Option<Vec<String>>,
    /// Có chữ tìm mà chỉ mục chưa kịp theo kho, nên trang này có thể thiếu ý vừa sửa.
    pub index_updating: bool,

    /// Trang kết quả.
    pub items: Vec<IdeaSummary>,
}

/// Liệt kê hoặc tìm ý trong một ảnh chụp. Giữ nguyên lỗi từ M1. Timeline tắt thì lọc theo Chương không
/// tính ý gắn qua cảnh.
pub fn idea_list(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: IdeaListReq,
) -> Result<IdeaListRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let Some(target_id) = req.target_id else {
            return ideas::read_page(vault, tx, &req, None);
        };
        let target = ListTarget::read(tx, timeline, target_id)?;
        let mut page = ideas::read_page(vault, tx, &req, Some(&target.ids))?;
        target.name_scenes(tx, timeline, &mut page.items)?;
        Ok(page)
    })
}

/// Yêu cầu đổi vòng đời ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaLifecycleSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Mã vòng đời.
    pub lifecycle_code: String,
}

/// Kết quả đổi vòng đời ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaLifecycleSetRes {}

/// Đổi vòng đời ý. Giữ nguyên lỗi từ M1.
pub fn idea_lifecycle_set(
    vault: &Vault,
    req: IdeaLifecycleSetReq,
    now: UtcMs,
) -> Result<IdeaLifecycleSetRes, AppError> {
    super::set_idea_lifecycle(vault, req.op_id, req.idea_id, &req.lifecycle_code, now)?;
    Ok(IdeaLifecycleSetRes {})
}

/// Yêu cầu lưu trữ ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Lý do thao tác.
    #[ts(optional)]
    pub reason: Option<String>,
}

/// Kết quả lưu trữ ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaArchiveRes {}

/// Lưu trữ ý. Giữ nguyên lỗi từ M1.
pub fn idea_archive(
    vault: &Vault,
    req: IdeaArchiveReq,
    now: UtcMs,
) -> Result<IdeaArchiveRes, AppError> {
    super::archive_idea(
        vault,
        &ArchiveOperation {
            op_id: req.op_id,
            root_object_id: req.idea_id,
            reason: req.reason.as_deref(),
            now,
        },
    )?;
    Ok(IdeaArchiveRes {})
}

/// Yêu cầu khôi phục ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Lý do thao tác.
    #[ts(optional)]
    pub reason: Option<String>,
}

/// Kết quả khôi phục ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaRestoreRes {}

/// Khôi phục ý. Giữ nguyên lỗi từ M1.
pub fn idea_restore(
    vault: &Vault,
    req: IdeaRestoreReq,
    now: UtcMs,
) -> Result<IdeaRestoreRes, AppError> {
    super::restore_idea(
        vault,
        &ArchiveOperation {
            op_id: req.op_id,
            root_object_id: req.idea_id,
            reason: req.reason.as_deref(),
            now,
        },
    )?;
    Ok(IdeaRestoreRes {})
}

/// Yêu cầu liệt kê thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagListReq {
    /// Phạm vi Thư viện hoặc Truyện.
    pub scope_id: Uuid,
}

/// Kết quả liệt kê thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagListRes {
    /// Danh sách thẻ.
    pub tags: Vec<IdeaTag>,
}

/// Liệt kê thẻ. Giữ nguyên lỗi từ M1.
pub fn idea_tag_list(vault: &Vault, req: IdeaTagListReq) -> Result<IdeaTagListRes, AppError> {
    Ok(IdeaTagListRes {
        tags: super::list_tags(vault, req.scope_id)?
            .into_iter()
            .map(Into::into)
            .collect(),
    })
}

/// Yêu cầu tạo thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagCreateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Phạm vi Thư viện hoặc Truyện.
    pub scope_id: Uuid,
    /// Tên thẻ.
    pub name: String,
}

/// Kết quả tạo thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagCreateRes {
    /// Thẻ vừa tạo hoặc đã có.
    pub tag: IdeaTag,
}

/// Tạo thẻ. Giữ nguyên lỗi từ M1.
pub fn idea_tag_create(vault: &Vault, req: IdeaTagCreateReq) -> Result<IdeaTagCreateRes, AppError> {
    Ok(IdeaTagCreateRes {
        tag: super::create_tag(vault, req.op_id, req.scope_id, &req.name)?.into(),
    })
}

/// Yêu cầu gắn hoặc gỡ thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagLinkReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// ID thẻ.
    pub tag_id: Uuid,
    /// Bật để gắn, tắt để gỡ.
    pub linked: bool,
}

/// Kết quả gắn hoặc gỡ thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagLinkRes {}

/// Gắn hoặc gỡ thẻ. Giữ nguyên lỗi từ M1.
pub fn idea_tag_link(
    vault: &Vault,
    req: IdeaTagLinkReq,
    now: UtcMs,
) -> Result<IdeaTagLinkRes, AppError> {
    super::link_tag(vault, req.op_id, req.idea_id, req.tag_id, req.linked, now)?;
    Ok(IdeaTagLinkRes {})
}

/// Yêu cầu đổi tên thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagRenameReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Phạm vi Thư viện hoặc Truyện của thẻ.
    pub scope_id: Uuid,
    /// ID thẻ.
    pub tag_id: Uuid,
    /// Tên mới.
    pub name: String,
}

/// Kết quả đổi tên thẻ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagRenameRes {
    /// Thẻ sau khi đổi tên.
    pub tag: IdeaTag,
}

/// Đổi tên thẻ ở mọi ý đang gắn. Trùng thẻ khác cùng phạm vi trả `conflict.state`.
pub fn idea_tag_rename(
    vault: &Vault,
    req: IdeaTagRenameReq,
    now: UtcMs,
) -> Result<IdeaTagRenameRes, AppError> {
    Ok(IdeaTagRenameRes {
        tag: super::rename_tag(vault, req.op_id, req.scope_id, req.tag_id, &req.name, now)?.into(),
    })
}

/// Yêu cầu bỏ thẻ khỏi phạm vi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Phạm vi Thư viện hoặc Truyện của thẻ.
    pub scope_id: Uuid,
    /// ID thẻ.
    pub tag_id: Uuid,
}

/// Kết quả bỏ thẻ khỏi phạm vi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaTagRemoveRes {}

/// Bỏ hẳn thẻ và mọi liên kết, không lấy lại được. Giữ nguyên lỗi từ M1.
pub fn idea_tag_remove(
    vault: &Vault,
    req: IdeaTagRemoveReq,
    now: UtcMs,
) -> Result<IdeaTagRemoveRes, AppError> {
    super::remove_tag(vault, req.op_id, req.scope_id, req.tag_id, now)?;
    Ok(IdeaTagRemoveRes {})
}
