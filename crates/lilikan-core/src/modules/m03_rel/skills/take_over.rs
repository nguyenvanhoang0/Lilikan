//! M3 · Kỹ năng gắn hồ sơ đi theo bản riêng của Truyện (phiếu P-K41).
use super::*;
use crate::contracts::profile_merge::{ProfileTakeOverHook, TakeOverCounts};
use rusqlite::Connection;

// Cây ở Lưu trữ lấy lại được nên cũng tính. ?1 là Truyện, ?2 là hồ sơ đang giữ chỗ.
const NODES: &str = "profile_id=?2 AND profile_kind='wiki_profile'
     AND tree_id IN (SELECT tree_id FROM rel_skill_trees WHERE scope_id=?1)";

/// Không kê kỹ năng ở `holdings`: Hoàn tác đưa chúng về bản chung.
pub struct SkillTakeOver;

impl ProfileTakeOverHook for SkillTakeOver {
    fn count(
        &self,
        conn: &Connection,
        story: Uuid,
        from: &[Uuid],
        counts: &mut TakeOverCounts,
    ) -> Result<(), AppError> {
        let mut nodes = conn.prepare(&format!(
            "SELECT count(*) FROM rel_skill_nodes WHERE {NODES}"
        ))?;
        for profile in from {
            counts.skill_nodes += nodes
                .query_row(params![story.as_bytes(), profile.as_bytes()], |r| {
                    r.get::<_, u32>(0)
                })?;
        }
        Ok(())
    }
    fn move_uses(
        &self,
        tx: &Transaction<'_>,
        story: Uuid,
        from: &[Uuid],
        to: Uuid,
        counts: &mut TakeOverCounts,
    ) -> Result<(), AppError> {
        let mut relink = tx.prepare(&format!(
            "UPDATE rel_skill_nodes SET profile_id=?3 WHERE {NODES}"
        ))?;
        for profile in from {
            counts.skill_nodes +=
                relink.execute(params![story.as_bytes(), profile.as_bytes(), to.as_bytes()])?
                    as u32;
        }
        Ok(())
    }
}
