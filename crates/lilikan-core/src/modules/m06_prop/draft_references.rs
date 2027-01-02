//! Mệnh đề, lượt và lần đóng gắn theo Chương, trả lời N2 khi hoàn tác «Tạo Chương» (P-G44).

use rusqlite::Connection;

use crate::{
    common::{error::AppError, id::ChapterId},
    contracts::doc_references::holds_chapter,
    foundation::n2_library::DraftReferenceHook,
};

/// Đăng ký M6 vào lượt hoàn tác «Tạo Chương» của N2.
pub struct PropositionReferences;

impl DraftReferenceHook for PropositionReferences {
    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        Ok(holds_chapter(conn, "m06_prop", chapter_id)?.then_some("referenced"))
    }
}
