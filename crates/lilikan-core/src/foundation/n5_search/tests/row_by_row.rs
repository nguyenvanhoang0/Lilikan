//! Cách tìm trước P-C35: đối chiếu từng hàng khớp, đọc lại bản văn khi cần. Chép nguyên làm chuẩn so
//! kết quả, thứ tự và số đếm; không dùng ngoài bộ thử. P-G16 đổi chữ của dòng khớp tên, thứ tự xếp và
//! khóa có dấu; phần còn lại giữ nguyên.

use std::collections::{HashMap, HashSet, hash_map::Entry};

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::{
        error::AppError,
        id::{ChapterId, DocId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n4_versions::read_content,
        n6_framework::configuration::{CfgScopeGetReq, ModuleLevel, cfg_scope_get},
    },
};

use super::super::{
    analyzer::{Analyzer, fold_accents, has_accents},
    doc::read_segment,
    index::{DOC_PART, read_index_meta, vault_id},
    matches::Manuscript,
    positions::match_range,
    query::{
        SearchHit, SearchQueryReq, SearchQueryRes, SearchScope, config_target,
        count_chapters_in_scope,
    },
};

pub(super) fn search_every_row(
    vault: &Vault,
    req: SearchQueryReq<'_>,
) -> Result<SearchQueryRes, AppError> {
    let query = req.query.trim();
    if query.is_empty() {
        return Ok(SearchQueryRes::default());
    }
    // Cho FTS5 tách từ trong một cụm chữ, kể cả khi tác giả gõ dấu câu hoặc từ khóa FTS.
    let phrase = |column, term: &str| format!("{column}: \"{}\"", term.replace('"', "\"\""));
    let folded = fold_accents(query);
    let original = phrase("body", &Analyzer::CURRENT.accented(query));
    let match_folded = !has_accents(query);
    let pattern = if match_folded {
        phrase("body_folded", &folded)
    } else {
        original.clone()
    };
    let context = req.scope.context();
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
                 ORDER BY (s.source_part = ?4 AND s.segment_key = '') DESC,
                          (s.source_part = ?4 AND s.segment_key = '' AND p.body_folded = ?5) DESC,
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
                    language_tag: None,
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
                    if Analyzer::CURRENT.key(&indexed_text, match_folded) != key {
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

struct ResolvedDoc {
    title: String,
    heading: String,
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
            return Ok(Some((self.heading.clone(), 0)));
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
                CASE WHEN d.doc_kind = 'prose' AND cd.role_code IN ('main', 'part', 'translation')
                     THEN cd.chapter_id END,
                (d.doc_kind = 'prose' AND p.doc_id IS NOT NULL AND cd.chapter_id IS NULL),
                CASE WHEN cd.role_code = 'main' THEN ch.title ELSE d.title END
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
                heading: row.get(6)?,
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
