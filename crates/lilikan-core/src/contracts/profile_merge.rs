//! Mỗi chủ ghi phần của mình trong cùng giao dịch gộp của Wiki.
use crate::common::{UtcMs, error::AppError, id::OpId};
use rusqlite::Transaction;
use serde_json::Value;
use uuid::Uuid;

/// Cả hai chiều dùng ID của lượt gộp gốc.
pub struct ProfileMerge {
    pub op_id: OpId,
    pub scope_id: Uuid,
    pub source: Uuid,
    pub destination: Uuid,
    pub now: UtcMs,
}
/// Nhật ký riêng, null khi không cần hoàn tác hàng nào.
pub struct MergePart {
    pub log: Value,
    pub needs_review: Vec<Uuid>,
}
/// Lỗi từ bất kỳ phần nào hủy toàn bộ giao dịch.
pub trait ProfileMergeHook {
    /// Mã chủ ghi trong danh mục.
    fn part(&self) -> &'static str;
    /// Chuyển hàng và trả ảnh cần kiểm trước khi hoàn tác.
    fn merge(&self, tx: &Transaction<'_>, op: &ProfileMerge) -> Result<MergePart, AppError>;
    /// Trả conflict.state nếu ảnh sau gộp không còn khớp.
    fn undo(&self, tx: &Transaction<'_>, op: &ProfileMerge, log: &Value) -> Result<(), AppError>;
}
