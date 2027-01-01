//! M6 khi một Chương được chia: việc gắn cảnh đi theo cảnh, việc gắn cả Chương ở lại Chương đầu, nên không
//! có hàng nào phải đổi. Phần này chỉ đếm cho bản xem trước (P-A99, ca 6b).

use rusqlite::{Connection, Transaction, params};
use serde_json::Value;

use crate::{
    common::error::AppError,
    contracts::text_move::{SplitCounts, SplitPreview, TextMove, TextMoveHook, count},
};

/// Điểm nối của M6, đếm cả khi Mệnh đề tắt.
pub struct PropositionTextMove;

impl TextMoveHook for PropositionTextMove {
    fn part(&self) -> &'static str {
        "m06_prop"
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let staying: i64 = conn.query_row(
            "SELECT (SELECT count(*) FROM prop_turns WHERE context_id = ?1 AND chapter_id = ?2)
                  + (SELECT count(*) FROM prop_propositions
                     WHERE context_id = ?1 AND start_chapter_id = ?2)
                  + (SELECT count(*) FROM prop_closings WHERE context_id = ?1 AND chapter_id = ?2)",
            params![
                preview.context_id.to_bytes(),
                preview.source.chapter_id.to_bytes()
            ],
            |row| row.get(0),
        )?;
        counts.propositions_staying += count(staying)?;
        Ok(())
    }

    fn apply(&self, _tx: &Transaction<'_>, _change: &TextMove<'_>) -> Result<Value, AppError> {
        Ok(Value::Null)
    }

    fn undo(&self, _tx: &Transaction<'_>, _log: &Value) -> Result<(), AppError> {
        Ok(())
    }
}
