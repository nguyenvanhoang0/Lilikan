//! Ghim của Hành trình viết. Mỗi loại ghim xếp thứ tự riêng trong `journey_pins`.

use rusqlite::{Transaction, params};
use uuid::Uuid;

use crate::common::error::AppError;

use super::{check_number, require_changed};

/// Loại đối tượng được ghim, theo tập `pin_kind` của DDL.
#[derive(Clone, Copy)]
pub(super) enum PinKind {
    Goal,
    Milestone,
}

impl PinKind {
    fn code(self) -> &'static str {
        match self {
            Self::Goal => "goal",
            Self::Milestone => "milestone",
        }
    }
}

/// Thêm vào cuối loại ghim. Đã ghim thì giữ nguyên thứ tự đang có.
pub(super) fn append(tx: &Transaction<'_>, kind: PinKind, id: Uuid) -> Result<(), AppError> {
    if tx
        .prepare("SELECT 1 FROM journey_pins WHERE pin_kind = ?1 AND target_id = ?2")?
        .exists(params![kind.code(), id.as_bytes()])?
    {
        return Ok(());
    }
    let last: i64 = tx.query_row(
        "SELECT COALESCE(MAX(sort), -1) FROM journey_pins WHERE pin_kind = ?1",
        [kind.code()],
        |row| row.get(0),
    )?;
    let next = last.saturating_add(1);
    check_number(next, "sort")?;
    tx.execute(
        "INSERT INTO journey_pins (pin_kind, target_id, sort) VALUES (?1, ?2, ?3)",
        params![kind.code(), id.as_bytes(), next],
    )?;
    Ok(())
}

pub(super) fn remove(tx: &Transaction<'_>, kind: PinKind, id: Uuid) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM journey_pins WHERE pin_kind = ?1 AND target_id = ?2",
        params![kind.code(), id.as_bytes()],
    )?;
    Ok(())
}

pub(super) fn set_sort(
    tx: &Transaction<'_>,
    kind: PinKind,
    id: Uuid,
    sort: i64,
) -> Result<(), AppError> {
    require_changed(
        tx.execute(
            "UPDATE journey_pins SET sort = ?3 WHERE pin_kind = ?1 AND target_id = ?2",
            params![kind.code(), id.as_bytes(), sort],
        )?,
        "Pin not found",
    )
}
