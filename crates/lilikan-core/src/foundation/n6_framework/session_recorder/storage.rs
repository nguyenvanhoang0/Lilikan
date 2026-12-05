//! Ghi lô và gộp quãng hết hạn trong các giao dịch riêng của journal.sqlite3.

use std::collections::BTreeMap;

use rusqlite::{OptionalExtension, Transaction, params};

use crate::common::error::AppError;
use crate::foundation::n1_vault::storage::{DbFile, Vault};

use super::{
    Batch, DAY_MS, DocId, HOUR_MS, MINUTE_MS, Observation, RecorderCodes, Scope, Session, StoryId,
    TransactionKind,
};

const HOUR_COUNT: usize = (DAY_MS / HOUR_MS) as usize;

pub(super) fn recording_enabled(vault: &Vault) -> Result<bool, AppError> {
    vault.read(DbFile::Journal, |conn| {
        Ok(conn
            .query_row(
                "SELECT recording_enabled FROM act_prefs WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(true))
    })
}

pub(super) fn write_batch(
    vault: &Vault,
    batch: &Batch,
    codes: &RecorderCodes<'_>,
    rule_version: i64,
) -> Result<(), AppError> {
    vault.write(DbFile::Journal, |tx| {
        // Phiên sử dụng phải có trước phiên viết tham chiếu đến nó.
        for session in batch.sessions.values().filter(|s| s.usage_id.is_none()) {
            write_session(tx, session, codes.source, rule_version)?;
        }
        for session in batch.sessions.values().filter(|s| s.usage_id.is_some()) {
            write_session(tx, session, codes.source, rule_version)?;
        }

        let mut spans = tx.prepare_cached(
            "INSERT INTO act_spans (
                 session_id, span_no, start_utc_ms, end_utc_ms, measured_ms,
                 tz_offset_min, area_code, activity_code, scope_id, doc_id
             ) VALUES (?1, ?2, ?3, ?4, ?4 - ?3, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(session_id, span_no) DO UPDATE SET
                 end_utc_ms = excluded.end_utc_ms, measured_ms = excluded.measured_ms
             WHERE excluded.end_utc_ms > act_spans.end_utc_ms",
        )?;
        for ((session_id, span_no), span) in &batch.spans {
            spans.execute(params![
                session_id.as_bytes(),
                span_no,
                span.start.utc_ms,
                span.end_utc_ms,
                span.start.tz_offset_min,
                codes.area,
                codes.activity,
                story_bytes(span.target.scope),
                span.target.stored_doc().map(|doc| doc.to_bytes()),
            ])?;
        }

        let mut counts = tx.prepare_cached(
            "INSERT INTO act_counts (
                 session_id, batch_seq, item_no, day, txn_kind, added, removed,
                 rule_version, doc_id, version_id
             ) VALUES (?1, ?2, ?3, date(?4, 'unixepoch'), ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(session_id, batch_seq, item_no) DO NOTHING",
        )?;
        for (item_no, (key, count)) in (0_i64..).zip(&batch.counts) {
            let kind = match key.kind {
                TransactionKind::Typing => "typing",
                TransactionKind::Paste => "paste",
                TransactionKind::Delete => "delete",
                TransactionKind::Import => "import",
                TransactionKind::Undo => "undo",
            };
            let inserted = counts.execute(params![
                key.session_id.as_bytes(),
                batch.seq,
                item_no,
                day_seconds(key.day),
                kind,
                count.added,
                count.removed,
                rule_version,
                key.doc.map(|doc| doc.to_bytes()),
                key.version_id.map(|id| *id.as_bytes()),
            ])?;
            if inserted != 0 {
                add_counts(
                    tx,
                    key.day,
                    key.scope,
                    count.added,
                    count.removed,
                    0,
                    rule_version,
                )?;
            }
        }

        if let Some((enabled, now)) = batch.recording {
            tx.execute(
                "INSERT INTO act_prefs (singleton, recording_enabled, updated_utc_ms)
                 VALUES (1, ?1, ?2)
                 ON CONFLICT(singleton) DO UPDATE SET
                     recording_enabled = excluded.recording_enabled,
                     updated_utc_ms = excluded.updated_utc_ms",
                params![enabled, now.utc_ms],
            )?;
        }
        Ok(())
    })
}

fn write_session(
    tx: &Transaction<'_>,
    session: &Session,
    source: &str,
    rule_version: i64,
) -> Result<(), AppError> {
    let kind = if session.usage_id.is_some() {
        "writing"
    } else {
        "usage"
    };
    let scope = session.target.map_or(Scope::All, |target| target.scope);
    let inserted = tx
        .prepare_cached(
            "INSERT INTO act_sessions (
                 session_id, usage_session_id, session_kind, source_code, started_utc_ms,
                 local_day, tz_offset_min, rule_version, scope_id, doc_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, date(?6, 'unixepoch'), ?7, ?8, ?9, ?10)
             ON CONFLICT(session_id) DO NOTHING",
        )?
        .execute(params![
            session.id.as_bytes(),
            session.usage_id.map(|id| *id.as_bytes()),
            kind,
            source,
            session.start.utc_ms,
            day_seconds(session.start.local_day()),
            session.start.tz_offset_min,
            rule_version,
            story_bytes(scope),
            session
                .target
                .and_then(|target| target.stored_doc())
                .map(|doc| doc.to_bytes()),
        ])?;
    if inserted != 0 && session.usage_id.is_some() {
        add_counts(tx, session.start.local_day(), scope, 0, 0, 1, rule_version)?;
    }
    if let Some(reason) = &session.end_reason {
        tx.prepare_cached(
            "UPDATE act_sessions SET ended_utc_ms = ?2, end_reason = ?3
             WHERE session_id = ?1 AND ended_utc_ms IS NULL",
        )?
        .execute(params![session.id.as_bytes(), session.last.utc_ms, reason])?;
    }
    Ok(())
}

fn day_seconds(day: i64) -> i64 {
    day * (DAY_MS / 1_000)
}

fn story_bytes(scope: Scope) -> Option<[u8; 16]> {
    match scope {
        Scope::Story(id) => Some(id.to_bytes()),
        _ => None,
    }
}

impl Scope {
    fn totals_key(self) -> (&'static str, Option<[u8; 16]>) {
        match self {
            Self::All => ("all", None),
            Self::Story(id) => ("story", Some(id.to_bytes())),
            Self::Standalone(id) => ("standalone", Some(id.to_bytes())),
        }
    }

    fn with_all(self) -> impl Iterator<Item = Self> {
        [Some(Self::All), (self != Self::All).then_some(self)]
            .into_iter()
            .flatten()
    }
}

fn add_counts(
    tx: &Transaction<'_>,
    day: i64,
    scope: Scope,
    added: i64,
    removed: i64,
    sessions: i64,
    rule_version: i64,
) -> Result<(), AppError> {
    let mut insert = tx.prepare_cached(
        "INSERT INTO act_daily_totals (
             day, scope_kind, scope_id, words_added, words_removed, sessions, rule_version
         ) VALUES (date(?1, 'unixepoch'), ?2, ifnull(?3, x''), ?4, ?5, ?6, ?7)
         ON CONFLICT(day, scope_kind, scope_id) DO UPDATE SET
             words_added = act_daily_totals.words_added + excluded.words_added,
             words_removed = act_daily_totals.words_removed + excluded.words_removed,
             sessions = act_daily_totals.sessions + excluded.sessions",
    )?;
    for scope in scope.with_all() {
        let (kind, id) = scope.totals_key();
        insert.execute(params![
            day_seconds(day),
            kind,
            id,
            added,
            removed,
            sessions,
            rule_version
        ])?;
    }
    Ok(())
}

#[derive(Default)]
struct DailyTime {
    hour_ms: [i64; HOUR_COUNT],
    rule_version: i64,
}

impl DailyTime {
    fn add(&mut self, start_local: i64, end_local: i64, rule_version: i64) {
        let mut cursor = start_local;
        while cursor < end_local {
            let next_hour = cursor - cursor.rem_euclid(HOUR_MS) + HOUR_MS;
            let next = end_local.min(next_hour);
            let hour = (cursor.rem_euclid(DAY_MS) / HOUR_MS) as usize;
            self.hour_ms[hour] += next - cursor;
            cursor = next;
        }
        self.rule_version = rule_version;
    }

    fn write(self, tx: &Transaction<'_>, day: i64, scope: Scope) -> Result<(), AppError> {
        let (kind, id) = scope.totals_key();
        let existing = tx
            .prepare_cached(
                "SELECT hour_hist FROM act_daily_totals
                 WHERE day = date(?1, 'unixepoch') AND scope_kind = ?2 AND scope_id = ifnull(?3, x'')",
            )?
            .query_row(params![day_seconds(day), kind, id], |row| row.get::<_, String>(0))
            .optional()?;
        let mut hours = match existing {
            Some(json) => serde_json::from_str::<[i64; HOUR_COUNT]>(&json)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?,
            None => [0; HOUR_COUNT],
        };
        for (hour, measured) in hours.iter_mut().zip(self.hour_ms) {
            *hour += measured / MINUTE_MS;
        }
        let active_min = self.hour_ms.iter().sum::<i64>() / MINUTE_MS;
        let hist = serde_json::to_string(&hours)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        tx.prepare_cached(
            "INSERT INTO act_daily_totals (
                 day, scope_kind, scope_id, active_min, hour_hist, rule_version
             ) VALUES (date(?1, 'unixepoch'), ?2, ifnull(?3, x''), ?4, ?5, ?6)
             ON CONFLICT(day, scope_kind, scope_id) DO UPDATE SET
                 active_min = act_daily_totals.active_min + excluded.active_min,
                 hour_hist = excluded.hour_hist",
        )?
        .execute(params![
            day_seconds(day),
            kind,
            id,
            active_min,
            hist,
            self.rule_version
        ])?;
        Ok(())
    }
}

// Dùng mốc địa phương của quãng và chỉ bỏ những ngày đã qua ngưỡng giữ.
const EXPIRED_SPAN: &str =
    "start_utc_ms < ?1 + ?2 AND end_utc_ms + act_spans.tz_offset_min * ?3 <= ?1";

pub(super) fn prune_spans(vault: &Vault, now: Observation) -> Result<usize, AppError> {
    vault.write(DbFile::Journal, |tx| {
        let setting = tx
            .query_row(
                "SELECT detail_keep FROM act_prefs WHERE singleton = 1",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        // Mặc định từ act_prefs và [phien] trong tham_so_mac_dinh.toml.
        let months = match setting.as_deref().unwrap_or("12m") {
            "all" => return Ok(0),
            "3m" => "-3 months",
            "12m" => "-12 months",
            other => {
                return Err(AppError::new("db.integrity")
                    .with_detail(format!("Unknown journal retention: {other}")));
            }
        };
        let cutoff_ms: i64 = tx.query_row(
            "SELECT unixepoch(?1, 'unixepoch', ?2, 'floor') * 1000",
            params![day_seconds(now.local_day()), months],
            |row| row.get(0),
        )?;
        let cutoff = params![cutoff_ms, DAY_MS, MINUTE_MS];
        let mut query = tx.prepare(&format!(
            "SELECT start_utc_ms, measured_ms, act_spans.tz_offset_min, act_spans.scope_id,
                    act_spans.doc_id, rule_version
             FROM act_spans JOIN act_sessions USING (session_id) WHERE {EXPIRED_SPAN}"
        ))?;
        let mut rows = query.query(cutoff)?;
        let mut totals = BTreeMap::<_, DailyTime>::new();
        while let Some(row) = rows.next()? {
            let start = Observation {
                utc_ms: row.get(0)?,
                tz_offset_min: row.get(2)?,
            };
            let end_local = start.local_ms() + row.get::<_, i64>(1)?;
            let scope = match (row.get(3)?, row.get(4)?) {
                (Some(story), _) => Scope::Story(StoryId::from_bytes(story)),
                (None, Some(doc)) => Scope::Standalone(DocId::from_bytes(doc)),
                (None, None) => Scope::All,
            };
            let rule_version = row.get(5)?;
            for scope in scope.with_all() {
                totals.entry((start.local_day(), scope)).or_default().add(
                    start.local_ms(),
                    end_local,
                    rule_version,
                );
            }
        }
        for ((day, scope), total) in totals {
            total.write(tx, day, scope)?;
        }
        Ok(tx.execute(
            &format!("DELETE FROM act_spans WHERE {EXPIRED_SPAN}"),
            cutoff,
        )?)
    })
}
