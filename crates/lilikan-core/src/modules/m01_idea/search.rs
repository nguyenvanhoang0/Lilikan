//! N5 chiếu tiêu đề và tên tag. Kết quả từ thân Doc được quy về ID Ý tưởng.

use std::{
    collections::{HashMap, HashSet},
    num::NonZeroU32,
    sync::OnceLock,
};

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    IDEA_CHANGED,
    ideas::{IdeaSummary, ListIdeas, collect_page, list_ideas},
    root_context, scope_target,
    tags::linked_tags,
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
            SearchProjection, SearchProjector, SearchQueryReq, SearchScope, SearchSegment,
            SearchSources, SearchTarget, fold_accents, has_accents, keep_accents, search_query,
            search_status,
        },
        n6_framework::configuration::read_scope_features,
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
        let mut segments = vec![SearchSegment {
            key: "title".into(),
            text: title,
        }];
        segments.extend(
            linked_tags(source, target.source_id)?
                .into_iter()
                .map(|tag| SearchSegment {
                    key: tag.id.to_string(),
                    text: tag.name,
                }),
        );

        // Hai lượt khác nhau có thể trùng mốc giờ. Dấu nguồn dựa trên đoạn thực tế.
        let mut stamp = Sha256::new();
        for segment in &segments {
            for value in [&segment.key, &segment.text] {
                stamp.update((value.len() as u64).to_le_bytes());
                stamp.update(value.as_bytes());
            }
        }
        Ok(Some(SearchProjection {
            revision_id: None,
            stamp: format!("{:x}", stamp.finalize()),
            segments,
        }))
    }
}

/// Tìm trong chỉ mục N5 của phạm vi, gộp tiêu đề, tag và cả thân Doc trước phân trang.
/// Chỉ mục thường chỉ chứa ý đang hoạt động. Chuỗi trắng trả danh sách theo bộ lọc.
pub fn search_ideas(
    vault: &Vault,
    request: ListIdeas,
    text: &str,
) -> Result<Vec<IdeaSummary>, AppError> {
    if text.trim().is_empty() {
        return list_ideas(vault, request);
    }
    vault.read(DbFile::Workspace, |conn| {
        let ideas = scoped_hits(vault, conn, request.scope_id, request.archived, text)?;
        collect_page(conn, request, Some(&ideas))
    })
}

/// Ý khớp chữ tìm trong phạm vi, gồm cả ý Thư viện mà Truyện đang dùng chung (phiếu P-F12).
pub(super) fn scoped_hits(
    vault: &Vault,
    conn: &Connection,
    scope_id: Uuid,
    archived: bool,
    text: &str,
) -> Result<HashSet<Uuid>, AppError> {
    scope_target(conn, scope_id)?;
    // Lưu trữ dùng lối liệt kê riêng, kể cả khi chỉ mục còn đoạn cũ.
    if archived {
        return Ok(HashSet::new());
    }
    let mut ideas = owned_hits(vault, conn, scope_id, text)?;
    let shared = conn
        .prepare(
            "SELECT r.object_id, o.owner_scope_id FROM scope_shared_refs r
             JOIN objects o ON o.object_id = r.object_id
             WHERE r.using_scope_id = ?1 AND r.object_kind = 'idea'",
        )?
        .query_map([scope_id.as_bytes()], |row| {
            Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?)))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    // Bản gốc nằm ở chỉ mục của Thư viện. Truyện không dùng ý nào thì không tìm thêm lượt thứ hai.
    if let Some((_, library_id)) = shared.first() {
        let found = owned_hits(vault, conn, *library_id, text)?;
        ideas.extend(
            shared
                .iter()
                .map(|(id, _)| *id)
                .filter(|id| found.contains(id)),
        );
    }
    Ok(ideas)
}

// Ý do đúng phạm vi này sở hữu. Công tắc của chính phạm vi đó quyết định đọc thêm đoạn bị N5 ẩn.
fn owned_hits(
    vault: &Vault,
    conn: &Connection,
    scope_id: Uuid,
    text: &str,
) -> Result<HashSet<Uuid>, AppError> {
    let target = scope_target(conn, scope_id)?;
    let Some(context_id) = root_context(conn, scope_id)? else {
        return Ok(HashSet::new());
    };
    let bodies = body_docs(conn, scope_id)?;
    // N5 giới hạn theo đoạn, còn trang này giới hạn theo ý sau khi gộp và lọc. Thân ý chung nguồn
    // với bản văn, nên gửi đúng các Doc đó để N5 không phải xếp hạng cả bản thảo của Truyện.
    let hits = search_query(
        vault,
        SearchQueryReq {
            query: text,
            scope: SearchScope::Context(context_id),
            limit: NonZeroU32::MAX,
            doc_kinds: None,
            sources: Some(SearchSources {
                parts: vec![IDEA_PART.into()],
                docs: bodies.keys().copied().collect(),
            }),
        },
    )?
    .hits;
    let mut ideas: HashSet<_> = hits
        .into_iter()
        .filter_map(|hit| match hit.source_kind.as_str() {
            IDEA_KIND => Some(hit.source_id),
            _ => bodies.get(&DocId(hit.source_id)).copied(),
        })
        .collect();
    if !read_scope_features(conn, target)?
        .get("idea.quick")
        .is_some_and(|enabled| enabled.value)
    {
        ideas.extend(search_hidden_metadata(
            vault,
            conn,
            context_id,
            text.trim(),
        )?);
    }
    Ok(ideas)
}

/// Thân của các ý do phạm vi sở hữu. Ý Dùng chung được tìm ở lượt của Thư viện (`scoped_hits`).
fn body_docs(conn: &Connection, scope_id: Uuid) -> Result<HashMap<DocId, Uuid>, AppError> {
    let mut statement = conn.prepare(
        "SELECT i.body_doc_id, i.idea_id FROM ideas i JOIN objects o ON o.object_id = i.idea_id
         WHERE i.body_doc_id IS NOT NULL AND o.owner_scope_id = ?1",
    )?;
    let bodies = statement.query_map([scope_id.as_bytes()], |row| {
        Ok((
            DocId::from_bytes(row.get(0)?),
            Uuid::from_bytes(row.get(1)?),
        ))
    })?;
    Ok(bodies.collect::<rusqlite::Result<_>>()?)
}

// Tìm chung của N5 bỏ nguồn mô-đun tắt. M1 vẫn đọc kết quả từ chính
// các đoạn tiêu đề, tag đã chiếu trong thế hệ chỉ mục được công bố.
fn search_hidden_metadata(
    vault: &Vault,
    workspace: &Connection,
    context_id: ContextId,
    query: &str,
) -> Result<Vec<Uuid>, AppError> {
    Ok(index_hits(vault, workspace, Some(context_id), query)?
        .into_iter()
        .map(|(_, _, id)| id)
        .collect())
}

// Mọi nơi đọc một thế hệ chỉ mục. Đối chiếu ngữ cảnh chủ ở kho khi lọc trang.
pub(super) fn index_hits(
    vault: &Vault,
    workspace: &Connection,
    context_id: Option<ContextId>,
    query: &str,
) -> Result<Vec<(Uuid, String, Uuid)>, AppError> {
    let vault_id: Option<[u8; 16]> = workspace
        .query_row(
            "SELECT vault_id FROM vault_info WHERE singleton = 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let Some(vault_id) = vault_id else {
        return Ok(Vec::new());
    };
    let analyzer_version = configured_analyzer_version()?;
    if search_status(vault)?.analyzer_version != Some(analyzer_version) {
        return Ok(Vec::new());
    }
    let (column, term) = if has_accents(query) {
        ("body", keep_accents(query))
    } else {
        ("body_folded", fold_accents(query))
    };
    let pattern = format!("{column}: \"{}\"", term.replace('"', "\"\""));
    vault.read(DbFile::Index, |index| {
        let mut query = index.prepare(
            "SELECT DISTINCT s.context_id,s.source_kind,s.source_id
             FROM search_postings JOIN search_sources s ON s.fts_rowid = search_postings.rowid
             JOIN search_meta m ON m.generation = s.generation AND m.singleton = 1
             WHERE search_postings MATCH ?1 AND ((?2 IS NULL AND s.source_kind='doc' AND s.source_part='n3')
             OR ((?2 IS NULL OR s.context_id=?2) AND s.source_part=?3))
               AND m.vault_id = ?4 AND m.analyzer_version = ?5",
        )?;
        let hits = query.query_map(
            params![
                pattern,
                context_id.map(|id|id.to_bytes()),
                IDEA_PART,
                vault_id,
                analyzer_version
            ],
            |row| Ok((Uuid::from_bytes(row.get(0)?),row.get(1)?,Uuid::from_bytes(row.get(2)?))),
        )?;
        Ok(hits.collect::<rusqlite::Result<_>>()?)
    })
}

fn configured_analyzer_version() -> Result<i64, AppError> {
    // Bộ thử của N5 đối chiếu phiên bản mã với cùng tham số này.
    static VERSION: OnceLock<Result<i64, AppError>> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            let defaults: toml::Value = toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
            )))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            defaults
                .get("tim")
                .and_then(|search| search.get("phien_ban_bo_phan_tich"))
                .and_then(|entry| entry.get("gia_tri"))
                .and_then(toml::Value::as_integer)
                .ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("Missing search analyzer version")
                })
        })
        .clone()
}
