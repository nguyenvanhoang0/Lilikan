//! Ca dùng đọc chỉ mục và đối chiếu phạm vi hiện tại của kết quả.

use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    num::NonZeroU32,
    ops::Range,
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, DocId, LibraryId, StoryId, VolumeId},
};
use crate::foundation::{
    n1_vault::storage::{DbFile, Vault},
    n4_versions::read_content,
    n6_framework::configuration::{CfgScopeGetReq, ModuleLevel, ScopeTarget, cfg_scope_get},
};

use super::{
    analyzer::{fold_accents, has_accents, keep_accents},
    doc::read_segment,
    index::{
        DOC_PART, IndexMeta, consumer_state, event_head, read_index_meta, sources_changed, vault_id,
    },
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

/// Loại bản thảo trong bộ lọc tìm kiếm theo danh mục N5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SearchDocKind {
    Chapter,
    Draft,
}

#[derive(Clone, Copy)]
enum Manuscript {
    Chapter(ChapterId),
    Draft,
}

impl Manuscript {
    fn kind(self) -> SearchDocKind {
        match self {
            Self::Chapter(_) => SearchDocKind::Chapter,
            Self::Draft => SearchDocKind::Draft,
        }
    }
}

/// Truy vấn văn bản và số kết quả tối đa do nơi gọi chọn.
pub struct SearchQueryReq<'a> {
    pub query: &'a str,
    pub scope: SearchScope,
    pub limit: NonZeroU32,
    /// `None` giữ mọi loại Doc. `Some` chỉ giữ các loại có trong danh sách.
    pub doc_kinds: Option<Vec<SearchDocKind>>,
    /// `None` giữ mọi nguồn. `Some` chỉ tìm, đếm và tính `limit` trên các `source_part` này.
    /// Danh sách rỗng hoặc mã lạ không khớp gì, không báo lỗi.
    pub source_parts: Option<Vec<String>>,
}

/// Số đếm bản thảo trong toàn phạm vi của lượt tìm.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchCounts {
    #[ts(type = "number")]
    pub segments: u64,
    #[ts(type = "number")]
    pub chapters_matched: u64,
    #[ts(type = "number")]
    pub chapters_in_scope: u64,
    #[ts(type = "number")]
    pub drafts_matched: u64,
}

/// Danh sách đã giới hạn và số đếm trong cùng ảnh chụp đọc.
#[derive(Debug, Default)]
pub struct SearchQueryRes {
    pub hits: Vec<SearchHit>,
    pub counts: SearchCounts,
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

/// Đọc trạng thái dựng, độ trễ con trỏ và việc kiểm tệp. Lỗi đọc dùng mã của Vault.
pub fn search_status(vault: &Vault) -> Result<SearchStatus, AppError> {
    let (pending, meta) = read_progress(vault)?;
    Ok(SearchStatus {
        updating: pending,
        generation: meta.as_ref().map(|meta| meta.generation),
        analyzer_version: meta.as_ref().map(|meta| meta.analyzer_version),
    })
}

/// Bên nhận còn việc mà `update_batch` làm được. Vòng bắt kịp dừng theo phép hỏi này, không theo
/// `SearchStatus::updating`: giá trị kia để màn đọc, đổi nghĩa thì không được kéo theo vòng lặp.
pub(super) fn has_pending_work(vault: &Vault) -> Result<bool, AppError> {
    Ok(read_progress(vault)?.0)
}

/// Còn việc hay không và thế hệ đang dùng, đọc trên một ảnh chụp Workspace.
fn read_progress(vault: &Vault) -> Result<(bool, Option<IndexMeta>), AppError> {
    vault.read(DbFile::Workspace, |workspace| {
        let Some(id) = vault_id(workspace)? else {
            return Ok((false, None));
        };
        let consumer = consumer_state(workspace)?;
        // Hỏi trước khi đọc thế hệ: phép kiểm báo hỏng xen giữa thì vẫn tính là còn việc.
        let needs_check = vault.index_needs_check();
        let meta = vault.read_index(read_index_meta)?.flatten();
        let event_head = event_head(workspace)?;
        let rebuild_sources = match &meta {
            Some(meta) => sources_changed(vault, meta)?,
            None => false,
        };
        let pending = super::rebuild::rebuild_is_active(vault)?
            || !consumer
                .as_ref()
                .is_some_and(|(state, _)| state == "paused")
                && (needs_check
                    || rebuild_sources
                    || !meta.as_ref().is_some_and(|meta| meta.matches(id))
                    || !consumer
                        .as_ref()
                        .is_some_and(|(state, seq)| state == "running" && *seq == event_head));
        Ok((pending, meta))
    })
}

/// Tìm cụm từ có dấu hoặc không dấu theo §12.3 và giữ phạm vi hiện hành.
/// Phạm vi thiếu trả `notfound.*`; lỗi đọc dùng mã của Vault.
pub fn search_query(vault: &Vault, req: SearchQueryReq<'_>) -> Result<SearchQueryRes, AppError> {
    let query = req.query.trim();
    if query.is_empty() {
        return Ok(SearchQueryRes::default());
    }
    // Cho FTS5 tách từ trong một cụm chữ, kể cả khi tác giả gõ dấu câu hoặc từ khóa FTS.
    let phrase = |column, term: &str| format!("{column}: \"{}\"", term.replace('"', "\"\""));
    let folded = fold_accents(query);
    let original = phrase("body", &keep_accents(query));
    let match_folded = !has_accents(query);
    let analyze = if match_folded {
        fold_accents
    } else {
        keep_accents
    };
    let pattern = if match_folded {
        phrase("body_folded", &folded)
    } else {
        original.clone()
    };
    let context = req.scope.context();
    let source_parts = req
        .source_parts
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    vault.read(DbFile::Workspace, |workspace| {
        let Some(id) = vault_id(workspace)? else {
            return Ok(SearchQueryRes::default());
        };
        let target = config_target(workspace, req.scope)?;
        let config = cfg_scope_get(vault, CfgScopeGetReq { target })?;
        let mut result = SearchQueryRes::default();
        result.counts.chapters_in_scope = count_chapters_in_scope(workspace, req.scope)?;
        let limit = req.limit.get() as usize;
        vault.read_index(|index| {
            let Some(meta) = read_index_meta(index)?.filter(|meta| meta.matches(id)) else {
                return Ok(());
            };
            // MATCH giữ quy tắc hoa/thường của FTS. Khóa không dấu so độ dài đủ của tiêu đề.
            // Khi tìm không dấu, MATCH trên cột gốc dùng để ưu tiên trước điểm FTS.
            let mut postings = index.prepare(
                "SELECT s.source_part, s.source_kind, s.source_id, s.source_revision_id,
                        s.segment_key, p.rowid,
                        CASE WHEN s.source_part = ?4 AND ?7 THEN p.body_folded ELSE p.body END
                 FROM search_postings p JOIN search_sources s ON s.fts_rowid = p.rowid
                 WHERE search_postings MATCH ?1 AND s.context_id = ?2 AND s.generation = ?3
                   AND (?8 IS NULL OR s.source_part IN (SELECT value FROM json_each(?8)))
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
                match_folded,
                source_parts
            ])?;
            let mut highlight = index.prepare(
                "SELECT highlight(search_postings, ?3, ?4, ?4) FROM search_postings
                 WHERE search_postings MATCH ?1 AND rowid = ?2",
            )?;
            let mut chapters = HashSet::new();
            let mut drafts = HashSet::new();
            let mut revision_contents = HashMap::new();
            while let Some(row) = rows.next()? {
                let return_hit = result.hits.len() < limit;
                let part: String = row.get(0)?;
                if part != DOC_PART
                    && (!return_hit
                        || !matches!(req.scope, SearchScope::Context(_))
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
                    let Some(doc) = resolve_doc(workspace, &req, &hit)? else {
                        continue;
                    };
                    let is_segment = !hit.segment_key.is_empty();
                    if !return_hit && (!is_segment || doc.manuscript.is_none()) {
                        continue;
                    }
                    let Some((indexed_text, leading_breaks)) =
                        doc.segment(workspace, &hit.segment_key, &mut revision_contents, limit)?
                    else {
                        continue;
                    };
                    // Mọi đoạn phải qua cùng phép đối chiếu, kể cả sau khi đủ số hit để trả.
                    if analyze(&indexed_text) != key {
                        continue;
                    }
                    if is_segment && let Some(manuscript) = doc.manuscript {
                        result.counts.segments += 1;
                        match manuscript {
                            Manuscript::Chapter(chapter) => {
                                chapters.insert(chapter);
                            }
                            Manuscript::Draft => {
                                drafts.insert(DocId(hit.source_id));
                            }
                        }
                    }
                    if !return_hit {
                        continue;
                    }
                    let range = match_range(
                        &mut highlight,
                        &pattern,
                        row.get(5)?,
                        &key,
                        &indexed_text,
                        match_folded,
                    )?;
                    hit.title = Some(doc.title);
                    hit.volume_title = doc.volume_title;
                    hit.chapter_title = doc.chapter_title;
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
                result.hits.push(hit);
            }
            result.counts.chapters_matched = chapters.len() as u64;
            result.counts.drafts_matched = drafts.len() as u64;
            Ok(())
        })?;
        Ok(result)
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

fn count_chapters_in_scope(conn: &Connection, scope: SearchScope) -> Result<u64, AppError> {
    let (volume, doc) = match scope {
        SearchScope::Context(_) => (None, None),
        SearchScope::Volume(_, id) => (Some(id.to_bytes()), None),
        SearchScope::Doc(_, id) => (None, Some(id.to_bytes())),
    };
    Ok(conn.query_row(
        "SELECT COUNT(*)
         FROM chapter_placements cp JOIN objects ch ON ch.object_id = cp.chapter_id
         WHERE cp.context_id = ?1 AND ch.lifecycle = 'active' AND ch.presence = 'present'
           AND (?2 IS NULL OR cp.volume_id = ?2)
           AND (?3 IS NULL OR EXISTS (
               SELECT 1 FROM chapter_docs cd
               WHERE (cd.context_id, cd.chapter_id, cd.doc_id) = (cp.context_id, cp.chapter_id, ?3)
           ))",
        params![scope.context().to_bytes(), volume, doc],
        |row| row.get::<_, i64>(0),
    )? as u64)
}

struct ResolvedDoc {
    title: String,
    volume_title: Option<String>,
    chapter_title: Option<String>,
    content_key: String,
    manuscript: Option<Manuscript>,
}

impl ResolvedDoc {
    fn segment(
        &self,
        conn: &Connection,
        segment_key: &str,
        revision_contents: &mut HashMap<String, Value>,
        limit: usize,
    ) -> Result<Option<(String, usize)>, AppError> {
        if segment_key.is_empty() {
            return Ok(Some((self.title.clone(), 0)));
        }
        // Chỉ dùng lại blob đã kiểm trong snapshot của lượt tìm này.
        // Giới hạn số blob giữ lại khi quét hết phạm vi để đếm.
        if revision_contents.len() == limit && !revision_contents.contains_key(&self.content_key) {
            revision_contents.clear();
        }
        let content = match revision_contents.entry(self.content_key.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let content = read_content(conn, entry.key())?;
                entry.insert(content)
            }
        };
        Ok(read_segment(content, segment_key))
    }
}

fn resolve_doc(
    conn: &Connection,
    req: &SearchQueryReq<'_>,
    hit: &SearchHit,
) -> Result<Option<ResolvedDoc>, AppError> {
    let volume = match req.scope {
        SearchScope::Volume(_, id) => Some(id.to_bytes()),
        _ => None,
    };
    if let SearchScope::Doc(_, doc) = req.scope
        && doc != DocId(hit.source_id)
    {
        return Ok(None);
    }
    // Workspace có thể đã đổi bản chính khi Index còn giữ đoạn của revision cũ.
    let result = conn.prepare_cached(
        "SELECT d.title, v.title, ch.title, r.content_key,
                CASE WHEN d.doc_kind = 'prose' AND cd.role_code IN ('main', 'part')
                     THEN cd.chapter_id END,
                (d.doc_kind = 'prose' AND p.doc_id IS NOT NULL AND cd.chapter_id IS NULL)
         FROM docs d JOIN doc_heads h USING (doc_id)
         JOIN doc_version_tips t ON (t.context_id, t.doc_id, t.version_id) =
                                   (h.context_id, h.doc_id, h.main_version_id)
         JOIN doc_revisions r ON (r.doc_id, r.revision_id) = (t.doc_id, t.revision_id)
         JOIN objects o ON o.object_id = d.doc_id
         LEFT JOIN doc_placements p ON (p.context_id, p.doc_id) = (h.context_id, h.doc_id)
         LEFT JOIN chapter_docs cd ON (cd.context_id, cd.doc_id) = (h.context_id, h.doc_id)
         LEFT JOIN chapters ch ON ch.chapter_id = cd.chapter_id
         LEFT JOIN objects chapter_obj ON chapter_obj.object_id = cd.chapter_id
         LEFT JOIN chapter_placements cp ON (cp.context_id, cp.chapter_id) = (cd.context_id, cd.chapter_id)
         LEFT JOIN volumes v ON v.volume_id = coalesce(p.volume_id, cp.volume_id)
         WHERE d.doc_id = ?1 AND h.context_id = ?2
           AND o.lifecycle = 'active' AND o.presence = 'present'
           AND (cd.chapter_id IS NULL OR (chapter_obj.lifecycle = 'active' AND chapter_obj.presence = 'present'))
           AND (?3 IS NULL OR v.volume_id = ?3) AND t.revision_id = ?4",
    )?.query_row(
        params![
            hit.source_id.as_bytes(),
            hit.context_id.to_bytes(),
            volume,
            hit.revision_id.as_ref().map(Uuid::as_bytes)
        ],
        |row| {
            let chapter = row.get::<_, Option<[u8; 16]>>(4)?.map(ChapterId::from_bytes);
            let is_draft = row.get::<_, bool>(5)?;
            let manuscript = chapter.map(Manuscript::Chapter).or(is_draft.then_some(Manuscript::Draft));
            Ok(ResolvedDoc {
                title: row.get(0)?,
                volume_title: row.get(1)?,
                chapter_title: row.get(2)?,
                content_key: row.get(3)?,
                manuscript,
            })
        },
    ).optional()?;
    Ok(result.filter(|doc| {
        req.doc_kinds.as_ref().is_none_or(|kinds| {
            doc.manuscript
                .is_some_and(|manuscript| kinds.contains(&manuscript.kind()))
        })
    }))
}
