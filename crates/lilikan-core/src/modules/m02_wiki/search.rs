//! Tìm hồ sơ theo điều đã ghi: bộ chiếu Wiki đọc Workspace, và lệnh tìm hồ sơ. N5 giữ quyền ghi Index.

use std::{
    cell::OnceCell,
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

use super::{
    PROFILE_KIND,
    lifecycle::{PROFILE_MERGED, resolve_profile_in},
    profile::PROFILE_CHANGED,
    read_model::{WikiOtherName, id_list, read_other_names, read_types_of},
    scope_target,
    wiki_reader::{ACTIVE_SCOPES, VISIBLE},
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n1_vault::{
            core_events::CoreEvent,
            storage::{DbFile, Vault},
        },
        n5_search::{
            LocateObjects, ObjectMatch, ObjectPlace, SearchObject, SearchProjection,
            SearchProjector, SearchSegment, SearchTarget, fold_accents, locate_objects,
            search_status,
        },
        n6_framework::configuration::read_scope_features,
    },
};

// U+3164 là ký tự đệm Hangul. unicode61 coi nó là một từ, ngăn khớp cụm qua ranh giới
// tên trong cả hai cột. Nó nằm ngoài bộ chữ tìm kiếm Việt/Latin của MHT-12.
const NAME_SEPARATOR: &str = "\n\u{3164}\n";

// Khóa đoạn của tên và của tóm tắt. Đoạn của một trường mang ID hàng giá trị.
const NAMES: &str = "";
const SUMMARY: &str = "summary";

/// Chiếu tên, bí danh, tóm tắt và các trường kiểu chữ của hồ sơ vào ngữ cảnh gốc của phạm vi.
/// Mọi tên nằm chung một đoạn. Bài của mục do bộ chiếu Doc của N5 chiếu, không chiếu lần hai ở đây.
pub struct WikiSearchProjector;

impl SearchProjector for WikiSearchProjector {
    fn name(&self) -> &'static str {
        PROFILE_KIND
    }

    fn source_part(&self) -> &'static str {
        "m02_wiki"
    }

    fn source_kind(&self) -> &'static str {
        PROFILE_KIND
    }

    // 2: thêm tóm tắt và trường kiểu chữ (P-K19).
    fn content_version(&self) -> u32 {
        2
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &[PROFILE_CHANGED, PROFILE_MERGED]
    }

    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        let (Some(scope), Some(id)) = (event.scope_id, event.object_id) else {
            return Err(AppError::new("db.integrity")
                .with_detail("Wiki event is missing its scope or profile"));
        };
        let context = source.query_row(
            "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind IN ('library', 'main')",
            [scope.as_bytes()],
            |row| row.get(0).map(ContextId::from_bytes),
        ).optional()?;
        let Some(context_id) = context else {
            return Ok(Vec::new());
        };
        let mut targets = vec![SearchTarget {
            context_id,
            source_id: id,
        }];
        if event.event_kind == PROFILE_MERGED {
            let destination = resolve_profile_in(source, id)?;
            if destination != id {
                targets.push(SearchTarget {
                    context_id,
                    source_id: destination,
                });
            }
        }
        Ok(targets)
    }

    fn snapshot_targets(&self, source: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        let mut targets = source.prepare(
            "SELECT c.context_id, p.profile_id
             FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
             JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('library', 'main')
             WHERE o.lifecycle = 'active' AND o.presence = 'present'
               AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
             ORDER BY c.context_id, p.profile_id",
        )?;
        Ok(targets
            .query_map([], |row| {
                Ok(SearchTarget {
                    context_id: ContextId::from_bytes(row.get(0)?),
                    source_id: Uuid::from_bytes(row.get(1)?),
                })
            })?
            .collect::<Result<_, _>>()?)
    }

    fn project(
        &self,
        source: &Connection,
        target: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        let exists = source
            .prepare_cached(
                "SELECT 1 FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
                 JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('library', 'main')
                 WHERE c.context_id = ?1 AND p.profile_id = ?2
                   AND o.lifecycle = 'active' AND o.presence = 'present'
                   AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)",
            )?
            .exists(params![target.context_id.to_bytes(), target.source_id.as_bytes()])?;
        if !exists {
            return Ok(None);
        }
        let segments: Vec<_> = read_texts(source, &[target.source_id])?
            .remove(&target.source_id)
            .unwrap_or_default()
            .into_segments();
        Ok(Some(SearchProjection {
            revision_id: None,
            stamp: stamp(&segments),
            segments,
        }))
    }
}

/// Chữ của một hồ sơ ngoài các bài: mọi tên, tóm tắt, rồi từng trường kiểu chữ.
#[derive(Default)]
struct ProfileTexts {
    /// Tên chính đứng đầu, rồi bí danh và tên của hồ sơ đã gộp vào.
    names: Vec<String>,
    summary: Option<String>,
    fields: Vec<TextField>,
}

struct TextField {
    id: Uuid,
    name: String,
    /// Trường hoặc mục chứa nó đang ẩn.
    hidden: bool,
    text: String,
}

impl ProfileTexts {
    fn into_segments(self) -> Vec<SearchSegment> {
        let names = SearchSegment {
            key: NAMES.into(),
            text: self.names.join(NAME_SEPARATOR),
        };
        let summary = self.summary.map(|text| SearchSegment {
            key: SUMMARY.into(),
            text,
        });
        let fields = self.fields.into_iter().map(|field| SearchSegment {
            key: field.id.to_string(),
            text: field.text,
        });
        std::iter::once(names)
            .chain(summary)
            .chain(fields)
            .collect()
    }
}

/// Bộ chiếu và lệnh tìm phải đọc cùng một chữ, nếu không mọi hàng chỉ mục bị coi là cũ.
fn read_texts(conn: &Connection, ids: &[Uuid]) -> Result<BTreeMap<Uuid, ProfileTexts>, AppError> {
    let ids = id_list(ids);
    let mut texts: BTreeMap<Uuid, ProfileTexts> = BTreeMap::new();
    let mut profiles = conn.prepare_cached(
        "SELECT p.profile_id, p.title, p.summary
         FROM json_each(?1) j CROSS JOIN wiki_profiles p ON p.profile_id = unhex(j.value)",
    )?;
    let mut rows = profiles.query([&ids])?;
    while let Some(row) = rows.next()? {
        let text = texts.entry(Uuid::from_bytes(row.get(0)?)).or_default();
        text.names.push(row.get(1)?);
        text.summary = row.get(2)?;
    }
    // Đọc tên gốc qua chuỗi chuyển hướng để Hoàn tác chỉ cần bỏ liên kết gộp.
    let mut aliases = conn.prepare_cached(
        "WITH RECURSIVE asked(id) AS (SELECT unhex(value) FROM json_each(?1)),
         merged(id, target) AS (
           SELECT r.from_profile_id, asked.id
           FROM asked CROSS JOIN wiki_redirects r ON r.to_profile_id = asked.id
           UNION
           SELECT r.from_profile_id, m.target FROM wiki_redirects r JOIN merged m ON r.to_profile_id = m.id
         )
         SELECT asked.id AS target, n.name_text, n.name_id AS id
         FROM asked CROSS JOIN wiki_names n ON n.profile_id = asked.id
         WHERE n.name_role = 'alias' AND n.review_code = 'confirmed'
         UNION ALL
         SELECT m.target, p.title, p.profile_id
         FROM merged m CROSS JOIN wiki_profiles p ON p.profile_id = m.id
         CROSS JOIN objects o ON o.object_id = p.profile_id
         WHERE o.lifecycle = 'active' AND o.presence = 'present'
         ORDER BY target, id",
    )?;
    let mut rows = aliases.query([&ids])?;
    while let Some(row) = rows.next()? {
        if let Some(text) = texts.get_mut(&Uuid::from_bytes(row.get(0)?)) {
            text.names.push(row.get(1)?);
        }
    }
    let mut fields = conn.prepare_cached(
        "SELECT a.profile_id, a.attribute_id, a.value, d.name,
           d.hidden OR coalesce(s.hidden, 0) OR coalesce(parent.hidden, 0)
         FROM json_each(?1) j CROSS JOIN wiki_attributes a ON a.profile_id = unhex(j.value)
         JOIN objects o ON o.object_id = a.profile_id
         JOIN wiki_attribute_defs d ON d.scope_id = o.owner_scope_id
           AND d.attribute_code = a.attribute_code AND d.value_kind = 'text'
         LEFT JOIN wiki_sections s ON s.profile_id = a.profile_id AND s.section_code = a.section_code
         LEFT JOIN wiki_sections parent ON parent.profile_id = a.profile_id
           AND parent.section_code = s.parent_section_code
         ORDER BY a.profile_id, a.position, a.attribute_code, a.attribute_id",
    )?;
    let mut rows = fields.query([&ids])?;
    while let Some(row) = rows.next()? {
        // Giá trị hỏng chỉ mất chữ của trường đó, như ở trang hồ sơ.
        let Ok(value) = serde_json::from_str::<String>(&row.get::<_, String>(2)?) else {
            continue;
        };
        if let Some(text) = texts.get_mut(&Uuid::from_bytes(row.get(0)?)) {
            text.fields.push(TextField {
                id: Uuid::from_bytes(row.get(1)?),
                name: row.get(3)?,
                hidden: row.get(4)?,
                text: value,
            });
        }
    }
    Ok(texts)
}

// Hai lượt sửa có thể trùng mốc giờ. Dấu nguồn dựa trên chính các đoạn.
fn stamp(segments: &[SearchSegment]) -> String {
    let mut stamp = Sha256::new();
    for segment in segments {
        for value in [&segment.key, &segment.text] {
            stamp.update((value.len() as u64).to_le_bytes());
            stamp.update(value.as_bytes());
        }
    }
    format!("{:x}", stamp.finalize())
}

/// Yêu cầu tìm hồ sơ theo tên và nội dung.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileSearchReq {
    /// Truyện hoặc Thư viện; hồ sơ Dùng chung mà Truyện đang dùng cũng được tìm. Trống để tìm ở Thư
    /// viện và mọi Truyện đang dùng.
    #[ts(optional)]
    pub scope_id: Option<Uuid>,
    /// Chữ tìm. Hồ sơ phải có đủ mọi từ, tính trên cả hồ sơ; chữ trong `"…"` tìm nguyên cụm.
    pub text: String,
    /// Chỉ giữ hồ sơ có ít nhất một nhãn này.
    #[ts(optional)]
    pub types: Option<Vec<String>>,
    /// Số hồ sơ trả về, trống để lấy hết.
    #[ts(optional)]
    pub limit: Option<u32>,
}

/// Kết quả tìm hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileSearchRes {
    /// Hồ sơ khớp tên đứng trước hồ sơ khớp nội dung; trong mỗi nhóm xếp theo tên.
    pub items: Vec<WikiProfileMatch>,
    /// Số hồ sơ khớp trước khi cắt theo `limit`.
    pub total: usize,
    /// Chỉ mục chưa kịp theo kho, nên có thể thiếu điều vừa ghi.
    pub index_updating: bool,
}

/// Một hồ sơ tìm được và chỗ khớp để hiện.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileMatch {
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Tên chính.
    pub title: String,
    /// Nhãn hồ sơ.
    pub types: Vec<String>,
    /// Tóm tắt tác giả ghi, trống khi chưa có.
    pub summary: Option<String>,
    /// Tên khác đã xác nhận và tên của các hồ sơ đã gộp vào.
    pub other_names: Vec<WikiOtherName>,
    /// Nơi khớp.
    pub place: WikiMatchPlace,
    /// Chỗ khớp nằm trong mục hoặc trường đang ẩn.
    pub hidden: bool,
    /// Câu chứa chỗ khớp, hoặc cả tên đã khớp.
    pub excerpt: String,
    /// Chỗ khớp của cả câu gõ, không có thì của từ hiếm nhất, trong `excerpt`. UTF-16 [đầu, cuối).
    pub match_utf16: [usize; 2],
}

/// Nơi khớp trong hồ sơ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiMatchPlace {
    /// Tên chính, khi đủ mọi từ nằm trong các tên.
    Title,
    /// Tên khác, khi đủ mọi từ nằm trong các tên.
    OtherName,
    /// Tóm tắt.
    Summary,
    /// Trường kiểu chữ.
    Field {
        /// Nhãn trường.
        name: String,
    },
    /// Bài của mục.
    Body {
        /// Tên mục, trống khi danh mục của phạm vi không có mã này.
        section: Option<String>,
    },
}

/// Tìm hồ sơ có đủ mọi từ trên tên, tóm tắt, trường kiểu chữ và bài của các mục, trong một ảnh chụp.
/// Hồ sơ ở Lưu trữ hoặc đã gộp không ra. Đọc cả khi Wiki tắt. Chữ trắng trả danh sách rỗng.
/// Phạm vi không có trả `notfound.object`, Truyện ở Lưu trữ trả `notfound.archived`.
pub fn wiki_profile_search(
    vault: &Vault,
    req: &WikiProfileSearchReq,
) -> Result<WikiProfileSearchRes, AppError> {
    // Hỏi trước khi tìm: chỉ mục kịp giữa chừng thì màn hỏi lại thêm một lượt, không sót.
    // Kho chỉ đọc không bao giờ bắt kịp nên không nói là đang cập nhật.
    let index_updating = !vault.is_read_only() && search_status(vault)?.updating;
    let (items, total) =
        vault.read_transaction(DbFile::Workspace, |conn| find_profiles(vault, conn, req))?;
    Ok(WikiProfileSearchRes {
        items,
        total,
        index_updating,
    })
}

/// Bài của một mục.
struct Body {
    section_code: String,
    /// Tên riêng của mục; trống thì lấy ở danh mục của phạm vi.
    name: Option<String>,
    /// Mục hoặc mục cha đang ẩn.
    hidden: bool,
}

/// Nơi của mọi trường và bài thuộc các hồ sơ đang xét.
#[derive(Default)]
struct Spots {
    /// Nhãn trường và cờ ẩn, theo khóa đoạn.
    fields: HashMap<String, (String, bool)>,
    bodies: HashMap<DocId, Body>,
}

fn find_profiles(
    vault: &Vault,
    conn: &Connection,
    req: &WikiProfileSearchReq,
) -> Result<(Vec<WikiProfileMatch>, usize), AppError> {
    if let Some(scope) = req.scope_id {
        // Chỉ để kiểm phạm vi còn dùng được; Wiki đang tắt thì vẫn tìm.
        read_scope_features(conn, scope_target(conn, scope)?)?;
    }
    let spots: OnceCell<Spots> = OnceCell::new();
    let (found, total) = locate_objects(
        vault,
        conn,
        &LocateObjects {
            query: &req.text,
            source_kind: PROFILE_KIND,
            limit: req.limit.map(|limit| limit as usize),
        },
        |profiles, docs| {
            let (objects, read) = read_searched(conn, req, profiles, docs)?;
            spots.get_or_init(|| read);
            Ok(objects)
        },
        // Đủ mọi từ ở tên thì là khớp tên. Còn lại hiện chỗ có nhiều từ nhất, và tên đứng sau cùng vì
        // hàng nào cũng đã hiện tên.
        |_, row| {
            let is_name = row.place == ObjectPlace::Segment(NAMES);
            let hidden = spots.get().is_some_and(|spots| match row.place {
                ObjectPlace::Segment(key) => spots.fields.get(key).is_some_and(|field| field.1),
                ObjectPlace::Doc(doc) => spots.bodies.get(&doc).is_some_and(|body| body.hidden),
            });
            (
                !(is_name && row.complete),
                is_name,
                Reverse(row.terms),
                hidden,
                matches!(row.place, ObjectPlace::Doc(_)),
            )
        },
        |object, place| {
            // Tên chính đứng đầu đoạn tên.
            let names = object.segments.first().map(|names| names.text.as_str());
            let title = names.and_then(|names| names.split(NAME_SEPARATOR).next());
            (
                place != ObjectPlace::Segment(NAMES),
                title.map(fold_accents),
                object.id,
            )
        },
    )?;
    let spots = spots.into_inner().unwrap_or_default();
    let ids: Vec<_> = found.iter().map(|found| found.id).collect();
    let mut heads = read_heads(conn, &ids)?;
    let mut types = read_types_of(conn, &ids)?;
    let mut other_names = read_other_names(conn, &ids)?;
    let mut items = Vec::with_capacity(found.len());
    for found in found {
        let Some((title, summary)) = heads.remove(&found.id) else {
            continue;
        };
        let (place, hidden) = match (found.doc, found.segment_key.as_str()) {
            (None, NAMES) if matched_name(&found).1 => (WikiMatchPlace::Title, false),
            (None, NAMES) => (WikiMatchPlace::OtherName, false),
            (None, SUMMARY) => (WikiMatchPlace::Summary, false),
            (None, key) => match spots.fields.get(key) {
                Some((name, hidden)) => (WikiMatchPlace::Field { name: name.clone() }, *hidden),
                None => continue,
            },
            (Some(doc), _) => match spots.bodies.get(&doc) {
                Some(body) => {
                    let section = section_name(conn, found.id, body)?;
                    (WikiMatchPlace::Body { section }, body.hidden)
                }
                None => continue,
            },
        };
        let (excerpt, match_utf16) = match place {
            WikiMatchPlace::Title | WikiMatchPlace::OtherName => {
                let (name, _, range) = matched_name(&found);
                (name, range)
            }
            _ => matched_sentence(&found),
        };
        items.push(WikiProfileMatch {
            profile_id: found.id,
            title,
            types: types.remove(&found.id).unwrap_or_default(),
            summary,
            other_names: other_names.remove(&found.id).unwrap_or_default(),
            place,
            hidden,
            excerpt: excerpt.to_owned(),
            match_utf16,
        });
    }
    Ok((items, total))
}

/// Hồ sơ đang dùng trong phạm vi tìm mà chính nó hoặc một bài của nó có hàng khớp.
fn read_searched(
    conn: &Connection,
    req: &WikiProfileSearchReq,
    profiles: &HashSet<Uuid>,
    docs: &HashSet<Uuid>,
) -> Result<(Vec<SearchObject>, Spots), AppError> {
    let list = |ids: &HashSet<Uuid>| id_list(&ids.iter().copied().collect::<Vec<_>>());
    let (visible, in_scope) = if req.scope_id.is_some() {
        (
            format!("{VISIBLE},"),
            "(o.owner_scope_id = ?1 OR o.object_id IN shared)".to_owned(),
        )
    } else {
        (
            "WITH".to_owned(),
            format!("o.owner_scope_id IN ({ACTIVE_SCOPES})"),
        )
    };
    let types = req.types.as_ref().filter(|types| !types.is_empty());
    let mut query = conn.prepare(&format!(
        "{visible} hit(id) AS (
           SELECT unhex(value) FROM json_each(?2)
           UNION
           SELECT s.profile_id FROM json_each(?3) j
           CROSS JOIN wiki_sections s ON s.body_doc_id = unhex(j.value)
         )
         SELECT o.object_id, c.context_id FROM hit CROSS JOIN objects o ON o.object_id = hit.id
         JOIN contexts c ON c.scope_id = o.owner_scope_id AND c.context_kind IN ('library', 'main')
         WHERE {in_scope} AND o.lifecycle = 'active' AND o.presence = 'present'
           AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = o.object_id)
           AND (?4 IS NULL OR EXISTS (
             SELECT 1 FROM wiki_profile_types t JOIN json_each(?4) f ON f.value = t.type_code
             WHERE t.profile_id = o.object_id))"
    ))?;
    let contexts = query
        .query_map(
            params![
                req.scope_id.as_ref().map(Uuid::as_bytes),
                list(profiles),
                list(docs),
                types.map(|types| serde_json::json!(types).to_string()),
            ],
            |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    ContextId::from_bytes(row.get(1)?),
                ))
            },
        )?
        .collect::<Result<HashMap<_, _>, _>>()?;
    let ids: Vec<_> = contexts.keys().copied().collect();

    let mut spots = Spots::default();
    let mut bodies: HashMap<Uuid, Vec<DocId>> = HashMap::new();
    for (profile, doc, body) in read_bodies(conn, &ids)? {
        bodies.entry(profile).or_default().push(doc);
        spots.bodies.insert(doc, body);
    }
    let mut objects = Vec::with_capacity(ids.len());
    for (id, texts) in read_texts(conn, &ids)? {
        let Some(&context_id) = contexts.get(&id) else {
            continue;
        };
        for field in &texts.fields {
            let spot = (field.name.clone(), field.hidden);
            spots.fields.insert(field.id.to_string(), spot);
        }
        let segments = texts.into_segments();
        objects.push(SearchObject {
            id,
            context_id,
            stamp: stamp(&segments),
            segments,
            docs: bodies.remove(&id).unwrap_or_default(),
        });
    }
    Ok((objects, spots))
}

/// Mọi bài của các hồ sơ. Kho lớn có hàng chục nghìn bài, nên chỉ đọc một bảng và tính cờ ẩn của mục cha
/// ở đây.
fn read_bodies(conn: &Connection, ids: &[Uuid]) -> Result<Vec<(Uuid, DocId, Body)>, AppError> {
    let mut query = conn.prepare(
        "SELECT s.profile_id, s.section_code, s.name, s.hidden, s.parent_section_code, s.body_doc_id
         FROM json_each(?1) j CROSS JOIN wiki_sections s ON s.profile_id = unhex(j.value)",
    )?;
    let mut rows = query.query([id_list(ids)])?;
    let mut hidden = HashSet::new();
    let mut bodies = Vec::new();
    while let Some(row) = rows.next()? {
        let profile = Uuid::from_bytes(row.get(0)?);
        let section_code: String = row.get(1)?;
        let is_hidden: bool = row.get(3)?;
        if is_hidden {
            hidden.insert((profile, section_code.clone()));
        }
        if let Some(doc) = row.get::<_, Option<_>>(5)?.map(DocId::from_bytes) {
            let parent: Option<String> = row.get(4)?;
            let body = Body {
                section_code,
                name: row.get(2)?,
                hidden: is_hidden,
            };
            bodies.push((profile, doc, parent, body));
        }
    }
    let bodies = bodies.into_iter().map(|(profile, doc, parent, mut body)| {
        body.hidden |= parent.is_some_and(|parent| hidden.contains(&(profile, parent)));
        (profile, doc, body)
    });
    Ok(bodies.collect())
}

/// Tên mục để hiện, trống khi danh mục của phạm vi không có mã này.
fn section_name(conn: &Connection, profile: Uuid, body: &Body) -> Result<Option<String>, AppError> {
    if body.name.is_some() {
        return Ok(body.name.clone());
    }
    let mut query = conn.prepare_cached(
        "SELECT c.name FROM objects o JOIN wiki_section_catalog c ON c.scope_id = o.owner_scope_id
         WHERE o.object_id = ?1 AND c.section_code = ?2",
    )?;
    Ok(query
        .query_row(params![profile.as_bytes(), body.section_code], |row| {
            row.get(0)
        })
        .optional()?)
}

/// Tên chính và tóm tắt có chữ.
fn read_heads(
    conn: &Connection,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, (String, Option<String>)>, AppError> {
    let mut query = conn.prepare(
        "SELECT p.profile_id, p.title, p.summary
         FROM json_each(?1) j CROSS JOIN wiki_profiles p ON p.profile_id = unhex(j.value)",
    )?;
    let rows = query.query_map([id_list(ids)], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), (row.get(1)?, row.get(2)?)))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Tên chứa đầu vùng khớp, có phải tên chính không, và vùng khớp trong tên đó.
fn matched_name(found: &ObjectMatch) -> (&str, bool, [usize; 2]) {
    let separator = NAME_SEPARATOR.encode_utf16().count();
    let mut start = 0;
    for (index, name) in found.text.split(NAME_SEPARATOR).enumerate() {
        let end = start + name.encode_utf16().count();
        if found.match_utf16.start < end {
            return (name, index == 0, within(found, start, end));
        }
        start = end + separator;
    }
    (&found.text, true, within(found, 0, usize::MAX))
}

/// Câu chứa đầu vùng khớp, và vùng khớp trong câu đó.
fn matched_sentence(found: &ObjectMatch) -> (&str, [usize; 2]) {
    let mut start = 0;
    for sentence in found.text.split_sentence_bounds() {
        let end = start + sentence.encode_utf16().count();
        if found.match_utf16.start < end {
            let text = sentence.trim_start();
            let start = start + sentence.encode_utf16().count() - text.encode_utf16().count();
            return (text.trim_end(), within(found, start, end));
        }
        start = end;
    }
    (&found.text, within(found, 0, usize::MAX))
}

fn within(found: &ObjectMatch, start: usize, end: usize) -> [usize; 2] {
    let range = &found.match_utf16;
    [
        range.start.saturating_sub(start),
        range.end.min(end).saturating_sub(start),
    ]
}
