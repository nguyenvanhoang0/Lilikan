//! Khoảng của quan hệ, cấp bậc, kỹ năng gắn theo Chương, trả lời N2 khi hoàn tác «Tạo Chương» (P-G44).

use rusqlite::Connection;

use crate::{
    common::{error::AppError, id::ChapterId},
    contracts::doc_references::holds_chapter,
    foundation::n2_library::DraftReferenceHook,
};

/// Đăng ký M3 vào lượt hoàn tác «Tạo Chương» của N2.
pub struct RelationReferences;

impl DraftReferenceHook for RelationReferences {
    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        Ok(holds_chapter(conn, "m03_rel", chapter_id)?.then_some("referenced"))
    }
}
