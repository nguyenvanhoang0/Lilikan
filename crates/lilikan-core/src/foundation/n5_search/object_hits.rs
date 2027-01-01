//! Chỗ khớp của đối tượng mô-đun: chọn cho mỗi đối tượng đủ mọi từ một đoạn để hiện, và tìm lại các từ trên
//! chữ gốc. Cùng luật khớp với [`search_objects`](super::search_objects), nhưng chỉ đối chiếu với kho những
//! hàng cần tới, vì mô-đun có thể có hàng chục nghìn bài (phiếu P-K19).

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

use rusqlite::{Connection, params};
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
    objects::{
        DOC_KIND, Rows, SearchObject, SourceRow, is_token_char, is_word_char, main_revisions,
        split_terms,
    },
    query::readable_index,
};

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
             FROM search_postings p CROSS JOIN search_sources s ON s.fts_rowid = p.rowid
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

/// Một đoạn khớp ít nhất một từ.
#[derive(Clone)]
pub struct ObjectHit {
    /// Chính đối tượng, hoặc một bài trong `docs` của nó.
    pub source_id: Uuid,
    /// Bản chính đã khớp, chỉ có khi nguồn là một bài.
    pub revision_id: Option<Uuid>,
    pub segment_key: String,
    /// Số từ khác nhau khớp ở đoạn này.
    pub terms: usize,
}

/// Các đối tượng có đủ mọi từ của `query`, mỗi đối tượng kèm đoạn khớp có `rank` lớn nhất. Hàng chỉ mục
/// không còn đúng với kho thì coi như không có. Lỗi đọc dùng mã của Vault.
pub fn search_object_hits<R: Ord>(
    vault: &Vault,
    workspace: &Connection,
    query: &str,
    source_kind: &str,
    objects: &[SearchObject],
    rank: impl Fn(&SearchObject, &ObjectHit) -> R,
) -> Result<HashMap<Uuid, ObjectHit>, AppError> {
    let terms = split_terms(query);
    let Some(id) = vault_id(workspace)?.filter(|_| !terms.is_empty() && !objects.is_empty()) else {
        return Ok(HashMap::new());
    };
    let found = vault.read_index(|index| {
        let Some((meta, analyzer)) = readable_index(index, id)? else {
            return Ok(HashMap::new());
        };
        let reader = Rows {
            index,
            analyzer,
            generation: meta.generation,
        };
        let folded = !has_accents(query);
        let patterns: Vec<_> = terms
            .iter()
            .map(|term| Pattern::with_folding(term, analyzer, folded).matching)
            .collect();
        let mut matched = matched_rows(&reader, source_kind, objects, &patterns)?;
        for (object, rows) in &mut matched {
            rows.sort_by_cached_key(|row| std::cmp::Reverse(rank(object, &row.hit())));
        }
        // Đối chiếu trước những hàng đủ để kết luận: với mỗi từ, hàng đứng đầu có từ đó. Chỉ đối tượng có
        // hàng đã cũ mới phải đối chiếu hết, nên chỉ mục đã bắt kịp thì mỗi từ tốn một bài.
        let mut hits = HashMap::new();
        let mut stale = Vec::new();
        let leading: Vec<_> = matched
            .iter()
            .map(|(object, rows)| (*object, leading_rows(rows, patterns.len())))
            .collect();
        for ((object, rows), checked) in matched.iter().zip(check(&reader, workspace, &leading)?) {
            match rows.first() {
                Some(first) if checked.iter().all(|valid| *valid) => {
                    hits.insert(object.id, first.hit());
                }
                _ => stale.push((*object, rows.iter().collect::<Vec<_>>())),
            }
        }
        for ((object, rows), checked) in stale.iter().zip(check(&reader, workspace, &stale)?) {
            let valid: Vec<_> = rows
                .iter()
                .zip(checked)
                .filter(|(_, valid)| *valid)
                .map(|(row, _)| *row)
                .collect();
            let covered: HashSet<_> = valid.iter().flat_map(|row| &row.terms).collect();
            if let Some(first) = valid.first().filter(|_| covered.len() == patterns.len()) {
                hits.insert(object.id, first.hit());
            }
        }
        Ok(hits)
    })?;
    Ok(found.unwrap_or_default())
}

/// Hàng chỉ mục khớp, chưa đối chiếu với kho.
struct MatchedRow {
    row: SourceRow,
    source_id: Uuid,
    is_doc: bool,
    /// Thứ tự các từ khớp ở hàng này.
    terms: Vec<usize>,
}

impl MatchedRow {
    fn hit(&self) -> ObjectHit {
        ObjectHit {
            source_id: self.source_id,
            // Dấu nguồn của Doc là chính revision đã chiếu.
            revision_id: self
                .is_doc
                .then(|| Uuid::parse_str(&self.row.stamp).ok())
                .flatten(),
            segment_key: self.row.segment_key.clone(),
            terms: self.terms.len(),
        }
    }
}

/// Các hàng khớp của từng đối tượng mà chỉ mục cho là đủ mọi từ.
fn matched_rows<'a>(
    reader: &Rows<'_>,
    source_kind: &str,
    objects: &'a [SearchObject],
    patterns: &[String],
) -> Result<Vec<(&'a SearchObject, Vec<MatchedRow>)>, AppError> {
    let mut rows = HashMap::new();
    for (kind, is_doc) in [(source_kind, false), (DOC_KIND, true)] {
        let owners: HashMap<Uuid, usize> = objects
            .iter()
            .enumerate()
            .flat_map(|(at, object)| {
                let docs = object.docs.iter().filter(|_| is_doc).map(|id| id.0);
                let own = (!is_doc).then_some(object.id);
                docs.chain(own).map(move |source| (source, at))
            })
            .collect();
        reader.visit(kind, owners.keys().copied(), |source_id, row| {
            if let Some(&at) = owners.get(&source_id)
                && objects[at].context_id == row.context_id
            {
                let matched = MatchedRow {
                    source_id,
                    is_doc,
                    terms: Vec::new(),
                    row,
                };
                rows.insert(matched.row.id, (at, matched));
            }
            Ok(())
        })?;
    }
    for (term, pattern) in patterns.iter().enumerate() {
        let ids: Vec<_> = rows.keys().copied().collect();
        let mut complete = HashSet::new();
        for id in reader.matching_rows(&ids, pattern)? {
            if let Some((at, row)) = rows.get_mut(&id) {
                row.terms.push(term);
                complete.insert(*at);
            }
        }
        rows.retain(|_, (at, _)| complete.contains(at));
    }
    let mut matched: HashMap<usize, Vec<MatchedRow>> = HashMap::new();
    for (at, row) in rows.into_values() {
        if !row.terms.is_empty() {
            matched.entry(at).or_default().push(row);
        }
    }
    Ok(matched
        .into_iter()
        .map(|(at, mut rows)| {
            // Cùng hạng thì đoạn được chiếu trước đứng trước.
            rows.sort_unstable_by_key(|row| row.row.id);
            (&objects[at], rows)
        })
        .collect())
}

fn leading_rows(rows: &[MatchedRow], terms: usize) -> Vec<&MatchedRow> {
    let mut seen = HashSet::<usize>::new();
    let mut leading = Vec::new();
    for row in rows {
        if seen.len() == terms {
            break;
        }
        let before = seen.len();
        seen.extend(&row.terms);
        if seen.len() > before {
            leading.push(row);
        }
    }
    leading
}

/// Hàng nào còn đúng với kho, theo đúng thứ tự đưa vào.
fn check(
    reader: &Rows<'_>,
    workspace: &Connection,
    rows: &[(&SearchObject, Vec<&MatchedRow>)],
) -> Result<Vec<Vec<bool>>, AppError> {
    let docs: HashSet<_> = rows
        .iter()
        .flat_map(|(_, rows)| rows)
        .filter(|row| row.is_doc)
        .map(|row| DocId(row.source_id))
        .collect();
    let revisions: HashMap<(DocId, ContextId), Uuid> = if docs.is_empty() {
        HashMap::new()
    } else {
        main_revisions(workspace, docs.into_iter())?
    };
    rows.iter()
        .map(|(object, rows)| {
            rows.iter()
                .map(|matched| {
                    let MatchedRow { row, source_id, .. } = matched;
                    if matched.is_doc {
                        let current = revisions.get(&(DocId(*source_id), object.context_id));
                        return Ok(current.is_some_and(|id| id.to_string() == row.stamp));
                    }
                    Ok(row.stamp == object.stamp || reader.is_unchanged(row, &object.segments)?)
                })
                .collect()
        })
        .collect()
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

#[cfg(test)]
mod tests {
    use super::TermMatcher;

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
}
