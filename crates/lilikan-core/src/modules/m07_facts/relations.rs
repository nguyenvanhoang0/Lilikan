//! Quan hệ có hiệu lực tại mốc và giá trị đổi theo mốc của quan hệ (phiếu P-M68).
use super::*;
use crate::common::UtcMs;
use crate::contracts::rel::v1::{Direction, RelationProvider};

/// Quan hệ phủ chắc chắn mốc tra, hoặc chưa xác định kèm lý do của biên.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationStatus {
    InEffect,
    Undetermined(&'static str),
}

/// Quan hệ tại mốc, nhìn từ hồ sơ được hỏi.
#[derive(Debug, PartialEq)]
pub struct RelationAt {
    pub relation_id: Uuid,
    pub type_id: Uuid,
    pub type_code: Option<String>,
    pub label: String,
    pub direction: Direction,
    pub other_id: Uuid,
    pub status: RelationStatus,
    /// Quá số lượng của loại tại mốc này. Mâu thuẫn giữa các giá trị nằm ở `value`.
    pub conflicting: bool,
    pub value: Status,
    pub state_ids: Vec<Uuid>,
}

type Rel<'a, 'db> = &'a dyn RelationProvider<Transaction<'db>>;
type Order<'a, 'db> = &'a dyn TimelineProvider<Transaction<'db>>;

#[allow(clippy::too_many_arguments)]
pub fn relations_at<'db>(
    _tx: &Transaction<'db>, _timeline: Order<'_, 'db>, _rel: Rel<'_, 'db>, _context_id: ContextId,
    _profile_id: Uuid, _unit: Bound, _phase: Phase, _type_id: Option<Uuid>,
) -> Result<Vec<RelationAt>, AppError> { Ok(vec![]) }
#[allow(clippy::too_many_arguments)]
pub fn record_relation_from<'db>(
    _tx: &Transaction<'db>, _timeline: Order<'_, 'db>, _rel: Rel<'_, 'db>, _context_id: ContextId,
    _relation_id: Uuid, _unit: Bound, _value: &str, _now: UtcMs,
) -> Result<Uuid, AppError> { Ok(Uuid::new_v4()) }
#[allow(clippy::too_many_arguments)]
pub fn record_relation_span<'db>(
    _tx: &Transaction<'db>, _timeline: Order<'_, 'db>, _rel: Rel<'_, 'db>, _context_id: ContextId,
    _relation_id: Uuid, _start: Bound, _end: Bound, _value: &str, _now: UtcMs,
) -> Result<Uuid, AppError> { Ok(Uuid::new_v4()) }
