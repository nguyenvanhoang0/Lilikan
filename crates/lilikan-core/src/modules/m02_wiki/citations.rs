//! M2 · Nguồn của hồ sơ: đoạn văn của Truyện mà tác giả gắn cho cả hồ sơ hoặc cho một trường.
//! Chữ thuộc bản văn, neo thuộc N3, «điều này lấy từ đâu» thuộc M2 (phiếu P-K20).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    OWNER_PART, invalid,
    lifecycle::resolve_profile_in,
    profile::{editable_head, read_head},
    require_wiki_enabled,
    text_links::{TextSpan, atomic, has_words, open_profile, open_story_doc, range_of, read_doc},
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::{
            DocTarget,
            anchor::{self, AnchorBinding, Attachment, ReturningAnchor},
        },
    },
};

mod reader;

pub use reader::{
    CitationChapter, CitationPlaceNow, CitedIdea, CitedText, ProfileCitations, list_citations,
};

/// Vai của neo giữ nguồn, tách khỏi neo của liên kết tên và của ý đưa vào hồ sơ.
pub(super) const CITATION_ROLE: &str = "wiki_citation";

/// Điều được gắn nguồn. Để dạng liệt kê vì sẽ có thêm loại đích.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CitationTarget {
    Profile {
        profile_id: Uuid,
    },
    Attribute {
        profile_id: Uuid,
        attribute_id: Uuid,
    },
}

impl CitationTarget {
    fn profile_id(self) -> Uuid {
        match self {
            Self::Profile { profile_id } | Self::Attribute { profile_id, .. } => profile_id,
        }
    }

    fn attribute_id(self) -> Option<Uuid> {
        match self {
            Self::Profile { .. } => None,
            Self::Attribute { attribute_id, .. } => Some(attribute_id),
        }
    }
}

/// Đoạn làm nguồn: vùng tác giả vừa chọn, hoặc neo cũ của một nguồn đã gỡ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CitationPlace {
    New {
        doc: DocTarget,
        span: TextSpan,
        expected_rev: Uuid,
    },
    /// Nhận cả neo đang mất chỗ: nguồn mất chỗ vẫn là nguồn, và Hoàn tác phải trả lại đủ.
    Anchor(Uuid),
}

#[derive(Clone, Debug)]
pub struct AddCitation {
    pub op_id: OpId,
    pub target: CitationTarget,
    pub place: CitationPlace,
}

/// `citation_id` khác `op_id` nghĩa là chỗ này đã là nguồn từ trước, lượt này không thêm hàng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddedCitation {
    pub citation_id: Uuid,
    pub anchor_id: Uuid,
}

/// Gắn một nguồn trong một giao dịch. Lỗi không để lại neo hay hàng nào.
///
/// Bản văn đã sang revision khác trả `conflict.stale`; `op_id` đã dùng cho nội dung khác trả
/// `conflict.state`. Vùng không có chữ, bản thảo ở Thư viện, trường không thuộc hồ sơ hoặc hồ sơ
/// của Truyện khác trả `input.invalid`; vùng mới trong Chương Lưu trữ, hoặc hồ sơ ở Lưu trữ trả
/// `notfound.archived`; Wiki tắt trả `module.off`.
pub fn add_citation(
    vault: &Vault,
    req: &AddCitation,
    now: UtcMs,
) -> Result<AddedCitation, AppError> {
    vault.write(DbFile::Workspace, |tx| add_citation_in(tx, req, now))
}

/// Như [`add_citation`] trong giao dịch của bên gọi.
pub fn add_citation_in(
    tx: &Transaction<'_>,
    req: &AddCitation,
    now: UtcMs,
) -> Result<AddedCitation, AppError> {
    if let Some(done) = repeated(tx, req)? {
        return Ok(done);
    }
    let (doc, story) = match &req.place {
        CitationPlace::New {
            doc, expected_rev, ..
        } => (*doc, open_story_doc(tx, *doc, *expected_rev)?),
        CitationPlace::Anchor(anchor_id) => {
            let doc = citation_anchor(tx, *anchor_id)?.target;
            let head = read_doc(tx, doc)?;
            if !head.is_story_text {
                return Err(invalid("anchor_id"));
            }
            require_wiki_enabled(tx, head.scope)?;
            (doc, head.scope)
        }
    };
    atomic(tx, || {
        let profile = open_profile(tx, story, req.target.profile_id(), now)?;
        let attribute = req.target.attribute_id();
        if let Some(attribute) = attribute
            && !tx
                .prepare_cached(
                    "SELECT 1 FROM wiki_attributes WHERE attribute_id = ?1 AND profile_id = ?2",
                )?
                .exists([attribute.as_bytes(), profile.as_bytes()])?
        {
            return Err(invalid("attribute_id"));
        }
        if let Some(done) = same_place(tx, profile, attribute, doc, &req.place)? {
            return Ok(done);
        }
        let anchor_id = match &req.place {
            CitationPlace::New {
                span, expected_rev, ..
            } => anchor::create(
                tx,
                doc,
                CITATION_ROLE,
                OWNER_PART,
                &range_of(span, *expected_rev),
                now,
            )?,
            CitationPlace::Anchor(anchor_id) => *anchor_id,
        };
        let binding = citation_anchor(tx, anchor_id)?;
        if !has_words(&binding) {
            return Err(invalid("place"));
        }
        tx.prepare_cached(
            "INSERT INTO wiki_citations
                (citation_id, profile_id, attribute_id, doc_id, anchor_id, binding_no)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?
        .execute(params![
            req.op_id.to_bytes(),
            profile.as_bytes(),
            attribute.as_ref().map(Uuid::as_bytes),
            doc.doc_id.to_bytes(),
            anchor_id.as_bytes(),
            binding.binding_no,
        ])?;
        Ok(AddedCitation {
            citation_id: req.op_id.0,
            anchor_id,
        })
    })
}

/// Gỡ một nguồn, giữ neo để Hoàn tác gắn lại đúng chỗ. Hồ sơ và bản văn không đổi.
///
/// `op_id` không có chỗ lưu: gửi lại, hay nguồn đã gỡ từ trước, đều cho cùng kết quả. Hồ sơ ở
/// Lưu trữ trả `notfound.archived`; Wiki tắt trả `module.off`.
pub fn remove_citation(vault: &Vault, _op_id: OpId, citation_id: Uuid) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let profile = tx
            .query_row(
                "SELECT profile_id FROM wiki_citations WHERE citation_id = ?1",
                [citation_id.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .optional()?;
        let Some(profile) = profile else {
            return Ok(());
        };
        editable_head(tx, profile)?;
        tx.execute(
            "DELETE FROM wiki_citations WHERE citation_id = ?1",
            [citation_id.as_bytes()],
        )?;
        Ok(())
    })
}

/// Bỏ neo không được trở lại dù chữ đã về đúng chỗ: cùng điều đó đã có nguồn khác đúng vùng này,
/// nên trở lại sẽ thành hai nguồn một chỗ. Neo vai khác được giữ nguyên cho bên khác xét.
pub(super) fn choose_returning(
    conn: &Connection,
    doc: DocTarget,
    mut returning: Vec<ReturningAnchor>,
) -> Result<Vec<ReturningAnchor>, AppError> {
    let ids: BTreeSet<_> = returning.iter().map(|anchor| anchor.anchor_id).collect();
    let mut statement = conn.prepare_cached(
        "SELECT a.anchor_id, b.attachment_code = 'lost', c.profile_id, c.attribute_id,
                b.start_paragraph_id, b.start_offset, b.end_paragraph_id, b.end_offset
         FROM wiki_citations c JOIN text_anchors a ON a.anchor_id = c.anchor_id
         JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
             AND b.binding_no = a.current_binding_no
         WHERE a.doc_id = ?1 AND a.context_id = ?2 AND a.owner_part = ?3 AND a.anchor_role = ?4
         ORDER BY a.created_utc_ms, a.anchor_id",
    )?;
    let mut rows = statement
        .query_map(
            params![
                doc.doc_id.to_bytes(),
                doc.context_id.to_bytes(),
                OWNER_PART,
                CITATION_ROLE
            ],
            |row| {
                let key = (
                    row.get::<_, [u8; 16]>(2)?,
                    row.get::<_, Option<[u8; 16]>>(3)?,
                    (row.get::<_, String>(4)?, row.get::<_, i64>(5)?),
                    (row.get::<_, String>(6)?, row.get::<_, i64>(7)?),
                );
                Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, bool>(1)?, key))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    // Nguồn đi theo đoạn vừa dán thì xét ở chỗ sắp tới, không phải chỗ đã mất (P-G63).
    let goals: BTreeMap<_, _> = returning
        .iter()
        .map(|anchor| (anchor.anchor_id, &anchor.range))
        .collect();
    for (id, _, (_, _, start, end)) in &mut rows {
        if let Some(goal) = goals.get(id) {
            *start = (goal.start.paragraph_id.clone(), goal.start.offset);
            *end = (goal.end.paragraph_id.clone(), goal.end.offset);
        }
    }
    let mut taken: BTreeSet<_> = rows
        .iter()
        .filter(|(_, lost, _)| !lost)
        .map(|(_, _, key)| key)
        .collect();
    let mut refused = BTreeSet::new();
    // Hai nguồn cùng mất, cùng trở lại một chỗ thì nguồn gắn trước được trở lại.
    for (id, lost, key) in &rows {
        if *lost && ids.contains(id) && !taken.insert(key) {
            refused.insert(*id);
        }
    }
    returning.retain(|anchor| !refused.contains(&anchor.anchor_id));
    Ok(returning)
}

/// Neo của liên kết tên, của ý hoặc của phần khác không phải một nguồn.
fn citation_anchor(conn: &Connection, anchor_id: Uuid) -> Result<AnchorBinding, AppError> {
    let binding = anchor::read_current(conn, anchor_id)?
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Citation anchor not found"))?;
    if binding.owner_part != OWNER_PART || binding.anchor_role != CITATION_ROLE {
        return Err(invalid("anchor_id"));
    }
    Ok(binding)
}

/// Nguồn đã có ở đúng chỗ này cho cùng điều này. Nguồn mất chỗ chỉ trùng khi gọi bằng chính neo đó.
fn same_place(
    conn: &Connection,
    profile: Uuid,
    attribute: Option<Uuid>,
    doc: DocTarget,
    place: &CitationPlace,
) -> Result<Option<AddedCitation>, AppError> {
    // Nguồn của hồ sơ đã gộp vào hiện ở cấp hồ sơ, nên cũng tính là đã có ở cấp đó.
    let mut statement = conn.prepare_cached(&format!(
        "{ORIGINS}
         SELECT c.citation_id, c.anchor_id FROM origins JOIN wiki_citations c ON c.profile_id = id
         WHERE c.doc_id = ?2 AND c.anchor_id IS NOT NULL
           AND (c.attribute_id IS ?3 OR (?3 IS NULL AND id <> ?1))
         ORDER BY c.citation_id"
    ))?;
    let rows = statement.query_map(
        params![
            profile.as_bytes(),
            doc.doc_id.to_bytes(),
            attribute.as_ref().map(Uuid::as_bytes)
        ],
        |row| {
            Ok(AddedCitation {
                citation_id: Uuid::from_bytes(row.get(0)?),
                anchor_id: Uuid::from_bytes(row.get(1)?),
            })
        },
    )?;
    let wanted = match place {
        CitationPlace::New { span, .. } => Some(span.clone()),
        CitationPlace::Anchor(anchor_id) => live_span(conn, *anchor_id)?,
    };
    for row in rows {
        let found = row?;
        let same_anchor = matches!(place, CitationPlace::Anchor(id) if *id == found.anchor_id);
        if same_anchor || (wanted.is_some() && live_span(conn, found.anchor_id)? == wanted) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn live_span(conn: &Connection, anchor_id: Uuid) -> Result<Option<TextSpan>, AppError> {
    let binding = citation_anchor(conn, anchor_id)?;
    Ok(
        (binding.attachment != Attachment::Lost).then_some(TextSpan {
            start: binding.range.start,
            end: binding.range.end,
        }),
    )
}

/// Nhận ra lượt đã ghi trước mọi phép kiểm khác, vì bản văn hay công tắc có thể đã đổi giữa hai
/// lần gửi. Cùng `op_id` mà khác nội dung trả `conflict.state`.
fn repeated(conn: &Connection, req: &AddCitation) -> Result<Option<AddedCitation>, AppError> {
    let row = conn
        .prepare_cached(
            "SELECT profile_id, attribute_id, anchor_id, binding_no FROM wiki_citations
             WHERE citation_id = ?1 AND anchor_id IS NOT NULL",
        )?
        .query_row([req.op_id.to_bytes()], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                row.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                Uuid::from_bytes(row.get(2)?),
                row.get::<_, i64>(3)?,
            ))
        })
        .optional()?;
    let Some((profile, attribute, anchor_id, binding_no)) = row else {
        return Ok(None);
    };
    let same_place = match &req.place {
        CitationPlace::New { doc, span, .. } => {
            let binding = anchor::read_binding(conn, anchor_id, binding_no)?.ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Citation has no anchor binding")
            })?;
            binding.target == *doc
                && binding.range.start == span.start
                && binding.range.end == span.end
        }
        CitationPlace::Anchor(id) => *id == anchor_id,
    };
    if !same_place
        || attribute != req.target.attribute_id()
        || resolve_profile_in(conn, profile)? != resolve_profile_in(conn, req.target.profile_id())?
    {
        return Err(AppError::new("conflict.state").with_detail("Citation operation already used"));
    }
    Ok(Some(AddedCitation {
        citation_id: req.op_id.0,
        anchor_id,
    }))
}

/// Hồ sơ hiện hành `?1` cùng mọi hồ sơ đã gộp vào nó. Gộp không dời hàng nên đọc theo chuyển hướng.
pub(super) const ORIGINS: &str = "WITH RECURSIVE origins(id) AS (
    SELECT ?1 UNION
    SELECT r.from_profile_id FROM origins JOIN wiki_redirects r ON r.to_profile_id = origins.id
 )";

/// Chép nguồn khi Sao chép hồ sơ: chỉ nguồn nằm trong Truyện đích, vì nguồn ở Truyện khác sẽ trỏ
/// ra ngoài phạm vi. Trả các nguồn bị bỏ lại. `fields` là trường cũ → trường của bản sao.
pub(super) fn copy_citations(
    tx: &Transaction<'_>,
    source: Uuid,
    copy: Uuid,
    story: Uuid,
    fields: &std::collections::BTreeMap<Uuid, Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let mut statement = tx.prepare(&format!(
        "{ORIGINS}
         SELECT c.citation_id, c.attribute_id, id = ?1,
                EXISTS (SELECT 1 FROM text_anchors a JOIN contexts x USING (context_id)
                        WHERE a.anchor_id = c.anchor_id AND x.scope_id = ?2)
         FROM origins JOIN wiki_citations c ON c.profile_id = id ORDER BY c.citation_id"
    ))?;
    let rows = statement
        .query_map(params![source.as_bytes(), story.as_bytes()], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                row.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                row.get::<_, bool>(2)?,
                row.get::<_, bool>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut omitted = Vec::new();
    for (id, attribute, own, in_story) in rows {
        // Trường của hồ sơ đã gộp không có ở bản sao; nguồn của nó vốn hiện ở cấp hồ sơ.
        let attribute = attribute.filter(|_| own);
        let copied = attribute.and_then(|old| fields.get(&old));
        if !in_story || (attribute.is_some() && copied.is_none()) {
            omitted.push(id);
            continue;
        }
        tx.execute(
            "INSERT INTO wiki_citations
                (citation_id, profile_id, attribute_id, source_id, doc_id, anchor_id, binding_no,
                 locator, note)
             SELECT ?2, ?3, ?4, source_id, doc_id, anchor_id, binding_no, locator, note
             FROM wiki_citations WHERE citation_id = ?1",
            params![
                id.as_bytes(),
                Uuid::new_v4().as_bytes(),
                copy.as_bytes(),
                copied.map(Uuid::as_bytes)
            ],
        )?;
    }
    Ok(omitted)
}

/// Đầu đọc dùng lại phép đọc hồ sơ hiện hành.
fn current_head(conn: &Connection, profile_id: Uuid) -> Result<Uuid, AppError> {
    read_head(conn, profile_id).map(|head| head.id)
}
