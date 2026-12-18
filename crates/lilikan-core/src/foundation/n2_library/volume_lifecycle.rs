use rusqlite::Transaction;
use serde_json::json;
use uuid::Uuid;

use super::structure::Change;
use crate::common::{
    error::AppError,
    id::{ContextId, OpId, StoryId, VolumeId},
};

/// Thao tác N2 đã xác định trước khi gọi phần sở hữu vị trí.
#[derive(Clone, Copy)]
pub enum VolumeLifecycleAction {
    Delete,
    Archive,
}

/// Định danh Quyển, ngữ cảnh và lượt ghi đang chạy trong giao dịch N2.
pub struct VolumeLifecycleOperation {
    pub story_id: StoryId,
    pub volume_id: VolumeId,
    pub context_id: ContextId,
    pub op_id: OpId,
    pub action: VolumeLifecycleAction,
}

/// Mục đã dời do điểm nối trả lại để N2 ghi lịch sử cấu trúc.
pub struct VolumePlacement {
    pub object_id: Uuid,
    pub object_kind: &'static str,
}

/// Phần sở hữu ghi vị trí của mình trước khi N2 lưu trữ hoặc xóa Quyển.
/// Lỗi từ bất kỳ điểm nối nào làm quay lui cả lượt.
pub trait VolumeLifecycleHook {
    /// Đưa các mục về Truyện và trả các ID đã dời trong giao dịch được truyền.
    fn apply(
        &self,
        tx: &Transaction<'_>,
        operation: &VolumeLifecycleOperation,
    ) -> Result<Vec<VolumePlacement>, AppError>;
}

pub(super) fn move_placements(
    tx: &Transaction<'_>,
    operation: &VolumeLifecycleOperation,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<Vec<Change>, AppError> {
    let mut changes = Vec::new();
    for hook in hooks {
        changes.extend(hook.apply(tx, operation)?.into_iter().map(|item| Change {
            object_id: item.object_id,
            kind: item.object_kind,
            before: Some(
                json!({ "context_id": operation.context_id, "volume_id": operation.volume_id }),
            ),
            after: Some(json!({ "context_id": operation.context_id, "volume_id": null })),
            neighbors: None,
        }));
    }
    Ok(changes)
}
