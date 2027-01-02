//! Việc «Dời Chương làm đổi N mệnh đề» (P-E51 phần 2), mỗi nhánh một hàng gom mọi mệnh đề.
//!
//! M6 tính nhãn và quyết định mệnh đề nào ở trong việc. N2 chỉ cất nhãn như một khối JSON, so bằng
//! nhau hay không, và chép nhãn hiện tại thành nhãn lúc bỏ qua khi tác giả bấm Bỏ qua.
use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError, id::ContextId};

const KIND: &str = "prop_shift_impact";

/// Một mệnh đề có nhãn khác trước khi dời.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct ShiftedProposition {
    pub proposition_id: Uuid,
    /// Lượt đầu tiên có nhãn đổi, trống khi chỉ đổi ở bước gom các ngụ ý.
    pub turn_id: Option<Uuid>,
    /// Nhãn gốc, trước lượt dời đầu tiên.
    pub before: Value,
    /// Các lượt theo thứ tự kể lúc có nhãn gốc. Không phải nhãn: đổi thứ tự mà nhãn như cũ thì im.
    pub order: Vec<Uuid>,
    pub now: Value,
    /// Nhãn lúc tác giả bỏ qua, trống khi chưa bỏ qua lần nào.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dismissed: Option<Value>,
}

#[derive(Default, Serialize, Deserialize)]
struct Payload {
    propositions: Vec<ShiftedProposition>,
}

fn key(context: ContextId) -> String {
    format!("prop_shift:{}", context.0)
}

/// Các mệnh đề của việc đang mở hay đã bỏ qua, trống khi chưa có việc hoặc việc đã xong.
pub(crate) fn shifted_propositions(
    tx: &Transaction<'_>,
    context: ContextId,
) -> Result<Vec<ShiftedProposition>, AppError> {
    let payload = tx
        .prepare_cached(
            "SELECT payload FROM review_queue
             WHERE source_part='m06_prop' AND dedupe_key=?1 AND state IN ('open','dismissed')",
        )?
        .query_row([key(context)], |r| r.get::<_, String>(0))
        .optional()?;
    payload.map_or(Ok(vec![]), |text| {
        serde_json::from_str::<Payload>(&text)
            .map(|payload| payload.propositions)
            .map_err(|e| AppError::new("db.integrity").with_detail(e.to_string()))
    })
}

/// Ghi danh sách mới. Rỗng thì việc đóng, lần sau mở lại như việc mới. Việc đã bỏ qua chỉ mở lại khi
/// có mệnh đề mang nhãn khác lúc bỏ qua. Danh sách như cũ thì không ghi.
pub(crate) fn save_shifted_propositions(
    tx: &Transaction<'_>,
    scope: Uuid,
    context: ContextId,
    propositions: Vec<ShiftedProposition>,
    now: UtcMs,
) -> Result<(), AppError> {
    let key = key(context);
    let Some(first) = propositions.first().map(|p| p.proposition_id) else {
        tx.prepare_cached(
            "UPDATE review_queue SET state='done', closed_by='app', resolved_utc_ms=?2
             WHERE source_part='m06_prop' AND dedupe_key=?1 AND state IN ('open','dismissed')",
        )?
        .execute(params![key, now])?;
        return Ok(());
    };
    let reopen = propositions
        .iter()
        .any(|p| p.dismissed.as_ref() != Some(&p.now));
    let payload = serde_json::to_string(&Payload { propositions })
        .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))?;
    tx.prepare_cached(
        "INSERT INTO review_queue(item_id, scope_id, context_id, source_part, item_kind,
                                  dedupe_key, target_id, target_kind, payload, created_utc_ms)
         VALUES(?1, ?2, ?3, 'm06_prop', ?4, ?5, ?6, 'prop_proposition', ?7, ?8)
         ON CONFLICT(source_part,dedupe_key) DO UPDATE
         SET payload=excluded.payload, target_id=excluded.target_id,
             state=iif(state='dismissed' AND NOT ?9,state,'open'),
             resolved_utc_ms=iif(state='dismissed' AND NOT ?9,resolved_utc_ms,NULL),
             closed_by=iif(state='dismissed' AND NOT ?9,closed_by,NULL),
             created_utc_ms=iif(state='open' OR (state='dismissed' AND NOT ?9),
                                created_utc_ms,excluded.created_utc_ms)
         WHERE payload IS NOT excluded.payload OR state NOT IN ('open','dismissed')",
    )?
    .execute(params![
        Uuid::new_v4().as_bytes(),
        scope.as_bytes(),
        context.to_bytes(),
        KIND,
        key,
        first.as_bytes(),
        payload,
        now,
        reopen,
    ])?;
    Ok(())
}

/// Tác giả vừa bấm Bỏ qua: nhãn hiện tại thành nhãn lúc bỏ qua. Loại việc khác giữ nguyên.
pub(in crate::foundation::n2_library) fn remember_dismissed_labels(
    tx: &Transaction<'_>,
    item: Uuid,
) -> Result<Option<Value>, AppError> {
    let payload = tx
        .query_row(
            "SELECT payload FROM review_queue WHERE item_id=?1 AND item_kind=?2",
            params![item.as_bytes(), KIND],
            |r| r.get::<_, String>(0),
        )
        .optional()?;
    let Some(text) = payload else {
        return Ok(None);
    };
    let bad = |e: serde_json::Error| AppError::new("db.integrity").with_detail(e.to_string());
    let mut payload: Payload = serde_json::from_str(&text).map_err(bad)?;
    for shifted in &mut payload.propositions {
        shifted.dismissed = Some(shifted.now.clone());
    }
    let value = serde_json::to_value(&payload).map_err(bad)?;
    tx.execute(
        "UPDATE review_queue SET payload=?2 WHERE item_id=?1",
        params![item.as_bytes(), value.to_string()],
    )?;
    Ok(Some(value))
}
