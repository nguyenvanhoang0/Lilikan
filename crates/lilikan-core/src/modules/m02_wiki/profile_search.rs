//! Tìm hồ sơ bằng điều đã ghi trong hồ sơ: tên, tóm tắt, trường kiểu Chữ và bài của mục.
//! Đủ từ tính trên cả hồ sơ, nên mỗi từ được nằm ở một chỗ khác nhau.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
    ops::Range,
};

use rusqlite::{Connection, params};
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

use super::{
    PROFILE_KIND,
    commands::{
        WikiMatchPlace, WikiProfileMatch, WikiProfileSearchReq, WikiProfileSearchRes, list_items,
    },
    profile_text::{ProfileText, read_profile_texts, stamp},
    read_model::id_list,
    summary::SUMMARY_LENGTH,
    wiki_reader::{ACTIVE_SCOPES, VISIBLE},
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    contracts::wiki::v1::ProfileListItem,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n4_versions::revision_content,
        n5_search::{
            ObjectHit, SearchObject, TermMatcher, candidate_sources, fold_accents, read_segment,
            search_object_hits, search_status,
        },
    },
};

/// Hồ sơ đang dùng có đủ mọi từ của `text`: khớp tên trước, khớp nội dung sau, mỗi nhóm theo tên.
/// Đọc cả khi Wiki tắt, như danh sách hồ sơ. Ô tìm trống thì không ra gì.
pub(super) fn search_profiles(
    vault: &Vault,
    req: &WikiProfileSearchReq,
) -> Result<WikiProfileSearchRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let matcher = TermMatcher::new(&req.text);
        if matcher.terms() == 0 {
            return Ok(WikiProfileSearchRes::default());
        }
        // Hỏi trước khi tìm: chỉ mục bắt kịp xen giữa thì cùng lắm báo thừa. Kho chỉ đọc không bao giờ
        // bắt kịp nên không nói là đang cập nhật.
        let index_updating = !vault.is_read_only() && search_status(vault)?.updating;
        let sources = candidate_sources(vault, conn, &req.text, PROFILE_KIND)?;
        let profiles = Profiles::read(conn, req, &sources)?;
        // Một từ thì chỉ bài có từ đó mới khớp được, khỏi đối chiếu mọi bài của hồ sơ.
        let single = matcher.terms() == 1;
        let objects: Vec<_> = profiles
            .owners
            .iter()
            .filter_map(|(&id, &context_id)| {
                let segments = profiles.texts.get(&id)?.segments();
                let docs = profiles.sections.get(&id).into_iter().flatten();
                Some(SearchObject {
                    id,
                    context_id,
                    stamp: stamp(&segments),
                    segments,
                    docs: docs
                        .filter_map(|section| section.body)
                        .filter(|doc| !single || sources.contains(&doc.0))
                        .collect(),
                })
            })
            .collect();
        let hits = search_object_hits(vault, conn, &req.text, PROFILE_KIND, &objects)?;
        let mut found: Vec<_> = hits
            .into_iter()
            .filter_map(|(id, hits)| profiles.best_place(id, hits, &matcher))
            .collect();
        found.sort_by_cached_key(|found| {
            let title = &found.text.title;
            (
                !found.is_name(),
                fold_accents(title),
                title.clone(),
                found.id,
            )
        });
        let total = found.len();
        found.truncate(req.limit.map_or(total, |limit| limit as usize));

        let mut items: HashMap<_, _> = if req.with_profiles {
            read_items(conn, &found)?
        } else {
            HashMap::new()
        };
        let mut matches = Vec::with_capacity(found.len());
        for found in &found {
            let text = found.read_text(conn)?;
            let (excerpt, matches_utf16) = excerpt(&text, &matcher);
            matches.push(WikiProfileMatch {
                profile_id: found.id,
                place: found.place.kind(),
                label: found.place.label(),
                section_hidden: found.place.is_hidden(),
                excerpt,
                matches_utf16,
                profile: items.remove(&found.id),
            });
        }
        Ok(WikiProfileSearchRes {
            matches,
            total,
            index_updating,
        })
    })
}

fn read_items(
    conn: &Connection,
    found: &[Found<'_>],
) -> Result<HashMap<Uuid, super::commands::WikiProfileListItem>, AppError> {
    let ids: Vec<_> = found.iter().map(|found| found.id).collect();
    let mut types = super::read_model::read_types_of(conn, &ids)?;
    let rows = found
        .iter()
        .map(|found| ProfileListItem {
            id: found.id,
            title: found.text.title.clone(),
            types: types.remove(&found.id).unwrap_or_default(),
        })
        .collect();
    let items = list_items(conn, rows)?;
    Ok(items.into_iter().map(|item| (item.id, item)).collect())
}

/// Mục của hồ sơ, theo thứ tự trên trang.
struct Section {
    code: String,
    name: Option<String>,
    /// Chính nó hoặc mục cha đang ẩn.
    hidden: bool,
    body: Option<DocId>,
}

struct Profiles {
    /// Ngữ cảnh gốc của phạm vi sở hữu, nơi các bài của hồ sơ nằm.
    owners: BTreeMap<Uuid, ContextId>,
    texts: BTreeMap<Uuid, ProfileText>,
    sections: HashMap<Uuid, Vec<Section>>,
}

impl Profiles {
    /// Các hồ sơ thấy được trong phạm vi mà chính nó hoặc một bài của nó có trong `sources`.
    fn read(
        conn: &Connection,
        req: &WikiProfileSearchReq,
        sources: &HashSet<Uuid>,
    ) -> Result<Self, AppError> {
        let sources: Vec<_> = sources.iter().copied().collect();
        let types = (!req.types.is_empty()).then(|| serde_json::json!(req.types).to_string());
        let mut query = conn.prepare(&format!(
            "{VISIBLE}, found(id) AS (SELECT unhex(value) FROM json_each(?2)),
             candidates(id) AS (
               SELECT id FROM found
               UNION SELECT s.profile_id FROM found JOIN wiki_sections s ON s.body_doc_id = found.id
             )
             SELECT p.profile_id, c.context_id
             FROM candidates JOIN wiki_profiles p ON p.profile_id = candidates.id
             JOIN objects o ON o.object_id = p.profile_id
             JOIN contexts c ON c.scope_id = o.owner_scope_id
               AND c.context_kind IN ('library', 'main')
             WHERE o.lifecycle = 'active' AND o.presence = 'present'
               AND CASE WHEN ?1 IS NULL THEN o.owner_scope_id IN ({ACTIVE_SCOPES})
                        ELSE o.owner_scope_id = ?1 OR o.object_id IN shared END
               AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
               AND (?3 IS NULL OR EXISTS (
                 SELECT 1 FROM wiki_profile_types t JOIN json_each(?3) f ON f.value = t.type_code
                 WHERE t.profile_id = p.profile_id))",
        ))?;
        let rows = query.query_map(
            params![
                req.scope_id.as_ref().map(Uuid::as_bytes),
                id_list(&sources),
                types
            ],
            |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    ContextId::from_bytes(row.get(1)?),
                ))
            },
        )?;
        let owners: BTreeMap<_, _> = rows.collect::<Result<_, _>>()?;
        let ids: Vec<_> = owners.keys().copied().collect();
        Ok(Self {
            texts: read_profile_texts(conn, &ids, false)?,
            sections: read_sections_of(conn, &ids)?,
            owners,
        })
    }

    /// Chỗ cho tác giả thấy vì sao hồ sơ ra: tên khi tên đủ mọi từ, nếu không thì chỗ nội dung có nhiều
    /// từ nhất, chỗ đang hiện trước chỗ ẩn, rồi theo thứ tự trên trang.
    fn best_place(
        &self,
        id: Uuid,
        hits: Vec<ObjectHit>,
        matcher: &TermMatcher,
    ) -> Option<Found<'_>> {
        let text = self.texts.get(&id)?;
        let context_id = *self.owners.get(&id)?;
        let sections = self.sections.get(&id).map_or(&[][..], Vec::as_slice);
        let mut best = None;
        for hit in hits {
            let Some((place, order)) = self.place_of(id, text, sections, &hit) else {
                continue;
            };
            let in_name = matches!(place, Place::Name);
            let complete_name = in_name && hit.terms == matcher.terms();
            let rank = (
                complete_name,
                !in_name,
                hit.terms,
                !place.is_hidden(),
                Reverse(order),
            );
            if best.as_ref().is_none_or(|(old, _)| *old < rank) {
                best = Some((rank, place));
            }
        }
        let (_, mut place) = best?;
        if matches!(place, Place::Name) {
            place = name_place(text, matcher);
        }
        Some(Found {
            id,
            context_id,
            text,
            place,
        })
    }

    fn place_of<'a>(
        &self,
        id: Uuid,
        text: &'a ProfileText,
        sections: &'a [Section],
        hit: &ObjectHit,
    ) -> Option<(Place<'a>, (usize, usize, String))> {
        // Tóm tắt, rồi từng mục: trường trước, bài sau. Giá trị ở mục đã rời trang đứng cuối.
        if hit.source_id != id {
            let body = Some(DocId(hit.source_id));
            let at = sections.iter().position(|section| section.body == body)?;
            let place = Place::Body {
                section: sections.get(at)?,
                doc_id: DocId(hit.source_id),
                revision_id: hit.revision_id?,
                segment_key: hit.segment_key.clone(),
            };
            return Some((place, (at + 1, usize::MAX, hit.segment_key.clone())));
        }
        match hit.segment_key.as_str() {
            ProfileText::NAMES => Some((Place::Name, (0, 0, String::new()))),
            ProfileText::SUMMARY => Some((
                Place::Summary(text.summary.as_deref()?),
                (0, 1, String::new()),
            )),
            key => {
                let index = text.fields.iter().position(|field| field.key() == key)?;
                let field = text.fields.get(index)?;
                let section = sections.iter().position(|s| s.code == field.section_code);
                let place = Place::Field {
                    name: field.name.as_deref(),
                    text: &field.text,
                    hidden: section.is_some_and(|at| sections[at].hidden),
                };
                let at = section.unwrap_or(sections.len());
                Some((place, (at + 1, index, String::new())))
            }
        }
    }
}

/// Tên có nhiều từ khớp nhất; tên chính thắng khi bằng nhau.
fn name_place<'a>(text: &'a ProfileText, matcher: &TermMatcher) -> Place<'a> {
    let count = |name: &str| {
        let found = matcher.find(name);
        let terms: HashSet<_> = found.into_iter().map(|(term, _)| term).collect();
        terms.len()
    };
    let mut best = (Place::Title(&text.title), count(&text.title));
    for name in &text.other_names {
        let terms = count(name);
        if terms > best.1 {
            best = (Place::Alias(name), terms);
        }
    }
    best.0
}

enum Place<'a> {
    /// Một trong các tên, chưa chọn tên nào.
    Name,
    Title(&'a str),
    Alias(&'a str),
    Summary(&'a str),
    Field {
        name: Option<&'a str>,
        text: &'a str,
        hidden: bool,
    },
    Body {
        section: &'a Section,
        doc_id: DocId,
        revision_id: Uuid,
        segment_key: String,
    },
}

impl Place<'_> {
    fn kind(&self) -> WikiMatchPlace {
        match self {
            Self::Name | Self::Title(_) => WikiMatchPlace::Title,
            Self::Alias(_) => WikiMatchPlace::Alias,
            Self::Summary(_) => WikiMatchPlace::Summary,
            Self::Field { .. } => WikiMatchPlace::Field,
            Self::Body { .. } => WikiMatchPlace::Section,
        }
    }

    fn label(&self) -> Option<String> {
        match self {
            Self::Field { name, .. } => name.map(str::to_owned),
            Self::Body { section, .. } => section.name.clone(),
            _ => None,
        }
    }

    fn is_hidden(&self) -> bool {
        match self {
            Self::Field { hidden, .. } => *hidden,
            Self::Body { section, .. } => section.hidden,
            _ => false,
        }
    }
}

struct Found<'a> {
    id: Uuid,
    context_id: ContextId,
    text: &'a ProfileText,
    place: Place<'a>,
}

impl Found<'_> {
    fn is_name(&self) -> bool {
        matches!(
            self.place.kind(),
            WikiMatchPlace::Title | WikiMatchPlace::Alias
        )
    }

    fn read_text(&self, conn: &Connection) -> Result<String, AppError> {
        Ok(match &self.place {
            Place::Name => self.text.title.clone(),
            Place::Title(text) | Place::Alias(text) | Place::Summary(text) => (*text).to_owned(),
            Place::Field { text, .. } => (*text).to_owned(),
            Place::Body {
                doc_id,
                revision_id,
                segment_key,
                ..
            } => {
                match revision_content(conn, self.context_id, *doc_id, *revision_id) {
                    Ok(content) => read_segment(&content, segment_key)
                        .map(|(text, _)| text)
                        .unwrap_or_default(),
                    // Bài hỏng chỉ mất mẩu chữ của hồ sơ đó. Mở chính bài đó vẫn báo lỗi.
                    Err(error)
                        if matches!(error.code.as_str(), "db.integrity" | "notfound.object") =>
                    {
                        String::new()
                    }
                    Err(error) => return Err(error),
                }
            }
        })
    }
}

/// Mẩu chữ quanh chỗ khớp đầu tiên, dài nhất bằng một dòng tóm tắt, và các chỗ khớp trong mẩu theo UTF-16.
fn excerpt(text: &str, matcher: &TermMatcher) -> (String, Vec<[usize; 2]>) {
    let mut places: Vec<Range<usize>> = matcher.find(text).into_iter().map(|(_, p)| p).collect();
    places.sort_unstable_by_key(|place| (place.start, place.end));
    let first = places.first().map_or(0, |place| place.start);
    let bounds: Vec<_> = text
        .grapheme_indices(true)
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect();
    let length = bounds.len() - 1;
    let at = bounds.partition_point(|&bound| bound < first);
    // Giữ một phần tư độ dài trước chỗ khớp; gần cuối bài thì lùi lại cho đủ mẩu.
    let from = at
        .saturating_sub(SUMMARY_LENGTH / 4)
        .min(length.saturating_sub(SUMMARY_LENGTH));
    let to = (from + SUMMARY_LENGTH).min(length);
    let (mut from, mut to) = (bounds[from], bounds[to]);
    // Không cắt giữa một từ.
    if from > 0 {
        from += text[from..first]
            .find(char::is_whitespace)
            .map_or(0, |space| space + 1);
    }
    if to < text.len()
        && let Some(space) = text[from..to].rfind(char::is_whitespace)
        && from + space > first
    {
        to = from + space;
    }
    let lead = if from > 0 { "…" } else { "" };
    let tail = if to < text.len() { "…" } else { "" };
    let utf16 = |to: usize| lead.encode_utf16().count() + text[from..to].encode_utf16().count();
    // Các từ liền nhau thành một vùng, để cụm đọc như một cụm.
    let mut marks: Vec<Range<usize>> = Vec::new();
    for place in places.iter().filter(|p| p.start >= from && p.end <= to) {
        match marks.last_mut() {
            Some(last)
                if place.start <= last.end
                    || text[last.end..place.start].chars().all(char::is_whitespace) =>
            {
                last.end = last.end.max(place.end);
            }
            _ => marks.push(place.clone()),
        }
    }
    let marks = marks
        .iter()
        .map(|mark| [utf16(mark.start), utf16(mark.end)])
        .collect();
    (format!("{lead}{}{tail}", &text[from..to]), marks)
}

/// Mục của cả lô hồ sơ, kể cả mục ẩn.
fn read_sections_of(
    conn: &Connection,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<Section>>, AppError> {
    let mut query = conn.prepare(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1))
         SELECT s.profile_id, s.section_code, coalesce(s.name, c.name),
                s.hidden OR coalesce(parent.hidden, 0), s.body_doc_id
         FROM ids JOIN wiki_sections s ON s.profile_id = ids.id
         JOIN objects o ON o.object_id = s.profile_id
         LEFT JOIN wiki_section_catalog c
           ON c.scope_id = o.owner_scope_id AND c.section_code = s.section_code
         LEFT JOIN wiki_sections parent
           ON parent.profile_id = s.profile_id AND parent.section_code = s.parent_section_code
         ORDER BY s.profile_id, coalesce(parent.position, s.position),
                  coalesce(s.parent_section_code, s.section_code),
                  s.parent_section_code IS NOT NULL, s.position, s.section_code",
    )?;
    let rows = query.query_map([id_list(ids)], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            Section {
                code: row.get(1)?,
                name: row.get(2)?,
                hidden: row.get(3)?,
                body: row.get::<_, Option<_>>(4)?.map(DocId::from_bytes),
            },
        ))
    })?;
    let mut sections: HashMap<_, Vec<_>> = HashMap::new();
    for row in rows {
        let (id, section) = row?;
        sections.entry(id).or_default().push(section);
    }
    Ok(sections)
}

#[cfg(test)]
mod tests {
    use super::{SUMMARY_LENGTH, TermMatcher, excerpt};

    // Nghiệm thu P-K19 ca 1: mẩu chữ ngắn, có chỗ khớp, không cắt giữa từ, chỗ tô đúng vị trí UTF-16.
    #[test]
    fn excerpts_keep_the_match_in_a_long_text() {
        let long = format!(
            "{}bị 🧑‍🚀 sẹo ở cổ tay. {}",
            "xa xôi ".repeat(90),
            "gần đây ".repeat(90)
        );
        let matcher = TermMatcher::new("sẹo cổ tay");
        for (text, expected) in [
            (long.as_str(), &["sẹo", "cổ tay"][..]),
            ("sẹo ở cổ tay", &["sẹo", "cổ tay"]),
            ("x sẹo cổ tay", &["sẹo cổ tay"]),
        ] {
            let (excerpt, marks) = excerpt(text, &matcher);
            let units: Vec<_> = excerpt.encode_utf16().collect();
            let marked: Vec<_> = marks
                .iter()
                .map(|&[from, to]| String::from_utf16(&units[from..to]).unwrap())
                .collect();
            assert_eq!(marked, expected, "{excerpt}");
            assert!(excerpt.chars().count() <= SUMMARY_LENGTH + 4);
            let words = excerpt.trim_matches('…').trim();
            assert!(text.contains(words));
            assert!(
                words
                    .split(' ')
                    .all(|word| text.split(' ').any(|w| w == word))
            );
        }
        let end = format!("{}sẹo", "xa ".repeat(200));
        let (excerpt, marks) = excerpt(&end, &matcher);
        assert!(excerpt.starts_with('…') && excerpt.ends_with("sẹo"));
        assert_eq!(marks.len(), 1);
    }
}
