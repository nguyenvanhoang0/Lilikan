//! Tìm đối tượng của một mô-đun theo vài từ rời nhau. Đủ từ tính trên cả đối tượng: tên, thẻ và từng đoạn
//! của bài là các hàng riêng trong chỉ mục, nên lấy giao theo ID đối tượng chứ không dùng `AND` của FTS5.

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

use rusqlite::{Connection, OptionalExtension, Row, Statement, params};
use serde_json::Value;
use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{n1_vault::storage::Vault, n4_versions::read_content},
};

use super::{
    analyzer::{Analyzer, has_accents},
    doc::read_segment,
    index::vault_id,
    matches::Pattern,
    positions::match_range,
    projectors::SearchSegment,
    query::readable_index,
};

const DOC_KIND: &str = "doc";

/// Tách ô tìm thành các từ và các cụm trong `"…"`, bỏ từ trùng, giữ thứ tự gõ. Chỉ chữ và số thuộc về
/// từ, cùng luật với chỉ mục. Dấu nháy thiếu một bên là dấu câu thường. Rỗng khi ô không có chữ nào.
pub fn split_terms(query: &str) -> Vec<String> {
    let query: String = query.nfc().collect();
    let parts: Vec<_> = query.split('"').collect();
    let mut terms = Vec::new();
    for (at, part) in parts.iter().enumerate() {
        let words = part
            .split(|ch| !is_word_char(ch))
            .filter(|word| word.chars().any(is_token_char));
        // Phần lẻ nằm giữa hai dấu nháy; phần lẻ cuối cùng thì chưa có dấu đóng.
        if at % 2 == 1 && at + 1 < parts.len() {
            terms.push(words.collect::<Vec<_>>().join(" "));
        } else {
            terms.extend(words.map(str::to_owned));
        }
    }
    let mut seen = HashSet::new();
    terms.retain(|term| !term.is_empty() && seen.insert(term.to_lowercase()));
    terms
}

/// Dấu kết hợp đi liền chữ đứng trước, để một từ gõ ở dạng tách rời không bị cắt đôi.
fn is_word_char(ch: char) -> bool {
    is_token_char(ch)
        || matches!(
            get_general_category(ch),
            GeneralCategory::NonspacingMark | GeneralCategory::SpacingMark
        )
}

/// Loại ký tự mà bộ tách `unicode61` của FTS5 coi là chữ: L*, N* và Co.
fn is_token_char(ch: char) -> bool {
    use GeneralCategory as C;
    matches!(
        get_general_category(ch),
        C::UppercaseLetter
            | C::LowercaseLetter
            | C::TitlecaseLetter
            | C::ModifierLetter
            | C::OtherLetter
            | C::DecimalNumber
            | C::LetterNumber
            | C::OtherNumber
            | C::PrivateUse
    )
}

/// Một đối tượng của mô-đun với chữ hiện hành trong kho. Bộ chiếu của mô-đun ghi `segments` dưới
/// `source_id` bằng chính `id`, còn các bài ở `docs` do bộ chiếu Doc ghi.
pub struct SearchObject {
    pub id: Uuid,
    pub context_id: ContextId,
    /// Dấu nguồn mà bộ chiếu sẽ ghi cho `segments`.
    pub stamp: String,
    pub segments: Vec<SearchSegment>,
    pub docs: Vec<DocId>,
}

/// ID các đối tượng có đủ mọi từ của `query` ([`split_terms`]). Có dấu hay không xét theo cả ô.
///
/// Đọc cả khi mô-đun đang tắt, nên chỉ dành cho mô-đun tìm trong đối tượng của chính nó: `source_kind`
/// là loại nguồn của bộ chiếu mô-đun đó. Phạm vi là đúng danh sách `objects`. Hàng chỉ mục chưa kịp theo
/// kho thì bỏ, nên không ra theo chữ cũ. Lỗi đọc dùng mã của Vault.
pub fn search_objects(
    vault: &Vault,
    workspace: &Connection,
    query: &str,
    source_kind: &str,
    objects: &[SearchObject],
) -> Result<HashSet<Uuid>, AppError> {
    let terms = split_terms(query);
    let Some(id) = vault_id(workspace)?.filter(|_| !terms.is_empty() && !objects.is_empty()) else {
        return Ok(HashSet::new());
    };
    let docs = objects.iter().flat_map(|object| &object.docs).copied();
    let revisions = main_revisions(workspace, docs)?;
    let found = vault.read_index(|index| {
        let Some((meta, analyzer)) = readable_index(index, id)? else {
            return Ok(HashSet::new());
        };
        let reader = Rows {
            index,
            analyzer,
            generation: meta.generation,
        };
        let mut rows = reader.of_segments(source_kind, objects)?;
        rows.extend(reader.of_docs(objects, &revisions)?);
        let folded = !has_accents(query);
        for term in &terms {
            let pattern = Pattern::with_folding(term, analyzer, folded);
            let matched = reader.matching(&rows, &pattern.matching)?;
            rows.retain(|_, object| matched.contains(object));
            if rows.is_empty() {
                break;
            }
        }
        Ok(rows.into_values().collect())
    })?;
    Ok(found.unwrap_or_default())
}

/// Nơi của một hàng khớp trong đối tượng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectPlace<'a> {
    /// Khóa của một đoạn trong `SearchObject::segments`.
    Segment(&'a str),
    /// Một đoạn của bài.
    Doc(DocId),
}

/// Một hàng khớp ít nhất một từ của đối tượng.
pub struct ObjectRow<'a> {
    pub place: ObjectPlace<'a>,
    /// Số từ của ô tìm có trong hàng.
    pub terms: usize,
    /// Hàng có đủ mọi từ.
    pub complete: bool,
}

/// Chỗ khớp để hiện của một đối tượng có đủ mọi từ.
pub struct ObjectMatch {
    pub id: Uuid,
    /// Bài chứa chỗ khớp; rỗng khi khớp ở `SearchObject::segments`.
    pub doc: Option<DocId>,
    pub segment_key: String,
    /// Chữ hiện hành của cả đoạn.
    pub text: String,
    /// Chỗ khớp đầu tiên trong `text` của cả câu gõ, không có thì của từ hiếm nhất. UTF-16 [đầu, cuối).
    pub match_utf16: Range<usize>,
}

/// Như [`search_objects`], kèm một chỗ khớp của mỗi đối tượng: hàng có `rank` nhỏ nhất, cùng hạng thì
/// hàng vào chỉ mục trước.
///
/// Đi từ hàng khớp về đối tượng nên không tốn theo số bài của mô-đun: `load` nhận ID nguồn của loại
/// `source_kind` và ID các bài có hàng khớp từ hiếm nhất, trả những đối tượng thuộc phạm vi đang tìm cùng
/// mọi bài của chúng.
pub fn locate_objects<K: Ord>(
    vault: &Vault,
    workspace: &Connection,
    query: &str,
    source_kind: &str,
    load: impl FnOnce(&HashSet<Uuid>, &HashSet<Uuid>) -> Result<Vec<SearchObject>, AppError>,
    rank: impl Fn(&SearchObject, &ObjectRow<'_>) -> K,
) -> Result<Vec<ObjectMatch>, AppError> {
    let terms = split_terms(query);
    let Some(id) = vault_id(workspace)?.filter(|_| !terms.is_empty()) else {
        return Ok(Vec::new());
    };
    let found = vault.read_index(|index| {
        let Some((meta, analyzer)) = readable_index(index, id)? else {
            return Ok(Vec::new());
        };
        let reader = Rows {
            index,
            analyzer,
            generation: meta.generation,
        };
        let folded = !has_accents(query);
        let mut patterns = Vec::with_capacity(terms.len());
        for term in &terms {
            let pattern = Pattern::with_folding(term, analyzer, folded).matching;
            match reader.count(&pattern)? {
                0 => return Ok(Vec::new()),
                count => patterns.push((count, pattern)),
            }
        }
        // Từ hiếm đứng trước: chỉ nạp đối tượng có từ đó, và vùng tô rơi vào từ đó, nên «seo co tay» tô
        // «sẹo» chứ không tô chữ «Có» đầu câu.
        patterns.sort_by_key(|(count, _)| *count);
        let mut patterns = patterns.into_iter();
        let Some((_, pattern)) = patterns.next() else {
            return Ok(Vec::new());
        };
        let rows = reader.hits(&pattern, source_kind)?;
        let sources = |in_doc| -> HashSet<Uuid> {
            let rows = rows.iter().filter(|hit| hit.in_doc == in_doc);
            rows.map(|hit| hit.source).collect()
        };
        let objects = load(&sources(false), &sources(true))?;
        let mut hits = vec![TermHits { pattern, rows }];
        let size: usize = objects.iter().map(|object| 1 + object.docs.len()).sum();
        let mut own_rows = None;
        for (count, pattern) in patterns {
            // Từ có nhiều hàng hơn số hàng của các đối tượng còn lại thì chỉ dò trong các hàng đó.
            let rows = if count <= size as i64 {
                reader.hits(&pattern, source_kind)?
            } else {
                let own_rows = match &own_rows {
                    Some(rows) => rows,
                    None => own_rows.insert(reader.rows_of(source_kind, &objects)?),
                };
                let matched = reader.matching_rows(own_rows.keys().copied(), &pattern)?;
                let rows = matched.iter().filter_map(|id| own_rows.get(id));
                rows.copied().collect()
            };
            hits.push(TermHits { pattern, rows });
        }
        // Hàng có nguyên câu gõ thì tô cả câu.
        let phrase = Pattern::with_folding(&terms.join(" "), analyzer, folded).matching;
        reader.locate(workspace, &objects, &hits, &phrase, folded, rank)
    })?;
    Ok(found.unwrap_or_default())
}

/// Hàng khớp một từ, chưa biết còn đúng với kho hay không. Từ hay gặp có hàng trăm nghìn hàng của bản
/// thảo nên chỉ giữ phần đủ để tìm đối tượng.
#[derive(Clone, Copy)]
struct Hit {
    row_id: i64,
    source: Uuid,
    in_doc: bool,
}

struct TermHits {
    /// Cụm FTS5 của từ.
    pattern: String,
    rows: Vec<Hit>,
}

/// Hàng khớp của một đối tượng đang xét.
struct Candidate<'a> {
    hit: &'a Hit,
    /// Vị trí trong danh sách từ, từ hiếm đứng trước.
    terms: Vec<usize>,
    /// Chỉ đọc sẵn cho đoạn của mô-đun, vì hạng của nó tùy khóa đoạn.
    row: Option<SourceRow>,
}

impl Candidate<'_> {
    fn place(&self) -> ObjectPlace<'_> {
        match &self.row {
            Some(row) if !self.hit.in_doc => ObjectPlace::Segment(&row.segment_key),
            _ => ObjectPlace::Doc(DocId(self.hit.source)),
        }
    }
}

const MAIN_REVISIONS: &str = "
    SELECT h.doc_id, h.context_id, t.revision_id
    FROM json_each(?1) j CROSS JOIN doc_heads h ON h.doc_id = unhex(j.value)
    JOIN doc_version_tips t ON (t.context_id, t.doc_id, t.version_id) =
                               (h.context_id, h.doc_id, h.main_version_id)
    JOIN objects o ON o.object_id = h.doc_id
    WHERE o.lifecycle = 'active' AND o.presence = 'present'";

/// Bản chính hiện hành của các bài, trong từng ngữ cảnh.
fn main_revisions(
    workspace: &Connection,
    docs: impl Iterator<Item = DocId>,
) -> Result<HashMap<(DocId, ContextId), Uuid>, AppError> {
    let docs = hex_list(docs.map(|id| id.0));
    let mut statement = workspace.prepare_cached(MAIN_REVISIONS)?;
    let revisions = statement.query_map([docs], |row| {
        Ok((
            (
                DocId::from_bytes(row.get(0)?),
                ContextId::from_bytes(row.get(1)?),
            ),
            Uuid::from_bytes(row.get(2)?),
        ))
    })?;
    Ok(revisions.collect::<rusqlite::Result<_>>()?)
}

fn main_revision(
    workspace: &Connection,
    doc: DocId,
    context: ContextId,
) -> Result<Option<Uuid>, AppError> {
    Ok(main_revisions(workspace, std::iter::once(doc))?.remove(&(doc, context)))
}

/// Hàng chỉ mục còn đúng với kho, kèm đối tượng của nó.
type ObjectRows = HashMap<i64, Uuid>;

struct Rows<'a> {
    index: &'a Connection,
    analyzer: Analyzer,
    generation: i64,
}

impl Rows<'_> {
    /// Số hàng khớp trong cả chỉ mục, mọi thế hệ.
    fn count(&self, pattern: &str) -> Result<i64, AppError> {
        let mut statement = self.index.prepare_cached(
            "SELECT count(*) FROM search_postings WHERE search_postings MATCH ?1",
        )?;
        Ok(statement.query_row([pattern], |row| row.get(0))?)
    }

    /// Mọi hàng của các đối tượng, kể cả hàng không còn đúng với kho.
    fn rows_of(
        &self,
        source_kind: &str,
        objects: &[SearchObject],
    ) -> Result<HashMap<i64, Hit>, AppError> {
        let ids: Vec<_> = objects.iter().map(|object| object.id).collect();
        let docs = objects.iter().flat_map(|object| &object.docs);
        let docs: Vec<_> = docs.map(|id| id.0).collect();
        let mut rows = HashMap::new();
        for (kind, sources, in_doc) in [(source_kind, ids, false), (DOC_KIND, docs, true)] {
            self.visit(kind, sources.into_iter(), |source, row| {
                let hit = Hit {
                    row_id: row.id,
                    source,
                    in_doc,
                };
                rows.insert(row.id, hit);
                Ok(())
            })?;
        }
        Ok(rows)
    }

    fn hits(&self, pattern: &str, source_kind: &str) -> Result<Vec<Hit>, AppError> {
        let mut statement = self.index.prepare_cached(
            "SELECT s.fts_rowid, s.source_id, s.source_kind = ?4
             FROM search_postings p CROSS JOIN search_sources s ON s.fts_rowid = p.rowid
             WHERE search_postings MATCH ?1 AND s.generation = ?2 AND s.source_kind IN (?3, ?4)",
        )?;
        let hits = statement.query_map(
            params![pattern, self.generation, source_kind, DOC_KIND],
            |row| {
                Ok(Hit {
                    row_id: row.get(0)?,
                    source: Uuid::from_bytes(row.get(1)?),
                    in_doc: row.get(2)?,
                })
            },
        )?;
        Ok(hits.collect::<rusqlite::Result<_>>()?)
    }

    /// Giữ đối tượng có đủ mọi từ trên các hàng còn đúng với kho, kèm chữ ở hàng đứng đầu.
    /// `hits` xếp từ hiếm trước; `phrase` là cụm gồm mọi từ liền nhau.
    fn locate<K: Ord>(
        &self,
        workspace: &Connection,
        objects: &[SearchObject],
        hits: &[TermHits],
        phrase: &str,
        folded: bool,
        rank: impl Fn(&SearchObject, &ObjectRow<'_>) -> K,
    ) -> Result<Vec<ObjectMatch>, AppError> {
        let by_id: HashMap<_, _> = objects
            .iter()
            .enumerate()
            .map(|(at, o)| (o.id, at))
            .collect();
        let by_doc: HashMap<_, _> = objects
            .iter()
            .enumerate()
            .flat_map(|(at, object)| object.docs.iter().map(move |id| (id.0, at)))
            .collect();
        let owner = |hit: &Hit| {
            let owners = if hit.in_doc { &by_doc } else { &by_id };
            owners.get(&hit.source).copied()
        };
        // Lọc thô trước khi đọc từng hàng: đối tượng thiếu một từ thì bỏ ngay.
        let mut found = vec![0; objects.len()];
        for (index, term) in hits.iter().enumerate() {
            for at in term.rows.iter().filter_map(owner) {
                if found[at] == index {
                    found[at] += 1;
                }
            }
        }
        let mut rows: HashMap<i64, (usize, Candidate<'_>)> = HashMap::new();
        for (index, term) in hits.iter().enumerate() {
            for hit in &term.rows {
                let Some(at) = owner(hit).filter(|&at| found[at] == hits.len()) else {
                    continue;
                };
                let (_, candidate) = rows.entry(hit.row_id).or_insert_with(|| {
                    let candidate = Candidate {
                        hit,
                        terms: Vec::new(),
                        row: None,
                    };
                    (at, candidate)
                });
                candidate.terms.push(index);
            }
        }
        let mut by_object: Vec<Vec<Candidate<'_>>> = objects.iter().map(|_| Vec::new()).collect();
        for (at, mut candidate) in rows.into_values() {
            if !candidate.hit.in_doc {
                candidate.row = self.source_row(candidate.hit.row_id)?;
                if candidate.row.is_none() {
                    continue;
                }
            }
            by_object[at].push(candidate);
        }

        let mut reader = MatchReader::new(self, workspace, folded)?;
        let mut matches = Vec::new();
        for (object, mut candidates) in objects.iter().zip(by_object) {
            candidates.sort_by_cached_key(|candidate| {
                let row = ObjectRow {
                    place: candidate.place(),
                    terms: candidate.terms.len(),
                    complete: candidate.terms.len() == hits.len(),
                };
                (rank(object, &row), candidate.hit.row_id)
            });
            // Hàng đứng đầu thường đã có đủ mọi từ, nên không phải đối chiếu các hàng sau.
            let mut best = None;
            let mut missing: HashSet<_> = (0..hits.len()).collect();
            for candidate in candidates {
                if missing.is_empty() {
                    break;
                }
                let Some(row) = reader.current_row(object, &candidate)? else {
                    continue;
                };
                for term in &candidate.terms {
                    missing.remove(term);
                }
                best.get_or_insert((candidate, row));
            }
            let Some((candidate, row)) = best.filter(|_| missing.is_empty()) else {
                continue;
            };
            let rarest = &hits[candidate.terms[0]].pattern;
            // Ô tìm một từ thì từ đó đã là cả câu.
            let has_all = hits.len() > 1 && candidate.terms.len() == hits.len();
            let phrase = has_all.then_some(phrase);
            matches.extend(reader.read(object, &candidate, row, phrase, rarest)?);
        }
        Ok(matches)
    }

    fn source_row(&self, row_id: i64) -> Result<Option<SourceRow>, AppError> {
        let mut statement = self.index.prepare_cached(
            "SELECT fts_rowid, context_id, source_stamp, segment_key FROM search_sources
             WHERE fts_rowid = ?1 AND context_id IS NOT NULL",
        )?;
        Ok(statement.query_row([row_id], SourceRow::read).optional()?)
    }

    fn of_docs(
        &self,
        objects: &[SearchObject],
        revisions: &HashMap<(DocId, ContextId), Uuid>,
    ) -> Result<ObjectRows, AppError> {
        let owners: HashMap<_, _> = objects
            .iter()
            .flat_map(|object| object.docs.iter().map(move |id| (id.0, object)))
            .collect();
        let mut rows = ObjectRows::new();
        self.visit(DOC_KIND, owners.keys().copied(), |source, row| {
            let Some(object) = owners
                .get(&source)
                .filter(|o| o.context_id == row.context_id)
            else {
                return Ok(());
            };
            let current = revisions.get(&(DocId(source), object.context_id));
            // Dấu nguồn của Doc là chính revision đã chiếu.
            if current.is_some_and(|revision| revision.to_string() == row.stamp) {
                rows.insert(row.id, object.id);
            }
            Ok(())
        })?;
        Ok(rows)
    }

    fn of_segments(&self, kind: &str, objects: &[SearchObject]) -> Result<ObjectRows, AppError> {
        let owners: HashMap<_, _> = objects.iter().map(|object| (object.id, object)).collect();
        let mut rows = ObjectRows::new();
        self.visit(kind, owners.keys().copied(), |source, row| {
            let Some(object) = owners
                .get(&source)
                .filter(|o| o.context_id == row.context_id)
            else {
                return Ok(());
            };
            // Một đoạn đổi thì dấu của cả nguồn đổi; đoạn còn nguyên chữ vẫn dùng được.
            if row.stamp == object.stamp || self.is_unchanged(&row, &object.segments)? {
                rows.insert(row.id, object.id);
            }
            Ok(())
        })?;
        Ok(rows)
    }

    fn visit(
        &self,
        kind: &str,
        sources: impl Iterator<Item = Uuid>,
        mut accept: impl FnMut(Uuid, SourceRow) -> Result<(), AppError>,
    ) -> Result<(), AppError> {
        let mut statement = self.index.prepare(
            "SELECT s.fts_rowid, s.context_id, s.source_stamp, s.segment_key, s.source_id
             FROM json_each(?1) j CROSS JOIN search_sources s
               ON s.source_kind = ?2 AND s.source_id = unhex(j.value)
             WHERE s.generation = ?3 AND s.context_id IS NOT NULL",
        )?;
        let mut rows = statement.query(params![hex_list(sources), kind, self.generation])?;
        while let Some(row) = rows.next()? {
            accept(Uuid::from_bytes(row.get(4)?), SourceRow::read(row)?)?;
        }
        Ok(())
    }

    fn is_unchanged(&self, row: &SourceRow, segments: &[SearchSegment]) -> Result<bool, AppError> {
        let Some(segment) = segments.iter().find(|s| s.key == row.segment_key) else {
            return Ok(false);
        };
        let mut statement = self
            .index
            .prepare_cached("SELECT body FROM search_postings WHERE rowid = ?1")?;
        let key: Option<String> = statement.query_row([row.id], |r| r.get(0)).optional()?;
        Ok(key.is_some_and(|key| key == self.analyzer.accented(&segment.text)))
    }

    /// Đối tượng có ít nhất một hàng khớp cụm FTS5.
    fn matching(&self, rows: &ObjectRows, pattern: &str) -> Result<HashSet<Uuid>, AppError> {
        let matched = self.matching_rows(rows.keys().copied(), pattern)?;
        let objects = matched.iter().filter_map(|id| rows.get(id));
        Ok(objects.copied().collect())
    }

    /// Các hàng khớp cụm FTS5. Lọc theo danh sách hàng ngay trong câu dò, không nối sang
    /// `search_sources`: từ hay gặp có hàng trăm nghìn hàng của bản thảo phải bỏ qua thật rẻ.
    fn matching_rows(
        &self,
        rows: impl Iterator<Item = i64>,
        pattern: &str,
    ) -> Result<Vec<i64>, AppError> {
        let rows: Vec<_> = rows.collect();
        let (Some(&first), Some(&last)) = (rows.iter().min(), rows.iter().max()) else {
            return Ok(Vec::new());
        };
        let list = Value::from(rows).to_string();
        let mut statement = self.index.prepare_cached(
            "SELECT rowid FROM search_postings
             WHERE search_postings MATCH ?1 AND rowid BETWEEN ?2 AND ?3
               AND +rowid IN (SELECT value FROM json_each(?4))",
        )?;
        let matched = statement.query_map(params![pattern, first, last, list], |row| row.get(0))?;
        Ok(matched.collect::<rusqlite::Result<_>>()?)
    }
}

/// Đối chiếu hàng khớp với kho và đọc chữ của nó, từng hàng một.
struct MatchReader<'a> {
    rows: &'a Rows<'a>,
    workspace: &'a Connection,
    folded: bool,
    highlight: Statement<'a>,
    in_phrase: Statement<'a>,
}

impl<'a> MatchReader<'a> {
    fn new(rows: &'a Rows<'a>, workspace: &'a Connection, folded: bool) -> Result<Self, AppError> {
        Ok(Self {
            rows,
            workspace,
            folded,
            highlight: rows.index.prepare(
                "SELECT highlight(search_postings, ?3, ?4, ?4) FROM search_postings
                 WHERE search_postings MATCH ?1 AND rowid = ?2",
            )?,
            in_phrase: rows.index.prepare(
                "SELECT 1 FROM search_postings WHERE search_postings MATCH ?1 AND rowid = ?2",
            )?,
        })
    }

    /// Hàng chỉ mục khi nó còn đúng với kho.
    fn current_row(
        &self,
        object: &SearchObject,
        candidate: &Candidate<'_>,
    ) -> Result<Option<SourceRow>, AppError> {
        let row = match &candidate.row {
            Some(row) => Some(row.clone()),
            None => self.rows.source_row(candidate.hit.row_id)?,
        };
        let Some(row) = row.filter(|row| row.context_id == object.context_id) else {
            return Ok(None);
        };
        let is_current = match candidate.place() {
            ObjectPlace::Doc(doc) => main_revision(self.workspace, doc, object.context_id)?
                .is_some_and(|revision| revision.to_string() == row.stamp),
            ObjectPlace::Segment(_) => {
                row.stamp == object.stamp || self.rows.is_unchanged(&row, &object.segments)?
            }
        };
        Ok(is_current.then_some(row))
    }

    /// Tô cả `phrase` khi hàng có nguyên câu gõ, không thì tô `rarest`.
    fn read(
        &mut self,
        object: &SearchObject,
        candidate: &Candidate<'_>,
        row: SourceRow,
        phrase: Option<&str>,
        rarest: &str,
    ) -> Result<Option<ObjectMatch>, AppError> {
        let (doc, text) = match candidate.place() {
            ObjectPlace::Doc(doc) => (Some(doc), read_doc_text(self.workspace, &row)?),
            ObjectPlace::Segment(key) => {
                let segment = object.segments.iter().find(|segment| segment.key == key);
                (None, segment.map(|segment| segment.text.clone()))
            }
        };
        let Some(text) = text else {
            return Ok(None);
        };
        let marked = match phrase {
            Some(phrase) if self.in_phrase.exists(params![phrase, row.id])? => phrase,
            _ => rarest,
        };
        let match_utf16 = match_range(
            &mut self.highlight,
            marked,
            row.id,
            &self.rows.analyzer.key(&text, self.folded),
            &text,
            self.folded,
        )?;
        Ok(Some(ObjectMatch {
            id: object.id,
            doc,
            segment_key: row.segment_key,
            text,
            match_utf16,
        }))
    }
}

#[derive(Clone)]
struct SourceRow {
    id: i64,
    context_id: ContextId,
    stamp: String,
    segment_key: String,
}

impl SourceRow {
    /// Bốn cột đầu của câu đọc theo thứ tự trường.
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            context_id: ContextId::from_bytes(row.get(1)?),
            stamp: row.get(2)?,
            segment_key: row.get(3)?,
        })
    }
}

/// Chữ của một đoạn trong đúng revision mà hàng chỉ mục đã chiếu.
fn read_doc_text(workspace: &Connection, row: &SourceRow) -> Result<Option<String>, AppError> {
    let Ok(revision) = Uuid::parse_str(&row.stamp) else {
        return Ok(None);
    };
    let content_key: String = workspace
        .prepare_cached("SELECT content_key FROM doc_revisions WHERE revision_id = ?1")?
        .query_row([revision.as_bytes()], |r| r.get(0))?;
    let content = read_content(workspace, &content_key)?;
    Ok(read_segment(&content, &row.segment_key).map(|(text, _)| text))
}

fn hex_list(ids: impl Iterator<Item = Uuid>) -> String {
    Value::from(ids.map(|id| id.simple().to_string()).collect::<Vec<_>>()).to_string()
}

#[cfg(test)]
mod tests {
    use super::split_terms;

    // Nghiệm thu P-G02 ca 3, 5: cụm trong dấu nháy, dấu nháy lẻ, từ trùng, dấu câu và chữ gõ tách rời.
    #[test]
    fn splits_words_and_quoted_phrases() {
        let cases: [(&str, &[&str]); 9] = [
            ("  thư, ông–Sáu! ", &["thư", "ông", "Sáu"]),
            ("\"mái  chèo\" thư", &["mái chèo", "thư"]),
            ("ông \"lá thư", &["ông", "lá", "thư"]),
            ("\"a b\" \"c", &["a b", "c"]),
            ("Thư thư THƯ \"thư\"", &["Thư"]),
            ("o\u{302}ng", &["ông"]),
            ("3.5 số_12", &["3", "5", "số", "12"]),
            ("\u{301} \"\" ...", &[]),
            ("", &[]),
        ];
        for (query, expected) in cases {
            assert_eq!(split_terms(query), expected, "{query}");
        }
    }
}
