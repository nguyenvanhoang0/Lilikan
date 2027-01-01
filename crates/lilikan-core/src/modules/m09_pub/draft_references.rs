//! Lần đăng, lịch đăng của Chương, trả lời N2 khi hoàn tác «Tạo Chương» (P-G44).

use rusqlite::{Connection, Transaction};

use crate::{
    common::{error::AppError, id::ChapterId},
    contracts::doc_references::holds_chapter,
    foundation::n2_library::DraftReferenceHook,
};

/// Đăng ký M9 vào lượt hoàn tác «Tạo Chương» của N2.
pub struct PublicationReferences;

impl DraftReferenceHook for PublicationReferences {
    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        // Lần ghi đã bỏ vẫn tính: hàng của nó còn để khôi phục, và còn khóa ngoại tới Chương.
        if conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM pub_records WHERE chapter_id = ?1)",
            [chapter_id.to_bytes()],
            |row| row.get(0),
        )? {
            return Ok(Some("published"));
        }
        Ok(holds_chapter(conn, "m09_pub", chapter_id)?.then_some("referenced"))
    }

    fn forget_chapter(&self, tx: &Transaction<'_>, chapter_id: ChapterId) -> Result<(), AppError> {
        // Đích của nhãn «Sẵn sàng» đã rút lại. N2 chỉ cho bỏ Chương khi không còn nhãn nào đang hiệu lực.
        tx.execute(
            "DELETE FROM pub_readiness WHERE progress_id IN
                 (SELECT progress_id FROM work_progress WHERE chapter_id = ?1)",
            [chapter_id.to_bytes()],
        )?;
        Ok(())
    }
}
