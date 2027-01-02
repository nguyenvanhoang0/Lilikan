//! M1 · Ý tưởng. M1 chỉ ghi bảng nghiệp vụ của Ý tưởng; vòng đời dùng N1.

use std::sync::OnceLock;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ContextId, DocId, LibraryId, OpId, StoryId},
    },
    foundation::{
        n1_vault::core_events::{NewCoreEvent, append_core_event},
        n6_framework::configuration::{ScopeTarget, read_scope_features},
    },
};

/// Lệnh IPC của Ý tưởng.
pub mod commands;
mod copy;
mod draft_moves;
mod draft_references;
mod ideas;
mod lifecycle;
mod link_target;
mod new_draft;
mod package;
mod placement;
mod review;
mod search;
pub use review::{
    ReviewFilter, ReviewOutcome, ReviewSession, ReviewStep, ReviewView, begin_review,
    card_position, close_review, next_card, open_review, rate_card, undo_review, view_review,
};
mod tags;
mod text_move;
mod text_positions;
mod use_targets;
mod uses;

pub use copy::{copy_idea, share_idea, unshare_idea};
pub use draft_moves::IdeaDraftMoves;
pub use draft_references::IdeaReferences;
pub use ideas::{
    CreateIdea, EditIdea, Idea, IdeaCursor, IdeaSource, IdeaSummary, ListIdeas, create_idea,
    edit_idea, list_ideas, read_idea,
};
pub use lifecycle::{archive_idea, restore_idea, set_idea_lifecycle};
pub use new_draft::{IdeaDraft, draft_from_idea};
pub use package::IdeaPackageCodec;
pub use placement::{IdeaVolumeLifecycle, idea_volume, place_idea_in_volume};
pub use search::{IdeaSearchProjector, search_ideas};
pub use text_positions::{IdeaText, read_idea_text, read_seen_idea_text};

pub use tags::{Tag, create_tag, link_tag, list_tags, remove_tag, rename_tag, tags_for_idea};

pub use text_move::IdeaTextMove;
pub use uses::{
    IdeaUse, IdeaUseSummary, IdeaUseTargetState, attach_idea_use, detach_idea_use, list_idea_uses,
    restore_idea_use, set_idea_use_code, summarize_idea_uses,
};

#[cfg(test)]
mod tests;

const IDEA_CHANGED: &str = "idea.changed";

struct IdeaTarget {
    scope_id: Uuid,
    doc_id: Option<DocId>,
    archived: bool,
}

fn idea_target(conn: &Connection, id: Uuid) -> Result<IdeaTarget, AppError> {
    conn.query_row(
        "SELECT o.owner_scope_id, i.body_doc_id, o.lifecycle = 'archived'
         FROM ideas i JOIN objects o ON o.object_id = i.idea_id
         WHERE i.idea_id = ?1 AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
        [id.as_bytes()],
        |row| {
            Ok(IdeaTarget {
                scope_id: Uuid::from_bytes(row.get(0)?),
                doc_id: row.get::<_, Option<[u8; 16]>>(1)?.map(DocId::from_bytes),
                archived: row.get(2)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

fn scope_target(conn: &Connection, scope_id: Uuid) -> Result<ScopeTarget, AppError> {
    let kind: Option<String> = conn
        .query_row(
            "SELECT scope_kind FROM scopes WHERE scope_id = ?1",
            [scope_id.as_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    match kind.as_deref() {
        Some("library") => Ok(ScopeTarget::Library(LibraryId(scope_id))),
        Some("story") => Ok(ScopeTarget::Story(StoryId(scope_id))),
        Some(_) => Err(invalid("scope_id", "invalid")),
        None => Err(AppError::new("notfound.object")),
    }
}

fn require_quick(conn: &Connection, scope_id: Uuid) -> Result<(), AppError> {
    require_feature(conn, scope_id, "idea.quick")
}

fn require_feature(conn: &Connection, scope_id: Uuid, feature: &str) -> Result<(), AppError> {
    let target = scope_target(conn, scope_id)?;
    if !read_scope_features(conn, target)?
        .get(feature)
        .is_some_and(|enabled| enabled.value)
    {
        return Err(AppError::new("module.off").with_detail(feature));
    }
    Ok(())
}

fn root_context(conn: &Connection, scope_id: Uuid) -> Result<Option<ContextId>, AppError> {
    Ok(conn.query_row(
        "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind IN ('library', 'main')",
        [scope_id.as_bytes()],
        |row| row.get(0).map(ContextId::from_bytes),
    ).optional()?)
}

fn record_idea_changed(
    tx: &Transaction<'_>,
    id: Uuid,
    scope_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    let context_id = root_context(tx, scope_id)?.ok_or_else(|| {
        AppError::new("db.integrity").with_detail("Idea scope has no root context")
    })?;
    tx.execute(
        "UPDATE ideas SET updated_utc_ms = ?2 WHERE idea_id = ?1",
        params![id.as_bytes(), now],
    )?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: IDEA_CHANGED,
            scope_id: Some(scope_id),
            context_id: Some(context_id.0),
            object_id: Some(id),
            object_kind: Some("idea"),
            payload: Some(&json!({ "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}

fn invalid(field: &str, reason: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: reason.into(),
    }]);
    error
}

fn require_active_idea(target: &IdeaTarget) -> Result<(), AppError> {
    if target.archived {
        return Err(AppError::new("conflict.state").with_detail("Archived idea"));
    }
    Ok(())
}

#[derive(Deserialize)]
struct IdeaCodes {
    review_action: Vec<String>,
    lifecycle_code: Vec<String>,
    use_code: Vec<String>,
}

fn validate_code(
    field: &str,
    code: &str,
    allowed: impl FnOnce(&IdeaCodes) -> &[String],
) -> Result<(), AppError> {
    #[derive(Deserialize)]
    struct Catalog {
        m01: Module,
    }

    #[derive(Deserialize)]
    struct Module {
        idea: IdeaCodes,
    }

    static CODES: OnceLock<Result<IdeaCodes, AppError>> = OnceLock::new();
    let codes = CODES
        .get_or_init(|| {
            toml::from_str::<Catalog>(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
            )))
            .map(|catalog| catalog.m01.idea)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)?;
    if !allowed(codes)
        .iter()
        .any(|allowed_code| allowed_code == code)
    {
        return Err(invalid(field, "invalid"));
    }
    Ok(())
}

/// Đọc theo lô tên đích Cần xử lý trong giao dịch của N2.
pub struct IdeaReviewNames;

impl crate::foundation::n2_library::ReviewTargetNames for IdeaReviewNames {
    fn story_rank(&self) -> Option<i64> {
        Some(2)
    }
    fn kind(&self) -> &str {
        "idea"
    }
    fn titles(
        &self,
        conn: &rusqlite::Connection,
        targets: &[crate::foundation::n2_library::ReviewTarget],
    ) -> Result<crate::foundation::n2_library::ReviewTitles, crate::common::error::AppError> {
        crate::foundation::n2_library::review_titles(
            conn,
            targets,
            "SELECT ctx,id,title FROM targets JOIN ideas ON idea_id=id",
        )
    }
    fn first_lines(
        &self,
        conn: &rusqlite::Connection,
        targets: &[crate::foundation::n2_library::ReviewTarget],
    ) -> Result<crate::foundation::n2_library::ReviewTitles, crate::common::error::AppError> {
        crate::foundation::n2_library::target_first_lines(
            conn,
            targets,
            "SELECT ctx,id,hex(h.working_revision_id) FROM targets JOIN ideas ON idea_id=id
             JOIN doc_heads h ON h.context_id=ctx AND h.doc_id=body_doc_id",
        )
    }
}

impl crate::foundation::n2_library::ReviewItemPlaces for IdeaReviewNames {
    fn kinds(&self) -> &[&str] {
        &["idea_target_relink"]
    }
    fn places(
        &self,
        conn: &rusqlite::Connection,
        items: &[&crate::foundation::n2_library::ReviewItemRef],
    ) -> Result<
        std::collections::HashMap<uuid::Uuid, crate::foundation::n2_library::ReviewPlace>,
        crate::common::error::AppError,
    > {
        use crate::foundation::n2_library::{ReviewPlace, optional_id, review_rows};
        let keys = items
            .iter()
            .filter_map(|i| Some((i.item_id, i.scope_id, i.context_id, i.target_id?)));
        // Việc của ý không mang ngữ cảnh thì xét chỗ ở mạch chính của Truyện.
        let rows = review_rows(
            conn,
            keys,
            "SELECT t.item,p.volume_id FROM targets t
             JOIN contexts c ON c.context_id=t.ctx
               OR (t.ctx IS NULL AND c.scope_id=t.scope AND c.context_kind='main')
             JOIN idea_placements p ON p.context_id=c.context_id AND p.idea_id=t.id",
            |r| {
                let place = ReviewPlace {
                    volume_id: optional_id(r, 1)?.map(crate::common::id::VolumeId),
                    ..ReviewPlace::default()
                };
                Ok((uuid::Uuid::from_bytes(r.get(0)?), place))
            },
        )?;
        Ok(rows.into_iter().collect())
    }
}
