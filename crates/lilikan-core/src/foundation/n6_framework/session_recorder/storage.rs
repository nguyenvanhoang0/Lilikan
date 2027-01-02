//! Ghi lô và gộp quãng hết hạn trong các giao dịch riêng của journal.sqlite3.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::foundation::n1_vault::storage::{DbFile, Vault};

use super::{
    ACTIVITY_CODE, AREA_CODE, Batch, CountDetail, DAY_MS, DocId, EndReason, GapWrite, HOUR_MS,
    MINUTE_MS, Observation, RULE_VERSION, RecordingScope, SOURCE_CODE, Scope, Session,
    SpanRetention, StoryId, TransactionKind, UnmeasuredGap, apportioned_ms, local_day,
};

const HOUR_COUNT: usize = (DAY_MS / HOUR_MS) as usize;
// Mã từ [journal_gap_reason] trong danh_muc_ma.toml.
const RECORDING_OFF: &str = "recording_off";

pub(super) fn close_interrupted_sessions(vault: &Vault) -> Result<(), AppError> {
    vault.write(DbFile::Journal, |tx| {
        // Tiếng ở hồ sơ Wiki đã ghi bền còn nguyên, nhưng thời lượng chỉ ghi lúc khép phiên nên đã mất.
        tx.execute(
            "INSERT INTO act_wiki_day_totals (session_id, day, story_id, active_ms)
             SELECT DISTINCT session_id, day, story_id, NULL
             FROM act_sessions JOIN act_wiki_counts USING (session_id)
             WHERE ended_utc_ms IS NULL",
            [],
        )?;
        // Mốc UTC phục hồi là ước lượng. Dòng đếm chỉ giữ ngày, nên dùng độ lệch
        // lúc bắt đầu để ước lượng UTC. Các hàng tổng bên dưới dùng ngày đã ghi.
        let mut update = tx.prepare(
            "UPDATE act_sessions AS open
             SET ended_utc_ms = max(
                 open.started_utc_ms,
                 coalesce((SELECT max(end_utc_ms) FROM act_spans
                           WHERE session_id = open.session_id), open.started_utc_ms),
                 coalesce((SELECT max(span.end_utc_ms)
                           FROM act_sessions AS child JOIN act_spans AS span USING (session_id)
                           WHERE child.usage_session_id = open.session_id), open.started_utc_ms),
                 coalesce((SELECT max(coalesce(child.ended_utc_ms, child.started_utc_ms))
                           FROM act_sessions AS child
                           WHERE child.usage_session_id = open.session_id), open.started_utc_ms),
                 coalesce((SELECT unixepoch(max(day)) * 1000 - open.tz_offset_min * ?2
                           FROM act_counts WHERE session_id = open.session_id), open.started_utc_ms),
                 coalesce((SELECT max(unixepoch(counts.day) * 1000 - child.tz_offset_min * ?2)
                           FROM act_sessions AS child JOIN act_counts AS counts USING (session_id)
                           WHERE child.usage_session_id = open.session_id), open.started_utc_ms),
                 coalesce((SELECT unixepoch(max(day)) * 1000 - open.tz_offset_min * ?2
                           FROM act_wiki_counts WHERE session_id = open.session_id), open.started_utc_ms)
             ), end_reason = ?1
             WHERE open.ended_utc_ms IS NULL
             RETURNING CASE WHEN session_kind = 'writing' THEN session_id END, scope_id, doc_id",
        )?;
        let closed = update
            .query_map(params![EndReason::InterruptedEstimated.code(), MINUTE_MS], |row| {
                Ok((
                    row.get::<_, Option<[u8; 16]>>(0)?,
                    Scope::from_stored(row.get(1)?, row.get(2)?),
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut observed_days = tx.prepare(
            "SELECT unixepoch(local_day) / ?2 FROM act_sessions WHERE session_id = ?1
             UNION SELECT unixepoch(day) / ?2 FROM act_counts WHERE session_id = ?1
             UNION SELECT unixepoch(date((start_utc_ms + tz_offset_min * ?3) / 1000.0, 'unixepoch')) / ?2
                   FROM act_spans WHERE session_id = ?1",
        )?;
        for (session_id, scope) in closed {
            if let Some(session_id) = session_id {
                // Có dấu vết của ngày đã chạm, nhưng không đủ căn cứ cho tổng thời lượng.
                let days = observed_days
                    .query_map(params![session_id, day_seconds(1), MINUTE_MS], |row| row.get::<_, i64>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                write_day_totals(tx, &session_id, days, scope, None)?;
            }
        }
        Ok(())
    })
}

impl TransactionKind {
    fn code(self) -> &'static str {
        match self {
            Self::Typing => "typing",
            Self::Paste => "paste",
            Self::Delete => "delete",
            Self::Import => "import",
            Self::Undo => "undo",
        }
    }
}

impl RecordingScope {
    fn key(self) -> (&'static str, [u8; 16]) {
        match self {
            Self::Library(id) => ("library", id.to_bytes()),
            Self::Story(id) => ("story", id.to_bytes()),
            Self::Volume(id) => ("volume", id.to_bytes()),
        }
    }
}

fn read_gap(row: &Row<'_>) -> rusqlite::Result<UnmeasuredGap> {
    Ok(UnmeasuredGap {
        gap_id: Uuid::from_bytes(row.get(0)?),
        start_utc_ms: row.get(1)?,
        end_utc_ms: row.get(2)?,
        tz_offset_min: row.get(3)?,
        end_estimated: row.get(4)?,
    })
}

pub(super) fn close_interrupted_gaps(vault: &Vault) -> Result<(), AppError> {
    vault.write(DbFile::Journal, |tx| {
        tx.execute(
            "UPDATE act_unmeasured
             SET end_utc_ms = coalesce(last_seen_utc_ms, start_utc_ms), end_estimated = 1
             WHERE end_utc_ms IS NULL",
            [],
        )?;
        Ok(())
    })
}

pub(super) fn unmeasured_gaps(
    vault: &Vault,
    scope: RecordingScope,
) -> Result<Vec<UnmeasuredGap>, AppError> {
    let (kind, id) = scope.key();
    vault.read(DbFile::Journal, |db| {
        let mut query = db.prepare(
            "SELECT gap_id, start_utc_ms, end_utc_ms, tz_offset_min, end_estimated FROM act_unmeasured
             WHERE scope_kind = ?1 AND scope_id = ?2 AND reason_code = ?3
             ORDER BY start_utc_ms, gap_id",
        )?;
        let rows = query.query_map(params![kind, id, RECORDING_OFF], read_gap)?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

pub(super) fn last_recorded_utc_ms(journal: &Connection) -> Result<Option<i64>, AppError> {
    Ok(journal.query_row(
        "SELECT max(at) FROM (
           SELECT max(coalesce(ended_utc_ms, started_utc_ms)) AS at FROM act_sessions
           UNION ALL SELECT max(end_utc_ms) FROM act_spans)",
        [],
        |row| row.get(0),
    )?)
}

/// Giờ dựng nhật ký. Chỉ nhật ký từng được phục hồi mới có hàng danh tính, và hàng đó cũng lấy từ giờ này.
fn journal_created_utc_ms(journal: &Connection) -> Result<Option<i64>, AppError> {
    Ok(journal.query_row(
        "SELECT coalesce((SELECT created_utc_ms FROM journal_info),
           (SELECT min(applied_utc_ms) FROM schema_migrations WHERE owner = 'nen' AND seq = 1))",
        [],
        |row| row.get(0),
    )?)
}

pub(super) fn writing_stamp(journal: &Connection) -> Result<String, AppError> {
    let created = journal_created_utc_ms(journal)?.unwrap_or_default();
    let (sessions, words): (i64, i64) = journal.query_row(
        "SELECT count(DISTINCT session_id), coalesce(sum(added + removed), 0) FROM (
           SELECT session_id, added, removed FROM act_counts
           UNION ALL SELECT session_id, added, removed FROM act_wiki_counts)
         WHERE added + removed > 0",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(format!("{created}:{sessions}:{words}"))
}

/// Tự dọn theo thiết lập chỉ xóa quãng viết, không xóa phiên, nên thiếu phiên nào cũng là mất.
pub(super) fn journal_continues(older: &Connection, newer: &Connection) -> Result<bool, AppError> {
    let created = journal_created_utc_ms(older)?;
    if created.is_none() || created != journal_created_utc_ms(newer)? {
        return Ok(false);
    }
    let mut kept = newer.prepare("SELECT 1 FROM act_sessions WHERE session_id = ?1")?;
    let mut sessions = older.prepare("SELECT session_id FROM act_sessions")?;
    let mut rows = sessions.query([])?;
    while let Some(row) = rows.next()? {
        if !kept.exists([row.get::<_, [u8; 16]>(0)?])? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Khoảng tắt ghi chưa khép, theo từng phạm vi.
pub(super) fn open_recording_off(vault: &Vault) -> Result<Vec<(String, Uuid)>, AppError> {
    vault.read(DbFile::Journal, |db| {
        let mut query = db.prepare(
            "SELECT DISTINCT scope_kind, scope_id FROM act_unmeasured
             WHERE reason_code = ?1 AND end_utc_ms IS NULL",
        )?;
        let rows = query.query_map([RECORDING_OFF], |row| {
            Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?)))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

/// Khoảng tắt ghi chưa khép, hoặc khép lúc đóng kho: sau nó nhật ký chưa ghi phiên nào.
pub(super) fn last_recording_off(vault: &Vault) -> Result<Vec<(String, Uuid)>, AppError> {
    vault.read(DbFile::Journal, |db| {
        let last_recorded = last_recorded_utc_ms(db)?;
        let mut query = db.prepare(
            "SELECT DISTINCT scope_kind, scope_id FROM act_unmeasured
             WHERE reason_code = ?1 AND (end_utc_ms IS NULL OR ?2 IS NULL OR end_utc_ms >= ?2)",
        )?;
        let rows = query.query_map(params![RECORDING_OFF, last_recorded], |row| {
            Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?)))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

pub(super) fn count_details(vault: &Vault, session_id: Uuid) -> Result<Vec<CountDetail>, AppError> {
    vault.read(DbFile::Journal, |db| {
        let mut query = db.prepare(
            "SELECT day, added, removed, scope_kind, scope_id
             FROM act_counts WHERE session_id = ?1
             ORDER BY batch_seq, item_no",
        )?;
        let rows = query.query_map([session_id.as_bytes()], |row| {
            let scope = match row.get::<_, Option<String>>(3)?.as_deref() {
                Some("story") => Scope::Story(StoryId::from_bytes(row.get(4)?)),
                Some("standalone") => Scope::Standalone(DocId::from_bytes(row.get(4)?)),
                None => Scope::All,
                Some(_) => return Err(rusqlite::Error::InvalidQuery),
            };
            Ok(CountDetail {
                day: row.get(0)?,
                scope,
                added: row.get(1)?,
                removed: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

pub(super) fn write_batch(vault: &Vault, batch: &Batch) -> Result<(), AppError> {
    vault.write(DbFile::Journal, |tx| {
        let mut gaps = tx.prepare_cached(
            "INSERT INTO act_unmeasured (
                 gap_id, start_utc_ms, end_utc_ms, tz_offset_min, reason_code, scope_kind, scope_id,
                 last_seen_utc_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(gap_id) DO UPDATE SET
                 end_utc_ms = excluded.end_utc_ms,
                 last_seen_utc_ms = coalesce(excluded.last_seen_utc_ms, act_unmeasured.last_seen_utc_ms)
             WHERE act_unmeasured.end_utc_ms IS NULL",
        )?;
        for GapWrite {
            scope,
            gap,
            last_seen_utc_ms,
        } in batch.gaps.values()
        {
            let (kind, id) = scope.key();
            gaps.execute(params![
                gap.gap_id.as_bytes(),
                gap.start_utc_ms,
                gap.end_utc_ms,
                gap.tz_offset_min,
                RECORDING_OFF,
                kind,
                id,
                last_seen_utc_ms,
            ])?;
        }

        // Phiên sử dụng phải có trước phiên viết tham chiếu đến nó.
        for session in batch.sessions.values().filter(|s| s.usage_id.is_none()) {
            write_session(tx, session)?;
        }
        for session in batch.sessions.values().filter(|s| s.usage_id.is_some()) {
            write_session(tx, session)?;
        }

        let mut spans = tx.prepare_cached(
            "INSERT INTO act_spans (
                 session_id, span_no, start_utc_ms, end_utc_ms, measured_ms,
                 tz_offset_min, area_code, activity_code, scope_id, doc_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(session_id, span_no) DO UPDATE SET
                 end_utc_ms = excluded.end_utc_ms, measured_ms = excluded.measured_ms
             WHERE excluded.measured_ms > act_spans.measured_ms
                OR excluded.end_utc_ms > act_spans.end_utc_ms",
        )?;
        for ((session_id, span_no), span) in &batch.spans {
            spans.execute(params![
                session_id.as_bytes(),
                span_no,
                span.start.utc_ms,
                span.end_utc_ms,
                span.measured_ms,
                span.start.tz_offset_min,
                AREA_CODE,
                ACTIVITY_CODE,
                story_bytes(span.target.scope),
                span.target.stored_doc().map(|doc| doc.to_bytes()),
            ])?;
        }

        let mut counts = tx.prepare_cached(
            "INSERT INTO act_counts (
                 session_id, batch_seq, item_no, day, txn_kind, added, removed,
                 rule_version, doc_id, version_id, scope_kind, scope_id
             ) VALUES (?1, ?2, ?3, date(?4, 'unixepoch'), ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(session_id, batch_seq, item_no) DO NOTHING",
        )?;
        for (item_no, (key, count)) in (0_i64..).zip(&batch.counts) {
            let (scope_kind, scope_id) = key.scope.totals_key();
            let inserted = counts.execute(params![
                key.session_id.as_bytes(),
                batch.seq,
                item_no,
                day_seconds(key.day),
                key.kind.code(),
                count.added,
                count.removed,
                RULE_VERSION,
                key.doc.map(|doc| doc.to_bytes()),
                key.version_id.map(|id| *id.as_bytes()),
                scope_id.map(|_| scope_kind),
                scope_id,
            ])?;
            if inserted != 0 {
                let typed = match key.kind {
                    TransactionKind::Typing => count.added,
                    _ => 0,
                };
                add_counts(
                    tx,
                    key.day,
                    key.scope,
                    count.added,
                    count.removed,
                    typed,
                    0,
                )?;
            }
        }

        let mut wiki_counts = tx.prepare_cached(
            "INSERT INTO act_wiki_counts (
                 session_id, batch_seq, item_no, day, txn_kind, added, removed,
                 rule_version, story_id, doc_id, version_id
             ) VALUES (?1, ?2, ?3, date(?4, 'unixepoch'), ?5, ?6, ?7, ?8, ifnull(?9, x''), ?10, ?11)
             ON CONFLICT(session_id, batch_seq, item_no) DO NOTHING",
        )?;
        for (item_no, (key, count)) in (0_i64..).zip(&batch.wiki_counts) {
            wiki_counts.execute(params![
                key.usage_id.as_bytes(),
                batch.seq,
                item_no,
                day_seconds(key.day),
                key.kind.code(),
                count.added,
                count.removed,
                RULE_VERSION,
                key.story.map(|story| story.to_bytes()),
                key.doc.to_bytes(),
                key.version_id.map(|id| *id.as_bytes()),
            ])?;
        }

        #[cfg(test)]
        super::tests::session_day_totals::before_commit(tx)?;
        Ok(())
    })
}

fn write_session(tx: &Transaction<'_>, session: &Session) -> Result<(), AppError> {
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
            SOURCE_CODE,
            session.start.utc_ms,
            day_seconds(session.start.local_day()),
            session.start.tz_offset_min,
            RULE_VERSION,
            story_bytes(scope),
            session
                .target
                .and_then(|target| target.stored_doc())
                .map(|doc| doc.to_bytes()),
        ])?;
    if inserted != 0 && session.usage_id.is_some() {
        add_counts(tx, session.start.local_day(), scope, 0, 0, 0, 1)?;
    }
    if let Some(reason) = session.end_reason {
        let changed = tx
            .prepare_cached(
                "UPDATE act_sessions SET ended_utc_ms = ?2, end_reason = ?3
             WHERE session_id = ?1 AND ended_utc_ms IS NULL",
            )?
            .execute(params![
                session.id.as_bytes(),
                session.last.utc_ms,
                reason.code()
            ])?;
        // Lô khép cũ không được thay tổng của phiên đã được phục hồi.
        if changed == 1 && session.usage_id.is_some() {
            write_day_totals(
                tx,
                session.id.as_bytes(),
                session.active_by_day.keys().copied(),
                scope,
                Some(&session.active_by_day),
            )?;
        } else if changed == 1 {
            write_wiki_totals(tx, session)?;
        }
    }
    Ok(())
}

fn write_wiki_totals(tx: &Transaction<'_>, usage: &Session) -> Result<(), AppError> {
    let mut insert = tx.prepare_cached(
        "INSERT INTO act_wiki_day_totals (session_id, day, story_id, active_ms)
         VALUES (?1, date(?2, 'unixepoch'), ifnull(?3, x''), ?4)",
    )?;
    for (&day, stories) in &usage.wiki_by_day {
        for (story, active_ms) in stories {
            insert.execute(params![
                usage.id.as_bytes(),
                day_seconds(day),
                story.map(|story| story.to_bytes()),
                active_ms,
            ])?;
        }
    }
    Ok(())
}

// Quãng bền chỉ chứng minh phạm vi đã chạm trong ngày, không chứng minh thời lượng.
fn recovered_scopes(
    tx: &Transaction<'_>,
    session_id: &[u8; 16],
) -> Result<BTreeMap<i64, BTreeSet<Scope>>, AppError> {
    let mut recovered = BTreeMap::<i64, BTreeSet<Scope>>::new();
    let mut query = tx.prepare_cached(
        "SELECT start_utc_ms, tz_offset_min, scope_id, doc_id
         FROM act_spans WHERE session_id = ?1",
    )?;
    let mut spans = query.query([session_id])?;
    while let Some(span) = spans.next()? {
        let day = local_day(span.get(0)?, span.get(1)?);
        recovered
            .entry(day)
            .or_default()
            .insert(Scope::from_stored(span.get(2)?, span.get(3)?));
    }
    Ok(recovered)
}

fn write_day_totals(
    tx: &Transaction<'_>,
    session_id: &[u8; 16],
    days: impl IntoIterator<Item = i64>,
    session_scope: Scope,
    active_by_day: Option<&BTreeMap<i64, BTreeMap<Scope, i64>>>,
) -> Result<(), AppError> {
    let mut insert = tx.prepare_cached(
        "INSERT INTO act_session_day_totals (session_id, day, active_ms)
         VALUES (?1, date(?2, 'unixepoch'), ?3)",
    )?;
    let mut insert_scope = tx.prepare_cached(
        "INSERT INTO act_session_day_scope_totals(session_id, day, scope_kind, scope_id, active_ms)
         VALUES (?1, date(?2, 'unixepoch'), ?3, ifnull(?4, x''), ?5)",
    )?;
    let recovered = if active_by_day.is_none() {
        recovered_scopes(tx, session_id)?
    } else {
        BTreeMap::new()
    };
    for day in days {
        let parts = active_by_day
            .and_then(|days| days.get(&day))
            .filter(|parts| !parts.is_empty());
        let active_ms = active_by_day.map(|_| parts.map_or(0, |m| m.values().sum::<i64>()));
        insert.execute(params![session_id, day_seconds(day), active_ms])?;
        let mut write_scope = |scope: Scope, ms: Option<i64>| {
            let (kind, id) = scope.totals_key();
            insert_scope.execute(params![session_id, day_seconds(day), kind, id, ms])
        };
        if let Some(parts) = parts {
            for (&scope, &ms) in parts {
                write_scope(scope, Some(ms))?;
            }
        } else if let Some(scopes) = recovered.get(&day) {
            for &scope in scopes {
                write_scope(scope, None)?;
            }
        } else {
            // Ngày không có quãng vẫn phân biệt số 0 đã đo với NULL sau ngắt.
            write_scope(session_scope, active_ms)?;
        }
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
    fn from_stored(story: Option<[u8; 16]>, doc: Option<[u8; 16]>) -> Self {
        match (story, doc) {
            (Some(story), _) => Self::Story(StoryId::from_bytes(story)),
            (None, Some(doc)) => Self::Standalone(DocId::from_bytes(doc)),
            (None, None) => Self::All,
        }
    }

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

/// Ngày có hàng `all` trống `words_typed` là ngày đã có số trước migration 0006.
/// Hàng mới của ngày đó cũng để trống, để mọi phạm vi đếm cùng một cách trọn ngày.
/// Nơi ghi nhiều phạm vi phải ghi hàng `all` trước.
fn is_legacy_day(tx: &Transaction<'_>, day: i64) -> Result<bool, AppError> {
    Ok(tx
        .prepare_cached(
            "SELECT EXISTS (
                 SELECT 1 FROM act_daily_totals
                 WHERE day = date(?1, 'unixepoch') AND scope_kind = 'all' AND words_typed IS NULL
             )",
        )?
        .query_row([day_seconds(day)], |row| row.get(0))?)
}

fn add_counts(
    tx: &Transaction<'_>,
    day: i64,
    scope: Scope,
    added: i64,
    removed: i64,
    typed: i64,
    sessions: i64,
) -> Result<(), AppError> {
    let typed = (!is_legacy_day(tx, day)?).then_some(typed);
    // Hàng đang trống cộng thêm vẫn trống, nên ngày cũ không đổi cách đếm.
    let mut insert = tx.prepare_cached(
        "INSERT INTO act_daily_totals (
             day, scope_kind, scope_id, words_added, words_removed, words_typed, sessions,
             rule_version
         ) VALUES (date(?1, 'unixepoch'), ?2, ifnull(?3, x''), ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(day, scope_kind, scope_id) DO UPDATE SET
             words_added = act_daily_totals.words_added + excluded.words_added,
             words_removed = act_daily_totals.words_removed + excluded.words_removed,
             words_typed = act_daily_totals.words_typed + excluded.words_typed,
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
            typed,
            sessions,
            RULE_VERSION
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
    fn add(&mut self, start: i64, end: i64, measured: i64, rule_version: i64) {
        let mut cursor = start;
        let mut assigned = 0;
        loop {
            let next_hour = cursor - cursor.rem_euclid(HOUR_MS) + HOUR_MS;
            let next = end.min(next_hour);
            let hour = (cursor.rem_euclid(DAY_MS) / HOUR_MS) as usize;
            let cumulative = apportioned_ms(start, end, next, measured);
            self.hour_ms[hour] += cumulative - assigned;
            if next == end {
                break;
            }
            assigned = cumulative;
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
        let active_min = self.hour_ms.iter().sum::<i64>() / MINUTE_MS;
        let whole_minutes = self.hour_ms.map(|measured| measured / MINUTE_MS);
        let remaining = active_min - whole_minutes.iter().sum::<i64>();
        let mut by_remainder: [usize; HOUR_COUNT] = std::array::from_fn(|hour| hour);
        // Khi phần dư bằng nhau, ưu tiên giờ sớm để kết quả ổn định.
        by_remainder.sort_unstable_by_key(|&hour| (Reverse(self.hour_ms[hour] % MINUTE_MS), hour));
        for (hour, whole) in hours.iter_mut().zip(whole_minutes) {
            *hour += whole;
        }
        for hour in by_remainder.into_iter().take(remaining as usize) {
            hours[hour] += 1;
        }
        let hist = serde_json::to_string(&hours)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        let typed = (!is_legacy_day(tx, day)?).then_some(0_i64);
        tx.prepare_cached(
            "INSERT INTO act_daily_totals (
                 day, scope_kind, scope_id, active_min, hour_hist, rule_version, words_typed
             ) VALUES (date(?1, 'unixepoch'), ?2, ifnull(?3, x''), ?4, ?5, ?6, ?7)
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
            self.rule_version,
            typed
        ])?;
        Ok(())
    }
}

// Dùng mốc địa phương của quãng và chỉ bỏ những ngày đã qua ngưỡng giữ.
const EXPIRED_SPAN: &str =
    "start_utc_ms < ?1 + ?2 AND end_utc_ms + act_spans.tz_offset_min * ?3 <= ?1";

pub(super) fn prune_spans(
    vault: &Vault,
    now: Observation,
    retention: SpanRetention,
) -> Result<usize, AppError> {
    let Some(months) = retention.months() else {
        return Ok(0);
    };
    let modifier = format!("-{months} months");
    vault.write(DbFile::Journal, |tx| {
        let cutoff_ms: i64 = tx.query_row(
            "SELECT unixepoch(?1, 'unixepoch', ?2, 'floor') * 1000",
            params![day_seconds(now.local_day()), modifier],
            |row| row.get(0),
        )?;
        let cutoff = params![cutoff_ms, DAY_MS, MINUTE_MS];
        let mut query = tx.prepare(&format!(
            "SELECT start_utc_ms, end_utc_ms, measured_ms, act_spans.tz_offset_min,
                    act_spans.scope_id, act_spans.doc_id, rule_version
             FROM act_spans JOIN act_sessions USING (session_id) WHERE {EXPIRED_SPAN}"
        ))?;
        let mut rows = query.query(cutoff)?;
        let mut totals = BTreeMap::<_, DailyTime>::new();
        while let Some(row) = rows.next()? {
            let offset = i64::from(row.get::<_, i32>(3)?) * MINUTE_MS;
            let start_local = row.get::<_, i64>(0)? + offset;
            let end_local = row.get::<_, i64>(1)? + offset;
            let measured = row.get(2)?;
            let scope = Scope::from_stored(row.get(4)?, row.get(5)?);
            let rule_version = row.get(6)?;
            for scope in scope.with_all() {
                totals
                    .entry((start_local.div_euclid(DAY_MS), scope))
                    .or_default()
                    .add(start_local, end_local, measured, rule_version);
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
