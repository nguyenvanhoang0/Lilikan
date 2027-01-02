//! Các chỗ đã xác nhận của một hồ sơ, đối chiếu với bản đang viết của từng bản văn.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, params};
use unicode_normalization::char::is_combining_mark;
use uuid::Uuid;

use super::{
    super::{OWNER_PART, citations::ORIGINS, text_links::NAME_ROLE},
    Casing, DocKey, same_name,
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId},
        tag_name::normalized_name,
    },
    foundation::{
        n2_library::chapter_no_sql,
        n3_editor::{
            DocTarget,
            anchor::{self, Attachment, Boundary},
            prose::{Prose, paragraph_texts},
        },
        n4_versions,
    },
    modules::m02_wiki::{require_wiki_enabled, text_links::TextSpan},
};

/// Số ký tự đọc kèm ở mỗi bên của một chỗ trong xem trước.
const CONTEXT: usize = 40;

/// Bản văn trong kết quả. `chapter_id` trống là bản thảo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameDoc {
    pub target: DocTarget,
    pub story_id: StoryId,
    pub story_title: String,
    pub volume_title: Option<String>,
    pub chapter_id: Option<ChapterId>,
    pub chapter_no: Option<i64>,
    pub title: String,
}

/// Các chỗ thay được trong một bản văn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameDocPlaces {
    pub doc: RenameDoc,
    pub revision_id: Uuid,
    /// Bản chính là bản khác và còn ghi tên cũ; lượt thay chỉ sửa bản đang viết.
    pub main_behind: bool,
    pub places: Vec<RenamePlace>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenamePlace {
    pub anchor_id: Uuid,
    pub text: String,
    pub before: String,
    pub after: String,
    pub casing: Casing,
}

/// Vì sao một chỗ đã xác nhận không thay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    /// Chỗ ghi hồ sơ bằng tên khác.
    OtherName,
    /// Neo mất chỗ, hoặc đoạn đã đổi từ lần gắn cuối.
    Lost,
    /// Truyện, Chương hoặc bản thảo đang ở Lưu trữ.
    Archived,
    /// Truyện đang tắt Wiki.
    WikiOff,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedPlace {
    pub anchor_id: Uuid,
    pub doc: RenameDoc,
    pub text: String,
    pub reason: SkipReason,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenamePreview {
    /// Tên mà chữ trong bài được so với.
    pub replaced_name: String,
    /// Theo Truyện, rồi thứ tự Chương, bản thảo sau cùng. Chỗ trong một bản văn theo vị trí.
    pub docs: Vec<RenameDocPlaces>,
    pub skipped: Vec<SkippedPlace>,
}

pub(super) struct DocRow {
    pub target: DocTarget,
    story_id: StoryId,
    story_title: String,
    volume_title: Option<String>,
    chapter_id: Option<ChapterId>,
    chapter_no: Option<i64>,
    title: String,
    /// Vì sao cả bản văn này không sửa được; `None` là sửa được.
    pub closed: Option<SkipReason>,
    /// Tip của bản chính khi bản chính khác bản đang viết.
    other_main: Option<Uuid>,
}

pub(super) struct StoredLink {
    pub link_id: Uuid,
    pub anchor_id: Uuid,
    pub name_id: Option<Uuid>,
    /// Chữ của lần gắn hiện hành, kể cả khi neo đã mất.
    pub excerpt: String,
}

/// Một chỗ đang đứng trong bản đang viết.
pub(super) struct FoundPlace {
    pub link: StoredLink,
    pub span: TextSpan,
    pub text: String,
}

#[derive(Default)]
pub(super) struct Sorted {
    pub found: Vec<FoundPlace>,
    pub skipped: Vec<(StoredLink, SkipReason)>,
}

// Quyết định sau cùng của từng neo tính như `linked_profiles`; số Chương theo cùng điều kiện với N2.
const LINKS: &str = concat!(
    ", linked AS MATERIALIZED (
        SELECT l.link_id, l.name_id, a.anchor_id, a.context_id, a.doc_id, a.created_utc_ms,
               COALESCE(b.boundary_excerpt, '') AS excerpt,
               (SELECT d.chapter_id FROM chapter_docs d
                WHERE d.context_id = a.context_id AND d.doc_id = a.doc_id LIMIT 1) AS chapter_id
        FROM origins JOIN wiki_text_links l ON l.profile_id = origins.id
        JOIN text_anchors a ON a.anchor_id = l.anchor_id AND a.context_id = l.context_id
        JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = a.current_binding_no
        WHERE l.confirm_code = 'confirmed' AND l.binding_no <= a.current_binding_no
          AND a.owner_part = ?2 AND a.anchor_role = ?3
          AND NOT EXISTS (SELECT 1 FROM wiki_text_links n
                          WHERE n.anchor_id = l.anchor_id AND n.context_id = l.context_id
                            AND n.binding_no > l.binding_no
                            AND n.binding_no <= a.current_binding_no)
    ), numbered AS MATERIALIZED (
        SELECT p.context_id, c.chapter_id, ROW_NUMBER() OVER story AS place,
               ",
    chapter_no_sql!("c.story_id"),
    " AS chapter_no
        FROM chapter_placements p
        JOIN chapters c ON c.chapter_id = p.chapter_id
        JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
        JOIN objects o ON o.object_id = c.chapter_id
        LEFT JOIN volumes v ON v.volume_id = p.volume_id
        LEFT JOIN objects vo ON vo.object_id = v.volume_id
        WHERE p.context_id IN (SELECT context_id FROM linked)
          AND c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
          AND (p.volume_id IS NULL
               OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
        WINDOW story AS (PARTITION BY p.context_id ORDER BY p.sort_key, c.chapter_id),
               kind AS (PARTITION BY p.context_id, c.kind_id ORDER BY p.sort_key, c.chapter_id)
    )
    SELECT linked.link_id, linked.name_id, linked.anchor_id, linked.excerpt,
           linked.context_id, linked.doc_id, s.story_id, s.title, v.title,
           linked.chapter_id, n.chapter_no, COALESCE(ch.title, d.title),
           EXISTS (SELECT 1 FROM objects o WHERE o.lifecycle = 'archived'
                   AND o.object_id IN (linked.doc_id, s.story_id, linked.chapter_id)),
           (SELECT t.revision_id FROM doc_version_tips t
            JOIN objects o ON o.object_id = t.version_id AND o.lifecycle = 'active'
            JOIN doc_revisions r ON r.revision_id = h.working_revision_id
            WHERE t.context_id = h.context_id AND t.doc_id = h.doc_id
              AND t.version_id = h.main_version_id AND r.version_id <> h.main_version_id)
    FROM linked
    JOIN contexts x ON x.context_id = linked.context_id AND x.context_kind = 'main'
    JOIN stories s ON s.story_id = x.scope_id
    JOIN docs d ON d.doc_id = linked.doc_id
    JOIN doc_heads h ON h.context_id = linked.context_id AND h.doc_id = linked.doc_id
    LEFT JOIN chapters ch ON ch.chapter_id = linked.chapter_id
    LEFT JOIN chapter_placements cp
        ON cp.context_id = linked.context_id AND cp.chapter_id = linked.chapter_id
    LEFT JOIN doc_placements dp ON dp.context_id = linked.context_id AND dp.doc_id = linked.doc_id
    LEFT JOIN volumes v ON v.volume_id = COALESCE(cp.volume_id, dp.volume_id)
    LEFT JOIN numbered n ON n.context_id = linked.context_id AND n.chapter_id = linked.chapter_id
    ORDER BY s.title, s.story_id, linked.chapter_id IS NULL, n.place IS NULL, n.place,
             linked.doc_id, linked.created_utc_ms, linked.anchor_id"
);

/// Chỗ đang xác nhận là hồ sơ này, gồm phần của các hồ sơ đã gộp vào nó, nhóm theo bản văn. `only` giới
/// hạn các bản văn cần đọc.
pub(super) fn read_links(
    conn: &Connection,
    profile: Uuid,
    only: Option<&BTreeSet<DocKey>>,
) -> Result<Vec<(DocRow, Vec<StoredLink>)>, AppError> {
    let mut statement = conn.prepare_cached(&format!("{ORIGINS}{LINKS}"))?;
    let mut rows = statement.query(params![profile.as_bytes(), OWNER_PART, NAME_ROLE])?;
    let mut docs: Vec<(DocRow, Vec<StoredLink>)> = Vec::new();
    while let Some(row) = rows.next()? {
        let target = DocTarget {
            context_id: ContextId::from_bytes(row.get(4)?),
            doc_id: DocId::from_bytes(row.get(5)?),
        };
        if only.is_some_and(|only| !only.contains(&super::key(target))) {
            continue;
        }
        let link = StoredLink {
            link_id: Uuid::from_bytes(row.get(0)?),
            name_id: optional_id(row.get(1)?),
            anchor_id: Uuid::from_bytes(row.get(2)?),
            excerpt: row.get(3)?,
        };
        if let Some((doc, links)) = docs.last_mut()
            && doc.target == target
        {
            links.push(link);
            continue;
        }
        let doc = DocRow {
            target,
            story_id: StoryId::from_bytes(row.get(6)?),
            story_title: row.get(7)?,
            volume_title: row.get(8)?,
            chapter_id: optional_id(row.get(9)?).map(ChapterId),
            chapter_no: row.get(10)?,
            title: row.get(11)?,
            closed: row.get::<_, bool>(12)?.then_some(SkipReason::Archived),
            other_main: optional_id(row.get(13)?),
        };
        docs.push((doc, vec![link]));
    }
    // Hồ sơ Dùng chung có chỗ ở nhiều Truyện, mỗi Truyện một công tắc. Truyện đã cất không cho đọc công tắc
    // (P-G31) mà cũng đã có lý do riêng.
    let mut switched_off = BTreeMap::new();
    for (doc, _) in docs.iter_mut().filter(|(doc, _)| doc.closed.is_none()) {
        let off = match switched_off.get(&doc.story_id) {
            Some(off) => *off,
            None => {
                let off = match require_wiki_enabled(conn, doc.story_id.0) {
                    Ok(()) => false,
                    Err(error) if error.code == "module.off" => true,
                    Err(error) => return Err(error),
                };
                switched_off.insert(doc.story_id, off);
                off
            }
        };
        if off {
            doc.closed = Some(SkipReason::WikiOff);
        }
    }
    Ok(docs)
}

impl DocRow {
    /// Bản chính là bản khác bản đang viết và còn ghi `name`.
    pub fn main_keeps(&self, conn: &Connection, name: &str) -> Result<bool, AppError> {
        let Some(tip) = self.other_main else {
            return Ok(false);
        };
        let content =
            n4_versions::revision_content(conn, self.target.context_id, self.target.doc_id, tip)?;
        let name = normalized_name(name);
        Ok(paragraph_texts(&content)
            .iter()
            .any(|text| mentions(&normalized_name(text), &name)))
    }

    pub fn summary(&self) -> RenameDoc {
        RenameDoc {
            target: self.target,
            story_id: self.story_id,
            story_title: self.story_title.clone(),
            volume_title: self.volume_title.clone(),
            chapter_id: self.chapter_id,
            chapter_no: self.chapter_no,
            title: self.title.clone(),
        }
    }

    pub fn preview(
        &self,
        prose: &Prose,
        found: &[FoundPlace],
        name: &str,
        main_behind: bool,
    ) -> RenameDocPlaces {
        RenameDocPlaces {
            doc: self.summary(),
            revision_id: prose.revision_id,
            main_behind,
            places: found
                .iter()
                .map(|place| {
                    let (before, after) = prose.around(&place.span.start, &place.span.end, CONTEXT);
                    RenamePlace {
                        anchor_id: place.link.anchor_id,
                        text: place.text.clone(),
                        before,
                        after,
                        casing: Casing::of(&place.text, name),
                    }
                })
                .collect(),
        }
    }
}

impl StoredLink {
    pub fn skipped(&self, doc: &DocRow, reason: SkipReason) -> SkippedPlace {
        SkippedPlace {
            anchor_id: self.anchor_id,
            doc: doc.summary(),
            text: self.excerpt.clone(),
            reason,
        }
    }
}

/// Chia các liên kết của một bản văn thành chỗ ghi đúng `name` và chỗ không thay. Xét theo chữ đang có
/// trong bài, không theo `name_id`: đổi tên giữ hàng tên cũ làm tên khác.
pub(super) fn sort_out(
    conn: &Connection,
    prose: &Prose,
    links: Vec<StoredLink>,
    name: &str,
) -> Result<Sorted, AppError> {
    let mut sorted = Sorted::default();
    for link in links {
        match locate(conn, prose, link)? {
            Ok(place) if same_name(&place.text, name) => sorted.found.push(place),
            Ok(place) => sorted.skipped.push((
                StoredLink {
                    excerpt: place.text,
                    ..place.link
                },
                SkipReason::OtherName,
            )),
            Err(link) => {
                let reason = if same_name(&link.excerpt, name) {
                    SkipReason::Lost
                } else {
                    SkipReason::OtherName
                };
                sorted.skipped.push((link, reason));
            }
        }
    }
    sort_places(prose, &mut sorted.found);
    Ok(sorted)
}

/// Mọi liên kết còn chỗ trong bản đang viết, không xét tên.
pub(super) fn locate_all(
    conn: &Connection,
    prose: &Prose,
    links: Vec<StoredLink>,
) -> Result<Vec<FoundPlace>, AppError> {
    let mut found = Vec::new();
    for link in links {
        if let Ok(place) = locate(conn, prose, link)? {
            found.push(place);
        }
    }
    sort_places(prose, &mut found);
    Ok(found)
}

/// `text` có `name` đứng trọn từ: «An» không tính ở «lan man». Cả hai đã qua `normalized_name`.
fn mentions(text: &str, name: &str) -> bool {
    let in_word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || is_combining_mark(c));
    let opens = in_word(name.chars().next());
    let closes = in_word(name.chars().next_back());
    !name.is_empty()
        && text.char_indices().any(|(at, _)| {
            text[at..].strip_prefix(name).is_some_and(|rest| {
                !(opens && in_word(text[..at].chars().next_back()))
                    && !(closes && in_word(rest.chars().next()))
            })
        })
}

fn sort_places(prose: &Prose, places: &mut [FoundPlace]) {
    places.sort_by_key(|place| {
        (
            prose.paragraph_index(&place.span.start.paragraph_id),
            place.span.start.offset,
        )
    });
}

fn locate(
    conn: &Connection,
    prose: &Prose,
    link: StoredLink,
) -> Result<Result<FoundPlace, StoredLink>, AppError> {
    let Some((start, end)) = standing(conn, link.anchor_id, prose)? else {
        return Ok(Err(link));
    };
    Ok(match prose.between(&start, &end) {
        Some(text) => Ok(FoundPlace {
            span: TextSpan { start, end },
            text,
            link,
        }),
        None => Err(link),
    })
}

/// Vùng của neo trong bản đang viết: lần gắn hiện hành khi chữ còn khớp. Vừa chuyển sang viết phiên bản
/// khác thì neo còn gắn theo bản kia, nên lùi về lần gắn gần nhất khớp chữ của bản này (ca 7c). Neo đã
/// mất thì không đoán.
pub(super) fn standing(
    conn: &Connection,
    anchor_id: Uuid,
    prose: &Prose,
) -> Result<Option<(Boundary, Boundary)>, AppError> {
    let Some(current) = anchor::read_current(conn, anchor_id)? else {
        return Ok(None);
    };
    if current.attachment == Attachment::Lost {
        return Ok(None);
    }
    let mut binding = Some(current);
    while let Some(anchor::AnchorBinding {
        binding_no,
        range,
        boundary_excerpt,
        ..
    }) = binding.take()
    {
        if let Some(excerpt) = boundary_excerpt
            && !excerpt.is_empty()
            && prose.reads(&range.start, &range.end, &excerpt)
        {
            return Ok(Some((range.start, range.end)));
        }
        if binding_no > 1 {
            binding = anchor::read_binding(conn, anchor_id, binding_no - 1)?;
        }
    }
    Ok(None)
}

fn optional_id(bytes: Option<[u8; 16]>) -> Option<Uuid> {
    bytes.map(Uuid::from_bytes)
}
