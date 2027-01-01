//! Hợp đồng IPC của nơi dùng. Ca dùng M1 kiểm quyền ghi và xử lý gửi lại.
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId},
    },
    contracts::timeline::v1::TimelineProvider,
    foundation::n1_vault::storage::{DbFile, Vault},
    modules::m01_idea::{self as idea, IdeaUseTargetState},
};
use rusqlite::Transaction;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Một nơi dùng đang gắn, kèm tên và chỗ mở.
#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseItem {
    /// ID lượt dùng.
    pub use_id: Uuid,
    /// ID đích. Lượt gắn vào Doc chính của một Chương trả về Chương đó.
    pub target_id: Uuid,
    /// Mã loại đích: chapter, doc hoặc tl_scene.
    pub target_kind: String,
    /// Mã trạng thái dùng.
    pub use_code: String,
    /// Tình trạng hiện tại của đích.
    pub target_state: IdeaUseTargetState,
    /// Tên đích, trống khi không đọc được.
    pub target_title: Option<String>,
    /// Số Chương theo thứ tự kể, trống khi Chương không đánh số hoặc không còn trong mạch kể.
    pub chapter_no: Option<i64>,
    /// Truyện chứa đích, trống khi đích thuộc Thư viện.
    pub story_id: Option<StoryId>,
    /// Tên Truyện chứa đích.
    pub story_title: Option<String>,
    /// Ngữ cảnh đã lưu ở lượt dùng.
    pub context_id: ContextId,
    /// Doc để mở Soạn thảo, trống khi đích không mở được.
    pub open_doc_id: Option<DocId>,
    /// Lúc gắn theo mili giây UTC.
    pub created_utc_ms: UtcMs,
}

/// Yêu cầu liệt kê nơi dùng của một ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseListReq {
    /// ID ý tưởng.
    pub idea_id: Uuid,
}

/// Nơi dùng đang gắn, xếp theo lúc gắn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseListRes {
    /// Các nơi dùng.
    pub uses: Vec<IdeaUseItem>,
}

/// Liệt kê nơi dùng đang gắn trong một ảnh chụp, không ghi kho. Ý lạ trả `notfound.object`.
/// Timeline tắt hoặc cảnh đã xóa thì tên cảnh trống, lượt dùng vẫn có.
pub fn idea_use_list(
    vault: &Vault,
    timeline: &impl for<'tx> TimelineProvider<Transaction<'tx>>,
    req: IdeaUseListReq,
) -> Result<IdeaUseListRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        Ok(IdeaUseListRes {
            uses: idea::use_targets::read_linked(tx, timeline, req.idea_id)?,
        })
    })
}

/// Yêu cầu gắn ý vào bản thảo, Chương hoặc cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseAttachReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// ID đích.
    pub target_id: Uuid,
}

/// Kết quả gắn nơi dùng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseAttachRes {
    /// Lượt vừa tạo, hoặc lượt đang gắn sẵn ở đích.
    pub use_id: Uuid,
    /// Lượt do chính `op_id` này tạo, kể cả khi gửi lại.
    pub created: bool,
}

/// Gắn dưới dạng Tham khảo. Giữ nguyên lỗi từ M1.
pub fn idea_use_attach(
    vault: &Vault,
    req: IdeaUseAttachReq,
    now: UtcMs,
) -> Result<IdeaUseAttachRes, AppError> {
    let use_id = idea::attach_idea_use(vault, req.op_id, req.idea_id, req.target_id, now)?;
    Ok(IdeaUseAttachRes {
        use_id,
        // Lõi lấy `op_id` làm ID lượt mới, nên lượt gửi lại vẫn phân biệt được với đích gắn sẵn.
        created: use_id == req.op_id.0,
    })
}

/// Yêu cầu đổi trạng thái một nơi dùng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lượt dùng.
    pub use_id: Uuid,
    /// Mã trạng thái dùng.
    pub use_code: String,
}

/// Kết quả đổi trạng thái một nơi dùng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseSetRes {}

/// Đổi trạng thái một nơi dùng. Giữ nguyên lỗi từ M1.
pub fn idea_use_set(
    vault: &Vault,
    req: IdeaUseSetReq,
    now: UtcMs,
) -> Result<IdeaUseSetRes, AppError> {
    idea::set_idea_use_code(vault, req.op_id, req.use_id, &req.use_code, now)?;
    Ok(IdeaUseSetRes {})
}

/// Yêu cầu gỡ một nơi dùng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseDetachReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lượt dùng.
    pub use_id: Uuid,
}

/// Kết quả gỡ một nơi dùng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseDetachRes {}

/// Gỡ một nơi dùng, lấy lại được bằng `idea_use_restore`. Giữ nguyên lỗi từ M1.
pub fn idea_use_detach(
    vault: &Vault,
    req: IdeaUseDetachReq,
    now: UtcMs,
) -> Result<IdeaUseDetachRes, AppError> {
    idea::detach_idea_use(vault, req.op_id, req.use_id, now)?;
    Ok(IdeaUseDetachRes {})
}

/// Yêu cầu lấy lại nơi dùng đã gỡ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lượt dùng.
    pub use_id: Uuid,
}

/// Kết quả lấy lại nơi dùng đã gỡ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUseRestoreRes {}

/// Lấy lại nơi dùng đã gỡ. Đích đã được gắn lại trả `conflict.state`.
pub fn idea_use_restore(
    vault: &Vault,
    req: IdeaUseRestoreReq,
    now: UtcMs,
) -> Result<IdeaUseRestoreRes, AppError> {
    idea::restore_idea_use(vault, req.op_id, req.use_id, now)?;
    Ok(IdeaUseRestoreRes {})
}
