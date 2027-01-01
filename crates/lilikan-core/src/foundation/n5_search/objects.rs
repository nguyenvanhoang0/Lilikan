//! Tìm đối tượng của một mô-đun theo vài từ rời nhau. Đủ từ tính trên cả đối tượng: tên, thẻ và từng đoạn
//! của bài là các hàng riêng trong chỉ mục, nên lấy giao theo ID đối tượng chứ không dùng `AND` của FTS5.

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n1_vault::storage::Vault,
};

use super::{
    analyzer::{Analyzer, has_accents},
    index::vault_id,
    matches::Pattern,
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

/// Chỗ khớp các từ của một ô tìm trên chữ gốc, cùng cách tách từ và quy dấu với chỉ mục. Dùng để cắt và tô
/// mẩu chữ của đối tượng đã tìm ra, không dùng để quyết định đối tượng nào khớp.
pub struct TermMatcher {
    folded: bool,
    terms: Vec<Vec<String>>,
}

impl TermMatcher {
    pub fn new(query: &str) -> Self {
        let folded = !has_accents(query);
        let terms = split_terms(query)
            .iter()
            .map(|term| words(term).map(|(_, word)| key(word, folded)).collect())
            .collect();
        Self { folded, terms }
    }

    /// Số từ khác nhau của ô tìm.
    pub fn terms(&self) -> usize {
        self.terms.len()
    }

    /// Các chỗ khớp, theo thứ tự trong `text`: từ thứ mấy của ô tìm và vị trí byte. Các chỗ có thể chồng nhau.
    pub fn find(&self, text: &str) -> Vec<(usize, Range<usize>)> {
        let words: Vec<_> = words(text)
            .map(|(start, word)| (start..start + word.len(), key(word, self.folded)))
            .collect();
        let mut found = Vec::new();
        for start in 0..words.len() {
            for (index, term) in self.terms.iter().enumerate() {
                let Some(place) = words.get(start..start + term.len()) else {
                    continue;
                };
                if let (Some(first), Some(last)) = (place.first(), place.last())
                    && place.iter().map(|(_, word)| word).eq(term)
                {
                    found.push((index, first.0.start..last.0.end));
                }
            }
        }
        found
    }
}

/// Các từ kèm vị trí byte trên chính `text`.
fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split(|ch| !is_word_char(ch))
        .map(|word| (word.as_ptr() as usize - text.as_ptr() as usize, word))
        .filter(|(_, word)| word.chars().any(is_token_char))
}

fn key(word: &str, folded: bool) -> String {
    Analyzer::CURRENT.key(word, folded).to_lowercase()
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
    read_matches(
        vault,
        workspace,
        query,
        source_kind,
        objects,
        |_, rows, _| Ok(rows.into_values().collect()),
    )
}

/// Một đoạn khớp ít nhất một từ, của đối tượng đã đủ mọi từ.
pub struct ObjectHit {
    /// Chính đối tượng, hoặc một bài trong `docs` của nó.
    pub source_id: Uuid,
    /// Bản chính đã khớp, chỉ có khi nguồn là một bài.
    pub revision_id: Option<Uuid>,
    pub segment_key: String,
    /// Số từ khác nhau khớp ở đoạn này.
    pub terms: usize,
}

/// Như [`search_objects`], kèm các đoạn khớp của từng đối tượng để nơi gọi chọn mẩu chữ hiện ra.
pub fn search_object_hits(
    vault: &Vault,
    workspace: &Connection,
    query: &str,
    source_kind: &str,
    objects: &[SearchObject],
) -> Result<HashMap<Uuid, Vec<ObjectHit>>, AppError> {
    read_matches(
        vault,
        workspace,
        query,
        source_kind,
        objects,
        |index, rows, terms| {
            let mut statement = index.prepare(
                "SELECT source_id, source_revision_id, segment_key FROM search_sources
                 WHERE fts_rowid = ?1",
            )?;
            let mut hits: HashMap<_, Vec<_>> = HashMap::new();
            for (row_id, terms) in terms {
                let Some(object) = rows.get(&row_id) else {
                    continue;
                };
                let hit = statement.query_row([row_id], |row| {
                    Ok(ObjectHit {
                        source_id: Uuid::from_bytes(row.get(0)?),
                        revision_id: row.get::<_, Option<_>>(1)?.map(Uuid::from_bytes),
                        segment_key: row.get(2)?,
                        terms,
                    })
                })?;
                hits.entry(*object).or_default().push(hit);
            }
            Ok(hits)
        },
    )
}

/// Các nguồn có từ hiếm nhất của `query`: bài, và đối tượng của `source_kind`. Đối tượng đủ mọi từ luôn
/// có ít nhất một nguồn ở đây, nên mô-đun có nhiều đối tượng chỉ phải đọc các đối tượng này từ kho rồi
/// mới gọi [`search_object_hits`]. Chưa đối chiếu với kho, và đọc cả khi mô-đun đang tắt.
pub fn candidate_sources(
    vault: &Vault,
    workspace: &Connection,
    query: &str,
    source_kind: &str,
) -> Result<HashSet<Uuid>, AppError> {
    let terms = split_terms(query);
    let Some(id) = vault_id(workspace)?.filter(|_| !terms.is_empty()) else {
        return Ok(HashSet::new());
    };
    let found = vault.read_index(|index| {
        let Some((meta, analyzer)) = readable_index(index, id)? else {
            return Ok(HashSet::new());
        };
        let folded = !has_accents(query);
        // Chỉ đếm tới mức ít nhất đã thấy, nên từ hay gặp không tốn công đếm hết.
        let mut count = index.prepare(
            "SELECT count(*) FROM (
               SELECT 1 FROM search_postings WHERE search_postings MATCH ?1 LIMIT ?2)",
        )?;
        let mut rarest = (i64::MAX, String::new());
        for term in &terms {
            let pattern = Pattern::with_folding(term, analyzer, folded).matching;
            let rows = count.query_row(params![pattern, rarest.0], |row| row.get(0))?;
            if rows < rarest.0 {
                rarest = (rows, pattern);
            }
        }
        let mut sources = index.prepare(
            "SELECT DISTINCT s.source_id
             FROM search_postings p JOIN search_sources s ON s.fts_rowid = p.rowid
             WHERE search_postings MATCH ?1 AND s.source_kind IN (?2, ?3) AND s.generation = ?4",
        )?;
        let sources = sources.query_map(
            params![rarest.1, source_kind, DOC_KIND, meta.generation],
            |row| row.get(0).map(Uuid::from_bytes),
        )?;
        Ok(sources.collect::<rusqlite::Result<_>>()?)
    })?;
    Ok(found.unwrap_or_default())
}

/// Hàng của các đối tượng đủ mọi từ, và số từ khớp ở từng hàng có khớp.
fn read_matches<T: Default>(
    vault: &Vault,
    workspace: &Connection,
    query: &str,
    source_kind: &str,
    objects: &[SearchObject],
    collect: impl FnOnce(&Connection, ObjectRows, HashMap<i64, usize>) -> Result<T, AppError>,
) -> Result<T, AppError> {
    let terms = split_terms(query);
    let Some(id) = vault_id(workspace)?.filter(|_| !terms.is_empty() && !objects.is_empty()) else {
        return Ok(T::default());
    };
    let revisions = main_revisions(workspace, objects)?;
    let found = vault.read_index(|index| {
        let Some((meta, analyzer)) = readable_index(index, id)? else {
            return Ok(T::default());
        };
        let reader = Rows {
            index,
            analyzer,
            generation: meta.generation,
        };
        let mut rows = reader.of_segments(source_kind, objects)?;
        rows.extend(reader.of_docs(objects, &revisions)?);
        let folded = !has_accents(query);
        let mut matches = HashMap::new();
        for term in &terms {
            let pattern = Pattern::with_folding(term, analyzer, folded);
            let mut matched = HashSet::new();
            for row_id in reader.matching(&rows, &pattern.matching)? {
                matched.extend(rows.get(&row_id).copied());
                *matches.entry(row_id).or_default() += 1;
            }
            rows.retain(|_, object| matched.contains(object));
            if rows.is_empty() {
                break;
            }
        }
        collect(index, rows, matches)
    })?;
    Ok(found.unwrap_or_default())
}

/// Bản chính hiện hành của các bài, trong đúng ngữ cảnh của đối tượng.
fn main_revisions(
    workspace: &Connection,
    objects: &[SearchObject],
) -> Result<HashMap<(DocId, ContextId), Uuid>, AppError> {
    let docs = hex_list(
        objects
            .iter()
            .flat_map(|object| &object.docs)
            .map(|id| id.0),
    );
    let mut statement = workspace.prepare(
        "SELECT h.doc_id, h.context_id, t.revision_id
         FROM json_each(?1) j CROSS JOIN doc_heads h ON h.doc_id = unhex(j.value)
         JOIN doc_version_tips t ON (t.context_id, t.doc_id, t.version_id) =
                                    (h.context_id, h.doc_id, h.main_version_id)
         JOIN objects o ON o.object_id = h.doc_id
         WHERE o.lifecycle = 'active' AND o.presence = 'present'",
    )?;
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

/// Hàng chỉ mục còn đúng với kho, kèm đối tượng của nó.
type ObjectRows = HashMap<i64, Uuid>;

struct Rows<'a> {
    index: &'a Connection,
    analyzer: Analyzer,
    generation: i64,
}

impl Rows<'_> {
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
            "SELECT s.source_id, s.fts_rowid, s.context_id, s.source_stamp, s.segment_key
             FROM json_each(?1) j CROSS JOIN search_sources s
               ON s.source_kind = ?2 AND s.source_id = unhex(j.value)
             WHERE s.generation = ?3 AND s.context_id IS NOT NULL",
        )?;
        let mut rows = statement.query(params![hex_list(sources), kind, self.generation])?;
        while let Some(row) = rows.next()? {
            let source = Uuid::from_bytes(row.get(0)?);
            let row = SourceRow {
                id: row.get(1)?,
                context_id: ContextId::from_bytes(row.get(2)?),
                stamp: row.get(3)?,
                segment_key: row.get(4)?,
            };
            accept(source, row)?;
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

    /// Các hàng khớp cụm FTS5. Lọc theo danh sách hàng ngay trong câu dò, không nối
    /// sang `search_sources`: từ hay gặp có hàng trăm nghìn hàng của bản thảo phải bỏ qua thật rẻ.
    fn matching(&self, rows: &ObjectRows, pattern: &str) -> Result<Vec<i64>, AppError> {
        let (Some(first), Some(last)) = (rows.keys().min(), rows.keys().max()) else {
            return Ok(Vec::new());
        };
        let list = Value::from(rows.keys().copied().collect::<Vec<_>>()).to_string();
        let mut statement = self.index.prepare_cached(
            "SELECT rowid FROM search_postings
             WHERE search_postings MATCH ?1 AND rowid BETWEEN ?2 AND ?3
               AND +rowid IN (SELECT value FROM json_each(?4))",
        )?;
        let matched = statement.query_map(params![pattern, first, last, list], |row| row.get(0))?;
        Ok(matched.collect::<rusqlite::Result<_>>()?)
    }
}

struct SourceRow {
    id: i64,
    context_id: ContextId,
    stamp: String,
    segment_key: String,
}

fn hex_list(ids: impl Iterator<Item = Uuid>) -> String {
    Value::from(ids.map(|id| id.simple().to_string()).collect::<Vec<_>>()).to_string()
}

#[cfg(test)]
mod tests {
    use super::{TermMatcher, split_terms};

    // Nghiệm thu P-K19 ca 1, 1b: mẩu chữ tô đúng từ trên chữ gốc, kể cả chữ gõ tách rời.
    #[test]
    fn finds_terms_on_the_original_text() {
        let found = |query: &str, text: &str| -> Vec<String> {
            TermMatcher::new(query)
                .find(text)
                .into_iter()
                .map(|(term, place)| format!("{term}:{}", &text[place]))
                .collect()
        };
        let text = "Bị sẹo ở CỔ tay, tay trái.";
        let all = ["0:sẹo", "1:CỔ", "2:tay", "2:tay"];
        assert_eq!(found("sẹo cổ tay", text), all);
        assert_eq!(found("seo co tay", text), all);
        assert_eq!(found("\"cổ tay\"", text), ["0:CỔ tay"]);
        assert!(found("sẹo co", text).iter().eq(["0:sẹo"]));
        assert_eq!(found("hòa", "Hoà về"), ["0:Hoà"]);
        assert_eq!(found("ông", "o\u{302}ng lái"), ["0:o\u{302}ng"]);
        assert!(found("", text).is_empty());
    }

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
