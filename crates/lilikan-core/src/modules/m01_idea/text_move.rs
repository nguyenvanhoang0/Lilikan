//! M1 chuyển chỗ dùng của ý theo chữ khi bài được chia (P-A99).

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    contracts::text_move::{
        AnchorColumn, OldReference, SplitCounts, SplitPreview, TextMove, TextMoveHook, count,
        read_log, write_log,
    },
};

/// Điểm nối của M1, chạy cả khi Ý tưởng tắt.
pub struct IdeaTextMove;

const USES: AnchorColumn = AnchorColumn {
    table: "idea_uses",
    key: "use_id",
    anchor: "anchor_id",
    binding: Some("binding_no"),
};
const MILESTONES: AnchorColumn = AnchorColumn {
    table: "idea_use_milestones",
    key: "milestone_id",
    anchor: "anchor_id",
    binding: Some("binding_no"),
};

#[derive(Serialize, Deserialize)]
struct Log {
    uses: Vec<OldReference>,
    milestones: Vec<OldReference>,
    /// Chỗ dùng đổi đích, kèm đích cũ.
    targets: Vec<(Uuid, Uuid)>,
}

fn set_target(tx: &Transaction<'_>, use_id: Uuid, target: Uuid) -> Result<(), AppError> {
    tx.prepare_cached("UPDATE idea_uses SET target_id = ?2 WHERE use_id = ?1")?
        .execute(params![use_id.as_bytes(), target.as_bytes()])?;
    Ok(())
}

impl TextMoveHook for IdeaTextMove {
    fn part(&self) -> &'static str {
        "m01_idea"
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let uses = |anchors: &[Uuid]| {
            let rows = USES.read(conn, &anchors.iter().collect::<Vec<_>>())?;
            count(i64::try_from(rows.len()).unwrap_or(i64::MAX))
        };
        counts.ideas_moved += uses(preview.moved)?;
        counts.notes_cut += uses(preview.cut)?;
        counts.already_lost += uses(preview.lost)?;
        Ok(())
    }

    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        let uses = change.repoint(tx, USES)?;
        let milestones = change.repoint(tx, MILESTONES)?;
        let mut targets = Vec::new();
        for used in uses.iter().filter(|used| used.moved) {
            let target = Uuid::from_bytes(tx.query_row(
                "SELECT target_id FROM idea_uses WHERE use_id = ?1",
                [used.key.as_bytes()],
                |row| row.get(0),
            )?);
            // Ý gắn vào cảnh thì đích vẫn là cảnh đó; chỉ đích là chính Chương hay Doc mới đổi theo chữ.
            let next = if target == change.source.chapter_id.0 {
                change.destination.chapter_id.0
            } else if target == change.source.doc_id.0 {
                change.destination.doc_id.0
            } else {
                continue;
            };
            set_target(tx, used.key, next)?;
            targets.push((used.key, target));
        }
        write_log(&Log {
            uses,
            milestones,
            targets,
        })
    }

    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        let log: Log = read_log(log)?;
        USES.restore(tx, &log.uses)?;
        MILESTONES.restore(tx, &log.milestones)?;
        for (use_id, target) in log.targets {
            set_target(tx, use_id, target)?;
        }
        Ok(())
    }
}
