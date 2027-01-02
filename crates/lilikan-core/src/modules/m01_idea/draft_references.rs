//! Ý đang gắn vào một tài liệu hay Chương, trả lời N2 khi sao chép và hoàn tác (P-G44).

use rusqlite::{Connection, params};

use super::link_target::{id_list, same_target};
use crate::{
    common::{error::AppError, id::ChapterId},
    contracts::doc_references::holds_chapter,
    foundation::{
        n2_library::{DraftReferenceHook, LeftBehind},
        n3_editor::DocTarget,
    },
};

/// Đăng ký M1 vào lượt sao chép Bản thảo và hoàn tác «Tạo Chương» của N2.
pub struct IdeaReferences;

impl DraftReferenceHook for IdeaReferences {
    fn count_links(
        &self,
        conn: &Connection,
        target: DocTarget,
        left: &mut LeftBehind,
    ) -> Result<(), AppError> {
        // Ý gắn vào Chương cũng là ý của Doc chính.
        let ids = id_list(&same_target(conn, target.doc_id.0)?);
        left.ideas += conn.query_row(
            "SELECT count(DISTINCT u.idea_id) FROM idea_uses u JOIN objects o ON o.object_id = u.idea_id
             WHERE u.context_id = ?1 AND u.detached_utc_ms IS NULL
               AND u.target_id IN (SELECT unhex(value) FROM json_each(?2))
               AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
            params![target.context_id.to_bytes(), ids],
            |row| row.get::<_, i64>(0),
        )?;
        Ok(())
    }

    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        Ok(holds_chapter(conn, "m01_idea", chapter_id)?.then_some("referenced"))
    }
}
