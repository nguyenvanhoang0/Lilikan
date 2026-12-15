//! N2 sở hữu việc Cần xử lý và giữ khóa chống trùng cho phần gửi.

use rusqlite::{Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError};

/// Việc Cần xử lý gắn với một đối tượng trong phạm vi của nó.
pub(crate) struct ReviewItem<'a> {
    pub scope_id: Uuid,
    pub source_part: &'a str,
    pub item_kind: &'a str,
    pub dedupe_key: &'a str,
    pub target_id: Uuid,
    pub target_kind: &'a str,
    pub payload: &'a Value,
}

/// Ghi việc trong giao dịch của bên gọi; khóa đã có giữ nguyên hàng và trạng thái.
pub(crate) fn enqueue_review(
    tx: &Transaction<'_>,
    item: &ReviewItem<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO review_queue
             (item_id, scope_id, source_part, item_kind, dedupe_key, target_id, target_kind,
              payload, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT (source_part, dedupe_key) DO NOTHING",
        params![
            Uuid::new_v4().as_bytes(),
            item.scope_id.as_bytes(),
            item.source_part,
            item.item_kind,
            item.dedupe_key,
            item.target_id.as_bytes(),
            item.target_kind,
            item.payload.to_string(),
            now,
        ],
    )?;
    Ok(())
}
