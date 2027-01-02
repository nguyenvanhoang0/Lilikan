//! Đọc tiến độ mục tiêu theo kỳ từ nhật ký N6 và xác nhận tiến độ N2.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::{
    common::{
        error::AppError,
        id::{LibraryId, StoryId},
    },
    foundation::n1_vault::storage::DbFile,
};

use super::{
    Journey,
    goals::{DayRange, GoalMeasure, GoalScope, load_goal, validate_day},
    optional_uuid_column, uuid_column,
};

pub(super) const MINUTE_MS: i64 = 60_000;
pub(super) const DAY_MS: i64 = 24 * 60 * MINUTE_MS;

/// Tình trạng đo của một ngày trong kỳ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalDayStatus {
    /// Có số đo, kể cả giá trị bằng 0.
    Measured,
    /// Đoạn chỉ tiêu được tác giả tạm dừng.
    Paused,
    /// Theo dõi tắt tại phạm vi mục tiêu hoặc phạm vi cha và ngày không có số nào.
    RecordingOff,
    /// Có quãng tắt ghi mà ngày vẫn có số (kèm số), hoặc chỉ tắt tại một phạm vi con và không có số nào.
    PartiallyUnmeasured,
    /// Phiên chạm ngày này nhưng N6 thiếu căn cứ tính thời lượng.
    Unmeasured,
}

/// Tiến độ trong một ngày có đoạn chỉ tiêu.
#[derive(Debug, PartialEq)]
pub struct GoalDayProgress {
    /// Ngày địa phương dạng YYYY-MM-DD.
    pub day: String,
    /// Chỉ tiêu nguyên kỳ của đoạn chứa ngày này.
    pub segment_target: f64,
    /// Số đo theo đơn vị của mục tiêu, rỗng khi ngày tạm dừng hoặc không có số nào đo được.
    pub value: Option<f64>,
    /// Tình trạng ngày dùng khi đánh giá kết quả.
    pub status: GoalDayStatus,
}

/// Tiến độ theo kỳ lịch chứa ngày được yêu cầu.
#[derive(Debug, PartialEq)]
pub struct GoalProgress {
    /// Ngày đầu kỳ.
    pub start_day: String,
    /// Ngày cuối kỳ, tính cả ngày này.
    pub end_day: String,
    /// Chỉ tiêu đã chia tỷ lệ theo các đoạn hoạt động, bỏ ngày tắt ghi không có số nào, và làm tròn lên.
    pub target: f64,
    /// Các ngày có đoạn chỉ tiêu, theo thứ tự tăng dần.
    pub days: Vec<GoalDayProgress>,
}

impl Journey<'_> {
    /// Đọc kỳ chứa `day` kể cả lúc M8 tắt. Khoảng đang tắt dùng mốc bền
    /// của N6. `tz_offset_min` là độ lệch lúc đọc xác nhận Chương của N2.
    /// Trả `input.invalid` cho ngày hoặc kỳ sai, `notfound.object` cho mục tiêu thiếu.
    pub fn read_goal_progress(
        &self,
        id: Uuid,
        day: &str,
        tz_offset_min: i32,
    ) -> Result<GoalProgress, AppError> {
        self.vault.read(DbFile::Journal, |journal| {
            validate_day(journal, day, "day")?;
            let goal = load_goal(journal, id)?;
            let range = goal.period.bounds(journal, day)?;
            let (period_start_ms, period_end_ms): (i64, i64) = journal.query_row(
                "SELECT unixepoch(?1) * 1000, unixepoch(?2, '+1 day') * 1000",
                params![range.start, range.end],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            let days = goal_days(journal, id, &range)?;
            let period_days = (period_end_ms - period_start_ms) / DAY_MS;
            let target = prorated_target(days.iter(), period_days);
            let mut progress = GoalProgress {
                start_day: range.start,
                end_day: range.end,
                target,
                days: Vec::with_capacity(days.len()),
            };
            if days.is_empty() {
                return Ok(progress);
            }
            let Some(query) = measure_query(goal.measure) else {
                let confirmations = self.vault.read(DbFile::Workspace, |workspace| {
                    chapter_confirmations(
                        workspace,
                        goal.scope,
                        period_start_ms,
                        period_end_ms,
                        tz_offset_min,
                    )
                })?;
                progress.days = days
                    .into_iter()
                    .map(|day| {
                        let count = confirmations.get(&day.date).copied().unwrap_or_default();
                        day.progress(GoalDayStatus::Measured, Some(count as f64))
                    })
                    .collect();
                return Ok(progress);
            };

            let volumes = match goal.scope {
                GoalScope::Story(story) => self.vault.read(DbFile::Workspace, |workspace| {
                    story_volumes(workspace, story)
                })?,
                _ => BTreeSet::new(),
            };
            let range = DayRange {
                start: progress.start_day.clone(),
                end: progress.end_day.clone(),
            };
            let manual = if goal.measure == GoalMeasure::Minutes {
                manual_minutes(journal, &range, goal.scope, &volumes)?
            } else {
                BTreeMap::new()
            };
            let gaps = tracking_gaps(journal, period_start_ms, period_end_ms, None, |kind, id| {
                goal_gap_reach(self.library, goal.scope, &volumes, kind, id)
            })?;
            let mut stmt = journal.prepare(query)?;
            let (kind, scope_id) = goal.scope.parts();
            let mut outcomes = Vec::with_capacity(days.len());
            for day in &days {
                let coverage = tracking_status(&gaps, day.start_ms);
                let amount: Option<f64> = if day.paused {
                    None
                } else {
                    stmt.query_row(params![day.date, kind, scope_id], |row| row.get(0))?
                };
                let amount = amount
                    .map(|amount| amount + manual.get(&day.date).copied().unwrap_or_default());
                // Cùng luật với Sản lượng (P-M95, phiếu P-F51): ngày có số thì giữ số dù có quãng tắt ghi;
                // chỉ ngày không có số nào mới là tắt ghi, để quãng tắt không bao giờ đọc ra 0.
                let (status, value) = match coverage {
                    GoalDayStatus::Measured if amount.is_none() && !day.paused => {
                        (GoalDayStatus::Unmeasured, None)
                    }
                    GoalDayStatus::Measured => (GoalDayStatus::Measured, amount),
                    off => match amount.filter(|amount| *amount > 0.0) {
                        Some(amount) => (GoalDayStatus::PartiallyUnmeasured, Some(amount)),
                        None => (off, None),
                    },
                };
                outcomes.push((status, value));
            }
            // Ngày tắt ghi không có số nào thì không tính vào chỉ tiêu tuần, tháng, như ngày tạm dừng (ca 5d).
            // Kỳ chỉ gồm ngày như vậy giữ nguyên chỉ tiêu, để màn không hiện chỉ tiêu 0.
            let counted = days
                .iter()
                .zip(&outcomes)
                .filter(|(_, (status, _))| *status != GoalDayStatus::RecordingOff)
                .map(|(day, _)| day);
            let counted_target = prorated_target(counted, period_days);
            if counted_target > 0.0 {
                progress.target = counted_target;
            }
            progress.days = days
                .into_iter()
                .zip(outcomes)
                .map(|(day, (status, value))| day.progress(status, value))
                .collect();
            Ok(progress)
        })
    }
}

struct ScheduledDay {
    date: String,
    start_ms: i64,
    segment_no: i64,
    target: f64,
    paused: bool,
}

impl ScheduledDay {
    fn progress(self, status: GoalDayStatus, value: Option<f64>) -> GoalDayProgress {
        GoalDayProgress {
            day: self.date,
            segment_target: self.target,
            value: if self.paused { None } else { value },
            status: if self.paused {
                GoalDayStatus::Paused
            } else {
                status
            },
        }
    }
}

fn goal_days(
    journal: &Connection,
    goal: Uuid,
    range: &DayRange,
) -> Result<Vec<ScheduledDay>, AppError> {
    // Nối đoạn đã áp dụng cuối đến đoạn chờ. Khi đang tạm dừng,
    // đoạn chờ chỉ có hiệu lực từ lúc tác giả tiếp tục.
    // Lưu trữ không đụng bảng đoạn: xét tạm dừng theo đoạn cuối, rồi cắt từ chính ngày Lưu trữ.
    let mut stmt = journal.prepare(
        "WITH RECURSIVE days(day) AS (
             SELECT ?2 UNION ALL SELECT date(day, '+1 day') FROM days WHERE day < ?3
         ), applied AS (
             SELECT period_no, start_day, end_day, target, paused, state,
                    ROW_NUMBER() OVER (ORDER BY start_day DESC, period_no DESC) AS newest
             FROM journey_goal_periods JOIN journey_goals USING (goal_id)
             WHERE goal_id = ?1 AND (end_day IS NULL OR end_day >= start_day)
         ), waiting AS (
             SELECT period_no, start_day, target, paused
             FROM journey_goal_periods JOIN journey_goals USING (goal_id)
             WHERE goal_id = ?1 AND end_day < start_day
               AND (state = 'active' OR (state = 'archived'
                    AND EXISTS (SELECT 1 FROM applied WHERE newest = 1 AND paused = 0)))
         ), schedule AS (
             SELECT period_no, start_day, target, paused,
                    CASE WHEN newest = 1 AND state IN ('active', 'paused', 'archived')
                         THEN (SELECT date(start_day, '-1 day') FROM waiting)
                         ELSE end_day END AS end_day
             FROM applied
             UNION ALL
             SELECT period_no, start_day, target, paused, NULL FROM waiting
         )
         SELECT day, unixepoch(day) * 1000, period_no, target, paused
         FROM days JOIN schedule
           ON start_day <= day AND (end_day IS NULL OR end_day >= day)
         JOIN journey_goals ON goal_id = ?1
         WHERE archived_day IS NULL OR day < archived_day
         ORDER BY day",
    )?;
    let rows = stmt.query_map(params![goal.as_bytes(), range.start, range.end], |row| {
        Ok(ScheduledDay {
            date: row.get(0)?,
            start_ms: row.get(1)?,
            segment_no: row.get(2)?,
            target: row.get(3)?,
            paused: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn prorated_target<'a>(days: impl Iterator<Item = &'a ScheduledDay>, period_days: i64) -> f64 {
    let mut segments = BTreeMap::new();
    for day in days.filter(|day| !day.paused) {
        let (_, count) = segments.entry(day.segment_no).or_insert((day.target, 0));
        *count += 1;
    }
    // Chỉ làm tròn sau khi chia cả kỳ. Cộng tử số trước để tránh sai số
    // ở các tỷ lệ lặp như 1/7 khi chỉ tiêu cả kỳ vốn là số nguyên.
    let weighted: f64 = segments
        .values()
        .map(|&(target, days)| target * f64::from(days))
        .sum();
    let period_days = period_days as f64;
    if weighted.is_finite() {
        return (weighted / period_days).ceil();
    }
    // Chỉ tiêu lớn vẫn biểu diễn được khi mỗi đoạn được chia tỷ lệ trước.
    let max_target = segments
        .values()
        .map(|&(target, _)| target)
        .fold(0.0, f64::max);
    segments
        .values()
        .map(|&(target, days)| target * (f64::from(days) / period_days))
        .sum::<f64>()
        .min(max_target)
        .ceil()
}

fn chapter_confirmations(
    workspace: &Connection,
    scope: GoalScope,
    start_ms: i64,
    end_ms: i64,
    tz_offset_min: i32,
) -> Result<BTreeMap<String, i64>, AppError> {
    // P-M50: N2 thu hồi hàng cũ đúng lúc xác nhận lại. Lần ngược từ mốc
    // còn hiệu lực trước khi lọc kỳ, kể cả khi đồng hồ chạy lùi.
    // P-C44: nối theo Doc của mốc, không theo ngôn ngữ lúc ghi. Doc đổi ngôn ngữ thì mốc đi theo,
    // còn bản dịch là Doc khác nên vẫn tính riêng.
    // UNION gộp các lượt trùng mili giây để không lặp vô hạn.
    let mut stmt = workspace.prepare(
        "WITH RECURSIVE drafts AS MATERIALIZED (
             SELECT p.context_id, p.chapter_id, p.doc_id,
                    p.confirmed_utc_ms, p.revoked_utc_ms
             FROM work_progress p
             JOIN contexts c USING (context_id)
             JOIN chapter_placements cp USING (context_id, chapter_id)
             WHERE c.context_kind = 'main' AND p.stage_code = 'draft_done'
               AND (?4 = 'all' OR (?4 = 'story' AND cp.story_id = ?5)
                               OR (?4 = 'volume' AND cp.volume_id = ?5))
         ), chain AS (
             SELECT context_id, chapter_id, doc_id, confirmed_utc_ms
             FROM drafts WHERE revoked_utc_ms IS NULL
             UNION
             SELECT d.context_id, d.chapter_id, d.doc_id, d.confirmed_utc_ms
             FROM chain c JOIN drafts d USING (context_id, chapter_id, doc_id)
             WHERE d.revoked_utc_ms = c.confirmed_utc_ms
         ), roots AS (
             SELECT * FROM chain
             EXCEPT
             SELECT context_id, chapter_id, doc_id, revoked_utc_ms
             FROM drafts WHERE revoked_utc_ms <> confirmed_utc_ms
         ), confirmations AS (
             SELECT MIN(confirmed_utc_ms) AS first_utc_ms
             FROM roots
             WHERE confirmed_utc_ms >= ?1 - ?3 AND confirmed_utc_ms < ?2 - ?3
             GROUP BY chapter_id
         )
         SELECT date((first_utc_ms + ?3) / 1000.0, 'unixepoch'), COUNT(*)
         FROM confirmations GROUP BY 1",
    )?;
    let (kind, id) = scope.parts();
    let offset_ms = i64::from(tz_offset_min) * MINUTE_MS;
    let rows = stmt.query_map(params![start_ms, end_ms, offset_ms, kind, id], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn measure_query(measure: GoalMeasure) -> Option<&'static str> {
    // N6 cộng chữ vào bảng ngày ngay khi ghi lô. Đọc số gộp để giữ đúng
    // phạm vi lúc làm và không cộng lại các hàng chi tiết.
    // Ngày có số trước P-C31 trống `words_typed`, giữ cách cũ gồm cả chữ dán.
    Some(match measure {
        GoalMeasure::Words => {
            "
            SELECT COALESCE((
                SELECT COALESCE(words_typed, words_added) FROM act_daily_totals
                WHERE day = ?1 AND scope_kind = ?2 AND scope_id = ifnull(?3, x'')
            ), 0)"
        }
        GoalMeasure::Sessions => {
            "
            SELECT CASE WHEN COUNT(*) > 0 THEN COUNT(ended_utc_ms) ELSE COALESCE((
                SELECT sessions FROM act_daily_totals
                WHERE day = ?1 AND scope_kind = ?2 AND scope_id = ifnull(?3, x'')
            ), 0) END
            FROM act_sessions
            WHERE local_day = ?1 AND session_kind = 'writing'
              AND (?2 = 'all' OR scope_id = ?3)"
        }
        GoalMeasure::Minutes => {
            // Giữ tổng ngày cho toàn Thư viện và dùng phạm vi phiên cho hàng cũ chưa tách.
            "
            SELECT CASE
                WHEN COUNT(*) = 0 THEN COALESCE((
                    SELECT active_min FROM act_daily_totals
                    WHERE day = ?1 AND scope_kind = ?2 AND scope_id = ifnull(?3, x'')
                ), 0)
                WHEN COUNT(active_ms) = COUNT(*) THEN SUM(active_ms) / 60000.0
            END
            FROM (
                SELECT CASE WHEN parts.session_id IS NULL THEN totals.active_ms
                            ELSE parts.active_ms END AS active_ms
                FROM act_session_day_totals AS totals JOIN act_sessions AS sessions USING (session_id)
                LEFT JOIN act_session_day_scope_totals AS parts
                  ON ?2 = 'story' AND parts.session_id = totals.session_id AND parts.day = totals.day
                WHERE totals.day = ?1 AND sessions.session_kind = 'writing'
                  AND sessions.ended_utc_ms IS NOT NULL
                  AND (?2 = 'all'
                       OR (parts.session_id IS NULL AND sessions.scope_id = ?3)
                       OR (parts.scope_kind = ?2 AND parts.scope_id = ?3))
            )"
        }
        // Chương được đọc từ Workspace bên trên.
        GoalMeasure::Chapters => return None,
    })
}

pub(super) fn story_volumes(
    workspace: &Connection,
    story: StoryId,
) -> Result<BTreeSet<Uuid>, AppError> {
    let mut stmt = workspace.prepare("SELECT volume_id FROM volumes WHERE story_id = ?1")?;
    let rows = stmt.query_map([story.to_bytes()], |row| uuid_column(row, 0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(super) fn manual_minutes(
    journal: &Connection,
    range: &DayRange,
    scope: GoalScope,
    volumes: &BTreeSet<Uuid>,
) -> Result<BTreeMap<String, f64>, AppError> {
    let mut stmt = journal.prepare(
        "SELECT day, scope_kind, scope_id, SUM(minutes)
         FROM journey_manual_entries WHERE day BETWEEN ?1 AND ?2
         GROUP BY day, scope_kind, scope_id",
    )?;
    let rows = stmt.query_map(params![range.start, range.end], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            optional_uuid_column(row, 2)?,
            row.get::<_, f64>(3)?,
        ))
    })?;
    let mut totals = BTreeMap::new();
    for row in rows {
        let (day, kind, id, minutes) = row?;
        if scope == GoalScope::All || matches_story_scope(scope, volumes, &kind, id) {
            *totals.entry(day).or_default() += minutes;
        }
    }
    Ok(totals)
}

fn matches_story_scope(
    scope: GoalScope,
    volumes: &BTreeSet<Uuid>,
    kind: &str,
    id: Option<Uuid>,
) -> bool {
    match (scope, kind, id) {
        (GoalScope::Story(story), "story", Some(id)) => story.0 == id,
        (GoalScope::Story(_), "volume", Some(id)) => volumes.contains(&id),
        _ => false,
    }
}

/// Khoảng tắt ghi chạm tới đâu của phạm vi đang đọc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GapReach {
    /// Tắt ở chính phạm vi đó hoặc ở phạm vi cha.
    Whole,
    /// Tắt ở một phạm vi con.
    Part,
}

pub(super) struct TrackingGap {
    pub local_start_ms: i64,
    pub local_end_ms: i64,
    pub reach: GapReach,
}

/// Khoảng tắt ghi chạm `[start_ms, end_ms)` theo giờ địa phương, bỏ khoảng mà `reach` trả rỗng.
/// `open_until_ms` là giờ địa phương mà khoảng đang tắt kéo tới; rỗng thì dừng ở mốc N6 đã ghi bền.
pub(super) fn tracking_gaps(
    journal: &Connection,
    start_ms: i64,
    end_ms: i64,
    open_until_ms: Option<i64>,
    reach: impl Fn(&str, Uuid) -> Option<GapReach>,
) -> Result<Vec<TrackingGap>, AppError> {
    // Khoảng đang mở dùng mốc N6 đã tiến theo đồng hồ đơn điệu.
    // Tính cả mốc quan sát cuối của khoảng mở, kể cả ngay khi vừa tắt ghi.
    let mut stmt = journal.prepare(
        "WITH gaps AS (
             SELECT scope_kind, scope_id,
                    start_utc_ms + tz_offset_min * ?3 AS local_start_ms,
                    COALESCE(end_utc_ms + tz_offset_min * ?3,
                             max(COALESCE(last_seen_utc_ms, start_utc_ms) + 1 + tz_offset_min * ?3,
                                 COALESCE(?4, 0))) AS local_end_ms
             FROM act_unmeasured WHERE reason_code = 'recording_off'
         )
         SELECT scope_kind, scope_id, local_start_ms, local_end_ms FROM gaps
         WHERE local_start_ms < ?2 AND local_end_ms > ?1 AND local_start_ms < local_end_ms",
    )?;
    let rows = stmt.query_map(params![start_ms, end_ms, MINUTE_MS, open_until_ms], |row| {
        Ok((
            row.get::<_, String>(0)?,
            uuid_column(row, 1)?,
            row.get(2)?,
            row.get(3)?,
        ))
    })?;
    let mut gaps = Vec::new();
    for row in rows {
        let (kind, id, local_start_ms, local_end_ms) = row?;
        if let Some(reach) = reach(&kind, id) {
            gaps.push(TrackingGap {
                local_start_ms,
                local_end_ms,
                reach,
            });
        }
    }
    Ok(gaps)
}

pub(super) fn goal_gap_reach(
    library: LibraryId,
    scope: GoalScope,
    volumes: &BTreeSet<Uuid>,
    kind: &str,
    id: Uuid,
) -> Option<GapReach> {
    match (scope, kind) {
        (_, "library") if id == library.0 => Some(GapReach::Whole),
        (GoalScope::Story(story), "story") if id == story.0 => Some(GapReach::Whole),
        (GoalScope::All, "story" | "volume") => Some(GapReach::Part),
        (GoalScope::Story(_), "volume") if volumes.contains(&id) => Some(GapReach::Part),
        _ => None,
    }
}

fn tracking_status(gaps: &[TrackingGap], start_ms: i64) -> GoalDayStatus {
    let mut status = GoalDayStatus::Measured;
    for gap in gaps {
        if gap.local_start_ms < start_ms + DAY_MS && gap.local_end_ms > start_ms {
            match gap.reach {
                GapReach::Whole => return GoalDayStatus::RecordingOff,
                GapReach::Part => status = GoalDayStatus::PartiallyUnmeasured,
            }
        }
    }
    status
}
