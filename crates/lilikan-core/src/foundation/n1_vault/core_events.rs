//! Nhật ký sự kiện bền và con trỏ bên nhận do N1 quản lý.

use std::num::NonZeroU32;

use rusqlite::{Error as SqlError, Transaction, params, types::Type};
use serde_json::Value;
use uuid::Uuid;

use super::object_registry::optional_uuid_at;
use super::storage::{DbFile, Vault};
use crate::common::{UtcMs, error::AppError};

// Đối chiếu mục [event_kind] của danh_muc_ma.toml trong bộ thử.
const EVENT_KINDS: &[&str] = &[
    "doc.saved",
    "doc.main_changed",
    "structure.moved",
    "object.archived",
    "object.restored",
    "object.purged",
    "scope.level_changed",
    "asset.replaced",
    "import.completed",
    "wiki.profile_changed",
    "wiki.profile_merged",
    "tl.scene_changed",
    "tl.order_changed",
    "cal.time_changed",
    "cal.calendar_changed",
];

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

impl Vault {
    /// Đăng ký bên nhận từ đầu luồng và giữ con trỏ nếu đã đăng ký.
    /// Khi luồng từng bị cắt, bên nhận mới cần đối chiếu toàn phần. Lỗi ghi trả `db.*`.
    pub fn register_event_consumer(&self, consumer_key: &str, now: UtcMs) -> Result<(), AppError> {
        self.write(DbFile::Workspace, |tx| {
            if tx.execute(
                "INSERT INTO event_consumers (consumer_key, updated_utc_ms)
                 VALUES (?1, ?2) ON CONFLICT (consumer_key) DO NOTHING",
                params![consumer_key, now],
            )? != 0
            {
                // INSERT do SQLite cấp seq liên tục cho luồng đã commit.
                // sqlite_sequence vẫn giữ mốc cao nhất khi đã cắt hết các dòng.
                tx.execute(
                    "UPDATE event_consumers SET state = 'rebuild_needed'
                     WHERE consumer_key = ?1
                       AND (SELECT COUNT(*) FROM core_events) <
                           COALESCE((SELECT seq FROM sqlite_sequence WHERE name = 'core_events'), 0)",
                    [consumer_key],
                )?;
            }
            Ok(())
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
    const DEFAULTS: &str =
        include_str!("../../../../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml");
    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    // Đọc đúng số ngày của tham số này trong bảng nội tuyến của tệp mặc định.
    DEFAULTS
        .lines()
        .find_map(|line| line.strip_prefix("giu_su_kien_nen = { gia_tri = "))
        .and_then(|entry| entry.split_once(','))
        .and_then(|(days, _)| days.trim().parse::<i64>().ok())
        .filter(|days| *days > 0)
        .and_then(|days| days.checked_mul(DAY_MS))
        .ok_or_else(|| {
            AppError::new("internal.bug").with_detail("Invalid core event retention default")
        })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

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
