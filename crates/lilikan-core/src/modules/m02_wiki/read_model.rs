//! Dữ liệu đọc của danh sách và trang hồ sơ. Mọi hàm nhận kết nối của một ảnh chụp do lệnh giữ.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Number;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    catalog::builtin_types,
    definition::{ValueKind, find_option},
    lifecycle::resolve_profile_in,
    placement::LIVE_PLACEMENTS,
    profile::read_types,
    section::{owner_context, read_sections, read_suggestions},
    summary::{read_body_lines, written},
    value::{AttributeValue, decode},
};
use crate::{
    common::{UtcMs, error::AppError, id::VolumeId},
    foundation::n3_editor::DocTarget,
};

/// Tên khác tên chính của hồ sơ.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOtherName {
    /// Chuỗi tên.
    pub text: String,
    /// Là tên chính hoặc bí danh của một hồ sơ đã gộp vào hồ sơ này.
    pub merged: bool,
}

/// Một loại hồ sơ trong danh mục của phạm vi.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTypeEntry {
    /// Mã loại.
    pub code: String,
    /// Tên hiển thị.
    pub name: String,
    /// Loại có sẵn của ứng dụng.
    pub builtin: bool,
    /// Tác giả đã ẩn loại này.
    pub hidden: bool,
}

/// Hồ sơ được hỏi, khi nó đã gộp vào hồ sơ trả về.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiRedirectedFrom {
    /// ID được hỏi.
    pub id: Uuid,
    /// Tên của hồ sơ được hỏi, trống khi hồ sơ đó đã xóa vĩnh viễn.
    pub title: Option<String>,
}

/// Mục gợi ý theo loại của hồ sơ.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionSuggestion {
    /// Mã mục.
    pub code: String,
    /// Tên mục.
    pub name: String,
}

/// Mục của trang hồ sơ kèm các trường.
#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileSection {
    /// Mã mục.
    pub code: String,
    /// Tên mục, trống khi danh mục của phạm vi không có mã này.
    pub name: Option<String>,
    /// Mã mục cha của mục con.
    pub parent_code: Option<String>,
    /// Vị trí trên trang.
    pub position: i64,
    /// Mục đang thu gọn.
    pub collapsed: bool,
    /// Mục đang ẩn.
    pub hidden: bool,
    /// Mục đã thêm vào trang; `false` khi chỉ có vì còn giá trị.
    pub on_page: bool,
    /// Các trường của mục.
    pub fields: Vec<WikiProfileField>,
    /// Bài viết của mục, đích mở được ngay bằng `ed_doc_open`; vắng khi chưa viết. Hồ sơ Dùng chung
    /// dùng ngữ cảnh Thư viện, dù đang mở từ Truyện nào.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub body: Option<DocTarget>,
}

/// Một trường của hồ sơ và giá trị đã đọc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileField {
    /// ID hàng giá trị.
    pub attribute_id: Uuid,
    /// Mã trường.
    pub code: String,
    /// Nhãn trường, trống khi từ điển của phạm vi không có mã này.
    pub name: Option<String>,
    /// Kiểu giá trị, trống khi không xác định được.
    pub kind: Option<ValueKind>,
    /// Đơn vị của trường số.
    pub unit: Option<String>,
    /// Trường đã ẩn khỏi từ điển.
    pub hidden: bool,
    /// Vị trí trong mục.
    pub position: i64,
    /// Lần sửa cuối của giá trị.
    pub updated_utc_ms: UtcMs,
    /// Giá trị lưu không đọc được.
    pub unreadable: bool,
    /// Giá trị kèm chữ để hiện; `null` khi trống hoặc không đọc được.
    pub value: Option<WikiFieldValue>,
}

/// Giá trị của trường theo kiểu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiFieldValue {
    /// Chữ.
    Text { text: String },
    /// Số; đơn vị nằm ở trường.
    Number {
        #[ts(type = "number")]
        number: Number,
    },
    /// Ngày theo chữ tác giả đã nhập.
    Date { date: String },
    /// Lựa chọn và tên hiện hành, kể cả khi đã ẩn.
    Option {
        id: Uuid,
        name: String,
        hidden: bool,
    },
    /// Các hồ sơ được trỏ tới, theo thứ tự.
    Ref { targets: Vec<WikiRefTarget> },
}

/// Hồ sơ đích của một tham chiếu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiRefTarget {
    /// ID hồ sơ giữ lại sau khi gộp.
    pub id: Uuid,
    /// Tên hồ sơ, trống khi đã xóa vĩnh viễn.
    pub title: Option<String>,
    /// Các mã loại hồ sơ.
    pub types: Vec<String>,
    /// Hồ sơ đang trong Lưu trữ.
    pub archived: bool,
    /// Hồ sơ đã xóa vĩnh viễn.
    pub purged: bool,
}

/// Phần tóm tắt dùng chung của dòng danh sách và trang hồ sơ.
#[derive(Default)]
pub(super) struct Overview {
    pub scope_id: Uuid,
    pub story_title: Option<String>,
    pub summary: Option<String>,
    pub body_line: Option<String>,
    pub updated_utc_ms: UtcMs,
    pub shared: bool,
    pub volume_id: Option<VolumeId>,
}

/// Danh sách ID cho `ids` trong SQL, để mỗi phép đọc chạy một câu lệnh cho cả trang.
pub(super) fn id_list(ids: &[Uuid]) -> String {
    let ids: Vec<_> = ids.iter().map(|id| id.simple().to_string()).collect();
    serde_json::json!(ids).to_string()
}

/// Đọc tóm tắt (hoặc dòng đầu của bài khi chưa có tóm tắt), lần sửa cuối, nơi sở hữu và Quyển đang xếp của cả lô hồ sơ.
pub(super) fn read_overviews(
    conn: &Connection,
    ids: &[Uuid],
) -> Result<BTreeMap<Uuid, Overview>, AppError> {
    let mut query = conn.prepare(&format!(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1))
         SELECT p.profile_id, p.summary, s.scope_kind = 'library',
           max(p.updated_utc_ms, coalesce(
             (SELECT max(a.updated_utc_ms) FROM wiki_attributes a WHERE a.profile_id = p.profile_id),
             p.updated_utc_ms)), s.scope_id, st.title,
           ({LIVE_PLACEMENTS} AND wp.profile_id = p.profile_id)
         FROM ids JOIN wiki_profiles p ON p.profile_id = ids.id
         JOIN objects o ON o.object_id = p.profile_id
         JOIN scopes s ON s.scope_id = o.owner_scope_id LEFT JOIN stories st ON st.story_id = s.scope_id",
    ))?;
    let rows = query.query_map([id_list(ids)], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            Overview {
                scope_id: Uuid::from_bytes(row.get(4)?),
                story_title: row.get(5)?,
                summary: row.get(1)?,
                body_line: None,
                shared: row.get(2)?,
                updated_utc_ms: row.get(3)?,
                volume_id: row.get::<_, Option<_>>(6)?.map(VolumeId::from_bytes),
            },
        ))
    })?;
    let mut overviews: BTreeMap<_, Overview> = rows.collect::<Result<_, _>>()?;
    let blank: Vec<_> = overviews
        .iter()
        .filter(|(_, overview)| written(overview.summary.as_deref()).is_none())
        .map(|(id, _)| *id)
        .collect();
    if !blank.is_empty() {
        for (id, line) in read_body_lines(conn, &blank)? {
            if let Some(overview) = overviews.get_mut(&id) {
                overview.body_line = Some(line);
            }
        }
    }
    Ok(overviews)
}

/// Đọc tên khác của cả lô hồ sơ. Trùng từng ký tự thì giữ một, dấu đã gộp thắng;
/// trùng tên chính của hồ sơ thì bỏ.
pub(super) fn read_other_names(
    conn: &Connection,
    ids: &[Uuid],
) -> Result<BTreeMap<Uuid, Vec<WikiOtherName>>, AppError> {
    let mut query = conn.prepare(
        "WITH RECURSIVE ids AS (SELECT unhex(value) AS id FROM json_each(?1)),
         merged(id, target) AS (
           SELECT r.from_profile_id, ids.id FROM ids JOIN wiki_redirects r ON r.to_profile_id = ids.id
           UNION
           SELECT r.from_profile_id, m.target FROM merged m JOIN wiki_redirects r ON r.to_profile_id = m.id
         ),
         names(target, name_text, merged) AS (
           SELECT ids.id, n.name_text, 0 FROM ids JOIN wiki_names n ON n.profile_id = ids.id
           WHERE n.review_code = 'confirmed'
           UNION ALL
           SELECT m.target, p.title, 1 FROM merged m JOIN wiki_profiles p ON p.profile_id = m.id
           JOIN objects o ON o.object_id = m.id WHERE o.lifecycle <> 'purged_stub'
           UNION ALL
           SELECT m.target, n.name_text, 1 FROM merged m JOIN wiki_names n ON n.profile_id = m.id
           JOIN objects o ON o.object_id = m.id
           WHERE n.review_code = 'confirmed' AND o.lifecycle <> 'purged_stub'
         )
         SELECT n.target, n.name_text, max(n.merged)
         FROM names n JOIN wiki_profiles p ON p.profile_id = n.target
         WHERE n.name_text <> p.title
         GROUP BY n.target, n.name_text ORDER BY n.target, n.name_text",
    )?;
    let rows = query.query_map([id_list(ids)], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            WikiOtherName {
                text: row.get(1)?,
                merged: row.get(2)?,
            },
        ))
    })?;
    let mut names: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for row in rows {
        let (id, name) = row?;
        names.entry(id).or_default().push(name);
    }
    Ok(names)
}

/// Bảy loại có sẵn ghép với hàng của phạm vi, hàng trong bảng thắng. Loại tự đặt xếp sau, theo mã.
pub(super) fn read_type_catalog(
    conn: &Connection,
    scope_id: Option<Uuid>,
) -> Result<Vec<WikiTypeEntry>, AppError> {
    let active = super::wiki_reader::ACTIVE_SCOPES;
    // Thư viện trước, rồi ID dạng BLOB. Dòng đầu quyết định tên, mọi dòng quyết định ẩn.
    let mut query = conn.prepare(&format!(
        "SELECT c.type_code, c.name, c.builtin, c.hidden, s.scope_kind='library'
         FROM wiki_type_catalog c JOIN scopes s USING(scope_id)
         WHERE c.scope_id = ?1 OR (?1 IS NULL AND c.scope_id IN ({active}))
         ORDER BY s.scope_kind='library' DESC, c.scope_id"
    ))?;
    let rows = query.query_map([scope_id.as_ref().map(Uuid::as_bytes)], |row| {
        Ok((
            WikiTypeEntry {
                code: row.get(0)?,
                name: row.get(1)?,
                builtin: row.get(2)?,
                hidden: row.get(3)?,
            },
            row.get::<_, bool>(4)?,
        ))
    })?;
    let mut stored = BTreeMap::<String, WikiTypeEntry>::new();
    for row in rows {
        let (entry, library) = row?;
        // Không có dòng Thư viện thì loại dựng sẵn giữ tên và trạng thái hiện mặc định.
        if scope_id.is_none() && !library && entry.builtin && !stored.contains_key(&entry.code) {
            continue;
        }
        stored
            .entry(entry.code.clone())
            .and_modify(|old| old.hidden &= entry.hidden)
            .or_insert(entry);
    }
    let mut types: Vec<_> = builtin_types()?
        .iter()
        .map(|(code, name)| {
            stored.remove(code).unwrap_or_else(|| WikiTypeEntry {
                code: code.clone(),
                name: name.clone(),
                builtin: true,
                hidden: false,
            })
        })
        .collect();
    types.extend(stored.into_values());
    Ok(types)
}

/// Hồ sơ được hỏi khi khác hồ sơ hiện hành. Tên trống khi hồ sơ đó đã xóa vĩnh viễn.
pub(super) fn read_redirect(
    conn: &Connection,
    requested: Uuid,
    current: Uuid,
) -> Result<Option<WikiRedirectedFrom>, AppError> {
    if requested == current {
        return Ok(None);
    }
    Ok(Some(WikiRedirectedFrom {
        id: requested,
        title: read_head(conn, requested)?.title,
    }))
}

/// Mục gợi ý theo loại; Wiki tắt thì trống.
pub(super) fn suggest(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
) -> Result<Vec<WikiSectionSuggestion>, AppError> {
    let suggestions = match read_suggestions(conn, scope_id, profile_id) {
        // Hồ sơ của Truyện ở Lưu trữ chỉ đọc nên không có gì để gợi ý thêm (P-G31).
        Err(error) if matches!(error.code.as_str(), "module.off" | "notfound.archived") => {
            Vec::new()
        }
        result => result?,
    };
    Ok(suggestions
        .into_iter()
        .map(|section| WikiSectionSuggestion {
            code: section.code,
            name: section.name,
        })
        .collect())
}

/// Đọc mọi mục và mọi giá trị của hồ sơ, kể cả phần đang ẩn. Giá trị ở mục chưa thêm vào trang
/// nằm trong mục có `on_page = false`, xếp sau các mục trên trang theo mã.
pub(super) fn read_page(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
) -> Result<Vec<WikiProfileSection>, AppError> {
    let page = read_sections(conn, scope_id, profile_id, true)?;
    // Mọi bài của một hồ sơ ở cùng ngữ cảnh, nên chỉ tra một lần và chỉ khi có bài.
    let context = if page.iter().any(|section| section.body_doc_id.is_some()) {
        Some(owner_context(conn, scope_id)?)
    } else {
        None
    };
    let mut sections: Vec<_> = page
        .into_iter()
        .map(|section| WikiProfileSection {
            code: section.code,
            name: section.name,
            parent_code: section.parent_code,
            position: section.position,
            collapsed: section.collapsed,
            hidden: section.hidden,
            on_page: true,
            fields: Vec::new(),
            body: context
                .zip(section.body_doc_id)
                .map(|(context_id, doc_id)| DocTarget { context_id, doc_id }),
        })
        .collect();
    let mut off_page = BTreeMap::new();
    for row in read_field_rows(conn, scope_id, profile_id)? {
        let field = read_field(conn, scope_id, row.field, row.kind_code, &row.json)?;
        let section = match sections
            .iter_mut()
            .find(|item| item.code == row.section_code)
        {
            Some(section) => section,
            None => {
                off_page
                    .entry(row.section_code.clone())
                    .or_insert_with(|| WikiProfileSection {
                        code: row.section_code,
                        name: row.section_name,
                        parent_code: None,
                        position: 0,
                        collapsed: false,
                        hidden: false,
                        on_page: false,
                        fields: Vec::new(),
                        body: None,
                    })
            }
        };
        section.fields.push(field);
    }
    sections.extend(off_page.into_values());
    Ok(sections)
}

/// Một trường kèm mục và JSON đang lưu, để gộp hồ sơ so và chép đúng hàng.
pub(super) struct StoredField {
    pub section_code: String,
    pub section_name: Option<String>,
    pub json: String,
    pub field: WikiProfileField,
}

/// Mọi trường của hồ sơ theo thứ tự trên trang, kể cả trường ẩn và trường không đọc được.
pub(super) fn read_fields(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
) -> Result<Vec<StoredField>, AppError> {
    read_field_rows(conn, scope_id, profile_id)?
        .into_iter()
        .map(|row| {
            Ok(StoredField {
                field: read_field(conn, scope_id, row.field, row.kind_code, &row.json)?,
                section_code: row.section_code,
                section_name: row.section_name,
                json: row.json,
            })
        })
        .collect()
}

struct FieldRow {
    section_code: String,
    section_name: Option<String>,
    kind_code: Option<String>,
    json: String,
    field: WikiProfileField,
}

fn read_field_rows(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
) -> Result<Vec<FieldRow>, AppError> {
    let mut query = conn.prepare(
        "SELECT a.section_code, c.name, d.value_kind, a.value, a.attribute_id, a.attribute_code,
           d.name, d.unit, coalesce(d.hidden, 0), a.position, a.updated_utc_ms
         FROM wiki_attributes a
         LEFT JOIN wiki_attribute_defs d ON d.scope_id = ?2 AND d.attribute_code = a.attribute_code
         LEFT JOIN wiki_section_catalog c ON c.scope_id = ?2 AND c.section_code = a.section_code
         WHERE a.profile_id = ?1 ORDER BY a.position, a.attribute_code, a.attribute_id",
    )?;
    let rows = query.query_map(params![profile_id.as_bytes(), scope_id.as_bytes()], |row| {
        Ok(FieldRow {
            section_code: row.get(0)?,
            section_name: row.get(1)?,
            kind_code: row.get(2)?,
            json: row.get(3)?,
            field: WikiProfileField {
                attribute_id: Uuid::from_bytes(row.get(4)?),
                code: row.get(5)?,
                name: row.get(6)?,
                kind: None,
                unit: row.get(7)?,
                hidden: row.get(8)?,
                position: row.get(9)?,
                updated_utc_ms: row.get(10)?,
                unreadable: false,
                value: None,
            },
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Dữ liệu hỏng của một trường chỉ đánh dấu trường đó; lỗi khác của kho vẫn chuyển cho bên gọi.
fn read_field(
    conn: &Connection,
    scope_id: Uuid,
    mut field: WikiProfileField,
    kind_code: Option<String>,
    json: &str,
) -> Result<WikiProfileField, AppError> {
    // Thiếu định nghĩa hoặc kiểu lạ thì không biết cách đọc giá trị.
    field.kind = kind_code.and_then(|code| ValueKind::parse(&code).ok());
    let Some(kind) = field.kind else {
        field.unreadable = true;
        return Ok(field);
    };
    match read_value(conn, scope_id, &field, kind, json) {
        Ok(value) => field.value = value,
        Err(error) if error.code == "db.integrity" => field.unreadable = true,
        Err(error) => return Err(error),
    }
    Ok(field)
}

fn read_value(
    conn: &Connection,
    scope_id: Uuid,
    field: &WikiProfileField,
    kind: ValueKind,
    json: &str,
) -> Result<Option<WikiFieldValue>, AppError> {
    let (value, _) = decode(conn, field.attribute_id, kind, json)?;
    Ok(match value {
        AttributeValue::Text(text) => (!text.is_empty()).then_some(WikiFieldValue::Text { text }),
        AttributeValue::Date(date) => (!date.is_empty()).then_some(WikiFieldValue::Date { date }),
        AttributeValue::Number(number) => Some(WikiFieldValue::Number { number }),
        AttributeValue::Option(id) => {
            let option = find_option(conn, scope_id, &field.code, id)?.ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Missing option for wiki attribute")
            })?;
            Some(WikiFieldValue::Option {
                id,
                name: option.name,
                hidden: option.hidden,
            })
        }
        AttributeValue::Ref(targets) => {
            let targets = targets
                .into_iter()
                .map(|id| read_target(conn, id))
                .collect::<Result<Vec<_>, _>>()?;
            (!targets.is_empty()).then_some(WikiFieldValue::Ref { targets })
        }
    })
}

fn read_target(conn: &Connection, id: Uuid) -> Result<WikiRefTarget, AppError> {
    let id = resolve_profile_in(conn, id)?;
    let head = read_head(conn, id)?;
    Ok(WikiRefTarget {
        id,
        title: head.title,
        types: read_types(conn, id)?,
        archived: head.archived,
        purged: head.purged,
    })
}

#[derive(Default)]
struct Head {
    title: Option<String>,
    archived: bool,
    purged: bool,
}

/// Tên và vòng đời của đúng ID này, không đi theo chuyển hướng. Hồ sơ đã xóa vĩnh viễn không có tên.
fn read_head(conn: &Connection, id: Uuid) -> Result<Head, AppError> {
    Ok(conn
        .query_row(
            "SELECT CASE WHEN o.lifecycle <> 'purged_stub' THEN p.title END,
               o.lifecycle = 'archived', o.lifecycle = 'purged_stub'
             FROM objects o LEFT JOIN wiki_profiles p ON p.profile_id = o.object_id
             WHERE o.object_id = ?1",
            [id.as_bytes()],
            |row| {
                Ok(Head {
                    title: row.get(0)?,
                    archived: row.get(1)?,
                    purged: row.get(2)?,
                })
            },
        )
        .optional()?
        .unwrap_or_default())
}

/// Đọc mã nhãn của cả lô hồ sơ, mỗi hồ sơ theo thứ tự mã.
pub(super) fn read_types_of(
    conn: &Connection,
    ids: &[Uuid],
) -> Result<BTreeMap<Uuid, Vec<String>>, AppError> {
    let mut query = conn.prepare(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1))
         SELECT t.profile_id, t.type_code FROM ids JOIN wiki_profile_types t ON t.profile_id = ids.id
         ORDER BY t.profile_id, t.type_code",
    )?;
    let rows = query.query_map([id_list(ids)], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?))
    })?;
    let mut types: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for row in rows {
        let (id, code) = row?;
        types.entry(id).or_default().push(code);
    }
    Ok(types)
}
