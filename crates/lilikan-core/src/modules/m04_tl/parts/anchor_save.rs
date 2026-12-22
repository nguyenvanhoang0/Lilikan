//! M4 cập nhật phần cảnh và mở việc theo kết quả dò neo của N3.

use std::collections::BTreeSet;

use serde_json::json;

use super::{
    super::{LINEAR_FEATURE, SCENE_KIND, context_scope, read_scope_features},
    OWNER, Problem, Role, SELECT, report, row, set_link,
};
use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::core_events::{NewCoreEvent, append_core_event},
        n2_library::review::enqueue_anchor_relink,
        n3_editor::{
            DocTarget,
            anchor::{AnchorProblem, AnchorSaveChange, AnchorSaveHook, AnchorSaveNotice},
        },
    },
};
use rusqlite::{Transaction, params};
use uuid::Uuid;

/// Điểm nối của M4 cho neo phần cảnh trong giao dịch lưu Doc.
pub struct TimelineAnchorSave;

impl AnchorSaveHook for TimelineAnchorSave {
    fn owner_part(&self) -> &'static str {
        OWNER
    }

    fn accepts(&self, tx: &Transaction<'_>, target: DocTarget) -> Result<bool, AppError> {
        let kind: String = tx.query_row(
            "SELECT context_kind FROM contexts WHERE context_id = ?1",
            [target.context_id.to_bytes()],
            |row| row.get(0),
        )?;
        Ok(matches!(kind.as_str(), "main" | "library"))
    }

    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        let anchor = notice.anchor_id;
        let original_no = notice.original.binding_no;
        let context = notice.original.target.context_id;
        let parts = tx
            .prepare(&format!(
                "{SELECT} AND (
                    (outline_anchor_id = ?2 AND outline_binding_no = ?3)
                    OR (prose_anchor_id = ?2 AND prose_binding_no = ?3)
                 ) ORDER BY scene_part_id"
            ))?
            .query_map(
                params![context.to_bytes(), anchor.as_bytes(), original_no],
                row,
            )?
            .collect::<Result<Vec<_>, _>>()?;

        let mut scenes = BTreeSet::new();
        for part in parts {
            for role in [Role::Outline, Role::Prose] {
                if part.link(role) != Some((anchor, original_no)) {
                    continue;
                }
                match notice.change {
                    AnchorSaveChange::Relinked(binding_no) => {
                        set_link(tx, part.key, role, Some((anchor, binding_no)))?;
                    }
                    AnchorSaveChange::NeedsRelink(problem) => {
                        report(tx, part.key, role, issue_problem(problem), notice.now)?;
                        scenes.insert(part.scene_id);
                    }
                }
            }
        }
        if let AnchorSaveChange::NeedsRelink(problem) = notice.change
            && let Some(&scene_id) = scenes.first()
        {
            let scope = context_scope(tx, context)?;
            // Dấu mất vẫn được giữ khi tắt, để lượt bắt kịp xử lý việc N2 sau.
            if !read_scope_features(tx, scope)?
                .get(LINEAR_FEATURE)
                .is_some_and(|feature| feature.value)
            {
                return Ok(());
            }
            let scope_id = tx.query_row(
                "SELECT scope_id FROM contexts WHERE context_id = ?1",
                [context.to_bytes()],
                |row| Ok(Uuid::from_bytes(row.get(0)?)),
            )?;
            enqueue_anchor_relink(tx, scope_id, context, anchor, scene_id, notice.now)?;
            append_core_event(
                tx,
                &NewCoreEvent {
                    event_kind: "tl.anchor_lost",
                    scope_id: Some(scope_id),
                    context_id: Some(context.0),
                    object_id: Some(scene_id),
                    object_kind: Some(SCENE_KIND),
                    payload: Some(&json!({
                        "anchor_id": anchor,
                        "binding_no": original_no,
                        "scene_ids": scenes,
                        "problem": issue_problem(problem).code(),
                    })),
                },
                notice.now,
            )?;
        }
        Ok(())
    }
}

fn issue_problem(problem: AnchorProblem) -> Problem {
    match problem {
        AnchorProblem::Lost => Problem::Lost,
        AnchorProblem::Ambiguous => Problem::Ambiguous,
    }
}
