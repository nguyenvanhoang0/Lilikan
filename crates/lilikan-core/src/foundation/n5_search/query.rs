//! Ca dùng đọc chỉ mục và đối chiếu phạm vi hiện tại của kết quả.

use std::{
    collections::{BinaryHeap, HashSet},
    num::NonZeroU32,
    ops::Range,
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, DocId, LibraryId, StoryId, VolumeId},
};
use crate::foundation::{
    n1_vault::storage::{DbFile, Vault},
    n6_framework::configuration::{
        CfgScopeGetReq, CfgScopeGetRes, ModuleLevel, ScopeTarget, cfg_scope_get,
    },
};

use super::{
    analyzer::Analyzer,
    index::{
        DOC_PART, IndexMeta, consumer_state, event_head, read_index_meta, sources_changed, vault_id,
    },
    matches::{DocKey, Docs, Eligible, Manuscript, Pattern, Posting, docs_in_scope, read_postings},
    positions::match_range,
};

// Bản sao [hieu_nang] tim_tran_dem trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const COUNT_CAP: u64 = 1_000;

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
    pub(super) fn context(self) -> ContextId {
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

/// Truy vấn văn bản và số kết quả tối đa do nơi gọi chọn.
pub struct SearchQueryReq<'a> {
    pub query: &'a str,
    pub scope: SearchScope,
    pub limit: NonZeroU32,
    /// `None` giữ mọi loại Doc. `Some` chỉ giữ các loại có trong danh sách.
    pub doc_kinds: Option<Vec<SearchDocKind>>,
    /// `None` giữ mọi nguồn.
    pub sources: Option<SearchSources>,
}

/// Bộ lọc nguồn. Chỉ tìm, đếm và tính `limit` trên các hàng thuộc một nguồn ở `parts`
/// **hoặc** thuộc một Doc ở `docs`. Cả hai rỗng thì không khớp gì; mã nguồn lạ không báo lỗi.
#[derive(Clone, Debug, Default)]
pub struct SearchSources {
    pub parts: Vec<String>,
    pub docs: Vec<DocId>,
}

/// Số đếm bản thảo trong toàn phạm vi của lượt tìm. Khi `SearchQueryRes::counts_capped` bật thì
/// `segments` là mức trần, còn `chapters_matched` và `drafts_matched` bằng 0 vì chưa đếm hết.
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
    /// Số đoạn khớp vượt mức trần `tim_tran_dem`, nên chỉ biết là «hơn» `counts.segments`.
    pub counts_capped: bool,
}

/// Kết quả kèm revision tại lúc lập chỉ mục và vị trí mở đoạn.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub source_part: String,
    pub source_kind: String,
    pub source_id: Uuid,
    pub context_id: ContextId,
    pub revision_id: Option<Uuid>,
    /// Với Doc, con trỏ JSON tới đoạn trong revision, rỗng khi khớp tên.
    pub segment_key: String,
    pub excerpt: String,
    /// Với Doc, vùng tô sáng đầu tiên do FTS5 trả, theo UTF-16 [đầu, cuối) trên
    /// đoạn hoặc tên gốc ở `excerpt`. Giữ cả vùng FTS5 gộp từ các lượt khớp chồng nhau.
    pub match_utf16: Option<Range<usize>>,
    /// Tên riêng của Doc, trống với Doc chính của Chương. Tên Chương ở `chapter_title`.
    pub title: Option<String>,
    pub volume_title: Option<String>,
    pub chapter_title: Option<String>,
    /// Chỉ có khi khớp ở bản dịch của Chương.
    pub language_tag: Option<String>,
}

/// Thế hệ và phiên bản trên đĩa, rỗng trước lần dựng chỉ mục đầu tiên.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchStatus {
    pub updating: bool,
    pub generation: Option<i64>,
    pub analyzer_version: Option<i64>,
}

/// Đọc trạng thái dựng, độ trễ con trỏ, mốc của chỉ mục và việc kiểm tệp. Lỗi đọc dùng mã của Vault.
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
                    // Con trỏ ở đầu sự kiện mà mốc của chỉ mục khác nó thì lô cuối đã mất (P-G16).
                    || !consumer.as_ref().is_some_and(|(state, seq)| {
                        state == "running"
                            && *seq == event_head
                            && meta.as_ref().and_then(|meta| meta.indexed_seq) == Some(*seq)
                    }));
        Ok((pending, meta))
    })
}

/// Tìm cụm từ có dấu hoặc không dấu theo §12.3 và giữ phạm vi hiện hành.
/// Phạm vi thiếu trả `notfound.*`; lỗi đọc dùng mã của Vault.
pub fn search_query(vault: &Vault, req: SearchQueryReq<'_>) -> Result<SearchQueryRes, AppError> {
    if req.query.trim().is_empty() {
        return Ok(SearchQueryRes::default());
    }
    vault.read(DbFile::Workspace, |workspace| {
        search_in(vault, workspace, &req)
    })
}

/// Tìm trên một ảnh chụp của kho. Bản lưu sau ảnh chụp không lẫn vào kết quả.
pub(super) fn search_in(
    vault: &Vault,
    workspace: &Connection,
    req: &SearchQueryReq<'_>,
) -> Result<SearchQueryRes, AppError> {
    let Some(id) = vault_id(workspace)? else {
        return Ok(SearchQueryRes::default());
    };
    let target = config_target(workspace, req.scope)?;
    let config = cfg_scope_get(vault, CfgScopeGetReq { target })?;
    let mut result = SearchQueryRes::default();
    result.counts.chapters_in_scope = count_chapters_in_scope(workspace, req.scope)?;
    vault.read_index(|index| {
        let Some((meta, analyzer)) = readable_index(index, id)? else {
            return Ok(());
        };
        let pattern = &Pattern::new(req.query.trim(), analyzer);
        let eligible = eligible_sources(workspace, req, config)?;
        let context_id = req.scope.context();
        let postings = read_postings(index, context_id, meta.generation, pattern, &eligible)?;
        let mut reader = Reader {
            index,
            pattern,
            docs: Docs::new(workspace, req),
        };
        let mut tally = Tally::default();
        // Chỉ lấy từ đỉnh đống đủ số kết quả, khỏi xếp hết hàng chục nghìn hàng.
        let mut ranked = BinaryHeap::from(postings.clone());
        let mut read = Vec::new();
        while result.hits.len() < req.limit.get() as usize {
            let Some(posting) = ranked.pop() else {
                break;
            };
            let row = reader.row(posting)?;
            read.push((posting.row_id, row.doc));
            if let Some(hit) = reader.read_hit(row, context_id, &mut tally)? {
                result.hits.push(hit);
            }
        }
        reader.count(&postings, &read, &mut tally)?;
        tally.write(&mut result);
        Ok(())
    })?;
    Ok(result)
}

/// Thế hệ đang công bố và luật để đọc nó, hoặc `None` khi chỉ mục của kho khác hay phiên bản lạ. Phải
/// đọc trong cùng ảnh chụp với câu tìm: chỉ mục mới công bố xen giữa thì luật cũng đổi theo.
fn readable_index(
    index: &Connection,
    vault_id: [u8; 16],
) -> Result<Option<(IndexMeta, Analyzer)>, AppError> {
    Ok(read_index_meta(index)?.and_then(|meta| {
        let analyzer = meta.reader(vault_id)?;
        Some((meta, analyzer))
    }))
}

/// Cho mô-đun tự truy vấn thế hệ đang công bố, cả khi đó là chỉ mục của phiên bản trước.
/// `read` nhận ảnh chụp chỉ mục, số thế hệ và cụm FTS5 của `query` theo đúng luật của chỉ mục đó.
/// Trả `None` khi chưa có chỉ mục đọc được; lỗi đọc dùng mã của Vault.
pub fn read_search_index<T>(
    vault: &Vault,
    workspace: &Connection,
    query: &str,
    read: impl FnOnce(&Connection, i64, &str) -> Result<T, AppError>,
) -> Result<Option<T>, AppError> {
    let Some(id) = vault_id(workspace)? else {
        return Ok(None);
    };
    let result = vault.read_index(|index| {
        let Some((meta, analyzer)) = readable_index(index, id)? else {
            return Ok(None);
        };
        let pattern = Pattern::new(query, analyzer);
        read(index, meta.generation, &pattern.matching).map(Some)
    })?;
    Ok(result.flatten())
}

/// Gộp phạm vi, bộ lọc và mô-đun đang bật thành danh sách nguồn mà câu truy vấn chỉ mục nhận.
fn eligible_sources(
    workspace: &Connection,
    req: &SearchQueryReq<'_>,
    config: CfgScopeGetRes,
) -> Result<Eligible, AppError> {
    let in_scope = docs_in_scope(workspace, req)?;
    let sources = req.sources.as_ref();
    let accepts = |part: &str| sources.is_none_or(|s| s.parts.iter().any(|p| p == part));
    let docs = match sources.filter(|_| !accepts(DOC_PART)) {
        None => in_scope,
        Some(SearchSources { docs, .. }) => Some(
            docs.iter()
                .copied()
                .filter(|id| in_scope.as_ref().is_none_or(|scope| scope.contains(id)))
                .collect(),
        ),
    };
    let module_parts = match req.scope {
        SearchScope::Context(_) => config
            .modules
            .into_iter()
            .filter(|(part, level)| level.value != ModuleLevel::Off && accepts(part))
            .map(|(part, _)| part)
            .collect(),
        SearchScope::Volume(..) | SearchScope::Doc(..) => Vec::new(),
    };
    Ok(Eligible { docs, module_parts })
}

/// Số đếm đang gom. Dừng được ngay khi vượt trần, vì từ đó chỉ còn nói «hơn».
#[derive(Default)]
struct Tally {
    segments: u64,
    chapters: HashSet<ChapterId>,
    drafts: HashSet<Uuid>,
}

impl Tally {
    fn add(&mut self, doc: Uuid, manuscript: Manuscript) {
        self.segments += 1;
        match manuscript {
            Manuscript::Chapter(chapter) => {
                self.chapters.insert(chapter);
            }
            Manuscript::Draft => {
                self.drafts.insert(doc);
            }
        }
    }

    fn is_capped(&self) -> bool {
        self.segments > COUNT_CAP
    }

    fn write(self, result: &mut SearchQueryRes) {
        result.counts_capped = self.is_capped();
        if result.counts_capped {
            result.counts.segments = COUNT_CAP;
        } else {
            result.counts.segments = self.segments;
            result.counts.chapters_matched = self.chapters.len() as u64;
            result.counts.drafts_matched = self.drafts.len() as u64;
        }
    }
}

/// Một hàng khớp đọc đủ từ chỉ mục.
struct IndexedRow {
    row_id: i64,
    source_part: String,
    source_kind: String,
    source_id: Uuid,
    revision_id: Option<Uuid>,
    segment_key: String,
    /// Rỗng với nguồn của mô-đun.
    doc: Option<DocKey>,
}

struct Reader<'a> {
    index: &'a Connection,
    pattern: &'a Pattern,
    docs: Docs<'a>,
}

impl Reader<'_> {
    fn row(&self, posting: Posting) -> Result<IndexedRow, AppError> {
        let mut statement = self.index.prepare_cached(
            "SELECT source_part, source_kind, source_id, source_revision_id, segment_key
             FROM search_sources WHERE fts_rowid = ?1",
        )?;
        Ok(statement.query_row([posting.row_id], |row| {
            let source_part: String = row.get(0)?;
            let source_id = Uuid::from_bytes(row.get(2)?);
            let revision_id = row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes);
            Ok(IndexedRow {
                row_id: posting.row_id,
                doc: (source_part == DOC_PART).then_some((DocId(source_id), revision_id)),
                source_part,
                source_kind: row.get(1)?,
                source_id,
                revision_id,
                segment_key: row.get(4)?,
            })
        })?)
    }

    /// Chữ hiện ra của nguồn mô-đun. Chỉ mục phiên bản 1 chưa quy cách đặt dấu nên khóa chính là chữ gốc,
    /// và ở kho chỉ đọc nó chưa có cột của index/0003.
    fn module_text(&self, row: &IndexedRow) -> Result<String, AppError> {
        let sql = if self.pattern.analyzer == Analyzer::CURRENT {
            "SELECT coalesce(s.original_text, p.body)
             FROM search_postings p JOIN search_sources s ON s.fts_rowid = p.rowid
             WHERE p.rowid = ?1"
        } else {
            "SELECT body FROM search_postings WHERE rowid = ?1"
        };
        let mut statement = self.index.prepare_cached(sql)?;
        Ok(statement.query_row([row.row_id], |row| row.get(0))?)
    }

    /// Khóa của Doc trong chỉ mục, ở cột mà truy vấn đã khớp.
    fn key(&self, row: &IndexedRow) -> Result<String, AppError> {
        let mut statement = self.index.prepare_cached(
            "SELECT CASE WHEN ?2 THEN body_folded ELSE body END
             FROM search_postings WHERE rowid = ?1",
        )?;
        Ok(statement.query_row(params![row.row_id, self.pattern.folded], |row| row.get(0))?)
    }

    /// Chữ hiện hành của hàng, hoặc `None` khi nó không còn đúng với khóa trong chỉ mục.
    /// Mọi đoạn phải qua cùng phép đối chiếu này, kể cả đoạn chỉ để đếm.
    fn current_text(
        &mut self,
        doc: DocKey,
        row: &IndexedRow,
        key: &str,
    ) -> Result<Option<(String, usize)>, AppError> {
        let Pattern {
            analyzer, folded, ..
        } = *self.pattern;
        let current = self.docs.segment(doc, &row.segment_key)?;
        Ok(current.filter(|(text, _)| analyzer.key(text, folded) == key))
    }

    fn read_hit(
        &mut self,
        row: IndexedRow,
        context_id: ContextId,
        tally: &mut Tally,
    ) -> Result<Option<SearchHit>, AppError> {
        let mut hit = SearchHit {
            source_part: row.source_part.clone(),
            source_kind: row.source_kind.clone(),
            source_id: row.source_id,
            context_id,
            revision_id: row.revision_id,
            segment_key: row.segment_key.clone(),
            excerpt: String::new(),
            match_utf16: None,
            title: None,
            volume_title: None,
            chapter_title: None,
            language_tag: None,
        };
        let Some(doc) = row.doc else {
            hit.excerpt = self.module_text(&row)?;
            return Ok(Some(hit));
        };
        let Some(resolved) = self.docs.resolve(doc)? else {
            return Ok(None);
        };
        hit.title = Some(resolved.title.clone());
        hit.volume_title.clone_from(&resolved.volume_title);
        hit.chapter_title.clone_from(&resolved.chapter_title);
        hit.language_tag.clone_from(&resolved.translation_language);
        let manuscript = resolved.manuscript;
        let key = self.key(&row)?;
        let Some((text, leading_breaks)) = self.current_text(doc, &row, &key)? else {
            return Ok(None);
        };
        if let Some(manuscript) = manuscript.filter(|_| !row.segment_key.is_empty()) {
            tally.add(row.source_id, manuscript);
        }
        let mut highlight = self.index.prepare_cached(
            "SELECT highlight(search_postings, ?3, ?4, ?4) FROM search_postings
             WHERE search_postings MATCH ?1 AND rowid = ?2",
        )?;
        let range = match_range(
            &mut highlight,
            &self.pattern.matching,
            row.row_id,
            &key,
            &text,
            self.pattern.folded,
        )?;
        hit.excerpt = if leading_breaks == 0 {
            text
        } else {
            "\n".repeat(leading_breaks) + &text
        };
        hit.match_utf16 = Some((range.start + leading_breaks)..(range.end + leading_breaks));
        Ok(Some(hit))
    }

    /// Đếm tiếp các đoạn không trả về, tới khi vượt trần. `read` là các hàng đã xét để lấy kết quả:
    /// đoạn cạnh chúng thường thuộc chính bản văn vừa đọc nên xét trước, rồi mới tới phần còn lại.
    fn count(
        &mut self,
        postings: &[Posting],
        read: &[(i64, Option<DocKey>)],
        tally: &mut Tally,
    ) -> Result<(), AppError> {
        let read: Vec<_> = read
            .iter()
            .filter_map(|&(row_id, doc)| {
                let position = postings.binary_search_by_key(&row_id, |posting| posting.row_id);
                Some((position.ok()?, doc))
            })
            .collect();
        let mut pending = vec![true; postings.len()];
        for &(position, _) in &read {
            pending[position] = false;
        }
        for (position, doc) in read.into_iter().filter(|(_, doc)| doc.is_some()) {
            let mut after = position + 1..postings.len();
            let mut before = (0..position).rev();
            let sides: [&mut dyn Iterator<Item = usize>; 2] = [&mut after, &mut before];
            for side in sides {
                for neighbor in side {
                    if tally.is_capped() {
                        return Ok(());
                    }
                    if !pending[neighbor] {
                        break;
                    }
                    let row = self.row(postings[neighbor])?;
                    if row.doc != doc {
                        break;
                    }
                    pending[neighbor] = false;
                    self.count_row(&row, tally)?;
                }
            }
        }
        for (posting, _) in postings.iter().zip(pending).filter(|(_, pending)| *pending) {
            if tally.is_capped() {
                break;
            }
            let row = self.row(*posting)?;
            self.count_row(&row, tally)?;
        }
        Ok(())
    }

    fn count_row(&mut self, row: &IndexedRow, tally: &mut Tally) -> Result<(), AppError> {
        let Some(doc) = row.doc.filter(|_| !row.segment_key.is_empty()) else {
            return Ok(());
        };
        let resolved = self.docs.resolve(doc)?;
        let Some(manuscript) = resolved.and_then(|doc| doc.manuscript) else {
            return Ok(());
        };
        let key = self.key(row)?;
        if self.current_text(doc, row, &key)?.is_some() {
            tally.add(row.source_id, manuscript);
        }
        Ok(())
    }
}

pub(super) fn config_target(
    conn: &Connection,
    scope: SearchScope,
) -> Result<ScopeTarget, AppError> {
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

pub(super) fn count_chapters_in_scope(
    conn: &Connection,
    scope: SearchScope,
) -> Result<u64, AppError> {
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
