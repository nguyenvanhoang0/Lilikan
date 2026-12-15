//! N2 sở hữu việc Cần xử lý và giữ khóa chống trùng cho phần gửi.

use rusqlite::{Transaction, params};
use serde_json::json;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError};

/// Việc Cần xử lý của giá trị `ref`, kèm các đích mà M2 xác nhận còn được trỏ tới.
pub(crate) struct WikiRefReview<'a> {
    pub scope_id: Uuid,
    pub owner_id: Uuid,
    pub attribute_id: Uuid,
    pub purged_profile_id: Uuid,
    pub referenced_profiles: &'a [Uuid],
}

/// Ghi một việc cho mỗi giá trị trong giao dịch của M2.
/// Giữ ID việc và chỉ mở lại khi stub được ghi trước đó đã hết được tham chiếu.
pub(crate) fn enqueue_wiki_ref_review(
    tx: &Transaction<'_>,
    item: &WikiRefReview<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    let payload =
        json!({"attribute_id": item.attribute_id, "purged_profile_id": item.purged_profile_id});
    tx.execute(
        "INSERT INTO review_queue
             (item_id, scope_id, source_part, item_kind, dedupe_key, target_id, target_kind,
              payload, created_utc_ms)
         VALUES (?1, ?2, 'm02_wiki', 'wiki_ref_purged', ?3, ?4, 'wiki_profile', ?5, ?6)
         ON CONFLICT (source_part, dedupe_key) DO UPDATE
         SET payload = excluded.payload, state = 'open', resolved_utc_ms = NULL
         WHERE review_queue.item_kind = excluded.item_kind
           AND json_extract(review_queue.payload, '$.purged_profile_id')
               IS NOT json_extract(excluded.payload, '$.purged_profile_id')
           AND NOT EXISTS (
             SELECT 1 FROM json_each(?7) AS ref
             WHERE ref.value = json_extract(review_queue.payload, '$.purged_profile_id')
           )",
        params![
            Uuid::new_v4().as_bytes(),
            item.scope_id.as_bytes(),
            format!("ref:{}", item.attribute_id),
            item.owner_id.as_bytes(),
            payload.to_string(),
            now,
            json!(item.referenced_profiles).to_string(),
        ],
    )?;
    Ok(())
}
