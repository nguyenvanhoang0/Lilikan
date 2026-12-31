//! M8 · Hành trình viết. M8 sở hữu bảng journey_* trong journal.sqlite3.
//! Phiên và quãng viết do N6 ghi, M8 chỉ đọc.

use rusqlite::{Connection, Transaction};
use uuid::Uuid;

use crate::{
    common::{error::AppError, id::LibraryId},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::{ScopeTarget, read_scope_features},
    },
};

pub mod commands;
mod goal_list;
mod goal_progress;
mod goals;
mod milestones;
mod output;
mod pins;
mod session_notes;
mod sessions;

pub use goal_list::{GoalItem, GoalPin, WaitingTarget};
pub use goal_progress::{GoalDayProgress, GoalDayStatus, GoalProgress};
pub use goals::{CreateGoal, GoalMeasure, GoalPeriod, GoalScope, GoalState};
pub use milestones::{Milestone, MilestonePin, MilestoneScope};
pub use output::{
    OutputAmounts, OutputDay, OutputDayStatus, OutputQuery, OutputReport, OutputScope,
};
pub use session_notes::SessionNote;
pub use sessions::{SessionDoc, SessionReport, SessionTarget, WritingSession};

#[cfg(test)]
mod tests;

/// Giờ tạo sau cùng của mục tiêu, cột mốc, ghi chú và việc ghi tay, đọc trên một tệp nhật ký bất kỳ.
pub fn last_journey_write_utc_ms(journal: &Connection) -> Result<Option<i64>, AppError> {
    Ok(journal.query_row(
        "SELECT max(at) FROM (
           SELECT max(created_utc_ms) AS at FROM journey_goals
           UNION ALL SELECT max(created_utc_ms) FROM journey_milestones
           UNION ALL SELECT max(created_utc_ms) FROM journey_session_notes
           UNION ALL SELECT max(created_utc_ms) FROM journey_manual_entries)",
        [],
        |row| row.get(0),
    )?)
}

/// Ca dùng Hành trình viết trong một kho. Mọi lượt ghi kiểm tính năng tại Thư viện.
pub struct Journey<'a> {
    vault: &'a Vault,
    library: LibraryId,
}

impl<'a> Journey<'a> {
    /// Dùng Thư viện của kho làm nguồn cấu hình ghi. Đọc lịch sử không cần bật tính năng.
    pub fn new(vault: &'a Vault, library: LibraryId) -> Self {
        Self { vault, library }
    }

    fn write<T>(
        &self,
        operation: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.vault.write(DbFile::Journal, |tx| {
            // Kiểm sau khi đã vào hàng ghi journal để lượt chờ không dùng cờ đã cũ.
            let enabled = self.vault.read(DbFile::Workspace, |conn| {
                let features = read_scope_features(conn, ScopeTarget::Library(self.library))?;
                Ok(features
                    .get("jour.goal")
                    .is_some_and(|feature| feature.value))
            })?;
            if !enabled {
                return Err(AppError::new("module.off").with_detail("jour.goal"));
            }
            operation(tx)
        })
    }
}

// MHT-01: từ chối trước khi công bố qua IPC hoặc ghi số không thể gửi lại.
const MAX_SAFE_INTEGER: i64 = (1_i64 << 53) - 1;

fn check_number(value: i64, field: &str) -> Result<(), AppError> {
    if !(-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&value) {
        let mut error = AppError::new("input.invalid");
        error.fields = Some(vec![crate::common::error::FieldError {
            field: field.into(),
            reason_key: "invalid".into(),
        }]);
        return Err(error);
    }
    Ok(())
}

fn require_changed(rows: usize, detail: &str) -> Result<(), AppError> {
    if rows == 0 {
        return Err(AppError::new("notfound.object").with_detail(detail));
    }
    Ok(())
}

fn uuid_column(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Uuid> {
    row.get(index).map(Uuid::from_bytes)
}

fn optional_uuid_column(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<Uuid>> {
    row.get::<_, Option<[u8; 16]>>(index)
        .map(|bytes| bytes.map(Uuid::from_bytes))
}
