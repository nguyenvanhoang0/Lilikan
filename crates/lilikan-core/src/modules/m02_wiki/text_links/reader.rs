//! Đọc các chỗ có neo tên cùng quyết định đang hiệu lực. Mọi chỗ của một Doc đi trong một câu SQL,
//! để số câu không tăng theo số liên kết.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{DecidedAs, NAME_ROLE, OWNER_PART, TextSpan, resolve_profile_in};
use crate::{
    common::error::AppError,
    foundation::n3_editor::{
        DocTarget,
        anchor::{Attachment, Boundary, paragraph_order},
    },
};

/// Hồ sơ hiện hành của liên kết và tên đang dùng.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedProfileName {
    pub profile_id: Uuid,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceDecision {
    Confirmed(LinkedProfileName),
    Rejected,
}

/// Một chỗ còn gắn được trong bản văn hiện hành.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedPlace {
    pub anchor_id: Uuid,
    pub link_id: Uuid,
    pub span: TextSpan,
    pub attachment: Attachment,
    pub decision: PlaceDecision,
}

/// Một chỗ đã mất, còn giữ chữ trích để tác giả nhận ra và gắn lại.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostPlace {
    pub anchor_id: Uuid,
    pub link_id: Uuid,
    pub excerpt: String,
    pub decision: PlaceDecision,
}

/// `links` theo vị trí trong bản văn, gồm cả chỗ đã từ chối. `lost` theo lúc tạo neo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextLinks {
    pub links: Vec<LinkedPlace>,
    pub lost: Vec<LostPlace>,
}

/// Neo tên cùng quyết định đang hiệu lực. `decided` trống khi chưa quyết định, đã hoàn tác, hoặc
/// hồ sơ đích đã bị xóa vĩnh viễn.
pub(in crate::modules::m02_wiki) struct StoredPlace {
    pub anchor_id: Uuid,
    pub attachment: Attachment,
    pub decided: Option<DecidedAs>,
    pub span: TextSpan,
    link_id: Option<Uuid>,
    excerpt: String,
    title: Option<String>,
}

impl StoredPlace {
    pub fn is_confirmed(&self) -> bool {
        matches!(self.decided, Some(DecidedAs::Confirmed { .. }))
    }

    pub fn covers_exactly(&self, span: &TextSpan) -> bool {
        self.span == *span
    }

    /// Chỗ này còn neo và không cho gắn neo khác vào vùng `span`. Chỗ đã từ chối cũng là một chỗ có
    /// neo riêng: gắn trùng khít sẽ thành hai neo một chỗ.
    pub fn blocks(&self, span: &TextSpan) -> bool {
        (self.is_confirmed() && self.overlaps(span))
            || (self.decided.is_some() && self.covers_exactly(span))
    }

    /// Hai vùng nửa mở trong cùng một đoạn. Kề nhau không tính là chồng.
    pub fn overlaps(&self, span: &TextSpan) -> bool {
        self.span.start.paragraph_id == span.start.paragraph_id
            && self.span.start.offset < span.end.offset
            && span.start.offset < self.span.end.offset
    }
}

// Lấy quyết định mới nhất trước khi xét xác nhận hay từ chối, như `linked_profiles`.
const PLACES: &str = "WITH RECURSIVE
    place AS MATERIALIZED (
        SELECT a.anchor_id, a.created_utc_ms, b.start_paragraph_id, b.start_offset,
               b.end_paragraph_id, b.end_offset, b.attachment_code, b.boundary_excerpt,
               (SELECT d.link_id FROM wiki_text_links d
                WHERE d.anchor_id = a.anchor_id AND d.context_id = a.context_id
                  AND d.binding_no <= a.current_binding_no
                ORDER BY d.binding_no DESC LIMIT 1) AS link_id
        FROM text_anchors a JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
            AND b.binding_no = a.current_binding_no
        WHERE a.doc_id = ?1 AND a.context_id = ?2 AND a.owner_part = ?3 AND a.anchor_role = ?4
          AND (?5 IS NULL OR b.start_paragraph_id = ?5)
    ),
    route(origin, id) AS (
        SELECT l.profile_id, l.profile_id FROM place JOIN wiki_text_links l USING (link_id)
        WHERE l.profile_id IS NOT NULL
        UNION
        SELECT route.origin, r.to_profile_id
        FROM route JOIN wiki_redirects r ON r.from_profile_id = route.id
    ),
    destination AS MATERIALIZED (
        SELECT route.origin, p.profile_id, p.title
        FROM route JOIN wiki_profiles p ON p.profile_id = route.id
        JOIN objects o ON o.object_id = p.profile_id AND o.lifecycle <> 'purged_stub'
        WHERE NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = route.id)
    )
    SELECT place.anchor_id, place.start_paragraph_id, place.start_offset, place.end_paragraph_id,
           place.end_offset, place.attachment_code, place.boundary_excerpt, l.link_id,
           l.confirm_code, destination.profile_id, destination.title
    FROM place LEFT JOIN wiki_text_links l ON l.link_id = place.link_id
    LEFT JOIN destination ON destination.origin = l.profile_id
    ORDER BY place.created_utc_ms, place.anchor_id";

/// Mọi neo tên của Doc, hoặc chỉ của một đoạn, theo lúc tạo. Gồm cả neo mất và neo chưa quyết định.
pub(in crate::modules::m02_wiki) fn read_places(
    conn: &Connection,
    target: DocTarget,
    paragraph_id: Option<&str>,
) -> Result<Vec<StoredPlace>, AppError> {
    let mut statement = conn.prepare_cached(PLACES)?;
    let mut rows = statement.query(params![
        target.doc_id.to_bytes(),
        target.context_id.to_bytes(),
        OWNER_PART,
        NAME_ROLE,
        paragraph_id
    ])?;
    let mut places = Vec::new();
    while let Some(row) = rows.next()? {
        let code: Option<String> = row.get(8)?;
        let profile_id = optional_id(row.get(9)?);
        places.push(StoredPlace {
            anchor_id: Uuid::from_bytes(row.get(0)?),
            span: TextSpan {
                start: Boundary {
                    paragraph_id: row.get(1)?,
                    offset: row.get(2)?,
                },
                end: Boundary {
                    paragraph_id: row.get(3)?,
                    offset: row.get(4)?,
                },
            },
            attachment: attachment(&row.get::<_, String>(5)?)?,
            excerpt: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
            link_id: optional_id(row.get(7)?),
            decided: code
                .as_deref()
                .and_then(|code| decided_as(code, profile_id)),
            title: row.get(10)?,
        });
    }
    Ok(places)
}

pub(super) fn list(conn: &Connection, target: DocTarget) -> Result<TextLinks, AppError> {
    let places = read_places(conn, target, None)?;
    let mut result = TextLinks::default();
    for place in places {
        let (Some(link_id), Some(decided)) = (place.link_id, place.decided) else {
            continue;
        };
        let decision = match decided {
            DecidedAs::Rejected => PlaceDecision::Rejected,
            DecidedAs::Confirmed { profile_id } => PlaceDecision::Confirmed(LinkedProfileName {
                profile_id,
                title: place.title.unwrap_or_default(),
            }),
        };
        if place.attachment == Attachment::Lost {
            result.lost.push(LostPlace {
                anchor_id: place.anchor_id,
                link_id,
                excerpt: place.excerpt,
                decision,
            });
        } else {
            result.links.push(LinkedPlace {
                anchor_id: place.anchor_id,
                link_id,
                span: place.span,
                attachment: place.attachment,
                decision,
            });
        }
    }
    if !result.links.is_empty() {
        let order = paragraph_order(conn, target)?;
        result.links.sort_by_key(|link| {
            // Đoạn không còn trong bản văn xếp cuối, chờ lượt lưu kế đánh dấu mất.
            let paragraph = order.get(&link.span.start.paragraph_id).copied();
            (
                paragraph.unwrap_or(usize::MAX),
                link.span.start.offset,
                link.span.end.offset,
            )
        });
    }
    Ok(result)
}

/// Quyết định có trước lần gắn đã cho, để lượt gửi lại trả đúng điều màn cần cho Hoàn tác.
pub(super) fn decision_before(
    conn: &Connection,
    anchor_id: Uuid,
    binding_no: i64,
) -> Result<Option<DecidedAs>, AppError> {
    let row = conn
        .prepare_cached(
            "SELECT confirm_code, profile_id FROM wiki_text_links
             WHERE anchor_id = ?1 AND binding_no < ?2 ORDER BY binding_no DESC LIMIT 1",
        )?
        .query_row(params![anchor_id.as_bytes(), binding_no], |row| {
            Ok((row.get::<_, String>(0)?, optional_id(row.get(1)?)))
        })
        .optional()?;
    let Some((code, profile)) = row else {
        return Ok(None);
    };
    let profile = profile.map(|id| resolve_profile_in(conn, id)).transpose()?;
    let present = match profile {
        Some(id) => conn
            .prepare_cached(
                "SELECT 1 FROM objects WHERE object_id = ?1 AND lifecycle <> 'purged_stub'",
            )?
            .exists([id.as_bytes()])?,
        None => false,
    };
    Ok(decided_as(&code, profile.filter(|_| present)))
}

fn decided_as(code: &str, profile_id: Option<Uuid>) -> Option<DecidedAs> {
    match (code, profile_id) {
        ("rejected", _) => Some(DecidedAs::Rejected),
        ("confirmed", Some(profile_id)) => Some(DecidedAs::Confirmed { profile_id }),
        _ => None,
    }
}

fn optional_id(bytes: Option<[u8; 16]>) -> Option<Uuid> {
    bytes.map(Uuid::from_bytes)
}

fn attachment(code: &str) -> Result<Attachment, AppError> {
    match code {
        "exact" => Ok(Attachment::Exact),
        "relinked" => Ok(Attachment::Relinked),
        "fuzzy" => Ok(Attachment::Fuzzy),
        "lost" => Ok(Attachment::Lost),
        _ => Err(AppError::new("db.integrity").with_detail("Invalid attachment code")),
    }
}
