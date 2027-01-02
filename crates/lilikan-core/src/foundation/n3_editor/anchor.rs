//! Ca dùng neo văn bản của N3. Mỗi lần gắn đã ghi còn đọc được theo số. Lần gắn do lượt lưu tạo được
//! cập nhật tại chỗ khi neo hai đầu chỉ dời đầu mút (P-G36).
//! Nếu SQLite đã hủy giao dịch hoặc dọn điểm lưu thất bại, bên gọi phải trả lỗi để kết thúc lượt ghi.

use std::{collections::BTreeMap, sync::OnceLock};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::{DocTarget, n4_versions};
use crate::common::{
    UtcMs,
    breakpoint::breakpoint,
    error::{AppError, FieldError},
    id::{ContextId, DocId},
};

mod scan;
mod transfer;
pub(super) use scan::scan_saved_doc;
pub use scan::{
    AnchorProblem, AnchorSaveChange, AnchorSaveHook, AnchorSaveNotice, ReturningAnchor,
};
pub(in crate::foundation) use scan::{BindingNumbers, IncomingAnchor, take_incoming};
pub(in crate::foundation) use transfer::{
    Fate, MovedText, PlannedAnchor, plan as plan_transfer, transfer, undo_transfer,
};

/// Một biên theo ID đoạn và số Unicode scalar tính từ đầu đoạn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Boundary {
    pub paragraph_id: String,
    pub offset: i64,
}

/// Vùng thuộc một revision, gồm biên đầu và loại trừ biên cuối.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorRange {
    pub revision_id: Uuid,
    pub start: Boundary,
    pub end: Boundary,
}

/// Trạng thái của một lần gắn theo DDL N3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attachment {
    Exact,
    Relinked,
    Fuzzy,
    Lost,
}

impl Attachment {
    fn code(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Relinked => "relinked",
            Self::Fuzzy => "fuzzy",
            Self::Lost => "lost",
        }
    }

    /// Mã trong kho hay trong gói; mã lạ trả `None`.
    pub(in crate::foundation) fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "exact" => Self::Exact,
            "relinked" => Self::Relinked,
            "fuzzy" => Self::Fuzzy,
            "lost" => Self::Lost,
            _ => return None,
        })
    }
}

/// Lần gắn đọc được, cùng vai trò và chủ ghi của neo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorBinding {
    pub binding_no: i64,
    pub target: DocTarget,
    pub anchor_role: String,
    pub owner_part: String,
    pub range: AnchorRange,
    pub attachment: Attachment,
    pub boundary_excerpt: Option<String>,
}

/// Tạo neo và lần 1 `exact` trong giao dịch bên gọi.
/// Chủ hoặc vùng sai trả `input.invalid` trước khi ghi.
pub fn create(
    tx: &Transaction<'_>,
    target: DocTarget,
    anchor_role: &str,
    owner_part: &str,
    range: &AnchorRange,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    require_part(owner_part)?;
    let excerpt = validate_range(tx, target, range)?;
    let anchor_id = Uuid::new_v4();
    with_anchor_write(tx, || {
        tx.execute(
            "INSERT INTO text_anchors
                (anchor_id, doc_id, context_id, anchor_role, owner_part, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                anchor_id.as_bytes(),
                target.doc_id.to_bytes(),
                target.context_id.to_bytes(),
                anchor_role,
                owner_part,
                now,
            ],
        )?;
        append_binding(
            tx,
            anchor_id,
            target,
            range,
            Attachment::Exact,
            Some(&excerpt),
            now,
        )?;
        Ok(anchor_id)
    })
}

/// Gắn lại thành lần mới `relinked` hoặc `fuzzy`, giữ nguyên các lần cũ.
/// Khác chủ trả `conflict.state`, neo thiếu trả `notfound.object`, vùng hoặc trạng thái sai trả `input.invalid`.
pub fn relink(
    tx: &Transaction<'_>,
    anchor_id: Uuid,
    owner_part: &str,
    range: &AnchorRange,
    attachment: Attachment,
    now: UtcMs,
) -> Result<i64, AppError> {
    let previous = owned_current(tx, anchor_id, owner_part)?;
    if !matches!(attachment, Attachment::Relinked | Attachment::Fuzzy) {
        return Err(invalid("attachment_code"));
    }
    let excerpt = validate_range(tx, previous.target, range)?;
    with_anchor_write(tx, || {
        append_binding(
            tx,
            anchor_id,
            previous.target,
            range,
            attachment,
            Some(&excerpt),
            now,
        )
    })
}

/// Gắn lại các neo của một Doc vào vùng mà bên gọi đã tính trên đầu làm việc, mỗi neo một lần
/// `relinked`. Chỉ đọc bài một lần. Lỗi như [`relink`]; neo của Doc khác trả `input.invalid`.
pub fn relink_all(
    tx: &Transaction<'_>,
    target: DocTarget,
    owner_part: &str,
    places: &[(Uuid, Boundary, Boundary)],
    now: UtcMs,
) -> Result<(), AppError> {
    if places.is_empty() {
        return Ok(());
    }
    let revision = n4_versions::read_working_revision(tx, target.context_id, target.doc_id)?;
    let content = n4_versions::read_content(tx, &revision.content_key)?;
    let mut paragraphs = Vec::new();
    collect_paragraphs(&content, &mut paragraphs);
    for (anchor_id, start, end) in places {
        let previous = owned_current(tx, *anchor_id, owner_part)?;
        if previous.target != target {
            return Err(invalid("anchor_id"));
        }
        let range = AnchorRange {
            revision_id: revision.revision_id,
            start: start.clone(),
            end: end.clone(),
        };
        let excerpt = excerpt_in(&paragraphs, &range)?;
        relink_found(tx, *anchor_id, &previous, &range, Some(&excerpt), now)?;
    }
    Ok(())
}

/// Ghi lần `relinked` tại vùng mà lượt dò đã thấy trong bản vừa lưu, cùng chữ của vùng đó.
/// Không đọc lại Chương để kiểm vùng, vì một lượt lưu có thể dời hàng trăm neo.
fn relink_found(
    tx: &Transaction<'_>,
    anchor_id: Uuid,
    previous: &AnchorBinding,
    range: &AnchorRange,
    excerpt: Option<&str>,
    now: UtcMs,
) -> Result<i64, AppError> {
    with_anchor_write(tx, || {
        append_binding(
            tx,
            anchor_id,
            previous.target,
            range,
            Attachment::Relinked,
            excerpt,
            now,
        )
    })
}

/// Thêm lần `lost` bằng cách giữ nguyên revision, biên và trích đoạn hiện hành.
/// Khác chủ trả `conflict.state`, neo thiếu trả `notfound.object`.
pub fn mark_lost(
    tx: &Transaction<'_>,
    anchor_id: Uuid,
    owner_part: &str,
    now: UtcMs,
) -> Result<i64, AppError> {
    let previous = owned_current(tx, anchor_id, owner_part)?;
    with_anchor_write(tx, || {
        append_binding(
            tx,
            anchor_id,
            previous.target,
            &previous.range,
            Attachment::Lost,
            previous.boundary_excerpt.as_deref(),
            now,
        )
    })
}

/// Đọc qua con trỏ hiện hành trong cùng snapshot; thiếu neo hoặc lần gắn trả `None`.
pub fn read_current(conn: &Connection, anchor_id: Uuid) -> Result<Option<AnchorBinding>, AppError> {
    read(conn, anchor_id, None)
}

/// Đọc đúng lần gắn lịch sử của neo; số không tồn tại trả `None`.
pub fn read_binding(
    conn: &Connection,
    anchor_id: Uuid,
    binding_no: i64,
) -> Result<Option<AnchorBinding>, AppError> {
    read(conn, anchor_id, Some(binding_no))
}

fn read(
    conn: &Connection,
    anchor_id: Uuid,
    binding_no: Option<i64>,
) -> Result<Option<AnchorBinding>, AppError> {
    // Một lượt lưu đọc và ghi hàng trăm neo bằng cùng câu lệnh, nên giữ câu đã biên dịch.
    let binding = conn
        .prepare_cached(
            "SELECT b.binding_no, a.context_id, a.doc_id, a.anchor_role, a.owner_part,
                    b.revision_id, b.start_paragraph_id, b.start_offset,
                    b.end_paragraph_id, b.end_offset, b.attachment_code, b.boundary_excerpt
             FROM text_anchors a
             JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
                 AND b.binding_no = COALESCE(?2, a.current_binding_no)
             WHERE a.anchor_id = ?1",
        )?
        .query_row(params![anchor_id.as_bytes(), binding_no], |row| {
            let code: String = row.get(10)?;
            let Some(attachment) = Attachment::from_code(&code) else {
                return Ok(Err(
                    AppError::new("db.integrity").with_detail("Invalid attachment code")
                ));
            };
            Ok(Ok(AnchorBinding {
                binding_no: row.get(0)?,
                target: DocTarget {
                    context_id: ContextId(Uuid::from_bytes(row.get(1)?)),
                    doc_id: DocId(Uuid::from_bytes(row.get(2)?)),
                },
                anchor_role: row.get(3)?,
                owner_part: row.get(4)?,
                range: AnchorRange {
                    revision_id: Uuid::from_bytes(row.get(5)?),
                    start: Boundary {
                        paragraph_id: row.get(6)?,
                        offset: row.get(7)?,
                    },
                    end: Boundary {
                        paragraph_id: row.get(8)?,
                        offset: row.get(9)?,
                    },
                },
                attachment,
                boundary_excerpt: row.get(11)?,
            }))
        })
        .optional()?;
    binding.transpose()
}

fn owned_current(
    conn: &Connection,
    anchor_id: Uuid,
    owner_part: &str,
) -> Result<AnchorBinding, AppError> {
    let binding = read_current(conn, anchor_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
    if binding.owner_part != owner_part {
        return Err(AppError::new("conflict.state"));
    }
    require_part(owner_part)?;
    Ok(binding)
}

fn with_anchor_write<T>(
    tx: &Transaction<'_>,
    write: impl FnOnce() -> Result<T, AppError>,
) -> Result<T, AppError> {
    // Một ca dùng lỗi không được để lại nửa lần gắn, kể cả khi bên gọi tiếp tục giao dịch.
    tx.execute_batch("SAVEPOINT n3_anchor_write")?;
    let result = write().and_then(|value| {
        tx.execute_batch("RELEASE n3_anchor_write")?;
        Ok(value)
    });
    // SQLITE_FULL có thể đã lùi cả giao dịch. Khi đó giữ lỗi ghi ban đầu.
    if result.is_err()
        && !tx.is_autocommit()
        && let Err(cleanup_error) =
            tx.execute_batch("ROLLBACK TO n3_anchor_write; RELEASE n3_anchor_write")
    {
        // Nếu không còn lùi riêng được lần gắn dở, hủy cả lượt ghi của bên gọi.
        if !tx.is_autocommit() {
            tx.execute_batch("ROLLBACK")?;
        }
        return Err(cleanup_error.into());
    }
    result
}

fn append_binding(
    tx: &Transaction<'_>,
    anchor_id: Uuid,
    target: DocTarget,
    range: &AnchorRange,
    attachment: Attachment,
    excerpt: Option<&str>,
    now: UtcMs,
) -> Result<i64, AppError> {
    let previous: i64 = tx
        .prepare_cached(
            "SELECT COALESCE(MAX(binding_no), 0) FROM anchor_revisions WHERE anchor_id = ?1",
        )?
        .query_row([anchor_id.as_bytes()], |row| row.get(0))?;
    let next = previous.checked_add(1).ok_or_else(|| {
        AppError::new("db.integrity").with_detail("Anchor binding number overflow")
    })?;
    tx.prepare_cached(
        "INSERT INTO anchor_revisions
            (anchor_id, binding_no, doc_id, revision_id, start_paragraph_id, start_offset,
             end_paragraph_id, end_offset, boundary_excerpt, attachment_code, bound_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
    )?
    .execute(params![
        anchor_id.as_bytes(),
        next,
        target.doc_id.to_bytes(),
        range.revision_id.as_bytes(),
        range.start.paragraph_id,
        range.start.offset,
        range.end.paragraph_id,
        range.end.offset,
        excerpt,
        attachment.code(),
        now,
    ])?;
    breakpoint!("n3.anchor.before_current_binding");
    tx.prepare_cached("UPDATE text_anchors SET current_binding_no = ?2 WHERE anchor_id = ?1")?
        .execute(params![anchor_id.as_bytes(), next])?;
    Ok(next)
}

fn validate_range(
    conn: &Connection,
    target: DocTarget,
    range: &AnchorRange,
) -> Result<String, AppError> {
    let revision = n4_versions::find_visible_revision(
        conn,
        target.context_id,
        target.doc_id,
        range.revision_id,
    )?
    .ok_or_else(|| invalid("revision_id"))?;
    let content = n4_versions::read_content(conn, &revision.content_key)?;
    let mut paragraphs = Vec::new();
    collect_paragraphs(&content, &mut paragraphs);
    excerpt_in(&paragraphs, range)
}

pub(super) fn excerpt_in(paragraphs: &[&Value], range: &AnchorRange) -> Result<String, AppError> {
    let start = locate(paragraphs, &range.start, "start")?;
    let end = locate(paragraphs, &range.end, "end")?;
    if start > end {
        return Err(invalid("end"));
    }

    let mut excerpt = String::new();
    for (index, paragraph) in paragraphs.iter().enumerate().take(end.0 + 1).skip(start.0) {
        if index != start.0 {
            excerpt.push('\n');
        }
        let text = paragraph_text(paragraph);
        let from = if index == start.0 { start.1 } else { 0 };
        let to = if index == end.0 {
            end.1
        } else {
            text.chars().count()
        };
        excerpt.extend(text.chars().skip(from).take(to - from));
    }
    Ok(excerpt)
}

/// Thứ tự đoạn từ 0 trên đầu làm việc của Doc trong cùng snapshot.
/// Trả lỗi đọc revision hoặc nội dung của N4 nếu không lấy được đầu làm việc.
pub fn paragraph_order(
    conn: &Connection,
    target: DocTarget,
) -> Result<BTreeMap<String, usize>, AppError> {
    let revision = n4_versions::read_working_revision(conn, target.context_id, target.doc_id)?;
    let content = n4_versions::read_content(conn, &revision.content_key)?;
    let mut paragraphs = Vec::new();
    collect_paragraphs(&content, &mut paragraphs);
    Ok(paragraphs
        .into_iter()
        .enumerate()
        .filter_map(|(index, node)| {
            node["attrs"]["id"]
                .as_str()
                .map(|id| (id.to_owned(), index))
        })
        .collect())
}

pub(super) fn collect_paragraphs<'a>(node: &'a Value, paragraphs: &mut Vec<&'a Value>) {
    if matches!(node["type"].as_str(), Some("paragraph" | "heading")) {
        paragraphs.push(node);
    }
    if let Some(children) = node["content"].as_array() {
        for child in children {
            collect_paragraphs(child, paragraphs);
        }
    }
}

fn locate(
    paragraphs: &[&Value],
    boundary: &Boundary,
    field: &str,
) -> Result<(usize, usize), AppError> {
    let index = paragraphs
        .iter()
        .position(|paragraph| paragraph["attrs"]["id"].as_str() == Some(&boundary.paragraph_id))
        .ok_or_else(|| invalid(field))?;
    let offset = usize::try_from(boundary.offset)
        .ok()
        .filter(|offset| *offset <= paragraph_text(paragraphs[index]).chars().count())
        .ok_or_else(|| invalid(field))?;
    Ok((index, offset))
}

/// Các đoạn có ID của một bản văn, theo thứ tự đọc, kèm chữ đúng như biên neo và con trỏ đếm: nút xuống
/// dòng là một ký tự `\n`, nút khác chữ không chiếm ký tự nào.
pub(crate) fn paragraph_texts(content: &Value) -> impl Iterator<Item = (&str, String)> {
    let mut paragraphs = Vec::new();
    collect_paragraphs(content, &mut paragraphs);
    paragraphs
        .into_iter()
        .filter_map(|node| Some((node["attrs"]["id"].as_str()?, paragraph_text(node))))
}

pub(super) fn paragraph_text(paragraph: &Value) -> String {
    paragraph["content"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|inline| match inline["type"].as_str() {
            Some("text") => inline["text"].as_str().unwrap_or_default(),
            Some("hardBreak") => "\n",
            _ => "",
        })
        .collect()
}

#[derive(Deserialize)]
struct PartCatalog {
    #[serde(rename = "phan")]
    parts: BTreeMap<String, String>,
}

fn require_part(owner_part: &str) -> Result<(), AppError> {
    static CATALOG: OnceLock<Result<PartCatalog, String>> = OnceLock::new();
    let catalog = CATALOG
        .get_or_init(|| {
            toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
            )))
            .map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(|error| AppError::new("internal.bug").with_detail(error))?;
    if !catalog.parts.contains_key(owner_part) {
        return Err(invalid("owner_part"));
    }
    Ok(())
}

fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.to_owned(),
        reason_key: "invalid".to_owned(),
    }]);
    error
}
