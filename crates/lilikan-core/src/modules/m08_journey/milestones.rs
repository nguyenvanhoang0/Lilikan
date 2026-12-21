//! Quản lý cột mốc và ghim cột mốc do M8 sở hữu.

use rusqlite::{OptionalExtension, Row, params, types::Type};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::StoryId,
    },
    foundation::n1_vault::storage::DbFile,
};

use super::{Journey, optional_uuid_column, require_changed, uuid_column};

/// Phạm vi cột mốc. Cột mốc cá nhân không mang ID Truyện.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MilestoneScope {
    /// Cột mốc riêng của tác giả.
    Personal,
    /// Cột mốc gắn với Truyện theo ID.
    Story(StoryId),
}

/// Cột mốc cá nhân hoặc của Truyện.
#[derive(Debug, PartialEq, Eq)]
pub struct Milestone {
    /// ID bền của cột mốc.
    pub milestone_id: Uuid,
    /// Tên tác giả đặt.
    pub name: String,
    /// Phạm vi tác giả chọn lúc tạo.
    pub scope: MilestoneScope,
    /// Ngày đạt dạng YYYY-MM-DD, nếu tác giả đã đặt.
    pub reached_day: Option<String>,
    /// Cột mốc ẩn được giữ lại và không hiện trong danh sách ghim.
    pub hidden: bool,
    /// Mốc UTC lúc tạo.
    pub created_utc_ms: UtcMs,
}

/// Cột mốc đang hiện cùng thứ tự ghim.
#[derive(Debug, PartialEq, Eq)]
pub struct MilestonePin {
    /// Cột mốc được ghim.
    pub milestone: Milestone,
    /// Vị trí tương đối, số nhỏ đứng trước.
    pub sort: i64,
}

impl Journey<'_> {
    /// Đọc cột mốc trong kho, gồm cả mục ẩn để tác giả có thể hiện lại.
    /// Lỗi đọc dùng mã của Vault.
    pub fn list_milestones(&self) -> Result<Vec<Milestone>, AppError> {
        self.vault.read(DbFile::Journal, |conn| {
            let mut stmt = conn.prepare(
                "SELECT milestone_id, name, scope_kind, scope_id, reached_day, hidden, created_utc_ms
                 FROM journey_milestones ORDER BY created_utc_ms DESC, milestone_id",
            )?;
            let rows = stmt.query_map([], decode_milestone)?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Tạo cột mốc và trả ID. Tính năng tắt trả `conflict.state`.
    pub fn create_milestone(
        &self,
        scope: MilestoneScope,
        name: &str,
        created_utc_ms: UtcMs,
    ) -> Result<Uuid, AppError> {
        self.create_with_id(Uuid::new_v4(), scope, name, created_utc_ms)
    }

    pub(super) fn create_with_id(
        &self,
        id: Uuid,
        scope: MilestoneScope,
        name: &str,
        created_utc_ms: UtcMs,
    ) -> Result<Uuid, AppError> {
        self.write(|tx| {
            let (scope_kind, scope_id) = match scope {
                MilestoneScope::Personal => ("personal", None),
                MilestoneScope::Story(story) => ("story", Some(story.to_bytes())),
            };
            if let Some(matches) = tx
                .query_row(
                    "SELECT name=?2 AND scope_kind=?3 AND scope_id IS ?4
                 FROM journey_milestones WHERE milestone_id=?1",
                    params![id.as_bytes(), name, scope_kind, scope_id],
                    |row| row.get::<_, bool>(0),
                )
                .optional()?
            {
                return if matches {
                    Ok(id)
                } else {
                    Err(AppError::new("conflict.state"))
                };
            }
            tx.execute(
                "INSERT INTO journey_milestones
                 (milestone_id, name, scope_kind, scope_id, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id.as_bytes(), name, scope_kind, scope_id, created_utc_ms],
            )?;
            Ok(id)
        })
    }

    /// Đổi tên cột mốc. ID thiếu trả `notfound.object`, tính năng tắt trả `conflict.state`.
    pub fn rename_milestone(&self, id: Uuid, name: &str) -> Result<(), AppError> {
        self.write(|tx| {
            require_changed(
                tx.execute(
                    "UPDATE journey_milestones SET name = ?2 WHERE milestone_id = ?1",
                    params![id.as_bytes(), name],
                )?,
                "Milestone not found",
            )
        })
    }

    /// Đặt hoặc bỏ ngày đạt. Ngày sai trả `input.invalid`, ID thiếu trả `notfound.object`,
    /// tính năng tắt trả `conflict.state`.
    pub fn set_milestone_reached_day(&self, id: Uuid, day: Option<&str>) -> Result<(), AppError> {
        self.write(|tx| {
            // So ngày đã chuẩn hóa để từ chối cả ngày lệch tháng lẫn chuỗi sai dạng.
            let valid: bool =
                tx.query_row("SELECT date(?1, '+0 days') IS ?1", [day], |row| row.get(0))?;
            if !valid {
                let mut error = AppError::new("input.invalid");
                error.fields = Some(vec![FieldError {
                    field: "reached_day".into(),
                    reason_key: "invalid".into(),
                }]);
                return Err(error);
            }
            require_changed(
                tx.execute(
                    "UPDATE journey_milestones SET reached_day = ?2 WHERE milestone_id = ?1",
                    params![id.as_bytes(), day],
                )?,
                "Milestone not found",
            )
        })
    }

    /// Ẩn hoặc hiện cột mốc, giữ nguyên ghim đã có. ID thiếu trả `notfound.object`,
    /// tính năng tắt trả `conflict.state`.
    pub fn set_milestone_hidden(&self, id: Uuid, hidden: bool) -> Result<(), AppError> {
        self.write(|tx| {
            require_changed(
                tx.execute(
                    "UPDATE journey_milestones SET hidden = ?2 WHERE milestone_id = ?1",
                    params![id.as_bytes(), hidden],
                )?,
                "Milestone not found",
            )
        })
    }

    /// Ghim cột mốc vào cuối danh sách. Ghim lại giữ thứ tự đã có. Vượt miền số IPC trả `input.invalid`.
    /// ID thiếu trả `notfound.object`, cột mốc ẩn hoặc tính năng tắt trả `conflict.state`.
    pub fn pin_milestone(&self, id: Uuid) -> Result<(), AppError> {
        self.write(|tx| {
            let hidden: bool = tx
                .query_row(
                    "SELECT hidden FROM journey_milestones WHERE milestone_id = ?1",
                    [id.as_bytes()],
                    |row| row.get(0),
                )
                .optional()?
                .ok_or_else(|| {
                    AppError::new("notfound.object").with_detail("Milestone not found")
                })?;
            if hidden {
                return Err(AppError::new("conflict.state").with_detail("Milestone is hidden"));
            }
            if tx
                .prepare("SELECT 1 FROM journey_pins WHERE pin_kind='milestone' AND target_id=?1")?
                .exists([id.as_bytes()])?
            {
                return Ok(());
            }
            let last: i64 = tx.query_row(
                "SELECT COALESCE(MAX(sort), -1) FROM journey_pins WHERE pin_kind='milestone'",
                [],
                |row| row.get(0),
            )?;
            let next = last.saturating_add(1);
            super::check_number(next, "sort")?;
            tx.execute(
                "INSERT INTO journey_pins (pin_kind, target_id, sort) VALUES ('milestone', ?1, ?2)",
                params![id.as_bytes(), next],
            )?;
            Ok(())
        })
    }

    /// Gỡ ghim cột mốc, kể cả đã ẩn. Tính năng tắt trả `conflict.state`.
    pub fn unpin_milestone(&self, id: Uuid) -> Result<(), AppError> {
        self.write(|tx| {
            tx.execute(
                "DELETE FROM journey_pins WHERE pin_kind = 'milestone' AND target_id = ?1",
                [id.as_bytes()],
            )?;
            Ok(())
        })
    }

    /// Đổi thứ tự một ghim đã có. Ghim thiếu trả `notfound.object`,
    /// tính năng tắt trả `conflict.state`.
    pub fn set_milestone_pin_sort(&self, id: Uuid, sort: i64) -> Result<(), AppError> {
        self.write(|tx| Self::set_pin_sort(tx, id, sort))
    }

    pub(super) fn set_pin_sort(
        tx: &rusqlite::Transaction<'_>,
        id: Uuid,
        sort: i64,
    ) -> Result<(), AppError> {
        require_changed(
            tx.execute(
                "UPDATE journey_pins SET sort = ?2 WHERE pin_kind = 'milestone' AND target_id = ?1",
                params![id.as_bytes(), sort],
            )?,
            "Milestone pin not found",
        )
    }

    /// Đọc ghim cột mốc đang hiện theo thứ tự ghim, dùng ID để phân xử khi bằng nhau.
    /// Lỗi đọc dùng mã của Vault.
    pub fn list_pinned_milestones(&self) -> Result<Vec<MilestonePin>, AppError> {
        self.vault.read(DbFile::Journal, |conn| {
            let mut stmt = conn.prepare(
                "SELECT m.milestone_id, m.name, m.scope_kind, m.scope_id, m.reached_day,
                        m.hidden, m.created_utc_ms, p.sort
                 FROM journey_pins AS p JOIN journey_milestones AS m ON m.milestone_id = p.target_id
                 WHERE p.pin_kind = 'milestone' AND m.hidden = 0
                 ORDER BY p.sort, p.target_id",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(MilestonePin {
                    milestone: decode_milestone(row)?,
                    sort: row.get(7)?,
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }
}

fn decode_milestone(row: &Row<'_>) -> rusqlite::Result<Milestone> {
    let kind: String = row.get(2)?;
    let scope = match (kind.as_str(), optional_uuid_column(row, 3)?) {
        ("personal", None) => MilestoneScope::Personal,
        ("story", Some(id)) => MilestoneScope::Story(StoryId(id)),
        _ => {
            return Err(rusqlite::Error::FromSqlConversionFailure(
                3,
                Type::Blob,
                "Milestone scope and ID do not match".into(),
            ));
        }
    };
    Ok(Milestone {
        milestone_id: uuid_column(row, 0)?,
        name: row.get(1)?,
        scope,
        reached_day: row.get(4)?,
        hidden: row.get(5)?,
        created_utc_ms: row.get(6)?,
    })
}
