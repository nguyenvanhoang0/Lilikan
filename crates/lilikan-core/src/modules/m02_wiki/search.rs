//! Bộ chiếu Wiki đọc Workspace. N5 giữ quyền ghi Index.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{
    PROFILE_KIND,
    lifecycle::{PROFILE_MERGED, resolve_profile_in},
    profile::PROFILE_CHANGED,
    profile_text::{read_profile_texts, stamp},
};
use crate::{
    common::{error::AppError, id::ContextId},
    foundation::{
        n1_vault::core_events::CoreEvent,
        n5_search::{SearchProjection, SearchProjector, SearchTarget},
    },
};

/// Chiếu tên, tóm tắt và trường kiểu Chữ của hồ sơ vào ngữ cảnh gốc của phạm vi.
/// Bài của mục là Doc nên đã có ở nguồn `n3`, không chiếu lại.
pub struct WikiSearchProjector;

impl SearchProjector for WikiSearchProjector {
    fn name(&self) -> &'static str {
        PROFILE_KIND
    }

    fn source_part(&self) -> &'static str {
        "m02_wiki"
    }

    fn source_kind(&self) -> &'static str {
        PROFILE_KIND
    }

    fn content_version(&self) -> u32 {
        2
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &[PROFILE_CHANGED, PROFILE_MERGED]
    }

    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        let (Some(scope), Some(id)) = (event.scope_id, event.object_id) else {
            return Err(AppError::new("db.integrity")
                .with_detail("Wiki event is missing its scope or profile"));
        };
        let context = source.query_row(
            "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind IN ('library', 'main')",
            [scope.as_bytes()],
            |row| row.get(0).map(ContextId::from_bytes),
        ).optional()?;
        let Some(context_id) = context else {
            return Ok(Vec::new());
        };
        let mut targets = vec![SearchTarget {
            context_id,
            source_id: id,
        }];
        if event.event_kind == PROFILE_MERGED {
            let destination = resolve_profile_in(source, id)?;
            if destination != id {
                targets.push(SearchTarget {
                    context_id,
                    source_id: destination,
                });
            }
        }
        Ok(targets)
    }

    fn snapshot_targets(&self, source: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        let mut targets = source.prepare(
            "SELECT c.context_id, p.profile_id
             FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
             JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('library', 'main')
             WHERE o.lifecycle = 'active' AND o.presence = 'present'
               AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
             ORDER BY c.context_id, p.profile_id",
        )?;
        Ok(targets
            .query_map([], |row| {
                Ok(SearchTarget {
                    context_id: ContextId::from_bytes(row.get(0)?),
                    source_id: Uuid::from_bytes(row.get(1)?),
                })
            })?
            .collect::<Result<_, _>>()?)
    }

    fn project(
        &self,
        source: &Connection,
        target: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        let exists = source
            .prepare_cached(
                "SELECT 1 FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
                 JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('library', 'main')
                 WHERE c.context_id = ?1 AND p.profile_id = ?2
                   AND o.lifecycle = 'active' AND o.presence = 'present'
                   AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)",
            )?
            .exists(params![
                target.context_id.to_bytes(),
                target.source_id.as_bytes()
            ])?;
        if !exists {
            return Ok(None);
        }
        let texts = read_profile_texts(source, &[target.source_id], true)?;
        Ok(texts.get(&target.source_id).map(|text| {
            let segments = text.segments();
            SearchProjection {
                revision_id: None,
                stamp: stamp(&segments),
                segments,
            }
        }))
    }
}
