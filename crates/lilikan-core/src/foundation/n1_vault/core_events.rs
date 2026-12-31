//! Nhật ký sự kiện bền và con trỏ bên nhận do N1 quản lý.

use std::num::NonZeroU32;

use rusqlite::{Error as SqlError, Transaction, params, types::Type};
use serde_json::Value;
use uuid::Uuid;

use super::catalog::EVENT_KINDS;
use super::object_registry::optional_uuid_at;
use super::storage::{DbFile, Vault};
use crate::common::{UtcMs, error::AppError};

/// Sự kiện cần ghi cùng thay đổi nghiệp vụ. Giá trị payload theo su_kien.schema.json.
pub struct NewCoreEvent<'a> {
    pub event_kind: &'a str,
    pub scope_id: Option<Uuid>,
    pub context_id: Option<Uuid>,
    pub object_id: Option<Uuid>,
    pub object_kind: Option<&'a str>,
    pub payload: Option<&'a Value>,
}

/// Sự kiện bền, đọc theo thứ tự `seq` tăng dần.
#[derive(Debug, PartialEq)]
pub struct CoreEvent {
    pub seq: i64,
    pub event_kind: String,
    pub scope_id: Option<Uuid>,
    pub context_id: Option<Uuid>,
    pub object_id: Option<Uuid>,
    pub object_kind: Option<String>,
    pub payload: Option<Value>,
    pub committed_utc_ms: UtcMs,
}

/// Một lô sự kiện kèm con trỏ đã dùng để đọc. Lô rỗng nếu bên nhận cần đối chiếu hoặc đang dừng.
#[derive(Debug, PartialEq)]
pub struct EventBatch {
    pub last_seq: i64,
    pub state: String,
    pub events: Vec<CoreEvent>,
}

/// Mốc sự kiện lấy cùng snapshot quét. Chỉ dùng để hoàn tất đối chiếu của kho đã đọc.
#[derive(Clone, Copy)]
pub struct EventSnapshot(i64);

/// Ghi sự kiện trong giao dịch nghiệp vụ và trả `seq`.
/// Mã lạ hoặc payload sai hợp đồng từ bên phát trả `internal.bug`.
pub fn append_core_event(
    tx: &Transaction<'_>,
    event: &NewCoreEvent<'_>,
    now: UtcMs,
) -> Result<i64, AppError> {
    if !EVENT_KINDS.contains(&event.event_kind) {
        return Err(AppError::new("internal.bug")
            .with_detail(format!("Unknown core event kind: {}", event.event_kind)));
    }
    if event
        .payload
        .is_some_and(|payload| !payload_matches_schema(payload))
    {
        return Err(AppError::new("internal.bug").with_detail("Invalid core event payload"));
    }
    Ok(tx.query_row(
        "INSERT INTO core_events
            (event_kind, scope_id, context_id, object_id, object_kind, payload, committed_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) RETURNING seq",
        params![
            event.event_kind,
            event.scope_id.as_ref().map(Uuid::as_bytes),
            event.context_id.as_ref().map(Uuid::as_bytes),
            event.object_id.as_ref().map(Uuid::as_bytes),
            event.object_kind,
            event.payload.map(Value::to_string),
            now
        ],
        |row| row.get(0),
    )?)
}

fn payload_matches_schema(payload: &Value) -> bool {
    let Some(fields) = payload.as_object() else {
        return false;
    };
    fields.iter().all(|(key, value)| match key.as_str() {
        "module" => value.is_string(),
        "level" => matches!(value.as_str(), Some("off" | "basic" | "adv")),
        "revision_id" | "op_id" | "job_id" => value.as_str().is_some_and(|text| {
            Uuid::parse_str(text).is_ok_and(|id| id.hyphenated().to_string() == text)
        }),
        "items" => value.is_array(),
        _ => true,
    })
}

/// Xác nhận đến `seq` đã xử lý. Gọi trong giao dịch ghi kết quả nếu cùng tệp kho.
/// Trả `conflict.state` khi con trỏ đã đổi, bên nhận cần đối chiếu hoặc mốc xác nhận sai.
/// Kiểm mốc cũ để một bên nhận chậm không ghi đè xác nhận mới.
pub fn advance_event_consumer(
    tx: &Transaction<'_>,
    consumer_key: &str,
    expected_last_seq: i64,
    seq: i64,
    now: UtcMs,
) -> Result<(), AppError> {
    let updated = tx.execute(
        "UPDATE event_consumers SET last_seq = ?3, updated_utc_ms = ?4
         WHERE consumer_key = ?1 AND last_seq = ?2 AND state = 'running'
           AND (?3 = last_seq OR (?3 > last_seq AND EXISTS (SELECT 1 FROM core_events WHERE seq = ?3)))",
        params![consumer_key, expected_last_seq, seq, now],
    )?;
    if updated == 0 {
        return Err(AppError::new("conflict.state").with_detail("Cannot advance event consumer"));
    }
    Ok(())
}

/// Hoàn tất đối chiếu ở mốc đã quét và chuyển bên nhận về chạy trong cùng giao dịch.
/// Với bên nhận mới, đăng ký từ mốc của lần dựng đầu. Trả `conflict.state` nếu
/// bên nhận đã chạy hoặc phần sự kiện cần đọc tiếp đã bị cắt.
pub fn complete_event_consumer_rebuild(
    tx: &Transaction<'_>,
    consumer_key: &str,
    snapshot: EventSnapshot,
    now: UtcMs,
) -> Result<(), AppError> {
    let EventSnapshot(seq) = snapshot;
    // Nếu mất phần đuôi sau snapshot trong khi quét, bên nhận cần đối chiếu lại
    // trước khi chuyển về chạy.
    if !retains_events_after(tx, seq)? {
        return Err(AppError::new("conflict.state")
            .with_detail("Core events after the rebuild snapshot are no longer available"));
    }
    let updated = tx.execute(
        "INSERT INTO event_consumers (consumer_key, last_seq, state, updated_utc_ms)
         VALUES (?1, ?2, 'running', ?3)
         ON CONFLICT (consumer_key) DO UPDATE
             SET last_seq = excluded.last_seq, state = excluded.state, updated_utc_ms = excluded.updated_utc_ms
             WHERE event_consumers.state = 'rebuild_needed'
               AND event_consumers.last_seq <= excluded.last_seq",
        params![consumer_key, seq, now],
    )?;
    if updated == 0 {
        return Err(AppError::new("conflict.state").with_detail("Cannot complete event rebuild"));
    }
    Ok(())
}

/// Lùi con trỏ của bên nhận đang chạy về `seq`, khi kết quả nó giữ ở tệp khác chỉ còn tới đó.
/// Chỉ N5 gọi: chỉ mục không cùng tệp với con trỏ nên mất điện có thể mất lô cuối mà con trỏ đã tiến
/// (P-G16 Phần 2). Trả false và không đổi gì khi sự kiện sau `seq` không còn đủ để đọc lại.
/// Trả `conflict.state` khi con trỏ đã đổi, bên nhận không đang chạy, hoặc `seq` không nằm trước con trỏ.
pub fn rewind_event_consumer(
    tx: &Transaction<'_>,
    consumer_key: &str,
    expected_last_seq: i64,
    seq: i64,
    now: UtcMs,
) -> Result<bool, AppError> {
    if !retains_events_after(tx, seq)? {
        return Ok(false);
    }
    let updated = tx.execute(
        "UPDATE event_consumers SET last_seq = ?3, updated_utc_ms = ?4
         WHERE consumer_key = ?1 AND last_seq = ?2 AND state = 'running' AND ?3 < last_seq",
        params![consumer_key, expected_last_seq, seq, now],
    )?;
    if updated == 0 {
        return Err(AppError::new("conflict.state").with_detail("Cannot rewind event consumer"));
    }
    Ok(true)
}

/// Mọi sự kiện đã cấp sau `seq` còn trong nhật ký. Luồng ghi cấp seq liên tục nên chỉ cần đếm.
fn retains_events_after(tx: &Transaction<'_>, seq: i64) -> Result<bool, AppError> {
    let retained: i64 = tx.query_row(
        "SELECT COUNT(*) FROM core_events WHERE seq > ?1",
        [seq],
        |row| row.get(0),
    )?;
    Ok(current_event_sequence(tx)? - seq == retained)
}

fn current_event_sequence(tx: &Transaction<'_>) -> Result<i64, AppError> {
    // sqlite_sequence giữ seq cao nhất đã cấp trong snapshot, kể cả khi dòng
    // tương ứng đã bị cắt khỏi core_events.
    Ok(tx.query_row(
        "SELECT COALESCE((SELECT seq FROM sqlite_sequence WHERE name = 'core_events'), 0)",
        [],
        |row| row.get(0),
    )?)
}

impl Vault {
    /// Đăng ký từ mốc hiện tại khi bên nhận đã có dữ liệu tương ứng.
    /// Giữ con trỏ nếu đã đăng ký. Khi cần quét cho lần dựng đầu, dùng
    /// `read_event_snapshot` và `complete_event_consumer_rebuild`. Lỗi ghi trả `db.*`.
    pub fn register_event_consumer(&self, consumer_key: &str, now: UtcMs) -> Result<(), AppError> {
        self.write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO event_consumers (consumer_key, last_seq, updated_utc_ms)
                 VALUES (?1, ?2, ?3) ON CONFLICT (consumer_key) DO NOTHING",
                params![consumer_key, current_event_sequence(tx)?, now],
            )?;
            Ok(())
        })
    }

    /// Quét dữ liệu nghiệp vụ trong snapshot đọc và lấy mốc của chính snapshot đó.
    /// Bên nhận áp dụng kết quả quét rồi chuyển mốc qua `complete_event_consumer_rebuild`.
    /// Lỗi quét được trả nguyên, lỗi SQLite trả `db.*`.
    pub fn read_event_snapshot<T>(
        &self,
        scan: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<(T, EventSnapshot), AppError> {
        self.read_transaction(DbFile::Workspace, |tx| {
            let seq = current_event_sequence(tx)?;
            let result = scan(tx)?;
            Ok((result, EventSnapshot(seq)))
        })
    }

    /// Đọc tối đa `limit` sự kiện sau `last_seq` mà không dịch con trỏ.
    /// Bên nhận chưa đăng ký trả `conflict.state`. Con trỏ và sự kiện lấy từ cùng lần đọc.
    pub fn read_core_events(
        &self,
        consumer_key: &str,
        limit: NonZeroU32,
    ) -> Result<EventBatch, AppError> {
        self.read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare(
                "SELECT c.last_seq, c.state, e.seq, e.event_kind, e.scope_id, e.context_id,
                        e.object_id, e.object_kind, e.payload, e.committed_utc_ms
                 FROM event_consumers c LEFT JOIN core_events e
                    ON c.state = 'running' AND e.seq > c.last_seq
                 WHERE c.consumer_key = ?1 ORDER BY e.seq LIMIT ?2",
            )?;
            let mut rows = stmt.query(params![consumer_key, limit.get()])?;
            let Some(first) = rows.next()? else {
                return Err(AppError::new("conflict.state").with_detail("Unknown event consumer"));
            };
            let mut batch = EventBatch {
                last_seq: first.get(0)?,
                state: first.get(1)?,
                events: Vec::new(),
            };
            let mut current = Some(first);
            while let Some(row) = current {
                if let Some(seq) = row.get(2)? {
                    let payload = row
                        .get::<_, Option<String>>(8)?
                        .map(|text| serde_json::from_str(&text))
                        .transpose()
                        .map_err(|error| {
                            SqlError::FromSqlConversionFailure(8, Type::Text, Box::new(error))
                        })?;
                    batch.events.push(CoreEvent {
                        seq,
                        event_kind: row.get(3)?,
                        scope_id: optional_uuid_at(row, 4)?,
                        context_id: optional_uuid_at(row, 5)?,
                        object_id: optional_uuid_at(row, 6)?,
                        object_kind: row.get(7)?,
                        payload,
                        committed_utc_ms: row.get(9)?,
                    });
                }
                current = rows.next()?;
            }
            Ok(batch)
        })
    }

    /// Cắt theo thời hạn trong tham_so_mac_dinh.toml. Cùng giao dịch, yêu cầu
    /// đối chiếu các bên nhận chưa qua mốc đã cắt. Trả số dòng xóa hoặc lỗi `db.*`.
    pub fn prune_core_events(&self, now: UtcMs) -> Result<usize, AppError> {
        let cutoff = now
            .checked_sub(event_retention_ms()?)
            .ok_or_else(|| AppError::new("internal.bug").with_detail("Invalid retention cutoff"))?;
        self.write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'rebuild_needed', updated_utc_ms = ?1
                 WHERE state <> 'rebuild_needed' AND last_seq <
                    (SELECT MAX(seq) FROM core_events WHERE committed_utc_ms < ?2)",
                params![now, cutoff],
            )?;
            Ok(tx.execute(
                "DELETE FROM core_events WHERE committed_utc_ms < ?1",
                [cutoff],
            )?)
        })
    }
}

fn event_retention_ms() -> Result<i64, AppError> {
    env!("LILIKAN_EVENT_RETENTION_MS").parse().map_err(|error| {
        AppError::new("internal.bug").with_detail(format!("Invalid core event retention: {error}"))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn event_payload_accepts_schema_examples_and_levels() {
        let schema: Value = serde_json::from_str(include_str!(
            "../../../../../docs/phat-trien/sqlite/json/su_kien.schema.json"
        ))
        .unwrap();
        for example in schema["examples"].as_array().unwrap() {
            assert!(payload_matches_schema(example));
        }
        for level in schema["properties"]["level"]["enum"].as_array().unwrap() {
            assert!(payload_matches_schema(
                &serde_json::json!({ "level": level })
            ));
        }
        assert!(payload_matches_schema(&serde_json::json!({
            "revision_id": "00000000-0000-0000-0000-000000000001",
            "op_id": "00000000-0000-0000-0000-000000000002",
            "job_id": "00000000-0000-0000-0000-000000000003",
            "items": [],
            "optional_field": null
        })));
    }

    #[test]
    fn event_kinds_and_retention_match_defaults() {
        let catalog: toml::Value = toml::from_str(include_str!(
            "../../../../../docs/phat-trien/sqlite/danh_muc_ma.toml"
        ))
        .unwrap();
        let kinds: BTreeSet<_> = catalog["event_kind"]
            .as_table()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(kinds, EVENT_KINDS.iter().copied().collect());
        let defaults: toml::Value = toml::from_str(include_str!(
            "../../../../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
        ))
        .unwrap();
        let days = defaults["su_kien"]["giu_su_kien_nen"]["gia_tri"]
            .as_integer()
            .unwrap();
        assert_eq!(event_retention_ms().unwrap(), days * 24 * 60 * 60 * 1000);
    }
}
