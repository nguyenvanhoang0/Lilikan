//! Mốc ngay trước lúc chia một Chương: ghim để luôn mở lại được, và nói mốc đó đi với Chương nào (P-A99).

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use super::list::VerListReq;
use crate::{
    common::{UtcMs, error::AppError, id::ChapterId},
    contracts::text_move::{
        AnchorColumn, OldReference, SplitCounts, SplitPreview, TextMove, TextMoveHook, read_log,
        write_log,
    },
};

const REASON: &str = "before_split";
const PART: &str = "n4";

/// Mốc có trước một lượt chia: khôi phục nó thì nửa sau có ở cả Chương này và `chapter_id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BeforeSplitInfo {
    pub revision_id: Uuid,
    pub chapter_id: ChapterId,
    /// Chương giữ nửa sau đang ở Lưu trữ.
    pub is_archived: bool,
}

/// Ghim mốc ngay trước lúc chia, kèm Chương nhận nửa sau.
pub(in crate::foundation) fn pin_before_split(
    tx: &Transaction<'_>,
    revision_id: Uuid,
    chapter_id: ChapterId,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO doc_pins (revision_id, reason_code, reason_part, reason_ref, pinned_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            revision_id.as_bytes(),
            REASON,
            PART,
            chapter_id.to_bytes(),
            now
        ],
    )?;
    Ok(())
}

/// Gỡ nhãn khi lượt chia được hoàn tác.
pub(in crate::foundation) fn unpin_before_split(
    tx: &Transaction<'_>,
    chapter_id: ChapterId,
) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM doc_pins WHERE reason_code = ?1 AND reason_part = ?2 AND reason_ref = ?3",
        params![REASON, PART, chapter_id.to_bytes()],
    )?;
    Ok(())
}

/// Các mốc của Doc có trước một lượt chia, theo thứ tự ghim. Chương nhận nửa sau đã mất thì không kê.
pub(super) fn read_before_splits(
    conn: &Connection,
    req: VerListReq,
) -> Result<Vec<BeforeSplitInfo>, AppError> {
    Ok(conn
        .prepare(
            "SELECT p.revision_id, p.reason_ref, o.lifecycle = 'archived'
             FROM doc_revisions r JOIN doc_pins p USING (revision_id)
             JOIN objects o ON o.object_id = p.reason_ref
             WHERE r.doc_id = ?1 AND p.reason_code = ?2 AND p.reason_part = ?3
               AND o.kind = 'chapter' AND o.presence = 'present'
               AND o.lifecycle IN ('active', 'archived')
             ORDER BY p.pinned_utc_ms, p.reason_ref",
        )?
        .query_map(params![req.doc_id.to_bytes(), REASON, PART], |row| {
            Ok(BeforeSplitInfo {
                revision_id: Uuid::from_bytes(row.get(0)?),
                chapter_id: ChapterId::from_bytes(row.get(1)?),
                is_archived: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}

/// Phần của N4 khi chữ sang Doc khác: điểm rẽ nhánh gắn vào đoạn.
pub(in crate::foundation) struct BranchTextMove;

const FORKS: AnchorColumn = AnchorColumn {
    table: "branch_meta",
    key: "context_id",
    anchor: "fork_anchor_id",
    binding: Some("fork_binding_no"),
};

impl TextMoveHook for BranchTextMove {
    fn part(&self) -> &'static str {
        PART
    }

    // Nhánh nằm ngoài miền của lượt chia nên bản xem trước không đếm.
    fn survey(
        &self,
        _conn: &Connection,
        _preview: &SplitPreview<'_>,
        _counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        Ok(())
    }

    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        write_log(&change.repoint(tx, FORKS)?)
    }

    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        FORKS.restore(tx, &read_log::<Vec<OldReference>>(log)?)
    }
}
