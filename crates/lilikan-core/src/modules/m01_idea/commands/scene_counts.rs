//! Hợp đồng IPC của số ý để dành theo cảnh (P-K39).
use crate::{
    common::{error::AppError, id::ContextId},
    foundation::n1_vault::storage::{DbFile, Vault},
    modules::m01_idea::scene_counts::count_by_scene,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Yêu cầu đếm ý để dành theo cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaSceneCountsReq {
    /// Ngữ cảnh chứa các cảnh.
    pub context_id: ContextId,
    /// Chỉ hỏi các cảnh này; bỏ trống thì mọi cảnh đang có ý.
    #[ts(optional)]
    pub scene_ids: Option<Vec<Uuid>>,
}

/// Số ý để dành của một cảnh.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaSceneCount {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Số ý Tham khảo hoặc Dự định dùng, luôn dương.
    pub count: u32,
}

/// Số ý để dành theo cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaSceneCountsRes {
    /// Cảnh không có ý để dành thì vắng mặt.
    pub scenes: Vec<IdeaSceneCount>,
}

/// Đếm ý chưa Đã dùng ở từng cảnh, không ghi kho. Ý ở Lưu trữ, lượt đã gỡ và ý của Truyện khác không
/// tính. Ý tưởng tắt thì trống; ngữ cảnh lạ trả `notfound.object`, Truyện ở Lưu trữ trả `notfound.archived`.
pub fn idea_scene_counts(
    vault: &Vault,
    req: IdeaSceneCountsReq,
) -> Result<IdeaSceneCountsRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        Ok(IdeaSceneCountsRes {
            scenes: count_by_scene(tx, req.context_id, req.scene_ids.as_deref())?,
        })
    })
}
