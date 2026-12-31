//! Đọc nguồn của một hồ sơ. Số Chương, số đoạn và vùng chữ tính lúc đọc, không lưu sẵn.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{CITATION_ROLE, CitationTarget, ORIGINS, OWNER_PART, TextSpan, current_head};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, StoryId},
    },
    foundation::n3_editor::{
        DocTarget,
        anchor::{Boundary, paragraph_order},
    },
};

/// Chương chứa đoạn nguồn. Bản thảo của Truyện thì không có.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CitationChapter {
    pub chapter_id: Uuid,
    /// Trống khi loại Chương không đánh số, hoặc Chương đang ở Lưu trữ.
    pub number: Option<i64>,
}

/// Chỗ hiện hành của đoạn nguồn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CitationPlaceNow {
    /// Số thứ tự của đoạn đầu, đếm từ 1.
    pub paragraph_no: usize,
    pub span: TextSpan,
}

/// Một nguồn từ đoạn văn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CitedText {
    pub citation_id: Uuid,
    pub target: CitationTarget,
    /// Dùng để gắn lại khi Hoàn tác, kể cả lúc mất chỗ.
    pub anchor_id: Uuid,
    pub doc: DocTarget,
    pub doc_title: String,
    pub story_id: StoryId,
    pub story_title: String,
    pub chapter: Option<CitationChapter>,
    /// Truyện, Chương hoặc bản văn đang ở Lưu trữ.
    pub archived: bool,
    pub excerpt: String,
    /// Trống khi đoạn đã đổi và chữ không còn tìm thấy.
    pub place: Option<CitationPlaceNow>,
}

/// Một lượt đã đưa ý vào hồ sơ này.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CitedIdea {
    pub adoption_id: Uuid,
    pub idea_id: Uuid,
    pub adopted_utc_ms: UtcMs,
    /// Câu đã đưa vào, trống khi đưa cả ý.
    pub excerpt: Option<String>,
}

/// Hai loại nguồn của hồ sơ, đều gồm phần của các hồ sơ đã gộp vào nó.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileCitations {
    /// Theo lúc gắn.
    pub texts: Vec<CitedText>,
    /// Theo giờ đưa vào.
    pub ideas: Vec<CitedIdea>,
}

// Số Chương theo cùng điều kiện với N2 `read_chapters`.
const TEXTS: &str = ", cited AS MATERIALIZED (
        SELECT c.citation_id, c.profile_id, c.attribute_id, a.anchor_id, a.doc_id, a.context_id,
               a.created_utc_ms, b.start_paragraph_id, b.start_offset, b.end_paragraph_id,
               b.end_offset, b.attachment_code = 'lost' AS lost, b.boundary_excerpt,
               (SELECT d.chapter_id FROM chapter_docs d
                WHERE d.context_id = a.context_id AND d.doc_id = a.doc_id LIMIT 1) AS chapter_id
        FROM origins JOIN wiki_citations c ON c.profile_id = origins.id
        JOIN text_anchors a ON a.anchor_id = c.anchor_id
        JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = a.current_binding_no
        WHERE a.owner_part = ?2 AND a.anchor_role = ?3
    ), numbered AS MATERIALIZED (
        SELECT p.context_id, c.chapter_id,
               CASE k.numbering
                 WHEN 'main_seq' THEN COUNT(*) FILTER (WHERE k.numbering = 'main_seq') OVER story
                 WHEN 'own_seq' THEN COUNT(*) OVER kind
               END AS chapter_no
        FROM chapter_placements p
        JOIN chapters c ON c.chapter_id = p.chapter_id
        JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
        JOIN objects o ON o.object_id = c.chapter_id
        LEFT JOIN volumes v ON v.volume_id = p.volume_id
        LEFT JOIN objects vo ON vo.object_id = v.volume_id
        WHERE p.context_id IN (SELECT context_id FROM cited)
          AND c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
          AND (p.volume_id IS NULL
               OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
        WINDOW story AS (PARTITION BY p.context_id ORDER BY p.sort_key, c.chapter_id),
               kind AS (PARTITION BY p.context_id, c.kind_id ORDER BY p.sort_key, c.chapter_id)
    )
    SELECT cited.citation_id, cited.profile_id = ?1, cited.attribute_id, cited.anchor_id,
           cited.doc_id, cited.context_id, COALESCE(ch.title, d.title), s.story_id, s.title,
           cited.chapter_id, n.chapter_no,
           EXISTS (SELECT 1 FROM objects o WHERE o.lifecycle = 'archived'
                   AND o.object_id IN (cited.doc_id, s.story_id, cited.chapter_id)),
           cited.boundary_excerpt, cited.lost, cited.start_paragraph_id, cited.start_offset,
           cited.end_paragraph_id, cited.end_offset,
           EXISTS (SELECT 1 FROM doc_heads h
                   WHERE h.context_id = cited.context_id AND h.doc_id = cited.doc_id)
    FROM cited JOIN docs d ON d.doc_id = cited.doc_id
    JOIN contexts x ON x.context_id = cited.context_id
    JOIN stories s ON s.story_id = x.scope_id
    LEFT JOIN chapters ch ON ch.chapter_id = cited.chapter_id
    LEFT JOIN numbered n ON n.context_id = cited.context_id AND n.chapter_id = cited.chapter_id
    ORDER BY cited.created_utc_ms, cited.citation_id";

/// Đọc mọi nguồn của hồ sơ hiện hành, kể cả khi Wiki tắt hay hồ sơ ở Lưu trữ. Mỗi bản văn chỉ đọc
/// nội dung một lần. Thiếu hồ sơ trả `notfound.object`.
pub fn list_citations(conn: &Connection, profile_id: Uuid) -> Result<ProfileCitations, AppError> {
    let profile = current_head(conn, profile_id)?;
    Ok(ProfileCitations {
        texts: read_texts(conn, profile)?,
        ideas: read_ideas(conn, profile)?,
    })
}

fn read_texts(conn: &Connection, profile: Uuid) -> Result<Vec<CitedText>, AppError> {
    let mut statement = conn.prepare_cached(&format!("{ORIGINS}{TEXTS}"))?;
    let mut rows = statement.query(params![profile.as_bytes(), OWNER_PART, CITATION_ROLE])?;
    let mut orders = BTreeMap::new();
    let mut texts = Vec::new();
    while let Some(row) = rows.next()? {
        let doc = DocTarget {
            doc_id: DocId::from_bytes(row.get(4)?),
            context_id: ContextId::from_bytes(row.get(5)?),
        };
        // Trường của hồ sơ đã gộp không có ở hồ sơ này, nên nguồn của nó hiện ở cấp hồ sơ.
        let own: bool = row.get(1)?;
        let attribute = optional_id(row.get(2)?).filter(|_| own);
        let span = TextSpan {
            start: Boundary {
                paragraph_id: row.get(14)?,
                offset: row.get(15)?,
            },
            end: Boundary {
                paragraph_id: row.get(16)?,
                offset: row.get(17)?,
            },
        };
        let (lost, has_text): (bool, bool) = (row.get(13)?, row.get(18)?);
        let place = if lost || !has_text {
            None
        } else {
            let order = match orders.entry((doc.context_id.0, doc.doc_id.0)) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(paragraph_order(conn, doc)?)
                }
            };
            order
                .get(&span.start.paragraph_id)
                .map(|index| CitationPlaceNow {
                    paragraph_no: index + 1,
                    span,
                })
        };
        texts.push(CitedText {
            citation_id: Uuid::from_bytes(row.get(0)?),
            target: match attribute {
                Some(attribute_id) => CitationTarget::Attribute {
                    profile_id: profile,
                    attribute_id,
                },
                None => CitationTarget::Profile {
                    profile_id: profile,
                },
            },
            anchor_id: Uuid::from_bytes(row.get(3)?),
            doc,
            doc_title: row.get(6)?,
            story_id: StoryId::from_bytes(row.get(7)?),
            story_title: row.get(8)?,
            chapter: match optional_id(row.get(9)?) {
                Some(chapter_id) => Some(CitationChapter {
                    chapter_id,
                    number: row.get(10)?,
                }),
                None => None,
            },
            archived: row.get(11)?,
            excerpt: row.get::<_, Option<String>>(12)?.unwrap_or_default(),
            place,
        });
    }
    Ok(texts)
}

fn read_ideas(conn: &Connection, profile: Uuid) -> Result<Vec<CitedIdea>, AppError> {
    let mut statement = conn.prepare_cached(&format!(
        "{ORIGINS}
         SELECT w.adoption_id, w.idea_id, w.adopted_utc_ms, w.source_anchor_id IS NOT NULL,
                (SELECT b.boundary_excerpt FROM text_anchors a JOIN anchor_revisions b
                     ON b.anchor_id = a.anchor_id AND b.binding_no = a.current_binding_no
                 WHERE a.anchor_id = w.source_anchor_id)
         FROM origins JOIN wiki_adoptions w ON w.profile_id = origins.id
         JOIN objects o ON o.object_id = w.idea_id AND o.kind = w.idea_kind
         WHERE o.presence = 'present' AND o.lifecycle <> 'purged_stub'
         ORDER BY w.adopted_utc_ms, w.adoption_id"
    ))?;
    let rows = statement.query_map([profile.as_bytes()], |row| {
        let partial: bool = row.get(3)?;
        let excerpt: Option<String> = row.get(4)?;
        Ok(CitedIdea {
            adoption_id: Uuid::from_bytes(row.get(0)?),
            idea_id: Uuid::from_bytes(row.get(1)?),
            adopted_utc_ms: row.get(2)?,
            excerpt: partial.then(|| excerpt.unwrap_or_default()),
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn optional_id(bytes: Option<[u8; 16]>) -> Option<Uuid> {
    bytes.map(Uuid::from_bytes)
}
