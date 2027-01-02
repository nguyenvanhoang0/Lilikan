//! M7 chuyển biên gắn đoạn theo chữ khi bài được chia (P-A99). Biên gắn Chương ở lại Chương đầu: cuối của
//! dữ kiện là lúc điều mới bắt đầu, khác khoảng của quan hệ (ca 6d).

use rusqlite::{Connection, Transaction, params};
use serde_json::Value;

use crate::{
    common::error::AppError,
    contracts::text_move::{
        AnchorColumn, OldReference, SplitCounts, SplitPreview, TextMove, TextMoveHook, count,
        read_log, write_log,
    },
};

/// Điểm nối của M7, chạy cả khi Dữ kiện theo mốc tắt.
pub struct FactsTextMove;

const fn column(
    table: &'static str,
    key: &'static str,
    anchor: &'static str,
    binding: &'static str,
) -> AnchorColumn {
    AnchorColumn {
        table,
        key,
        anchor,
        binding: Some(binding),
    }
}

const COLUMNS: [AnchorColumn; 6] = [
    column(
        "moc_fact_states",
        "fact_id",
        "start_anchor_id",
        "start_binding_no",
    ),
    column(
        "moc_fact_states",
        "fact_id",
        "end_anchor_id",
        "end_binding_no",
    ),
    column(
        "moc_relation_states",
        "state_id",
        "start_anchor_id",
        "start_binding_no",
    ),
    column(
        "moc_relation_states",
        "state_id",
        "end_anchor_id",
        "end_binding_no",
    ),
    column(
        "moc_knowledge",
        "knowledge_id",
        "from_anchor_id",
        "from_binding_no",
    ),
    column("moc_reveals", "reveal_id", "anchor_id", "binding_no"),
];

impl TextMoveHook for FactsTextMove {
    fn part(&self) -> &'static str {
        "m07_moc"
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let only_here: i64 = conn.query_row(
            "SELECT count(*) FROM moc_fact_states
             WHERE context_id = ?1 AND start_chapter_id = ?2 AND end_chapter_id = ?2
               AND removed_utc_ms IS NULL",
            params![
                preview.context_id.to_bytes(),
                preview.source.chapter_id.to_bytes()
            ],
            |row| row.get(0),
        )?;
        counts.only_here_staying += count(only_here)?;
        Ok(())
    }

    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        let log = COLUMNS
            .iter()
            .map(|column| change.repoint(tx, *column))
            .collect::<Result<Vec<_>, _>>()?;
        write_log(&log)
    }

    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        let log: Vec<Vec<OldReference>> = read_log(log)?;
        for (column, old) in COLUMNS.iter().zip(&log) {
            column.restore(tx, old)?;
        }
        Ok(())
    }
}
