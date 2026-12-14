//! Ca dùng đọc chỉ mục và đối chiếu phạm vi hiện tại của kết quả.

use std::{
    collections::{HashMap, hash_map::Entry},
    num::NonZeroU32,
    ops::Range,
};

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{
    error::AppError,
    id::{ContextId, DocId, LibraryId, StoryId, VolumeId},
};
use crate::foundation::{
    n1_vault::storage::{DbFile, Vault},
    n4_versions::read_content,
    n6_framework::configuration::{CfgScopeGetReq, ModuleLevel, ScopeTarget, cfg_scope_get},
};

use super::{
    analyzer::{fold_accents, has_accents, keep_accents},
    doc::read_segment,
    index::{DOC_PART, consumer_state, event_head, read_index_meta, vault_id},
    positions::match_range,
};

/// Phạm vi của lần tìm cơ bản trong một ngữ cảnh.
#[derive(Clone, Copy)]
pub enum SearchScope {
    /// Thư viện hoặc ngữ cảnh của một Truyện.
    Context(ContextId),
    /// Nháp và Chương ở Quyển trong ngữ cảnh đã chọn.
    Volume(ContextId, VolumeId),
    /// Chỉ một bản thảo trong ngữ cảnh đã chọn.
    Doc(ContextId, DocId),
}

impl SearchScope {
    fn context(self) -> ContextId {
        match self {
            Self::Context(id) | Self::Volume(id, _) | Self::Doc(id, _) => id,
        }
    }
}

/// Truy vấn văn bản và số kết quả tối đa do nơi gọi chọn.
pub struct SearchQueryReq<'a> {
    pub query: &'a str,
    pub scope: SearchScope,
    pub limit: NonZeroU32,
}

/// Kết quả kèm revision tại lúc lập chỉ mục và vị trí mở đoạn.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub source_part: String,
    pub source_kind: String,
    pub source_id: Uuid,
    pub context_id: ContextId,
    pub revision_id: Option<Uuid>,
    /// Với Doc, con trỏ JSON tới đoạn trong revision, rỗng khi khớp tiêu đề.
    pub segment_key: String,
    pub excerpt: String,
    /// Với Doc, vùng tô sáng đầu tiên do FTS5 trả, theo UTF-16 [đầu, cuối) trên
    /// đoạn hoặc tiêu đề gốc. Giữ cả vùng FTS5 gộp từ các lượt khớp chồng nhau.
    pub match_utf16: Option<Range<usize>>,
    pub title: Option<String>,
    pub volume_title: Option<String>,
    pub chapter_title: Option<String>,
}

/// Thế hệ và phiên bản trên đĩa, rỗng trước lần dựng chỉ mục đầu tiên.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchStatus {
    pub updating: bool,
    pub generation: Option<i64>,
    pub analyzer_version: Option<i64>,
}

/// Đọc trạng thái dựng và độ trễ con trỏ. Lỗi đọc dùng mã của Vault.
pub fn search_status(vault: &Vault) -> Result<SearchStatus, AppError> {
    vault.read(DbFile::Workspace, |workspace| {
        let Some(id) = vault_id(workspace)? else {
            return Ok(SearchStatus {
                updating: false,
                generation: None,
                analyzer_version: None,
            });
        };
        let consumer = consumer_state(workspace)?;
        let meta = vault.read_index(read_index_meta)?.flatten();
        let event_head = event_head(workspace)?;
        let updating = super::rebuild::rebuild_is_active(vault)?
            || !consumer
                .as_ref()
                .is_some_and(|(state, _)| state == "paused")
                && (!meta.as_ref().is_some_and(|meta| meta.matches(id))
                    || !consumer
                        .as_ref()
                        .is_some_and(|(state, seq)| state == "running" && *seq == event_head));
        Ok(SearchStatus {
            updating,
            generation: meta.as_ref().map(|meta| meta.generation),
            analyzer_version: meta.as_ref().map(|meta| meta.analyzer_version),
        })
    })
}

/// Tìm cụm từ có dấu hoặc không dấu theo §12.3 và giữ phạm vi hiện hành.
/// Phạm vi thiếu trả `notfound.*`; lỗi đọc dùng mã của Vault.
pub fn search_query(vault: &Vault, req: SearchQueryReq<'_>) -> Result<Vec<SearchHit>, AppError> {
    let query = req.query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    // Cho FTS5 tách từ trong một cụm chữ, kể cả khi tác giả gõ dấu câu hoặc từ khóa FTS.
    let phrase = |column, term: &str| format!("{column}: \"{}\"", term.replace('"', "\"\""));
    let folded = fold_accents(query);
    let original = phrase("body", &keep_accents(query));
    let match_folded = !has_accents(query);
    let pattern = if match_folded {
        phrase("body_folded", &folded)
    } else {
        original.clone()
    };
    let context = req.scope.context();
    vault.read(DbFile::Workspace, |workspace| {
        let Some(id) = vault_id(workspace)? else {
            return Ok(Vec::new());
        };
        let target = config_target(workspace, req.scope)?;
        let config = cfg_scope_get(vault, CfgScopeGetReq { target })?;
        let hits = vault.read_index(|index| {
            let Some(meta) = read_index_meta(index)?.filter(|meta| meta.matches(id)) else {
                return Ok(Vec::new());
            };
            // MATCH giữ quy tắc hoa/thường của FTS. Khóa không dấu so độ dài đủ của tiêu đề.
            // Khi tìm không dấu, MATCH trên cột gốc dùng để ưu tiên trước điểm FTS.
            let mut postings = index.prepare(
                "SELECT s.source_part, s.source_kind, s.source_id, s.source_revision_id,
                        s.segment_key, p.rowid,
                        CASE WHEN s.source_part = ?4 AND ?7 THEN p.body_folded ELSE p.body END
                 FROM search_postings p JOIN search_sources s ON s.fts_rowid = p.rowid
                 WHERE search_postings MATCH ?1 AND s.context_id = ?2 AND s.generation = ?3
                 ORDER BY (s.source_part = ?4 AND s.segment_key = '' AND p.body_folded = ?5) DESC,
                          CASE WHEN ?1 <> ?6 THEN p.rowid IN (
                              SELECT rowid FROM search_postings WHERE search_postings MATCH ?6
                          ) ELSE 0 END DESC,
                          p.rank, s.fts_rowid",
            )?;
            let mut rows = postings.query(params![
                pattern,
                context.to_bytes(),
                meta.generation,
                DOC_PART,
                folded,
                original,
                match_folded
            ])?;
            let mut highlight = index.prepare(
                "SELECT highlight(search_postings, ?3, ?4, ?4) FROM search_postings
                 WHERE search_postings MATCH ?1 AND rowid = ?2",
            )?;
            let mut hits = Vec::new();
            let mut revision_contents = HashMap::new();
            while let Some(row) = rows.next()? {
                let part: String = row.get(0)?;
                if part != DOC_PART
                    && (!matches!(req.scope, SearchScope::Context(_))
                        || !config
                            .modules
                            .get(&part)
                            .is_some_and(|level| level.value != ModuleLevel::Off))
                {
                    continue;
                }
                let source_id = Uuid::from_bytes(row.get(2)?);
                let mut hit = SearchHit {
                    source_part: part,
                    source_kind: row.get(1)?,
                    source_id,
                    context_id: context,
                    revision_id: row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes),
                    segment_key: row.get(4)?,
                    excerpt: String::new(),
                    match_utf16: None,
                    title: None,
                    volume_title: None,
                    chapter_title: None,
                };
                let key: String = row.get(6)?;
                if hit.source_part == DOC_PART {
                    let Some((indexed_text, leading_breaks)) =
                        resolve_doc(workspace, req.scope, &mut hit, &mut revision_contents)?
                    else {
                        continue;
                    };
                    let Some(range) = match_range(
                        &mut highlight,
                        &pattern,
                        row.get(5)?,
                        &key,
                        &indexed_text,
                        match_folded,
                    )?
                    else {
                        continue;
                    };
                    hit.excerpt = if leading_breaks == 0 {
                        indexed_text
                    } else {
                        "\n".repeat(leading_breaks) + &indexed_text
                    };
                    hit.match_utf16 =
                        Some((range.start + leading_breaks)..(range.end + leading_breaks));
                } else {
                    hit.excerpt = key;
                }
                hits.push(hit);
                if hits.len() == req.limit.get() as usize {
                    break;
                }
            }
            Ok(hits)
        })?;
        Ok(hits.unwrap_or_default())
    })
}

fn config_target(conn: &Connection, scope: SearchScope) -> Result<ScopeTarget, AppError> {
    let volume = match scope {
        SearchScope::Volume(_, volume) => Some(volume),
        _ => None,
    };
    let (id, is_library) = conn.query_row(
        "SELECT c.scope_id, s.scope_kind = 'library' FROM contexts c JOIN scopes s USING (scope_id)
         JOIN objects o ON o.object_id = c.context_id
         WHERE c.context_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present'
           AND (?2 IS NULL OR EXISTS (
               SELECT 1 FROM volumes v WHERE v.volume_id = ?2 AND v.story_id = c.scope_id))",
        params![scope.context().to_bytes(), volume.as_ref().map(VolumeId::to_bytes)],
        |row| Ok((row.get::<_, [u8; 16]>(0)?, row.get::<_, bool>(1)?)),
    ).optional()?.ok_or_else(|| AppError::new("notfound.object"))?;
    Ok(match volume {
        Some(volume) => ScopeTarget::Volume(volume),
        None if is_library => ScopeTarget::Library(LibraryId::from_bytes(id)),
        None => ScopeTarget::Story(StoryId::from_bytes(id)),
    })
}

fn resolve_doc(
    conn: &Connection,
    scope: SearchScope,
    hit: &mut SearchHit,
    revision_contents: &mut HashMap<String, Value>,
) -> Result<Option<(String, usize)>, AppError> {
    let volume = match scope {
        SearchScope::Volume(_, id) => Some(id.to_bytes()),
        _ => None,
    };
    if let SearchScope::Doc(_, doc) = scope
        && doc != DocId(hit.source_id)
    {
        return Ok(None);
    }
    // Workspace có thể đã đổi bản chính khi Index còn giữ đoạn của revision cũ.
    let result = conn.query_row(
        "SELECT d.title, v.title, ch.title, r.content_key
         FROM docs d JOIN doc_heads h USING (doc_id)
         JOIN doc_version_tips t ON (t.context_id, t.doc_id, t.version_id) =
                                   (h.context_id, h.doc_id, h.main_version_id)
         JOIN doc_revisions r ON (r.doc_id, r.revision_id) = (t.doc_id, t.revision_id)
         JOIN objects o ON o.object_id = d.doc_id
         LEFT JOIN doc_placements p ON (p.context_id, p.doc_id) = (h.context_id, h.doc_id)
         LEFT JOIN chapter_docs cd ON (cd.context_id, cd.doc_id) = (h.context_id, h.doc_id)
         LEFT JOIN chapters ch ON ch.chapter_id = cd.chapter_id
         LEFT JOIN chapter_placements cp ON (cp.context_id, cp.chapter_id) = (cd.context_id, cd.chapter_id)
         LEFT JOIN volumes v ON v.volume_id = coalesce(p.volume_id, cp.volume_id)
         WHERE d.doc_id = ?1 AND h.context_id = ?2
           AND o.lifecycle = 'active' AND o.presence = 'present'
           AND (?3 IS NULL OR v.volume_id = ?3) AND t.revision_id = ?4",
        params![
            hit.source_id.as_bytes(),
            hit.context_id.to_bytes(),
            volume,
            hit.revision_id.as_ref().map(Uuid::as_bytes)
        ],
        |row| Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?, row.get::<_, String>(3)?)),
    ).optional()?;
    let Some((title, volume, chapter, content_key)) = result else {
        return Ok(None);
    };
    let segment = if hit.segment_key.is_empty() {
        Some((title.clone(), 0))
    } else {
        // Chỉ dùng lại blob đã kiểm trong snapshot của lượt tìm này.
        let content = match revision_contents.entry(content_key) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let content = read_content(conn, entry.key())?;
                entry.insert(content)
            }
        };
        read_segment(content, &hit.segment_key)
    };
    hit.title = Some(title);
    hit.volume_title = volume;
    hit.chapter_title = chapter;
    Ok(segment)
}
