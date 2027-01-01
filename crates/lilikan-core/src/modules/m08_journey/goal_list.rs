//! Đọc danh sách mục tiêu và quản lý ghim mục tiêu.

use std::collections::HashSet;

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{StoryId, VolumeId},
    },
    foundation::n1_vault::storage::DbFile,
};

use super::{
    Journey,
    goals::{
        GoalMeasure, GoalPeriod, GoalScope, GoalState, goal_archived, load_goal, load_segments,
        validate_day,
    },
    pins::{self, PinKind},
    uuid_column,
};

/// Lần đổi chỉ tiêu đã hẹn mà chưa áp dụng.
#[derive(Clone, Debug, PartialEq)]
pub struct WaitingTarget {
    /// Ngày hẹn dạng YYYY-MM-DD. Mục tiêu tạm dừng hay ở Lưu trữ có thể còn lần hẹn đã qua ngày.
    pub start_day: String,
    /// Chỉ tiêu sẽ áp dụng.
    pub target: f64,
}

/// Mục tiêu trong danh sách, với chỉ tiêu đang áp tại ngày đọc.
#[derive(Clone, Debug, PartialEq)]
pub struct GoalItem {
    /// ID bền của mục tiêu.
    pub goal_id: Uuid,
    /// Đơn vị được theo dõi.
    pub measure: GoalMeasure,
    /// Phạm vi nhận hoạt động. Truyện hay Quyển có thể đã ở Lưu trữ hoặc không còn.
    pub scope: GoalScope,
    /// Chu kỳ đo.
    pub period: GoalPeriod,
    /// Trạng thái đang lưu.
    pub state: GoalState,
    /// Chỉ tiêu trọn kỳ đang áp. Ở Lưu trữ là chỉ tiêu cuối trước ngày Lưu trữ.
    pub target: f64,
    /// Lần hẹn đang chờ, nếu có.
    pub waiting: Option<WaitingTarget>,
    /// Có hàng ghim, kể cả khi đang ở Lưu trữ và không hiện trong danh sách ghim.
    pub pinned: bool,
    /// Mốc UTC khi tạo.
    pub created_utc_ms: UtcMs,
}

/// Mục tiêu đang ghim cùng thứ tự ghim.
#[derive(Clone, Debug, PartialEq)]
pub struct GoalPin {
    /// Mục tiêu được ghim.
    pub goal: GoalItem,
    /// Vị trí tương đối trong các ghim mục tiêu, số nhỏ đứng trước.
    pub sort: i64,
}

/// Truyện đang ở Lưu trữ cùng các Quyển của chúng. Mục tiêu nằm ở kho nhật ký nên phải đọc trước từ Workspace.
pub(super) struct StoredScopes(HashSet<Uuid>);

impl StoredScopes {
    /// Phạm vi của mục tiêu có đang ở Lưu trữ theo Truyện không.
    pub(super) fn hold(&self, scope: GoalScope) -> bool {
        match scope {
            GoalScope::All => false,
            GoalScope::Story(StoryId(id)) | GoalScope::Volume(VolumeId(id)) => self.0.contains(&id),
        }
    }
}

impl Journey<'_> {
    pub(super) fn stored_scopes(&self) -> Result<StoredScopes, AppError> {
        self.vault.read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare(
                "WITH stored AS (SELECT object_id AS id FROM objects
                                 WHERE kind = 'story' AND lifecycle = 'archived')
                 SELECT id FROM stored
                 UNION ALL SELECT volume_id FROM volumes WHERE story_id IN (SELECT id FROM stored)",
            )?;
            let ids = stmt.query_map([], |row| uuid_column(row, 0))?;
            Ok(StoredScopes(ids.collect::<Result<_, _>>()?))
        })
    }

    /// Đọc mục tiêu theo thời điểm tạo rồi ID, kể cả lúc M8 tắt. `scope` là đúng một Truyện,
    /// không gồm mục tiêu của Quyển trong Truyện đó; trống là mọi mục tiêu trong kho. Mục tiêu của Truyện
    /// đang ở Lưu trữ tạm vắng như mục tiêu ở Lưu trữ, khôi phục Truyện thì có lại (P-G31).
    /// Trả `input.invalid` khi `today` sai dạng.
    pub fn list_goals(
        &self,
        scope: Option<StoryId>,
        today: &str,
        include_archived: bool,
    ) -> Result<Vec<GoalItem>, AppError> {
        let stored = self.stored_scopes()?;
        self.vault.read(DbFile::Journal, |conn| {
            validate_day(conn, today, "today")?;
            let mut stmt = conn.prepare(
                "SELECT goal_id FROM journey_goals
                 WHERE (?1 IS NULL OR (scope_kind = 'story' AND scope_id = ?1))
                   AND (?2 OR state <> 'archived')
                 ORDER BY created_utc_ms, goal_id",
            )?;
            let rows = stmt.query_map(
                params![scope.map(|story| story.to_bytes()), include_archived],
                |row| uuid_column(row, 0),
            )?;
            let mut goals = Vec::new();
            for id in rows {
                let goal = read_item(conn, id?, today)?;
                if include_archived || !stored.hold(goal.scope) {
                    goals.push(goal);
                }
            }
            Ok(goals)
        })
    }

    /// Đọc ghim mục tiêu theo thứ tự ghim, bỏ qua mục tiêu ở Lưu trữ hoặc của Truyện ở Lưu trữ.
    /// Trả `input.invalid` khi `today` sai dạng.
    pub fn list_pinned_goals(&self, today: &str) -> Result<Vec<GoalPin>, AppError> {
        let stored = self.stored_scopes()?;
        self.vault.read(DbFile::Journal, |conn| {
            validate_day(conn, today, "today")?;
            let mut stmt = conn.prepare(
                "SELECT p.target_id, p.sort
                 FROM journey_pins AS p JOIN journey_goals AS g ON g.goal_id = p.target_id
                 WHERE p.pin_kind = 'goal' AND g.state <> 'archived'
                 ORDER BY p.sort, p.target_id",
            )?;
            let rows = stmt.query_map([], |row| Ok((uuid_column(row, 0)?, row.get(1)?)))?;
            let mut goals = Vec::new();
            for row in rows {
                let (id, sort) = row?;
                let goal = read_item(conn, id, today)?;
                if !stored.hold(goal.scope) {
                    goals.push(GoalPin { goal, sort });
                }
            }
            Ok(goals)
        })
    }

    /// Ghim mục tiêu vào cuối danh sách. Ghim lại giữ thứ tự đã có. ID thiếu trả
    /// `notfound.object`, ở Lưu trữ trả `conflict.state`, tính năng tắt trả `module.off`.
    pub fn pin_goal(&self, id: Uuid) -> Result<(), AppError> {
        self.write(|tx| {
            if load_goal(tx, id)?.state == GoalState::Archived {
                return Err(goal_archived());
            }
            pins::append(tx, PinKind::Goal, id)
        })
    }

    /// Gỡ ghim mục tiêu, kể cả khi ở Lưu trữ. Tính năng tắt trả `module.off`.
    pub fn unpin_goal(&self, id: Uuid) -> Result<(), AppError> {
        self.write(|tx| pins::remove(tx, PinKind::Goal, id))
    }

    /// Đổi thứ tự một ghim mục tiêu đã có. Ghim thiếu trả `notfound.object`,
    /// tính năng tắt trả `module.off`.
    pub fn set_goal_pin_sort(&self, id: Uuid, sort: i64) -> Result<(), AppError> {
        self.write(|tx| pins::set_sort(tx, PinKind::Goal, id, sort))
    }
}

fn read_item(conn: &Connection, id: Uuid, today: &str) -> Result<GoalItem, AppError> {
    let goal = load_goal(conn, id)?;
    let mut segments = load_segments(conn, id)?;
    // Lượt đọc không chốt đoạn chờ, nên tự tính lần hẹn đã chạy.
    let applied = segments.take_applied(goal.archived_day.as_deref(), today);
    let (pinned, created_utc_ms) = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM journey_pins WHERE pin_kind = 'goal' AND target_id = goal_id),
                created_utc_ms
         FROM journey_goals WHERE goal_id = ?1",
        [id.as_bytes()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(GoalItem {
        goal_id: id,
        measure: goal.measure,
        scope: goal.scope,
        period: goal.period,
        state: goal.state,
        target: applied.map_or(segments.current.target, |segment| segment.target),
        waiting: segments.waiting.map(|segment| WaitingTarget {
            start_day: segment.start_day,
            target: segment.target,
        }),
        pinned,
        created_utc_ms,
    })
}
