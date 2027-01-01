//! M3 giữ khoảng của quan hệ khi Chương kết thúc khoảng được chia đôi (P-A99).

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    contracts::text_move::{
        SplitCounts, SplitPreview, TextMove, TextMoveHook, count, read_log, write_log,
    },
};

/// Điểm nối của M3, chạy cả khi Quan hệ tắt.
pub struct RelationTextMove;

#[derive(Serialize, Deserialize)]
struct Log {
    source_chapter: Uuid,
    spans: Vec<Uuid>,
}

impl TextMoveHook for RelationTextMove {
    fn part(&self) -> &'static str {
        "m03_rel"
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let (relations, only_here): (i64, i64) = conn.query_row(
            "SELECT (SELECT count(DISTINCT relation_id) FROM rel_spans
                     WHERE context_id = ?1 AND end_chapter_id = ?2),
                    (SELECT count(*) FROM rel_rank_holdings
                     WHERE context_id = ?1 AND from_chapter_id = ?2 AND only_here = 1)
                  + (SELECT count(*) FROM rel_skill_learned
                     WHERE context_id = ?1 AND from_chapter_id = ?2 AND only_here = 1)",
            params![
                preview.context_id.to_bytes(),
                preview.source.chapter_id.to_bytes()
            ],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        counts.relations_extended += count(relations)?;
        counts.only_here_staying += count(only_here)?;
        Ok(())
    }

    // Quan hệ «đến hết Chương 14» phải đến hết phần chữ cũ của Chương 14, nay là hết Chương 15. Bậc và kỹ
    // năng chỉ có chỗ bắt đầu nên ở lại Chương đầu (ca 6c).
    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        let spans = tx
            .prepare(
                "UPDATE rel_spans SET end_chapter_id = ?3
                 WHERE context_id = ?1 AND end_chapter_id = ?2 RETURNING span_id",
            )?
            .query_map(
                params![
                    change.context_id.to_bytes(),
                    change.source.chapter_id.to_bytes(),
                    change.destination.chapter_id.to_bytes(),
                ],
                |row| row.get(0).map(Uuid::from_bytes),
            )?
            .collect::<Result<Vec<_>, _>>()?;
        write_log(&Log {
            source_chapter: change.source.chapter_id.0,
            spans,
        })
    }

    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        let log: Log = read_log(log)?;
        for span in log.spans {
            tx.prepare_cached("UPDATE rel_spans SET end_chapter_id = ?2 WHERE span_id = ?1")?
                .execute(params![span.as_bytes(), log.source_chapter.as_bytes()])?;
        }
        Ok(())
    }
}
