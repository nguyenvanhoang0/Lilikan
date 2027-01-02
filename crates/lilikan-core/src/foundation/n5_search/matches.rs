//! Đoạn khớp của một lượt tìm: hàng chỉ mục đã xếp hạng, và phép đối chiếu với bản chính trong kho.

use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet, hash_map::Entry},
};

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, DocId},
};
use crate::foundation::n4_versions::read_content;

use super::{
    analyzer::{Analyzer, fold_accents, has_accents},
    doc::{DOC_HEADING, read_segment},
    index::DOC_PART,
    query::{SearchDocKind, SearchQueryReq, SearchScope},
};

/// Cụm FTS5 và cột phải dò của một truy vấn.
pub(super) struct Pattern {
    /// Cụm dò trên cột đang chọn.
    pub matching: String,
    /// Cùng cụm trên cột giữ dấu, để đoạn đúng cả dấu đứng trước.
    pub accented: String,
    /// Khóa không dấu, so với cả tiêu đề.
    pub folded_key: String,
    pub folded: bool,
    /// Luật của chính chỉ mục đang đọc.
    pub analyzer: Analyzer,
}

impl Pattern {
    /// Cho FTS5 tách từ trong một cụm chữ, kể cả khi tác giả gõ dấu câu hoặc từ khóa FTS.
    pub fn new(query: &str, analyzer: Analyzer) -> Self {
        Self::with_folding(query, analyzer, !has_accents(query))
    }

    /// `folded` do nơi gọi chọn, khi cụm chỉ là một phần của ô tìm.
    pub fn with_folding(query: &str, analyzer: Analyzer, folded: bool) -> Self {
        let phrase = |column, term: &str| format!("{column}: \"{}\"", term.replace('"', "\"\""));
        let folded_key = fold_accents(query);
        let accented = phrase("body", &analyzer.accented(query));
        Self {
            matching: if folded {
                phrase("body_folded", &folded_key)
            } else {
                accented.clone()
            },
            accented,
            folded_key,
            folded,
            analyzer,
        }
    }
}

/// Nguồn được nhận trong câu truy vấn chỉ mục. Doc ngoài danh sách không tốn công xếp hạng.
pub(super) struct Eligible {
    /// `None` nhận mọi Doc. Danh sách được phép rộng hơn phạm vi: [`Docs`] vẫn xét lại từng Doc.
    pub docs: Option<HashSet<DocId>>,
    pub module_parts: Vec<String>,
}

/// Một hàng chỉ mục khớp, chưa đối chiếu với kho. Từ hay gặp có hàng chục nghìn hàng, mà mỗi cột lấy
/// thêm ở mỗi hàng đều tốn thời gian, nên chỉ giữ phần để xếp thứ tự.
#[derive(Clone, Copy)]
pub(super) struct Posting {
    pub row_id: i64,
    /// Tên trùng hẳn truy vấn đứng đầu, rồi tên khớp một phần, rồi nội dung. Cùng bậc thì đúng cả dấu
    /// đứng trước.
    priority: i64,
    rank: f64,
}

// Hàng đứng trước trong kết quả là hàng lớn hơn, để lấy dần từ đỉnh `BinaryHeap`.
impl Ord for Posting {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.priority.cmp(&other.priority))
            .then_with(|| other.rank.total_cmp(&self.rank))
            .then_with(|| other.row_id.cmp(&self.row_id))
    }
}

impl PartialOrd for Posting {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Posting {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Posting {}

/// Mọi hàng khớp trong một thế hệ chỉ mục, theo `row_id` tăng dần. Các đoạn của một bản văn ghi vào
/// chỉ mục cùng lúc nên nằm liền nhau. Thứ tự trả kết quả là thứ tự giảm dần của [`Posting`].
pub(super) fn read_postings(
    index: &Connection,
    context_id: ContextId,
    generation: i64,
    pattern: &Pattern,
    eligible: &Eligible,
) -> Result<Vec<Posting>, AppError> {
    let json = |list: Vec<String>| Value::from(list).to_string();
    let doc_ids = eligible
        .docs
        .as_ref()
        .map(|docs| json(docs.iter().map(|id| id.0.simple().to_string()).collect()));
    // MATCH giữ quy tắc hoa/thường của FTS. Khóa không dấu so độ dài đủ của tiêu đề.
    // Khi tìm không dấu, MATCH trên cột gốc dùng để ưu tiên trước điểm FTS.
    // Không ORDER BY: với hàng chục nghìn hàng, bộ xếp của SQLite tốn gần bằng cả phần dò.
    let mut statement = index.prepare(
        "SELECT p.rowid,
                CASE WHEN s.source_part <> ?4 OR s.segment_key <> '' THEN 0
                     WHEN p.body_folded = ?5 THEN 4 ELSE 2 END
                + CASE WHEN ?1 <> ?6 THEN p.rowid IN (
                    SELECT rowid FROM search_postings WHERE search_postings MATCH ?6
                ) ELSE 0 END,
                p.rank
         FROM search_postings p JOIN search_sources s ON s.fts_rowid = p.rowid
         WHERE search_postings MATCH ?1 AND s.context_id = ?2 AND s.generation = ?3
           AND CASE WHEN s.source_part = ?4
                    THEN ?7 IS NULL OR s.source_id IN (SELECT unhex(value) FROM json_each(?7))
                    ELSE s.source_part IN (SELECT value FROM json_each(?8)) END",
    )?;
    let rows = statement.query_map(
        params![
            pattern.matching,
            context_id.to_bytes(),
            generation,
            DOC_PART,
            pattern.folded_key,
            pattern.accented,
            doc_ids,
            json(eligible.module_parts.clone()),
        ],
        |row| {
            Ok(Posting {
                row_id: row.get(0)?,
                priority: row.get(1)?,
                rank: row.get(2)?,
            })
        },
    )?;
    let mut postings = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    postings.sort_unstable_by_key(|posting| posting.row_id);
    Ok(postings)
}

/// Bản thảo là bài `prose` không thuộc Chương nào, cùng luật với danh sách bản thảo (`n2_library/drafts.rs`).
/// Không đòi hàng ở `doc_placements`: nháp tạo ở Thư viện hay ngoài Quyển không có hàng đó (phiếu P-U04).
const LOOSE_PROSE: &str = "FROM doc_heads h JOIN docs d USING (doc_id)
                 WHERE h.context_id = ?1 AND d.doc_kind = 'prose' AND NOT EXISTS (
                     SELECT 1 FROM chapter_docs c
                     WHERE (c.context_id, c.doc_id) = (h.context_id, h.doc_id))";

/// Danh sách Doc đủ hẹp để lọc ngay trong chỉ mục, hoặc `None` khi phạm vi gần như là cả ngữ cảnh.
/// Chỉ xét vị trí; trạng thái và loại của từng Doc do [`Docs::resolve`] quyết định.
pub(super) fn docs_in_scope(
    workspace: &Connection,
    req: &SearchQueryReq<'_>,
) -> Result<Option<HashSet<DocId>>, AppError> {
    let wants = |kind| {
        req.doc_kinds
            .as_ref()
            .is_none_or(|kinds| kinds.contains(&kind))
    };
    let chapters = wants(SearchDocKind::Chapter);
    let drafts = wants(SearchDocKind::Draft);
    let context = req.scope.context().to_bytes();
    let (sql, volume) = match req.scope {
        // Nhận cả hai loại thì không cần đếm xem loại nào chiếm đa số.
        SearchScope::Context(_) if chapters && drafts => return Ok(None),
        SearchScope::Doc(_, id) => return Ok(Some(HashSet::from([id]))),
        SearchScope::Context(_) => {
            // Loại chiếm đa số thì lọc trước hầu như không bớt hàng nào, chỉ thêm việc.
            let (chapter_docs, loose_docs): (i64, i64) = workspace.query_row(
                &format!(
                    "SELECT (SELECT COUNT(*) FROM chapter_docs WHERE context_id = ?1),
                            (SELECT COUNT(*) {LOOSE_PROSE})"
                ),
                [context],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if chapters && chapter_docs >= loose_docs || drafts && loose_docs > chapter_docs {
                return Ok(None);
            }
            (
                format!(
                    "SELECT doc_id FROM chapter_docs WHERE context_id = ?1 AND ?2
                     UNION ALL
                     SELECT h.doc_id {LOOSE_PROSE} AND ?3 AND ?4 IS NULL"
                ),
                None,
            )
        }
        SearchScope::Volume(_, id) => (
            "SELECT cd.doc_id FROM chapter_placements cp
             JOIN chapter_docs cd ON (cd.context_id, cd.chapter_id) = (cp.context_id, cp.chapter_id)
             WHERE cp.context_id = ?1 AND ?2 AND cp.volume_id = ?4
             UNION ALL
             SELECT doc_id FROM doc_placements WHERE context_id = ?1 AND ?3 AND volume_id = ?4"
                .to_owned(),
            Some(id.to_bytes()),
        ),
    };
    let mut statement = workspace.prepare(&sql)?;
    let docs = statement.query_map(params![context, chapters, drafts, volume], |row| {
        row.get(0).map(DocId::from_bytes)
    })?;
    Ok(Some(docs.collect::<rusqlite::Result<_>>()?))
}

#[derive(Clone, Copy)]
pub(super) enum Manuscript {
    Chapter(ChapterId),
    Draft,
}

impl Manuscript {
    pub fn kind(self) -> SearchDocKind {
        match self {
            Self::Chapter(_) => SearchDocKind::Chapter,
            Self::Draft => SearchDocKind::Draft,
        }
    }
}

pub(super) struct ResolvedDoc {
    pub title: String,
    /// Chữ của dòng khớp tên, cùng luật với bộ chiếu Doc.
    heading: String,
    pub volume_title: Option<String>,
    pub chapter_title: Option<String>,
    /// Ngôn ngữ của bản dịch trong Chương, trống với mọi Doc khác.
    pub translation_language: Option<String>,
    content_key: String,
    pub manuscript: Option<Manuscript>,
}

/// Bản của một Doc trong chỉ mục. Doc có thể còn hàng của nhiều revision nên khóa gồm cả revision.
pub(super) type DocKey = (DocId, Option<Uuid>);

/// Tra Doc của hàng khớp trong ảnh chụp kho. Mỗi Doc chỉ tra một lần, vào lúc cần tới.
pub(super) struct Docs<'a> {
    workspace: &'a Connection,
    req: &'a SearchQueryReq<'a>,
    resolved: HashMap<DocKey, Option<ResolvedDoc>>,
    /// Chỉ dùng lại blob đã kiểm trong snapshot của lượt tìm này, không quá `limit` blob.
    contents: HashMap<String, Value>,
}

impl<'a> Docs<'a> {
    pub fn new(workspace: &'a Connection, req: &'a SearchQueryReq<'a>) -> Self {
        Self {
            workspace,
            req,
            resolved: HashMap::new(),
            contents: HashMap::new(),
        }
    }

    /// Trả `None` khi revision trong chỉ mục không còn là bản chính, hoặc Doc ngoài phạm vi và bộ lọc.
    pub fn resolve(&mut self, key: DocKey) -> Result<Option<&ResolvedDoc>, AppError> {
        Ok(match self.resolved.entry(key) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                entry.insert(resolve_doc(self.workspace, self.req, key.0, key.1)?)
            }
        }
        .as_ref())
    }

    /// Chữ hiện hành của một đoạn và số nút xuống dòng đầu đoạn. Khóa rỗng là tên.
    pub fn segment(
        &mut self,
        key: DocKey,
        segment_key: &str,
    ) -> Result<Option<(String, usize)>, AppError> {
        let Some(doc) = self.resolve(key)? else {
            return Ok(None);
        };
        if segment_key.is_empty() {
            return Ok(Some((doc.heading.clone(), 0)));
        }
        let content_key = doc.content_key.clone();
        if self.contents.len() >= self.req.limit.get() as usize
            && !self.contents.contains_key(&content_key)
        {
            self.contents.clear();
        }
        let content = match self.contents.entry(content_key) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let content = read_content(self.workspace, entry.key())?;
                entry.insert(content)
            }
        };
        Ok(read_segment(content, segment_key))
    }
}

fn resolve_doc(
    conn: &Connection,
    req: &SearchQueryReq<'_>,
    id: DocId,
    revision_id: Option<Uuid>,
) -> Result<Option<ResolvedDoc>, AppError> {
    let volume = match req.scope {
        SearchScope::Volume(_, id) => Some(id.to_bytes()),
        _ => None,
    };
    if let SearchScope::Doc(_, doc) = req.scope
        && doc != id
    {
        return Ok(None);
    }
    // Workspace có thể đã đổi bản chính khi Index còn giữ đoạn của revision cũ.
    let result = conn.prepare_cached(&format!(
        "SELECT d.title, v.title, ch.title, r.content_key,
                CASE WHEN d.doc_kind = 'prose' AND cd.role_code IN ('main', 'part', 'translation')
                     THEN cd.chapter_id END,
                (d.doc_kind = 'prose' AND cd.chapter_id IS NULL),
                {DOC_HEADING},
                CASE WHEN cd.role_code = 'translation' THEN d.language_tag END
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
           AND (?3 IS NULL OR v.volume_id = ?3) AND t.revision_id = ?4"
    ))?.query_row(
        params![
            id.to_bytes(),
            req.scope.context().to_bytes(),
            volume,
            revision_id.as_ref().map(Uuid::as_bytes)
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
                heading: row.get(6)?,
                translation_language: row.get(7)?,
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
