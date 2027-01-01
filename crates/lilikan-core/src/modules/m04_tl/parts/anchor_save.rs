//! M4 cập nhật phần cảnh và mở việc theo kết quả dò neo của N3.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use super::{
    super::{LINEAR_FEATURE, SCENE_KIND, context_scope, read_scope_features},
    OWNER, Problem, Role, SELECT,
    issues::close_returned,
    report, row, set_link,
};
use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::core_events::{NewCoreEvent, append_core_event},
        n2_library::review::{close_anchor_relink, enqueue_anchor_relink},
        n3_editor::{
            DocTarget,
            anchor::{
                AnchorProblem, AnchorSaveChange, AnchorSaveHook, AnchorSaveNotice, Attachment,
                ReturningAnchor,
            },
        },
    },
};
use rusqlite::{Transaction, params};
use uuid::Uuid;

/// Mọi vai mà [`Role::accepts_anchor`] nhận.
pub(super) const STORED_ROLES: [&str; 3] = ["outline", "prose", "scene_prose"];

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

    /// Cảnh là vùng hai đầu ở mọi vai của phần cảnh.
    fn span_roles(&self) -> &'static [&'static str] {
        &STORED_ROLES
    }

    fn followed_tables(&self) -> &'static [&'static str] {
        &["tl_scene_parts"]
    }

    /// Chỉ trả neo mà phần cảnh còn dùng. Chỗ đang thuộc cảnh khác, hoặc cảnh khác cùng đòi, thì không
    /// gắn neo nào để kết quả không theo thứ tự ID.
    fn choose_returning(
        &self,
        tx: &Transaction<'_>,
        target: DocTarget,
        mut returning: Vec<ReturningAnchor>,
    ) -> Result<Vec<ReturningAnchor>, AppError> {
        let mut scenes: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
        let mut stmt = tx.prepare(
            "SELECT outline_anchor_id, scene_id FROM tl_scene_parts
             WHERE context_id = ?1 AND outline_anchor_id IS NOT NULL
             UNION SELECT prose_anchor_id, scene_id FROM tl_scene_parts
             WHERE context_id = ?1 AND prose_anchor_id IS NOT NULL",
        )?;
        let mut rows = stmt.query([target.context_id.to_bytes()])?;
        while let Some(row) = rows.next()? {
            scenes
                .entry(Uuid::from_bytes(row.get(0)?))
                .or_default()
                .insert(Uuid::from_bytes(row.get(1)?));
        }
        returning.retain(|back| {
            scenes.get(&back.anchor_id).is_some_and(|own| {
                back.rivals
                    .iter()
                    .filter_map(|rival| scenes.get(rival))
                    .all(|others| others.is_subset(own))
            })
        });
        Ok(returning)
    }

    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        let anchor = notice.anchor_id;
        let original_no = notice.original.binding_no;
        let context = notice.original.target.context_id;
        // Lúc mất, phần cảnh vẫn giữ số của lần gắn cuối còn chỗ, nên neo trở lại khớp theo ID neo.
        let returns = notice.original.attachment == Attachment::Lost;
        let parts = tx
            .prepare(&format!(
                "{SELECT} AND (
                    (outline_anchor_id = ?2 AND (?4 OR outline_binding_no = ?3))
                    OR (prose_anchor_id = ?2 AND (?4 OR prose_binding_no = ?3))
                 ) ORDER BY scene_part_id"
            ))?
            .query_map(
                params![context.to_bytes(), anchor.as_bytes(), original_no, returns],
                row,
            )?
            .collect::<Result<Vec<_>, _>>()?;

        let mut scenes = BTreeSet::new();
        for part in parts {
            for role in [Role::Outline, Role::Prose] {
                if !part
                    .link(role)
                    .is_some_and(|(id, no)| id == anchor && (returns || no == original_no))
                {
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
        if returns && matches!(notice.change, AnchorSaveChange::Relinked(_)) {
            close_returned(tx, context, anchor, notice.now)?;
            close_anchor_relink(tx, anchor, notice.now)?;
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
