//! Tên đã nối trong một tài liệu và dấu duyệt của Chương, trả lời N2 khi sao chép và hoàn tác (P-G44).

use rusqlite::Connection;

use super::{OWNER_PART, text_links::read_places};
use crate::{
    common::{error::AppError, id::ChapterId},
    contracts::doc_references::holds_chapter,
    foundation::{
        n2_library::{DraftReferenceHook, LeftBehind},
        n3_editor::DocTarget,
    },
};

/// Đăng ký M2 vào lượt sao chép Bản thảo và hoàn tác «Tạo Chương» của N2.
pub struct WikiReferences;

impl DraftReferenceHook for WikiReferences {
    fn count_links(
        &self,
        conn: &Connection,
        target: DocTarget,
        left: &mut LeftBehind,
    ) -> Result<(), AppError> {
        for place in read_places(conn, target, None)? {
            left.wiki_links += i64::from(place.is_confirmed());
        }
        Ok(())
    }

    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        Ok(holds_chapter(conn, OWNER_PART, chapter_id)?.then_some("referenced"))
    }
}
