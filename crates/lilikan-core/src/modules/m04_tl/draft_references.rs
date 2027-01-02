//! Cảnh neo trong một tài liệu và mục gắn theo Chương, trả lời N2 khi sao chép và hoàn tác (P-G44).

use rusqlite::{Connection, params};

use crate::{
    common::{error::AppError, id::ChapterId},
    contracts::doc_references::holds_chapter,
    foundation::{
        n2_library::{DraftReferenceHook, LeftBehind},
        n3_editor::DocTarget,
    },
};

/// Đăng ký M4 vào lượt sao chép Bản thảo và hoàn tác «Tạo Chương» của N2.
pub struct TimelineReferences;

impl DraftReferenceHook for TimelineReferences {
    fn count_links(
        &self,
        conn: &Connection,
        target: DocTarget,
        left: &mut LeftBehind,
    ) -> Result<(), AppError> {
        left.scenes += conn.query_row(
            "SELECT count(DISTINCT p.scene_id) FROM tl_scene_parts p
             JOIN text_anchors a ON a.anchor_id IN (p.prose_anchor_id, p.outline_anchor_id)
             JOIN objects o ON o.object_id = p.scene_id
             WHERE p.context_id = ?1 AND a.doc_id = ?2
               AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
            params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
            |row| row.get::<_, i64>(0),
        )?;
        Ok(())
    }

    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError> {
        Ok(holds_chapter(conn, "m04_tl", chapter_id)?.then_some("referenced"))
    }
}
