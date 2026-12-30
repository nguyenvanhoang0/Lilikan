use rusqlite::{Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::structure::Change;
use crate::common::{
    error::AppError,
    id::{ContextId, OpId, StoryId, VolumeId},
};

/// Thao tác được yêu cầu. Quyển rỗng vẫn xóa trực tiếp khi điểm nối không có mục để dời.
#[derive(Clone, Copy)]
pub enum VolumeLifecycleAction<'a> {
    Delete,
    Archive,
    UndoDelete {
        placements: &'a [PreviousVolumePlacement],
    },
    /// Quyển vừa rời Lưu trữ. `placements` là mục lượt cất đó đã dời và chưa bị dời tiếp.
    Restore {
        placements: &'a [PreviousVolumePlacement],
    },
}

/// Định danh Quyển, ngữ cảnh và lượt ghi đang chạy trong giao dịch N2.
pub struct VolumeLifecycleOperation<'a> {
    pub story_id: StoryId,
    pub volume_id: VolumeId,
    pub context_id: ContextId,
    pub op_id: OpId,
    pub action: VolumeLifecycleAction<'a>,
}

/// Mục đã dời do điểm nối trả lại để N2 ghi lịch sử cấu trúc.
pub struct VolumePlacement {
    pub object_id: Uuid,
    pub object_kind: &'static str,
}

/// Vị trí còn đủ điều kiện trả về Quyển, lấy từ lượt xóa gốc của N2.
pub struct PreviousVolumePlacement {
    pub object_id: Uuid,
    pub object_kind: String,
    pub(super) sort_key: Option<String>,
}

/// Phần sở hữu ghi vị trí của mình trong lượt xóa, Lưu trữ hoặc hoàn tác Quyển.
/// Lỗi từ bất kỳ điểm nối nào làm quay lui cả lượt.
pub trait VolumeLifecycleHook {
    /// Dời hoặc trả về Quyển các mục do phần này sở hữu. Trả ID đã đổi vị trí.
    fn apply(
        &self,
        tx: &Transaction<'_>,
        operation: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError>;

    /// Phần này còn giữ mục nào ở Quyển không, kể cả mục đang Lưu trữ. Chỉ hoàn tác dời nhóm
    /// hỏi, để không bỏ Quyển mới đã có cảnh dự kiến hay ý tưởng.
    fn holds_items(&self, _tx: &Transaction<'_>, _volume_id: VolumeId) -> Result<bool, AppError> {
        Ok(false)
    }
}

pub(super) fn move_placements(
    tx: &Transaction<'_>,
    operation: &VolumeLifecycleOperation<'_>,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<Vec<Change>, AppError> {
    let (from, to) = match operation.action {
        VolumeLifecycleAction::Delete | VolumeLifecycleAction::Archive => {
            (Some(operation.volume_id), None)
        }
        VolumeLifecycleAction::UndoDelete { .. } | VolumeLifecycleAction::Restore { .. } => {
            (None, Some(operation.volume_id))
        }
    };
    let mut after = json!({ "context_id": operation.context_id, "volume_id": to });
    if matches!(operation.action, VolumeLifecycleAction::Archive) {
        // Phân biệt với lượt cất cũ, vốn không biết mục nào đã dời tiếp. Lượt xóa giữ dạng không có khóa.
        after["moved_again"] = json!(false);
    }
    let mut changes = Vec::new();
    for hook in hooks {
        changes.extend(hook.apply(tx, operation)?.into_iter().map(|item| Change {
            object_id: item.object_id,
            kind: item.object_kind,
            before: Some(json!({ "context_id": operation.context_id, "volume_id": from })),
            after: Some(after.clone()),
            neighbors: None,
        }));
    }
    Ok(changes)
}

/// Ghi nhận mục đã dời tiếp trong cùng giao dịch ghi vị trí của phần sở hữu.
/// Vị trí trước–sau vẫn nằm trong lịch sử, kể cả khi mục trở lại Chưa phân bổ.
/// Lượt cất Quyển cũng nhận dấu này, kể cả lượt cất sinh ra từ hoàn tác khôi phục.
pub fn invalidate_volume_undo_placement(
    tx: &Transaction<'_>,
    context_id: ContextId,
    object_id: Uuid,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE structure_op_items SET after = json_set(after, '$.moved_again', json('true'))
         WHERE object_id = ?1 AND json_extract(after, '$.context_id') = ?2
           AND json_type(after, '$.volume_id') = 'null'
           AND json_extract(after, '$.moved_again') IS NOT TRUE
           AND op_id IN (
               SELECT op.op_id FROM structure_ops op JOIN archive_ops receipt USING (op_id)
               JOIN structure_op_items first ON first.op_id = op.op_id AND first.item_no = 0
               WHERE ((op.undo_of_op_id IS NULL
                       AND ((op.op_kind = 'group_move' AND receipt.op_kind = 'purge' AND first.object_kind = 'volume')
                         OR (op.op_kind = 'move' AND receipt.op_kind = 'restore' AND first.object_kind = 'doc')))
                    OR (op.op_kind = 'volume_archive' AND receipt.op_kind = 'archive'))
                 AND receipt.done_utc_ms IS NOT NULL
                 AND NOT EXISTS (SELECT 1 FROM structure_ops undo WHERE undo.undo_of_op_id = op.op_id)
           )",
        params![object_id.as_bytes(), context_id.0.to_string()],
    )?;
    Ok(())
}
