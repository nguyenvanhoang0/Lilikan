//! M10 khi bài gốc được chia: bản dịch và các cặp đối chiếu ở lại Chương đầu, đọc neo theo mốc trước khi
//! chia. Bài gốc đổi nên bản dịch tự vào Cần rà, không phải ghi gì (P-A99, ca 9).

use rusqlite::{Connection, Transaction, params};
use serde_json::Value;

use crate::{
    common::error::AppError,
    contracts::text_move::{SplitCounts, SplitPreview, TextMove, TextMoveHook, count},
};

/// Điểm nối của M10, đếm cả khi Đối chiếu bản dịch tắt.
pub struct TranslationTextMove;

impl TextMoveHook for TranslationTextMove {
    fn part(&self) -> &'static str {
        "m10_tr"
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let translations: i64 = conn.query_row(
            "SELECT count(DISTINCT translated_doc_id) FROM tr_sources
             WHERE context_id = ?1 AND source_doc_id = ?2",
            params![
                preview.context_id.to_bytes(),
                preview.source.doc_id.to_bytes()
            ],
            |row| row.get(0),
        )?;
        counts.translations_staying += count(translations)?;
        Ok(())
    }

    fn apply(&self, _tx: &Transaction<'_>, _change: &TextMove<'_>) -> Result<Value, AppError> {
        Ok(Value::Null)
    }

    fn undo(&self, _tx: &Transaction<'_>, _log: &Value) -> Result<(), AppError> {
        Ok(())
    }
}
