//! Đưa một ý tưởng vào hồ sơ Wiki (WIKI-05, 09 M2 §2): hồ sơ, trường, bí danh, neo và bản ghi
//! nguồn trong một giao dịch. Ý được kiểm qua sổ đối tượng; M2 không đọc bảng của M1.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    OWNER_PART, invalid,
    lifecycle::resolve_profile_in,
    profile::{NewProfile, ProfileHead, add_alias_in, editable_head, finish_edit, insert_profile},
    require_wiki_enabled,
    scope::ensure_reference,
    section::ensure_section,
    value::{
        AttributeValue, CurrentValue, WriteAttribute, read_current_values, write_attribute_in,
    },
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::{
            DocTarget,
            anchor::{self, AnchorRange, Boundary},
            body,
        },
    },
};

mod reader;
mod removal;
pub(super) use reader::read_idea_adoptions;
pub use removal::{AdoptionRef, remove_adoption, restore_adoption};

const IDEA_KIND: &str = "idea";
const SOURCE_ROLE: &str = "idea_source";
const FIRST_BINDING: i64 = 1;

/// Bản văn nội dung của ý và revision tác giả đang xem. Bên gọi lấy Doc từ M1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeenDoc {
    pub doc_id: DocId,
    pub revision_id: Uuid,
}

/// Vùng chọn trên revision đang xem, gồm biên đầu và loại trừ biên cuối.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdeaPart {
    pub start: Boundary,
    pub end: Boundary,
}

/// Ý nguồn. `doc` trống khi ý chỉ có tiêu đề; `part` trống là lấy cả ý.
#[derive(Clone, Debug)]
pub struct AdoptionSource {
    pub idea_id: Uuid,
    pub doc: Option<SeenDoc>,
    pub part: Option<IdeaPart>,
}

/// Nơi nhận: hồ sơ mới lấy ID theo lượt ghi, hoặc hồ sơ có sẵn (đi theo chuyển hướng gộp).
#[derive(Clone, Copy, Debug)]
pub enum AdoptionTarget<'a> {
    New {
        scope_id: Uuid,
        title: &'a str,
        type_codes: &'a [&'a str],
        summary: Option<&'a str>,
    },
    Existing {
        profile_id: Uuid,
    },
}

/// Cách ghi một trường khi hồ sơ đã có hoặc chưa có giá trị.
#[derive(Clone, Copy, Debug)]
pub enum FieldMode<'a> {
    /// Chỉ ghi khi trường đang trống.
    Set,
    /// Thay đúng hàng `attribute_id`, kèm giá trị tác giả đã xem.
    Replace { seen: &'a AttributeValue },
    /// Thêm hồ sơ vào trường trỏ nhiều hồ sơ, giữ các đích đang có.
    Append,
}

/// Một trường cần ghi. `attribute_id` của hàng mới do bên gọi cấp để gửi lại được.
#[derive(Clone, Copy, Debug)]
pub struct AdoptedField<'a> {
    pub attribute_id: Uuid,
    pub section_code: &'a str,
    pub attribute_code: &'a str,
    pub value: &'a AttributeValue,
    pub mode: FieldMode<'a>,
}

/// Một lượt đưa ý vào Wiki.
#[derive(Clone, Copy, Debug)]
pub struct AdoptIdea<'a> {
    pub op_id: OpId,
    pub source: &'a AdoptionSource,
    pub target: AdoptionTarget<'a>,
    pub fields: &'a [AdoptedField<'a>],
    pub aliases: &'a [&'a str],
}

/// Kết quả của lượt, giữ nguyên khi gửi lại cùng `op_id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdoptedIdea {
    pub adoption_id: Uuid,
    pub profile_id: Uuid,
}

/// Đưa ý vào hồ sơ. Không ghi bảng nào của M1. Lỗi ở bất kỳ bước nào bỏ cả lượt.
///
/// - `conflict.state`: `op_id` đã dùng cho nội dung khác.
/// - `conflict.stale`: ý đã sang revision khác, hoặc giá trị cần thay không còn như đã xem.
/// - `input.invalid`: sai phạm vi, vùng chọn, nhãn, mục hay kiểu; trường đang có giá trị khác mà
///   chỉ gửi `Set` (lý do `exists`). Lỗi của trường nêu `fields.<mã trường>`.
/// - `notfound.archived`: ý hoặc hồ sơ đang Lưu trữ; `module.off`: Wiki tắt.
pub fn adopt_idea(vault: &Vault, req: &AdoptIdea<'_>, now: UtcMs) -> Result<AdoptedIdea, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        // Trước mọi phép kiểm khác: từ lượt đầu tới nay ý có thể đã sửa, hồ sơ có thể đã gộp.
        if let Some(previous) = read_adoption(tx, req.op_id)? {
            return if previous.matches(tx, req)? {
                Ok(previous.result)
            } else {
                Err(AppError::new("conflict.state").with_detail("Adoption operation already used"))
            };
        }

        let idea = read_idea_scope(tx, req.source.idea_id)?;
        require_wiki_enabled(tx, idea.scope_id)?;
        if idea.archived {
            return Err(AppError::new("notfound.archived"));
        }
        require_current_doc(tx, idea.context_id, req.source)?;

        let head = open_target(vault, tx, &idea, req, now)?;
        for field in req.fields {
            adopt_field(tx, &head, field, now)
                .map_err(|error| name_field(error, field.attribute_code))?;
        }
        for alias in req.aliases {
            add_alias_in(vault, tx, &head, alias)?;
        }
        let anchor_id = create_source_anchor(tx, idea.context_id, req.source, now)?;

        let adoption_id = Uuid::new_v4();
        let doc = req.source.doc;
        tx.execute(
            "INSERT INTO wiki_adoptions
                (adoption_id, idea_id, idea_kind, profile_id, context_id, operation_id,
                 source_doc_id, source_revision_id, source_anchor_id, adopted_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                adoption_id.as_bytes(),
                req.source.idea_id.as_bytes(),
                IDEA_KIND,
                head.id.as_bytes(),
                idea.context_id.to_bytes(),
                req.op_id.to_bytes(),
                doc.map(|doc| doc.doc_id.to_bytes()),
                doc.map(|doc| *doc.revision_id.as_bytes()),
                anchor_id.map(|id| *id.as_bytes()),
                now,
            ],
        )?;
        // Nguồn mới cũng là thay đổi của hồ sơ, nên mỗi lượt luôn có đúng một sự kiện.
        finish_edit(tx, req.op_id, &head, now)?;
        Ok(AdoptedIdea {
            adoption_id,
            profile_id: head.id,
        })
    })
}

struct StoredAdoption {
    result: AdoptedIdea,
    idea_id: Uuid,
    doc: Option<SeenDoc>,
    anchor_id: Option<Uuid>,
}

impl StoredAdoption {
    /// So phần bản ghi nguồn có lưu. Hồ sơ so sau chuyển hướng; vùng chọn so với lần gắn đầu,
    /// vì neo có thể đã dời theo lượt sửa ý giữa hai lần gửi.
    fn matches(&self, conn: &Connection, req: &AdoptIdea<'_>) -> Result<bool, AppError> {
        if self.idea_id != req.source.idea_id || self.doc != req.source.doc {
            return Ok(false);
        }
        let requested = match req.target {
            AdoptionTarget::New { .. } => req.op_id.0,
            AdoptionTarget::Existing { profile_id } => profile_id,
        };
        if resolve_profile_in(conn, requested)? != resolve_profile_in(conn, self.result.profile_id)?
        {
            return Ok(false);
        }
        let (Some(anchor_id), Some(part)) = (self.anchor_id, &req.source.part) else {
            return Ok(self.anchor_id.is_none() && req.source.part.is_none());
        };
        let first = anchor::read_binding(conn, anchor_id, FIRST_BINDING)?.ok_or_else(|| {
            AppError::new("db.integrity").with_detail("Adoption anchor has no first binding")
        })?;
        Ok(first.range.start == part.start && first.range.end == part.end)
    }
}

fn read_adoption(conn: &Connection, op_id: OpId) -> Result<Option<StoredAdoption>, AppError> {
    let optional_id = |bytes: Option<[u8; 16]>| bytes.map(Uuid::from_bytes);
    Ok(conn
        .query_row(
            "SELECT adoption_id, profile_id, idea_id, source_doc_id, source_revision_id,
                    source_anchor_id
             FROM wiki_adoptions WHERE operation_id = ?1",
            [op_id.to_bytes()],
            |row| {
                let doc = optional_id(row.get(3)?).zip(optional_id(row.get(4)?));
                Ok(StoredAdoption {
                    result: AdoptedIdea {
                        adoption_id: Uuid::from_bytes(row.get(0)?),
                        profile_id: Uuid::from_bytes(row.get(1)?),
                    },
                    idea_id: Uuid::from_bytes(row.get(2)?),
                    doc: doc.map(|(doc_id, revision_id)| SeenDoc {
                        doc_id: DocId(doc_id),
                        revision_id,
                    }),
                    anchor_id: optional_id(row.get(5)?),
                })
            },
        )
        .optional()?)
}

struct IdeaScope {
    scope_id: Uuid,
    context_id: ContextId,
    archived: bool,
    in_library: bool,
}

fn read_idea_scope(conn: &Connection, idea_id: Uuid) -> Result<IdeaScope, AppError> {
    conn.query_row(
        "SELECT o.owner_scope_id, c.context_id, o.lifecycle = 'archived', s.scope_kind = 'library'
         FROM objects o JOIN scopes s ON s.scope_id = o.owner_scope_id
         JOIN contexts c ON c.scope_id = s.scope_id AND c.context_kind IN ('library', 'main')
         WHERE o.object_id = ?1 AND o.kind = ?2 AND o.presence = 'present'
           AND o.lifecycle <> 'purged_stub'",
        params![idea_id.as_bytes(), IDEA_KIND],
        |row| {
            Ok(IdeaScope {
                scope_id: Uuid::from_bytes(row.get(0)?),
                context_id: ContextId(Uuid::from_bytes(row.get(1)?)),
                archived: row.get(2)?,
                in_library: row.get(3)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object").with_detail("Idea not found"))
}

/// Ý đã sửa sau khi tác giả xem thì dừng, kể cả khi lấy cả ý: `anchor::create` nhận cả bản cũ.
fn require_current_doc(
    conn: &Connection,
    context_id: ContextId,
    source: &AdoptionSource,
) -> Result<(), AppError> {
    let Some(doc) = source.doc else {
        return if source.part.is_some() {
            Err(invalid("part"))
        } else {
            Ok(())
        };
    };
    let target = DocTarget {
        context_id,
        doc_id: doc.doc_id,
    };
    if body::read(conn, target)?.revision_id != doc.revision_id {
        return Err(AppError::new("conflict.stale").with_detail("Idea body has changed"));
    }
    Ok(())
}

fn open_target(
    vault: &Vault,
    tx: &Transaction<'_>,
    idea: &IdeaScope,
    req: &AdoptIdea<'_>,
    now: UtcMs,
) -> Result<ProfileHead, AppError> {
    let head = match req.target {
        AdoptionTarget::New {
            scope_id,
            title,
            type_codes,
            summary,
        } => {
            require_target_scope(tx, idea, scope_id)?;
            require_wiki_enabled(tx, scope_id)?;
            let id = req.op_id.0;
            // Không có bản ghi nguồn mà ID đã dùng: lượt cũ là việc khác, hoặc hồ sơ đã bị xóa.
            if tx
                .prepare("SELECT 1 FROM objects WHERE object_id = ?1")?
                .exists([id.as_bytes()])?
            {
                return Err(AppError::new("conflict.state")
                    .with_detail("Profile creation operation already used"));
            }
            let profile = NewProfile {
                op_id: req.op_id,
                scope_id,
                title,
                type_codes,
            };
            let summary = summary.filter(|text| !text.trim().is_empty());
            insert_profile(vault, tx, &profile, summary, now)?;
            editable_head(tx, id)?
        }
        AdoptionTarget::Existing { profile_id } => {
            let head = editable_head(tx, profile_id)?;
            require_target_scope(tx, idea, head.scope)?;
            head
        }
    };
    if head.scope != idea.scope_id {
        ensure_reference(tx, idea.scope_id, head.id, now)?;
    }
    Ok(head)
}

/// Ý của Truyện vào hồ sơ của chính Truyện đó hoặc Dùng chung; ý của Thư viện chỉ vào Dùng chung.
fn require_target_scope(
    conn: &Connection,
    idea: &IdeaScope,
    scope_id: Uuid,
) -> Result<(), AppError> {
    if scope_id == idea.scope_id {
        return Ok(());
    }
    let is_library = conn
        .prepare("SELECT 1 FROM scopes WHERE scope_id = ?1 AND scope_kind = 'library'")?
        .exists([scope_id.as_bytes()])?;
    if idea.in_library || !is_library {
        return Err(invalid("destination"));
    }
    Ok(())
}

fn adopt_field(
    tx: &Transaction<'_>,
    head: &ProfileHead,
    field: &AdoptedField<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    let current = read_current_values(tx, head, field.attribute_code)?;
    let own = current.iter().find(|row| row.id == field.attribute_id);
    match field.mode {
        FieldMode::Set => {
            // Tính theo mã trường: hai màn cùng thấy trống rồi cùng ghi không được ra hai hàng.
            if current.iter().any(|row| row.value == *field.value) {
                return Ok(());
            }
            if !current.is_empty() {
                return Err(occupied());
            }
            write_field(tx, head, field, None, field.value, now)
        }
        FieldMode::Replace { seen } => {
            let row = own.ok_or_else(changed_since_seen)?;
            if row.value == *field.value {
                return Ok(());
            }
            if row.value != *seen {
                return Err(changed_since_seen());
            }
            write_field(tx, head, field, Some(row), field.value, now)
        }
        FieldMode::Append => {
            let AttributeValue::Ref(added) = field.value else {
                return Err(invalid("mode"));
            };
            if own.is_none() && !current.is_empty() {
                return Err(occupied());
            }
            let mut targets = match own.map(|row| &row.value) {
                Some(AttributeValue::Ref(targets)) => targets.clone(),
                Some(_) => return Err(invalid("mode")),
                None => Vec::new(),
            };
            let before = targets.len();
            for &target in added {
                // Đích đang có đã được dời theo lượt gộp, nên so bằng ID hiện hành.
                let target = resolve_profile_in(tx, target)?;
                if !targets.contains(&target) {
                    targets.push(target);
                }
            }
            if own.is_some() && targets.len() == before {
                return Ok(());
            }
            write_field(tx, head, field, own, &AttributeValue::Ref(targets), now)
        }
    }
}

fn write_field(
    tx: &Transaction<'_>,
    head: &ProfileHead,
    field: &AdoptedField<'_>,
    row: Option<&CurrentValue>,
    value: &AttributeValue,
    now: UtcMs,
) -> Result<(), AppError> {
    if row.is_none() {
        ensure_section(tx, head, field.section_code)?;
    }
    write_attribute_in(
        tx,
        head,
        &WriteAttribute {
            id: field.attribute_id,
            profile_id: head.id,
            section_code: row.map_or(field.section_code, |row| &row.section_code),
            attribute_code: field.attribute_code,
            // Hàng đang có giữ nguyên chỗ trên trang; hàng mới xuống cuối mục.
            position: row.map(|row| row.position),
            exact: row.is_some(),
            value: Some(value),
        },
        now,
    )?;
    Ok(())
}

fn create_source_anchor(
    tx: &Transaction<'_>,
    context_id: ContextId,
    source: &AdoptionSource,
    now: UtcMs,
) -> Result<Option<Uuid>, AppError> {
    let (Some(doc), Some(part)) = (source.doc, &source.part) else {
        return Ok(None);
    };
    let target = DocTarget {
        context_id,
        doc_id: doc.doc_id,
    };
    let range = AnchorRange {
        revision_id: doc.revision_id,
        start: part.start.clone(),
        end: part.end.clone(),
    };
    let anchor_id = anchor::create(tx, target, SOURCE_ROLE, OWNER_PART, &range, now)?;
    // Vùng không có chữ nào thì không có gì để tô lại, và N3 không dò theo được khi ý đổi.
    let has_text = anchor::read_current(tx, anchor_id)?
        .and_then(|binding| binding.boundary_excerpt)
        .is_some_and(|text| !text.trim().is_empty());
    if !has_text {
        return Err(invalid("part"));
    }
    Ok(Some(anchor_id))
}

fn occupied() -> AppError {
    let mut error = invalid("value").with_detail("Field already has a different value");
    for field in error.fields.iter_mut().flatten() {
        field.reason_key = "exists".into();
    }
    error
}

fn changed_since_seen() -> AppError {
    let mut error =
        AppError::new("conflict.stale").with_detail("Field value has changed since it was read");
    error.fields = invalid("value").fields;
    error
}

/// Một lượt có tới 40 trường, nên lỗi phải nói đúng trường nào.
fn name_field(mut error: AppError, attribute_code: &str) -> AppError {
    for field in error.fields.iter_mut().flatten() {
        field.field = format!("fields.{attribute_code}");
    }
    error
}
