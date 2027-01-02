//! Dữ kiện có biên là Chương, trả lời N2 khi hoàn tác «Tạo Chương» (P-G44).

use rusqlite::Connection;

use crate::{
    common::{error::AppError, id::ChapterId},
    contracts::doc_references::holds_chapter,
    foundation::n2_library::DraftReferenceHook,
};

/// Đăng ký M7 vào lượt hoàn tác «Tạo Chương» của N2.
pub struct FactReferences;

impl DraftReferenceHook for FactReferences {
    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        Ok(holds_chapter(conn, "m07_moc", chapter_id)?.then_some("referenced"))
    }
}
