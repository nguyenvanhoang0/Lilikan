//! Lượt dùng ý đi theo Bản thảo khi N2 dời nó giữa Thư viện và Truyện (P-G75).
//!
//! Không ghi `ideas` và không báo `idea.changed`: dời bài không phải là sửa ý. Không hỏi Ý tưởng có
//! đang bật không, vì tính năng tắt vẫn phải giữ đủ dữ liệu.

use rusqlite::{Transaction, params};
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError, id::StoryId},
    foundation::n2_library::{
        DraftMoveHook, DraftRelocation, DraftReturnBlocker,
        shared_refs::{carry_shared_ref, take_back_shared_ref},
    },
};

/// Đăng ký M1 vào lượt dời Bản thảo của N2.
pub struct IdeaDraftMoves;

impl DraftMoveHook for IdeaDraftMoves {
    fn module(&self) -> &'static str {
        "m01_idea"
    }

    fn enter_story(
        &self,
        tx: &Transaction<'_>,
        draft: &DraftRelocation,
    ) -> Result<Vec<Uuid>, AppError> {
        // Cả lượt đã gỡ: lịch sử dùng đi theo bài.
        tx.execute(
            "UPDATE idea_uses SET context_id = ?2
             WHERE context_id = ?1 AND target_id = ?3 AND target_kind = 'doc'",
            params![
                draft.from.to_bytes(),
                draft.to.to_bytes(),
                draft.doc_id.to_bytes()
            ],
        )?;
        let mut linked = tx.prepare(
            "SELECT DISTINCT u.idea_id FROM idea_uses u
             JOIN objects o ON o.object_id = u.idea_id
             JOIN scopes owner ON owner.scope_id = o.owner_scope_id
             WHERE u.context_id = ?1 AND u.target_id = ?2 AND u.detached_utc_ms IS NULL
               AND owner.scope_kind = 'library' AND o.presence = 'present'
               AND o.lifecycle <> 'purged_stub'
             ORDER BY u.idea_id",
        )?;
        let ideas = linked
            .query_map(
                params![draft.to.to_bytes(), draft.doc_id.to_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut shared = Vec::new();
        for idea in ideas {
            if carry_shared_ref(tx, draft.story_id.0, idea, "idea", draft.now)? {
                shared.push(idea);
            }
        }
        Ok(shared)
    }

    fn return_blockers(
        &self,
        tx: &Transaction<'_>,
        draft: &DraftRelocation,
    ) -> Result<Vec<DraftReturnBlocker>, AppError> {
        // Ý của Truyện không gắn được vào Bản thảo của Thư viện. Lượt đã gỡ thì không vướng.
        let mut linked = tx.prepare(
            "SELECT u.idea_id FROM idea_uses u JOIN objects o ON o.object_id = u.idea_id
             WHERE u.context_id = ?1 AND u.target_id = ?2 AND u.detached_utc_ms IS NULL
               AND o.owner_scope_id = ?3 AND o.presence = 'present'
               AND o.lifecycle <> 'purged_stub'
             GROUP BY u.idea_id ORDER BY min(u.created_utc_ms), u.idea_id",
        )?;
        Ok(linked
            .query_map(
                params![
                    draft.from.to_bytes(),
                    draft.doc_id.to_bytes(),
                    draft.story_id.to_bytes()
                ],
                |row| {
                    Ok(DraftReturnBlocker {
                        object_id: Uuid::from_bytes(row.get(0)?),
                        reason_key: "story_idea",
                    })
                },
            )?
            .collect::<rusqlite::Result<_>>()?)
    }

    fn leave_story(&self, tx: &Transaction<'_>, draft: &DraftRelocation) -> Result<(), AppError> {
        // Lượt đã gỡ của ý thuộc Truyện ở lại lịch sử của Truyện.
        tx.execute(
            "UPDATE idea_uses SET context_id = ?2
             WHERE context_id = ?1 AND target_id = ?3 AND target_kind = 'doc'
               AND NOT EXISTS (SELECT 1 FROM objects o
                               WHERE o.object_id = idea_uses.idea_id AND o.owner_scope_id = ?4)",
            params![
                draft.from.to_bytes(),
                draft.to.to_bytes(),
                draft.doc_id.to_bytes(),
                draft.story_id.to_bytes()
            ],
        )?;
        Ok(())
    }

    fn release_shared(
        &self,
        tx: &Transaction<'_>,
        story_id: StoryId,
        shared: &[Uuid],
        moved_utc_ms: UtcMs,
    ) -> Result<(), AppError> {
        let mut in_use = tx.prepare(
            "SELECT EXISTS (SELECT 1 FROM idea_uses u JOIN contexts c USING (context_id)
                            WHERE u.idea_id = ?1 AND c.scope_id = ?2 AND u.detached_utc_ms IS NULL)",
        )?;
        for idea in shared {
            if !in_use.query_row(params![idea.as_bytes(), story_id.to_bytes()], |row| {
                row.get::<_, bool>(0)
            })? {
                take_back_shared_ref(tx, story_id.0, *idea, moved_utc_ms)?;
            }
        }
        Ok(())
    }
}
