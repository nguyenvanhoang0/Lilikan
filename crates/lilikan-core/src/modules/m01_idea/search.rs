//! N5 chiếu tiêu đề và tên tag. Kết quả từ thân Doc được quy về ID Ý tưởng.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    IDEA_CHANGED,
    ideas::{IdeaSummary, ListIdeas, collect_page, list_ideas},
    root_context,
    tags::{Tag, linked_tags, page_tags},
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n1_vault::{
            core_events::CoreEvent,
            storage::{DbFile, Vault},
        },
        n5_search::{
            SearchObject, SearchProjection, SearchProjector, SearchSegment, SearchTarget,
            search_objects,
        },
    },
};

const IDEA_PART: &str = "m01_idea";
const IDEA_KIND: &str = "idea";

/// Bộ chiếu chỉ đọc Workspace. N5 sở hữu mọi thay đổi của Index.
pub struct IdeaSearchProjector;

impl SearchProjector for IdeaSearchProjector {
    fn name(&self) -> &'static str {
        IDEA_KIND
    }
    fn source_part(&self) -> &'static str {
        IDEA_PART
    }
    fn source_kind(&self) -> &'static str {
        IDEA_KIND
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &[
            IDEA_CHANGED,
            "object.archived",
            "object.restored",
            "object.purged",
        ]
    }

    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        if event.event_kind == IDEA_CHANGED {
            let (context_id, source_id) =
                event.context_id.zip(event.object_id).ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("Idea change has no search target")
                })?;
            return Ok(vec![SearchTarget {
                context_id: ContextId(context_id),
                source_id,
            }]);
        }

        let mut targets = Vec::new();
        let mut source_scope = source.prepare(
            "SELECT o.owner_scope_id FROM objects o WHERE o.kind = 'idea' AND o.object_id = ?1",
        )?;
        for item in event
            .payload
            .as_ref()
            .and_then(|payload| payload["items"].as_array())
            .into_iter()
            .flatten()
        {
            let source_id = item
                .as_str()
                .and_then(|id| Uuid::parse_str(id).ok())
                .ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("Invalid archive item ID")
                })?;
            let scope: Option<[u8; 16]> = source_scope
                .query_row([source_id.as_bytes()], |row| row.get(0))
                .optional()?;
            if let Some(scope_id) = scope
                && let Some(context_id) = root_context(source, Uuid::from_bytes(scope_id))?
            {
                targets.push(SearchTarget {
                    context_id,
                    source_id,
                });
            }
        }
        Ok(targets)
    }

    fn snapshot_targets(&self, source: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        let mut query = source.prepare(
            "SELECT c.context_id, i.idea_id FROM ideas i JOIN objects o ON o.object_id = i.idea_id
             JOIN contexts c ON c.scope_id = o.owner_scope_id
             WHERE c.context_kind IN ('library', 'main')
               AND o.lifecycle = 'active' AND o.presence = 'present'
             ORDER BY c.context_id, i.idea_id",
        )?;
        let rows = query.query_map([], |row| {
            Ok(SearchTarget {
                context_id: ContextId::from_bytes(row.get(0)?),
                source_id: Uuid::from_bytes(row.get(1)?),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn project(
        &self,
        source: &Connection,
        target: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        let title: Option<String> = source
            .query_row(
                "SELECT i.title FROM ideas i JOIN objects o ON o.object_id = i.idea_id
             JOIN contexts c ON c.scope_id = o.owner_scope_id
             WHERE i.idea_id = ?1 AND c.context_id = ?2 AND c.context_kind IN ('library', 'main')
               AND o.lifecycle = 'active' AND o.presence = 'present'",
                params![target.source_id.as_bytes(), target.context_id.to_bytes()],
                |row| row.get(0),
            )
            .optional()?;
        let Some(title) = title else {
            return Ok(None);
        };
        let segments = segments(title, linked_tags(source, target.source_id)?.iter());
        Ok(Some(SearchProjection {
            revision_id: None,
            stamp: stamp(&segments),
            segments,
        }))
    }
}

/// Tìm các ý có đủ mọi từ của `text` trong phạm vi; đủ từ tính trên cả tiêu đề, thẻ và thân.
/// Chỉ mục chỉ chứa ý đang hoạt động. Chuỗi trắng trả danh sách theo bộ lọc.
pub fn search_ideas(
    vault: &Vault,
    request: ListIdeas,
    text: &str,
) -> Result<Vec<IdeaSummary>, AppError> {
    if text.trim().is_empty() {
        return list_ideas(vault, request);
    }
    vault.read(DbFile::Workspace, |conn| {
        let ideas = if request.archived {
            HashSet::new()
        } else {
            matching_ideas(vault, conn, Some(request.scope_id), text, &page_tags(conn)?)?
        };
        collect_page(conn, request, Some(&ideas))
    })
}

/// Ý đang hoạt động khớp chữ tìm, gồm cả ý Thư viện mà Truyện đang dùng chung (phiếu P-F12). Không có
/// phạm vi thì tìm ở Thư viện và mọi Truyện đang hoạt động. Ý tưởng đang tắt vẫn tìm ra. `tags` là thẻ
/// của mọi ý, đọc bằng `page_tags`.
pub(super) fn matching_ideas(
    vault: &Vault,
    conn: &Connection,
    scope_id: Option<Uuid>,
    text: &str,
    tags: &HashMap<Uuid, Vec<Tag>>,
) -> Result<HashSet<Uuid>, AppError> {
    // Ý Dùng chung nằm ở ngữ cảnh của Thư viện, nên mỗi ý mang ngữ cảnh của chính phạm vi sở hữu nó.
    let mut statement = conn.prepare(
        "SELECT i.idea_id, i.title, i.body_doc_id, c.context_id
         FROM ideas i JOIN objects o ON o.object_id = i.idea_id
         JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('main', 'library')
         LEFT JOIN objects s ON s.object_id = o.owner_scope_id
         WHERE o.presence = 'present' AND o.lifecycle = 'active'
           AND (o.owner_scope_id = ?1
             OR EXISTS (SELECT 1 FROM scope_shared_refs r WHERE r.using_scope_id = ?1
                        AND r.object_id = i.idea_id AND r.object_kind = 'idea')
             OR (?1 IS NULL AND (c.context_kind = 'library'
                                 OR (s.lifecycle = 'active' AND s.presence = 'present'))))",
    )?;
    let ideas = statement.query_map([scope_id.map(Uuid::into_bytes)], |row| {
        let id = Uuid::from_bytes(row.get(0)?);
        let segments = segments(row.get(1)?, tags.get(&id).into_iter().flatten());
        Ok(SearchObject {
            id,
            context_id: ContextId::from_bytes(row.get(3)?),
            stamp: stamp(&segments),
            segments,
            docs: row
                .get::<_, Option<[u8; 16]>>(2)?
                .map(DocId::from_bytes)
                .into_iter()
                .collect(),
        })
    })?;
    let ideas = ideas.collect::<rusqlite::Result<Vec<_>>>()?;
    search_objects(vault, conn, text, IDEA_KIND, &ideas)
}

/// Các đoạn của một ý ngoài thân: tiêu đề, rồi từng thẻ theo thứ tự tên.
fn segments<'a>(title: String, tags: impl Iterator<Item = &'a Tag>) -> Vec<SearchSegment> {
    let title = SearchSegment {
        key: "title".into(),
        text: title,
    };
    let tags = tags.map(|tag| SearchSegment {
        key: tag.id.to_string(),
        text: tag.name.clone(),
    });
    std::iter::once(title).chain(tags).collect()
}

// Hai lượt khác nhau có thể trùng mốc giờ. Dấu nguồn dựa trên đoạn thực tế.
fn stamp(segments: &[SearchSegment]) -> String {
    let mut stamp = Sha256::new();
    for segment in segments {
        for value in [&segment.key, &segment.text] {
            stamp.update((value.len() as u64).to_le_bytes());
            stamp.update(value.as_bytes());
        }
    }
    format!("{:x}", stamp.finalize())
}
