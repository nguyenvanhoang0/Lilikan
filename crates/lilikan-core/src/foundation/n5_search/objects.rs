//! Tìm đối tượng của một mô-đun theo vài từ rời nhau. Đủ từ tính trên cả đối tượng: tên, thẻ và từng đoạn
//! của bài là các hàng riêng trong chỉ mục, nên lấy giao theo ID đối tượng chứ không dùng `AND` của FTS5.

use std::collections::{HashMap, HashSet};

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

pub(super) const DOC_KIND: &str = "doc";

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
pub(super) fn is_word_char(ch: char) -> bool {
    is_token_char(ch)
        || matches!(
            get_general_category(ch),
            GeneralCategory::NonspacingMark | GeneralCategory::SpacingMark
        )
}

/// Loại ký tự mà bộ tách `unicode61` của FTS5 coi là chữ: L*, N* và Co.
pub(super) fn is_token_char(ch: char) -> bool {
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
    let docs = objects
        .iter()
        .flat_map(|object| object.docs.iter().copied());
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

/// Bản chính hiện hành của các bài, theo từng ngữ cảnh.
pub(super) fn main_revisions(
    workspace: &Connection,
    docs: impl Iterator<Item = DocId>,
) -> Result<HashMap<(DocId, ContextId), Uuid>, AppError> {
    let docs = hex_list(docs.map(|id| id.0));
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

pub(super) struct Rows<'a> {
    pub index: &'a Connection,
    pub analyzer: Analyzer,
    pub generation: i64,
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

    pub(super) fn visit(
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

    pub(super) fn is_unchanged(
        &self,
        row: &SourceRow,
        segments: &[SearchSegment],
    ) -> Result<bool, AppError> {
        let Some(segment) = segments.iter().find(|s| s.key == row.segment_key) else {
            return Ok(false);
        };
        let mut statement = self
            .index
            .prepare_cached("SELECT body FROM search_postings WHERE rowid = ?1")?;
        let key: Option<String> = statement.query_row([row.id], |r| r.get(0)).optional()?;
        Ok(key.is_some_and(|key| key == self.analyzer.accented(&segment.text)))
    }

    /// Đối tượng có ít nhất một hàng khớp cụm FTS5. Lọc theo danh sách hàng ngay trong câu dò, không nối
    /// sang `search_sources`: từ hay gặp có hàng trăm nghìn hàng của bản thảo phải bỏ qua thật rẻ.
    fn matching(&self, rows: &ObjectRows, pattern: &str) -> Result<HashSet<Uuid>, AppError> {
        let ids: Vec<_> = rows.keys().copied().collect();
        let matched = self.matching_rows(&ids, pattern)?;
        Ok(matched
            .iter()
            .filter_map(|id| rows.get(id))
            .copied()
            .collect())
    }

    /// Các hàng của `rows` khớp cụm FTS5.
    pub(super) fn matching_rows(&self, rows: &[i64], pattern: &str) -> Result<Vec<i64>, AppError> {
        let (Some(first), Some(last)) = (rows.iter().min(), rows.iter().max()) else {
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

pub(super) struct SourceRow {
    pub id: i64,
    pub context_id: ContextId,
    pub stamp: String,
    pub segment_key: String,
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
