//! Các đoạn chỉ tiêu của mục tiêu Hành trình viết do M8 sở hữu.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{StoryId, VolumeId},
    },
    foundation::n1_vault::storage::DbFile,
};

use super::Journey;

/// Đơn vị đo của mục tiêu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalMeasure {
    /// Tổng chữ thêm do N6 ghi.
    Words,
    /// Phút viết đã đo và ghi thủ công.
    Minutes,
    /// Số phiên viết đã khép.
    Sessions,
    /// Số Chương đã xác nhận hoàn thành bản thảo.
    Chapters,
}

/// Phạm vi đo mục tiêu. Quyển chỉ hỗ trợ đo theo Chương.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalScope {
    /// Toàn Thư viện, gồm bản thảo độc lập.
    All,
    /// Một Truyện.
    Story(StoryId),
    /// Một Quyển trong Truyện.
    Volume(VolumeId),
}

/// Chu kỳ lịch dùng để đo mục tiêu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalPeriod {
    /// Một ngày địa phương.
    Day,
    /// Thứ Hai đến Chủ Nhật.
    Week,
    /// Tháng dương lịch.
    Month,
    /// Kỳ tùy chọn, chưa được hỗ trợ trong v0.
    Custom,
}

/// Dữ liệu tạo mục tiêu với đoạn chỉ tiêu đầu tiên.
#[derive(Clone, Copy, Debug)]
pub struct CreateGoal<'a> {
    /// Đơn vị được theo dõi.
    pub measure: GoalMeasure,
    /// Phạm vi nhận hoạt động.
    pub scope: GoalScope,
    /// Chu kỳ đo.
    pub period: GoalPeriod,
    /// Ngày đầu của đoạn chỉ tiêu, dạng YYYY-MM-DD.
    pub start_day: &'a str,
    /// Chỉ tiêu dương và hữu hạn cho một kỳ trọn vẹn.
    pub target: f64,
    /// Mốc UTC khi tạo.
    pub created_utc_ms: UtcMs,
}

impl Journey<'_> {
    /// Tạo mục tiêu cùng đoạn đầu trong một giao dịch. Trả `input.invalid` cho
    /// ngày, chỉ tiêu hoặc cách đo ngoài miền v0 và `conflict.state` khi tắt M8.
    pub fn create_goal(&self, request: CreateGoal<'_>) -> Result<Uuid, AppError> {
        self.write(|tx| {
            validate_day(tx, request.start_day, "start_day")?;
            validate_target(request.target)?;
            if request.period == GoalPeriod::Custom {
                return Err(invalid("period_kind"));
            }
            if matches!(request.scope, GoalScope::Volume(_))
                && request.measure != GoalMeasure::Chapters
            {
                return Err(invalid("measure"));
            }
            let (scope_kind, scope_id) = request.scope.parts();
            if request.scope != GoalScope::All {
                self.vault.read(DbFile::Workspace, |conn| {
                    let exists: bool = conn.query_row(
                        "SELECT CASE WHEN ?1 = 'story' THEN EXISTS (
                           SELECT 1 FROM stories WHERE story_id = ?2
                         ) ELSE EXISTS (SELECT 1 FROM volumes WHERE volume_id = ?2) END",
                        params![scope_kind, scope_id],
                        |row| row.get(0),
                    )?;
                    if !exists {
                        return Err(
                            AppError::new("notfound.object").with_detail("Goal scope not found")
                        );
                    }
                    Ok(())
                })?;
            }
            let id = Uuid::new_v4();
            tx.execute(
                "INSERT INTO journey_goals
                 (goal_id, measure, scope_kind, scope_id, period_kind, created_utc_ms, last_written_day)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    id.as_bytes(),
                    request.measure.code(),
                    scope_kind,
                    scope_id,
                    request.period.code(),
                    request.created_utc_ms,
                    request.start_day
                ],
            )?;
            insert_segment(
                tx,
                id,
                1,
                request.start_day,
                None,
                request.target,
                false,
            )?;
            Ok(id)
        })
    }

    /// Đổi chỉ tiêu từ ngày chọn hoặc từ kỳ kế tiếp, thay đoạn chờ trong cùng giao dịch.
    /// Trả `conflict.state` nếu đồng hồ lùi và ngày chọn đã được ghi nhận.
    pub fn change_goal_target(
        &self,
        id: Uuid,
        today: &str,
        effective_day: Option<&str>,
        target: f64,
    ) -> Result<(), AppError> {
        self.write(|tx| {
            validate_target(target)?;
            let goal = load_goal(tx, id)?;
            let timeline = timeline_for_write(tx, id, today, &goal)?;
            let date = if let Some(day) = effective_day {
                validate_day(tx, day, "effective_day")?;
                day.to_owned()
            } else {
                let range = goal.period.bounds(tx, today)?;
                tx.query_row("SELECT date(?1, '+1 day')", [&range.end], |row| row.get(0))?
            };
            if timeline.clock_rewound && date <= timeline.recorded_through {
                return Err(AppError::new("conflict.state")
                    .with_detail("Goal target has already taken effect on the requested date"));
            }
            if date < timeline.current.start_day {
                return Err(invalid("effective_day"));
            }

            let next = next_segment_no(tx, id)?;
            remove_waiting(tx, id, timeline.waiting.as_ref())?;
            if timeline.current.paused || date > timeline.recorded_through {
                let before = day_before(tx, &date)?;
                insert_segment(tx, id, next, &date, Some(&before), target, false)?;
            } else {
                close_segment(tx, id, &timeline.current, &date)?;
                insert_segment(tx, id, next, &date, None, target, false)?;
            }
            record_goal_day(tx, id, &timeline.recorded_through)
        })
    }

    /// Tạm dừng hoặc tiếp tục từ hôm nay. Tiếp tục nhận chỉ tiêu đã hẹn nếu đã tới ngày hẹn.
    /// Đổi trạng thái và đoạn trong một giao dịch. Ngày lùi trả `conflict.state`.
    pub fn set_goal_paused(&self, id: Uuid, today: &str, paused: bool) -> Result<(), AppError> {
        self.write(|tx| {
            let goal = load_goal(tx, id)?;
            let timeline = timeline_for_write(tx, id, today, &goal)?;
            if timeline.clock_rewound {
                return Err(AppError::new("conflict.state").with_detail(
                    "Cannot change goal pause on a date before its recorded history",
                ));
            }
            let current = timeline.current;
            if current.paused == paused {
                return record_goal_day(tx, id, today);
            }

            let next = next_segment_no(tx, id)?;
            let due = timeline
                .waiting
                .filter(|segment| !paused && segment.start_day.as_str() <= today);
            let target = due
                .as_ref()
                .map_or(current.target, |segment| segment.target);
            remove_waiting(tx, id, due.as_ref())?;
            close_segment(tx, id, &current, today)?;
            insert_segment(tx, id, next, today, None, target, paused)?;
            tx.execute(
                "UPDATE journey_goals SET state = ?2, last_written_day = ?3 WHERE goal_id = ?1",
                params![
                    id.as_bytes(),
                    if paused { "paused" } else { "active" },
                    today
                ],
            )?;
            Ok(())
        })
    }
}

impl GoalMeasure {
    fn code(self) -> &'static str {
        match self {
            Self::Words => "words",
            Self::Minutes => "minutes",
            Self::Sessions => "sessions",
            Self::Chapters => "chapters",
        }
    }
}

impl GoalScope {
    pub(super) fn parts(self) -> (&'static str, Option<[u8; 16]>) {
        match self {
            Self::All => ("all", None),
            Self::Story(id) => ("story", Some(id.to_bytes())),
            Self::Volume(id) => ("volume", Some(id.to_bytes())),
        }
    }
}

impl GoalPeriod {
    fn code(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Custom => "custom",
        }
    }

    pub(super) fn bounds(self, conn: &Connection, day: &str) -> Result<DayRange, AppError> {
        if self == Self::Custom {
            return Err(invalid("period_kind"));
        }
        Ok(conn.query_row(
            "SELECT CASE ?2 WHEN 'day' THEN ?1
                            WHEN 'week' THEN date(?1, '-6 days', 'weekday 1')
                            WHEN 'month' THEN date(?1, 'start of month') END,
                    CASE ?2 WHEN 'day' THEN ?1
                            WHEN 'week' THEN date(?1, 'weekday 0')
                            WHEN 'month' THEN date(?1, 'start of month', '+1 month', '-1 day') END",
            params![day, self.code()],
            |row| {
                Ok(DayRange {
                    start: row.get(0)?,
                    end: row.get(1)?,
                })
            },
        )?)
    }
}

pub(super) struct DayRange {
    pub start: String,
    pub end: String,
}

pub(super) struct Goal {
    pub measure: GoalMeasure,
    pub scope: GoalScope,
    pub period: GoalPeriod,
    state: String,
    last_written_day: Option<String>,
}

pub(super) fn load_goal(conn: &Connection, id: Uuid) -> Result<Goal, AppError> {
    let (measure, scope, scope_id, period, state, last_written_day) = conn
        .query_row(
            "SELECT measure, scope_kind, scope_id, period_kind, state, last_written_day
         FROM journey_goals WHERE goal_id = ?1",
            [id.as_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    super::optional_uuid_column(row, 2)?,
                    row.get::<_, String>(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Goal not found"))?;
    let measure = match measure.as_str() {
        "words" => GoalMeasure::Words,
        "minutes" => GoalMeasure::Minutes,
        "sessions" => GoalMeasure::Sessions,
        "chapters" => GoalMeasure::Chapters,
        _ => return Err(AppError::new("db.integrity").with_detail("Unknown goal measure")),
    };
    let scope = match (scope.as_str(), scope_id) {
        ("all", None) => GoalScope::All,
        ("story", Some(id)) => GoalScope::Story(StoryId(id)),
        ("volume", Some(id)) if measure == GoalMeasure::Chapters => GoalScope::Volume(VolumeId(id)),
        _ => return Err(AppError::new("db.integrity").with_detail("Invalid goal scope")),
    };
    let period = match period.as_str() {
        "day" => GoalPeriod::Day,
        "week" => GoalPeriod::Week,
        "month" => GoalPeriod::Month,
        "custom" => GoalPeriod::Custom,
        _ => return Err(AppError::new("db.integrity").with_detail("Unknown goal period")),
    };
    Ok(Goal {
        measure,
        scope,
        period,
        state,
        last_written_day,
    })
}

pub(super) fn validate_day(conn: &Connection, day: &str, field: &str) -> Result<(), AppError> {
    let valid: bool =
        conn.query_row("SELECT date(?1, '+0 days') IS ?1", [day], |row| row.get(0))?;
    if !valid {
        return Err(invalid(field));
    }
    Ok(())
}

fn validate_target(target: f64) -> Result<(), AppError> {
    if !target.is_finite() || target <= 0.0 {
        return Err(invalid("target"));
    }
    Ok(())
}

fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.to_owned(),
        reason_key: "invalid".into(),
    }]);
    error
}

struct Segment {
    number: i64,
    start_day: String,
    target: f64,
    paused: bool,
}

struct Timeline {
    current: Segment,
    waiting: Option<Segment>,
    recorded_through: String,
    clock_rewound: bool,
}

fn timeline_for_write(
    tx: &Transaction<'_>,
    id: Uuid,
    today: &str,
    goal: &Goal,
) -> Result<Timeline, AppError> {
    validate_day(tx, today, "today")?;
    if !matches!(goal.state.as_str(), "active" | "paused") {
        return Err(AppError::new("conflict.state").with_detail("Goal is closed"));
    }
    // Đoạn chờ chưa áp dụng nên có khoảng ngày rỗng ngay trước ngày hẹn.
    let mut current = tx
        .query_row(
            "SELECT period_no, start_day, target, paused
         FROM journey_goal_periods
         WHERE goal_id = ?1 AND (end_day IS NULL OR end_day >= start_day)
         ORDER BY start_day DESC, period_no DESC LIMIT 1",
            [id.as_bytes()],
            decode_segment,
        )
        .optional()?
        .ok_or_else(|| {
            AppError::new("conflict.state").with_detail("Goal has no effective segment")
        })?;
    let mut waiting = tx
        .query_row(
            "SELECT period_no, start_day, target, paused
         FROM journey_goal_periods WHERE goal_id = ?1 AND end_day < start_day",
            [id.as_bytes()],
            decode_segment,
        )
        .optional()?;

    if current.paused != (goal.state == "paused") {
        return Err(AppError::new("conflict.state")
            .with_detail("Goal state differs from effective segment"));
    }
    let previous_day = goal
        .last_written_day
        .as_deref()
        .unwrap_or(&current.start_day);
    let clock_rewound = today < previous_day;
    let recorded_through = today.max(previous_day).to_owned();
    if !clock_rewound
        && !current.paused
        && waiting
            .as_ref()
            .is_some_and(|segment| segment.start_day.as_str() <= today)
        && let Some(due) = waiting.take()
    {
        close_segment(tx, id, &current, &due.start_day)?;
        tx.execute(
            "UPDATE journey_goal_periods SET end_day = NULL WHERE goal_id = ?1 AND period_no = ?2",
            params![id.as_bytes(), due.number],
        )?;
        current = due;
    }
    Ok(Timeline {
        current,
        waiting,
        recorded_through,
        clock_rewound,
    })
}

fn decode_segment(row: &rusqlite::Row<'_>) -> rusqlite::Result<Segment> {
    Ok(Segment {
        number: row.get(0)?,
        start_day: row.get(1)?,
        target: row.get(2)?,
        paused: row.get(3)?,
    })
}

fn record_goal_day(tx: &Transaction<'_>, id: Uuid, day: &str) -> Result<(), AppError> {
    tx.execute(
        "UPDATE journey_goals SET last_written_day = ?2 WHERE goal_id = ?1",
        params![id.as_bytes(), day],
    )?;
    Ok(())
}

fn remove_waiting(
    tx: &Transaction<'_>,
    id: Uuid,
    waiting: Option<&Segment>,
) -> Result<(), AppError> {
    if let Some(waiting) = waiting {
        tx.execute(
            "DELETE FROM journey_goal_periods WHERE goal_id = ?1 AND period_no = ?2",
            params![id.as_bytes(), waiting.number],
        )?;
    }
    Ok(())
}

fn day_before(conn: &Connection, day: &str) -> Result<String, AppError> {
    Ok(conn.query_row("SELECT date(?1, '-1 day')", [day], |row| row.get(0))?)
}

fn next_segment_no(tx: &Transaction<'_>, id: Uuid) -> Result<i64, AppError> {
    let last: i64 = tx.query_row(
        "SELECT MAX(period_no) FROM journey_goal_periods WHERE goal_id = ?1",
        [id.as_bytes()],
        |row| row.get(0),
    )?;
    last.checked_add(1)
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Goal segment number overflow"))
}

fn close_segment(
    tx: &Transaction<'_>,
    id: Uuid,
    segment: &Segment,
    at: &str,
) -> Result<(), AppError> {
    if segment.start_day == at {
        // Đổi đúng ngày đầu: đoạn cũ không có ngày nào trước mốc cắt.
        tx.execute(
            "DELETE FROM journey_goal_periods WHERE goal_id = ?1 AND period_no = ?2",
            params![id.as_bytes(), segment.number],
        )?;
    } else {
        tx.execute(
            "UPDATE journey_goal_periods SET end_day = date(?3, '-1 day')
             WHERE goal_id = ?1 AND period_no = ?2",
            params![id.as_bytes(), segment.number, at],
        )?;
    }
    Ok(())
}

fn insert_segment(
    tx: &Transaction<'_>,
    id: Uuid,
    number: i64,
    start: &str,
    end: Option<&str>,
    target: f64,
    paused: bool,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO journey_goal_periods (goal_id, period_no, start_day, end_day, target, paused)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id.as_bytes(), number, start, end, target, paused],
    )?;
    Ok(())
}
