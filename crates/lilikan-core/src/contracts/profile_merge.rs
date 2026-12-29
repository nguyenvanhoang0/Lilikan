//! Mỗi chủ ghi phần của mình trong cùng giao dịch gộp của Wiki.
use crate::common::{UtcMs, error::AppError, id::OpId};
use rusqlite::Transaction;
use serde::{Deserialize, Serialize};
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
/// Cặp trùng trong một ngữ cảnh sau khi M3 đổi đầu quan hệ.
pub struct RelationDuplicate {
    pub context: Uuid,
    pub archived: Uuid,
    pub kept: Uuid,
}

/// Loại của một mục cần tác giả xem lại sau khi gộp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewKind {
    Relation,
    Proposition,
    RankHolding,
    SkillLearned,
    /// Nhật ký cũ không còn chủ nào nhận ID, hoặc loại do bản sau ghi.
    /// Đọc được cả hai để một nhãn lạ không khóa hoàn tác.
    #[serde(other)]
    Unknown,
}

/// Không có `Ord`: danh sách xếp theo ID trong từng mô-đun, xếp theo loại trước sẽ đổi thứ tự.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewItem {
    pub kind: ReviewKind,
    pub id: Uuid,
}

/// Nhật ký riêng, null khi không cần hoàn tác hàng nào.
pub struct MergePart {
    pub log: Value,
    pub duplicates: Vec<RelationDuplicate>,
    pub needs_review: Vec<ReviewItem>,
}
/// Lỗi từ bất kỳ phần nào hủy toàn bộ giao dịch.
pub trait ProfileMergeHook {
    /// Mã chủ ghi trong danh mục.
    fn part(&self) -> &'static str;
    /// Chuyển hàng và trả ảnh cần kiểm trước khi hoàn tác.
    fn merge(&self, tx: &Transaction<'_>, op: &ProfileMerge) -> Result<MergePart, AppError>;
    /// Chạy sau mọi lượt chuyển đầu. Chủ ghi nối ảnh hoàn tác vào nhật ký riêng.
    /// Lỗi từ bước này cũng hủy cả giao dịch.
    fn merge_relations(
        &self,
        _tx: &Transaction<'_>,
        _op: &ProfileMerge,
        _pairs: &[RelationDuplicate],
        _log: &mut Value,
    ) -> Result<Vec<ReviewItem>, AppError> {
        Ok(vec![])
    }
    /// Loại của một ID trong nhật ký cũ, trống khi hàng không còn hoặc không thuộc bảng của mình.
    fn review_kind(
        &self,
        _tx: &Transaction<'_>,
        _id: Uuid,
    ) -> Result<Option<ReviewKind>, AppError> {
        Ok(None)
    }
    /// Trả conflict.state nếu ảnh sau gộp không còn khớp.
    fn undo(&self, tx: &Transaction<'_>, op: &ProfileMerge, log: &Value) -> Result<(), AppError>;
}
