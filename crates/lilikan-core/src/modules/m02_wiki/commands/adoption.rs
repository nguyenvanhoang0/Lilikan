//! Lệnh đưa ý tưởng vào hồ sơ (phiếu P-M94, P-E45). Adapter lấy Doc và vị trí chữ của ý từ M1, vì
//! M2 không đọc bảng của M1.
use rusqlite::{Connection, OptionalExtension};

use super::super::{
    AdoptIdea, AdoptedField, AdoptionRef, AdoptionSource, AdoptionTarget, FieldMode, IdeaPart,
    SeenDoc, adoption, invalid, require_wiki_enabled, value::AttributeValue,
};
use super::{AppError, Deserialize, OpId, Serialize, TS, UtcMs, Uuid, Vault, WikiAttributeInput};
use crate::{
    common::id::ContextId,
    contracts::wiki::v1::IdeaAdoptionsRequest,
    foundation::n3_editor::anchor::{self, Boundary},
};

/// Vùng chữ trong chuỗi nội dung mà `idea_get` trả, gồm biên đầu và loại trừ biên cuối.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaSelection {
    /// Vị trí đầu, tính theo đơn vị UTF-16.
    pub start: u32,
    /// Vị trí cuối, tính theo đơn vị UTF-16.
    pub end: u32,
}

/// Hồ sơ nhận ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiIdeaDestination {
    /// Hồ sơ mới, lấy ID theo lượt ghi.
    New {
        /// Truyện của ý hoặc Thư viện.
        scope_id: Uuid,
        /// Tên chính.
        title: String,
        /// Các mã loại hồ sơ.
        type_codes: Vec<String>,
        /// Tóm tắt.
        #[ts(optional)]
        summary: Option<String>,
    },
    /// Hồ sơ có sẵn.
    Existing { profile_id: Uuid },
}

/// Cách ghi một trường.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiIdeaFieldMode {
    /// Chỉ ghi khi trường đang trống.
    Set,
    /// Thay giá trị tác giả đã xem.
    Replace { seen: WikiAttributeInput },
    /// Thêm hồ sơ vào trường trỏ nhiều hồ sơ.
    Append,
}

/// Một trường ghi cùng lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaField {
    /// ID hàng đang có, hoặc ID mới do màn cấp.
    pub attribute_id: Uuid,
    /// Mã mục.
    pub section_code: String,
    /// Mã trường.
    pub attribute_code: String,
    /// Giá trị.
    pub value: WikiAttributeInput,
    /// Cách ghi.
    pub mode: WikiIdeaFieldMode,
}

/// Yêu cầu đưa ý vào hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Mốc nội dung mà `idea_get` đã trả. Chỉ trống khi `idea_get` trả trống.
    pub expected_rev: Option<Uuid>,
    /// Phần của ý được đưa vào. Trống là cả ý.
    pub selection: Option<WikiIdeaSelection>,
    /// Hồ sơ nhận.
    pub destination: WikiIdeaDestination,
    /// Các trường ghi cùng lượt.
    pub fields: Vec<WikiIdeaField>,
    /// Bí danh thêm cùng lượt.
    pub aliases: Vec<String>,
}

/// Kết quả đưa ý vào hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptRes {
    /// ID lượt đưa vào.
    pub adoption_id: Uuid,
    /// ID hồ sơ nhận.
    pub profile_id: Uuid,
}

/// Đưa ý vào hồ sơ. `doc` và `part` do adapter lấy từ M1 theo `expected_rev` và `selection`.
/// Giữ nguyên lỗi của [`adoption::adopt_idea`]; lỗi vùng chọn nêu trường `selection`.
pub fn wiki_idea_adopt(
    vault: &Vault,
    req: WikiIdeaAdoptReq,
    doc: Option<SeenDoc>,
    part: Option<IdeaPart>,
    now: UtcMs,
) -> Result<WikiIdeaAdoptRes, AppError> {
    // Ý không có Doc thì không có chữ để chọn.
    if req.selection.is_some() != part.is_some() {
        return Err(invalid("selection"));
    }
    let source = AdoptionSource {
        idea_id: req.idea_id,
        doc,
        part,
    };
    let type_codes: Vec<&str>;
    let target = match &req.destination {
        WikiIdeaDestination::New {
            scope_id,
            title,
            type_codes: codes,
            summary,
        } => {
            type_codes = codes.iter().map(String::as_str).collect();
            AdoptionTarget::New {
                scope_id: *scope_id,
                title,
                type_codes: &type_codes,
                summary: summary.as_deref(),
            }
        }
        WikiIdeaDestination::Existing { profile_id } => AdoptionTarget::Existing {
            profile_id: *profile_id,
        },
    };
    let fields: Vec<_> = req.fields.into_iter().map(FieldInput::from).collect();
    let fields: Vec<_> = fields.iter().map(FieldInput::as_adopted).collect();
    let aliases: Vec<_> = req.aliases.iter().map(String::as_str).collect();
    let adopted = adoption::adopt_idea(
        vault,
        &AdoptIdea {
            op_id: req.op_id,
            source: &source,
            target,
            fields: &fields,
            aliases: &aliases,
        },
        now,
    )
    .map_err(name_selection)?;
    Ok(WikiIdeaAdoptRes {
        adoption_id: adopted.adoption_id,
        profile_id: adopted.profile_id,
    })
}

/// Giữ giá trị đã đổi kiểu để ca dùng mượn.
struct FieldInput {
    attribute_id: Uuid,
    section_code: String,
    attribute_code: String,
    value: AttributeValue,
    mode: ModeInput,
}

enum ModeInput {
    Set,
    Replace(AttributeValue),
    Append,
}

impl From<WikiIdeaField> for FieldInput {
    fn from(field: WikiIdeaField) -> Self {
        Self {
            attribute_id: field.attribute_id,
            section_code: field.section_code,
            attribute_code: field.attribute_code,
            value: field.value.into(),
            mode: match field.mode {
                WikiIdeaFieldMode::Set => ModeInput::Set,
                WikiIdeaFieldMode::Replace { seen } => ModeInput::Replace(seen.into()),
                WikiIdeaFieldMode::Append => ModeInput::Append,
            },
        }
    }
}

impl FieldInput {
    fn as_adopted(&self) -> AdoptedField<'_> {
        AdoptedField {
            attribute_id: self.attribute_id,
            section_code: &self.section_code,
            attribute_code: &self.attribute_code,
            value: &self.value,
            mode: match &self.mode {
                ModeInput::Set => FieldMode::Set,
                ModeInput::Replace(seen) => FieldMode::Replace { seen },
                ModeInput::Append => FieldMode::Append,
            },
        }
    }
}

/// Lõi gọi phần đưa vào là `part`; màn gửi `selection`.
fn name_selection(mut error: AppError) -> AppError {
    for field in error.fields.iter_mut().flatten() {
        if field.field == "part" {
            field.field = "selection".into();
        }
    }
    error
}

/// Yêu cầu đọc các lượt đã đưa một ý vào Wiki.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptionListReq {
    /// ID ý tưởng.
    pub idea_id: Uuid,
}

/// Phần của ý đã đưa vào.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptedPart {
    /// Vùng chữ trong nội dung hiện hành, trống khi đã mất chỗ.
    pub selection: Option<WikiIdeaSelection>,
    /// Câu trích. Đã mất chỗ thì là câu lúc còn gắn.
    pub excerpt: String,
    /// Câu đã đưa vào không còn tìm thấy trong ý.
    pub lost: bool,
}

/// Một lượt đã đưa ý vào hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoption {
    /// ID lượt đưa vào.
    pub adoption_id: Uuid,
    /// ID hồ sơ hiện hành sau gộp.
    pub profile_id: Uuid,
    /// Tên hồ sơ, trống khi Wiki tắt.
    pub profile_title: Option<String>,
    /// Giờ đưa vào.
    pub adopted_utc_ms: UtcMs,
    /// Phần đã đưa vào, trống là cả ý.
    pub part: Option<WikiIdeaAdoptedPart>,
}

/// Các lượt đã đưa một ý vào Wiki.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptionListRes {
    /// Các lượt, theo giờ đưa vào.
    pub items: Vec<WikiIdeaAdoption>,
}

/// Đọc các lượt đã đưa một ý vào Wiki, kể cả khi Wiki tắt (09 M2 §2: khi đó không kèm tên hồ sơ).
/// `locate` đổi hai biên sang vùng chữ và câu trích trên nội dung hiện hành của ý, trong cùng `conn`.
pub fn wiki_idea_adoption_list(
    conn: &Connection,
    req: &WikiIdeaAdoptionListReq,
    locate: impl Fn(&Boundary, &Boundary) -> Option<(WikiIdeaSelection, String)>,
) -> Result<WikiIdeaAdoptionListRes, AppError> {
    let found = adoption::read_idea_adoptions(
        conn,
        &IdeaAdoptionsRequest {
            idea_ids: vec![req.idea_id],
        },
    )?;
    if found.is_empty() {
        return Ok(WikiIdeaAdoptionListRes { items: Vec::new() });
    }
    let shows_titles = wiki_is_on(conn, req.idea_id)?;
    let mut title = conn.prepare("SELECT title FROM wiki_profiles WHERE profile_id = ?1")?;
    let items = found
        .into_iter()
        .map(|adoption| {
            let profile_title = if shows_titles {
                title
                    .query_row([adoption.profile_id.as_bytes()], |row| row.get(0))
                    .optional()?
            } else {
                None
            };
            Ok(WikiIdeaAdoption {
                adoption_id: adoption.adoption_id,
                profile_id: adoption.profile_id,
                profile_title,
                adopted_utc_ms: adoption.adopted_utc_ms,
                part: adoption
                    .anchor
                    .map(|anchor| read_part(conn, anchor.anchor_id, &locate))
                    .transpose()?,
            })
        })
        .collect::<Result<_, AppError>>()?;
    Ok(WikiIdeaAdoptionListRes { items })
}

fn read_part(
    conn: &Connection,
    anchor_id: Uuid,
    locate: impl Fn(&Boundary, &Boundary) -> Option<(WikiIdeaSelection, String)>,
) -> Result<WikiIdeaAdoptedPart, AppError> {
    let binding = anchor::read_current(conn, anchor_id)?
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Adoption anchor is missing"))?;
    let place = (binding.attachment != anchor::Attachment::Lost)
        .then(|| locate(&binding.range.start, &binding.range.end))
        .flatten();
    Ok(match place {
        Some((selection, excerpt)) => WikiIdeaAdoptedPart {
            selection: Some(selection),
            excerpt,
            lost: false,
        },
        None => WikiIdeaAdoptedPart {
            selection: None,
            excerpt: binding.boundary_excerpt.unwrap_or_default(),
            lost: true,
        },
    })
}

/// Yêu cầu gỡ một lượt đưa ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptionRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh tác giả đang đứng: Truyện đang mở hoặc Thư viện.
    pub context_id: ContextId,
    /// ID lượt đưa vào.
    pub adoption_id: Uuid,
}

/// Kết quả gỡ lượt đưa ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptionRemoveRes {}

/// Gỡ lượt đưa ý, giữ chữ của trường, bí danh và ý nguồn. Giữ nguyên lỗi của
/// [`adoption::remove_adoption`].
pub fn wiki_idea_adoption_remove(
    vault: &Vault,
    req: &WikiIdeaAdoptionRemoveReq,
    now: UtcMs,
) -> Result<WikiIdeaAdoptionRemoveRes, AppError> {
    adoption::remove_adoption(
        vault,
        &AdoptionRef {
            op_id: req.op_id,
            context_id: req.context_id,
            adoption_id: req.adoption_id,
        },
        now,
    )?;
    Ok(WikiIdeaAdoptionRemoveRes {})
}

/// Yêu cầu lấy lại lượt đưa ý đã gỡ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptionRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Như lúc gỡ.
    pub context_id: ContextId,
    /// ID lượt đưa vào.
    pub adoption_id: Uuid,
}

/// Kết quả lấy lại lượt đưa ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiIdeaAdoptionRestoreRes {}

/// Lấy lại lượt đã gỡ, kể cả chỗ trích. Giữ nguyên lỗi của [`adoption::restore_adoption`].
pub fn wiki_idea_adoption_restore(
    vault: &Vault,
    req: &WikiIdeaAdoptionRestoreReq,
    now: UtcMs,
) -> Result<WikiIdeaAdoptionRestoreRes, AppError> {
    adoption::restore_adoption(
        vault,
        &AdoptionRef {
            op_id: req.op_id,
            context_id: req.context_id,
            adoption_id: req.adoption_id,
        },
        now,
    )?;
    Ok(WikiIdeaAdoptionRestoreRes {})
}

/// Công tắc Wiki ở phạm vi của ý.
fn wiki_is_on(conn: &Connection, idea_id: Uuid) -> Result<bool, AppError> {
    let scope: [u8; 16] = conn.query_row(
        "SELECT owner_scope_id FROM objects WHERE object_id = ?1",
        [idea_id.as_bytes()],
        |row| row.get(0),
    )?;
    match require_wiki_enabled(conn, Uuid::from_bytes(scope)) {
        Ok(()) => Ok(true),
        Err(error) if error.code == "module.off" => Ok(false),
        Err(error) => Err(error),
    }
}
