//! Lần đăng, lịch đăng của Chương, trả lời N2 khi hoàn tác «Tạo Chương» (P-G44).

use rusqlite::Connection;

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
        // Lần ghi đã bỏ vẫn tính: tác giả còn khôi phục được nó.
        if conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM pub_records WHERE chapter_id = ?1)",
            [chapter_id.to_bytes()],
            |row| row.get(0),
        )? {
            return Ok(Some("published"));
        }
        Ok(holds_chapter(conn, "m09_pub", chapter_id)?.then_some("referenced"))
    }
}
