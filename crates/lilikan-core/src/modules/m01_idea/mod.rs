//! M1 · Ý tưởng. M1 chỉ ghi bảng nghiệp vụ của Ý tưởng; vòng đời dùng N1.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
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

mod ideas;
mod lifecycle;
mod package;
mod search;
mod tags;

pub use ideas::{
    CreateIdea, EditIdea, Idea, IdeaCursor, IdeaSummary, ListIdeas, create_idea, edit_idea,
    list_ideas, read_idea,
};
pub use lifecycle::{archive_idea, restore_idea};
pub use package::IdeaPackageCodec;
pub use search::{IdeaSearchProjector, search_ideas};
pub use tags::{Tag, create_tag, link_tag, list_tags, remove_tag, rename_tag, tags_for_idea};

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
    let target = scope_target(conn, scope_id)?;
    if !read_scope_features(conn, target)?
        .get("idea.quick")
        .is_some_and(|enabled| enabled.value)
    {
        return Err(AppError::new("conflict.state").with_detail("idea.quick"));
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
