//! Bộ chiếu Wiki đọc Workspace. N5 giữ quyền ghi Index.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{PROFILE_KIND, lifecycle::PROFILE_MERGED, profile::PROFILE_CHANGED};
use crate::{
    common::{error::AppError, id::ContextId},
    foundation::{
        n1_vault::core_events::CoreEvent,
        n5_search::{SearchProjection, SearchProjector, SearchSegment, SearchTarget},
    },
};

/// Chiếu tên và bí danh Wiki vào ngữ cảnh gốc của phạm vi.
/// Dùng một đoạn cho mỗi hồ sơ để N5 trả một ứng viên mỗi ID.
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
        Ok(context
            .into_iter()
            .map(|context_id| SearchTarget {
                context_id,
                source_id: id,
            })
            .collect())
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
        let profile = source.query_row(
            "SELECT p.title, p.updated_utc_ms
             FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
             JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('library', 'main')
             WHERE c.context_id = ?1 AND p.profile_id = ?2
               AND o.lifecycle = 'active' AND o.presence = 'present'
               AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)",
            params![target.context_id.to_bytes(), target.source_id.as_bytes()],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
        ).optional()?;
        let Some((title, updated)) = profile else {
            return Ok(None);
        };
        let mut aliases = source.prepare(
            "SELECT name_text FROM wiki_names
             WHERE profile_id = ?1 AND name_role = 'alias' AND review_code = 'confirmed'
             ORDER BY name_id",
        )?;
        let mut names = vec![title];
        for alias in
            aliases.query_map([target.source_id.as_bytes()], |row| row.get::<_, String>(0))?
        {
            names.push(alias?);
        }
        Ok(Some(SearchProjection {
            revision_id: None,
            stamp: updated.to_string(),
            segments: vec![SearchSegment {
                key: String::new(),
                text: names.join("\n"),
            }],
        }))
    }
}
