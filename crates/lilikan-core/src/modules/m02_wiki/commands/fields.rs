//! Lệnh ghi mục, giá trị theo hồ sơ và từ điển theo phạm vi.
use super::super::{
    definition::{self, NewDefinition, ValueKind},
    edit, invalid,
    section::{self, Change},
    value::{self, AttributeValue, WriteAttribute},
};
use super::{AppError, Deserialize, OpId, Serialize, TS, UtcMs, Uuid, Vault};
use crate::foundation::n3_editor::DocTarget;

/// Giá trị gửi lên chỉ mang ID của tùy chọn hoặc đích.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WikiAttributeInput {
    /// Chữ.
    Text { text: String },
    /// Số.
    Number {
        #[ts(type = "number")]
        number: serde_json::Number,
    },
    /// Ngày.
    Date { date: String },
    /// Lựa chọn.
    Option { id: Uuid },
    /// Hồ sơ được trỏ tới.
    Ref { targets: Vec<Uuid> },
}
impl From<WikiAttributeInput> for AttributeValue {
    fn from(input: WikiAttributeInput) -> Self {
        match input {
            WikiAttributeInput::Text { text } => Self::Text(text),
            WikiAttributeInput::Number { number } => Self::Number(number),
            WikiAttributeInput::Date { date } => Self::Date(date),
            WikiAttributeInput::Option { id } => Self::Option(id),
            WikiAttributeInput::Ref { targets } => Self::Ref(targets),
        }
    }
}
/// Trường của phạm vi, gồm cả trường ẩn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiDefinition {
    /// Mã trường.
    pub code: String,
    /// Tên hiển thị.
    pub name: String,
    /// Kiểu trường.
    pub kind: ValueKind,
    /// Đơn vị.
    pub unit: Option<String>,
    /// Loại đích.
    pub ref_kind: Option<String>,
    /// Thay đổi theo mốc.
    pub time_varying: bool,
    /// Đang ẩn.
    pub hidden: bool,
    /// Có sẵn.
    pub builtin: bool,
    /// Thứ tự.
    pub sort: i64,
    /// Mục gợi ý.
    pub suggested_section: Option<String>,
}
/// Tùy chọn còn dùng được.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOption {
    /// ID tùy chọn.
    pub id: Uuid,
    /// Tên hiển thị.
    pub name: String,
    /// Thứ tự.
    pub sort: i64,
    /// Đang ẩn.
    pub hidden: bool,
    /// Có sẵn.
    pub builtin: bool,
}
/// Yêu cầu thêm mục gốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionAddReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Mã mục.
    pub section_code: String,
    /// Vị trí từ 0, trống là cuối.
    pub position: Option<i64>,
}
/// Kết quả thêm mục gốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionAddRes {}
/// Thêm mục gốc. Giữ nguyên lỗi của M2.
pub fn wiki_section_add(
    vault: &Vault,
    req: WikiSectionAddReq,
    now: UtcMs,
) -> Result<WikiSectionAddRes, AppError> {
    section::change(
        vault,
        req.op_id,
        req.profile_id,
        now,
        &req.section_code,
        req.position,
        Change::Add,
    )?;
    Ok(WikiSectionAddRes {})
}
/// Yêu cầu tạo mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionCreateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Mã mục gốc.
    pub parent_code: String,
    /// Tên hiển thị.
    pub name: String,
    /// Vị trí từ 0, trống là cuối.
    pub position: Option<i64>,
}
/// Kết quả tạo mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionCreateRes {
    /// Mã mục.
    pub section_code: String,
}
/// Tạo mục con. Giữ nguyên lỗi của M2.
pub fn wiki_section_create(
    vault: &Vault,
    req: WikiSectionCreateReq,
    now: UtcMs,
) -> Result<WikiSectionCreateRes, AppError> {
    let section_code = edit::code(req.op_id.0);
    section::change(
        vault,
        req.op_id,
        req.profile_id,
        now,
        &section_code,
        req.position,
        Change::Create(&req.parent_code, &req.name, false),
    )?;
    Ok(WikiSectionCreateRes { section_code })
}
/// Yêu cầu tạo bài viết cho một mục.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionBodyCreateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Mã mục đã thêm vào hồ sơ, kể cả mục đang ẩn.
    pub section_code: String,
}
/// Kết quả tạo bài viết.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionBodyCreateRes {
    /// Đích mở được ngay bằng `ed_doc_open`.
    pub body: DocTarget,
}
/// Tạo bài rỗng cho mục, hoặc trả bài mục đã có. Giữ nguyên lỗi của M2.
pub fn wiki_section_body_create(
    vault: &Vault,
    req: WikiSectionBodyCreateReq,
    now: UtcMs,
) -> Result<WikiSectionBodyCreateRes, AppError> {
    let body =
        section::create_section_body(vault, req.op_id, req.profile_id, &req.section_code, now)?;
    Ok(WikiSectionBodyCreateRes { body })
}
/// Yêu cầu dời mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionMoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Mã mục.
    pub section_code: String,
    /// Mục gốc mới, trống để giữ cha.
    pub parent_code: Option<String>,
    /// Vị trí từ 0, trống là cuối.
    pub position: Option<i64>,
}
/// Kết quả dời mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionMoveRes {}
/// Dời mục con. Giữ nguyên lỗi của M2.
pub fn wiki_section_move(
    vault: &Vault,
    req: WikiSectionMoveReq,
    now: UtcMs,
) -> Result<WikiSectionMoveRes, AppError> {
    section::change(
        vault,
        req.op_id,
        req.profile_id,
        now,
        &req.section_code,
        req.position,
        Change::Move(req.parent_code.as_deref()),
    )?;
    Ok(WikiSectionMoveRes {})
}
/// Yêu cầu đổi tên mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionRenameReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Mã mục.
    pub section_code: String,
    /// Tên hiển thị.
    pub name: String,
}
/// Kết quả đổi tên mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionRenameRes {}
/// Đổi tên mục con. Giữ nguyên lỗi của M2.
pub fn wiki_section_rename(
    vault: &Vault,
    req: WikiSectionRenameReq,
    now: UtcMs,
) -> Result<WikiSectionRenameRes, AppError> {
    section::change(
        vault,
        req.op_id,
        req.profile_id,
        now,
        &req.section_code,
        None,
        Change::Rename(&req.name),
    )?;
    Ok(WikiSectionRenameRes {})
}
/// Yêu cầu đặt trạng thái ẩn mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionHiddenSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Mã mục.
    pub section_code: String,
    /// Đang ẩn.
    pub hidden: bool,
}
/// Kết quả đặt trạng thái ẩn mục con.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiSectionHiddenSetRes {}
/// Đặt trạng thái ẩn mục con. Giữ nguyên lỗi của M2.
pub fn wiki_section_hidden_set(
    vault: &Vault,
    req: WikiSectionHiddenSetReq,
    now: UtcMs,
) -> Result<WikiSectionHiddenSetRes, AppError> {
    section::change(
        vault,
        req.op_id,
        req.profile_id,
        now,
        &req.section_code,
        None,
        Change::Hidden(req.hidden),
    )?;
    Ok(WikiSectionHiddenSetRes {})
}
/// Yêu cầu đặt hoặc xóa giá trị.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAttributeSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// ID hàng giá trị.
    pub attribute_id: Uuid,
    /// Mã mục.
    pub section_code: String,
    /// Mã trường.
    pub attribute_code: String,
    /// Vị trí từ 0, trống là cuối.
    pub position: Option<i64>,
    /// Để trống để xóa hàng.
    pub value: Option<WikiAttributeInput>,
}
/// Kết quả đặt hoặc xóa giá trị.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAttributeSetRes {}
/// Đặt hoặc xóa giá trị. Giữ nguyên lỗi của M2.
pub fn wiki_attribute_set(
    vault: &Vault,
    req: WikiAttributeSetReq,
    now: UtcMs,
) -> Result<WikiAttributeSetRes, AppError> {
    let value = req.value.map(AttributeValue::from);
    value::write_attribute(
        vault,
        req.op_id,
        &WriteAttribute {
            id: req.attribute_id,
            profile_id: req.profile_id,
            section_code: &req.section_code,
            attribute_code: &req.attribute_code,
            position: req.position,
            exact: false,
            value: value.as_ref(),
        },
        now,
    )?;
    Ok(WikiAttributeSetRes {})
}
/// Trường gợi ý của danh mục, phạm vi chưa có trường nào ứng với nó.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiFieldSuggestion {
    /// Mã gợi ý, gửi lại ở `suggestion` khi tác giả chọn.
    pub code: String,
    /// Tên hiển thị.
    pub name: String,
    /// Mã mục mà gợi ý thuộc về.
    pub section_code: String,
}
/// Yêu cầu tạo trường: từ một gợi ý, hoặc trường tự đặt có tên và kiểu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiDefinitionCreateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Phạm vi sở hữu.
    pub scope_id: Uuid,
    /// Mã gợi ý. Có mã này thì không gửi `name`, `kind`, `unit`, `options`.
    #[ts(optional)]
    pub suggestion: Option<String>,
    /// Tên hiển thị của trường tự đặt.
    #[ts(optional)]
    pub name: Option<String>,
    /// Kiểu của trường tự đặt.
    #[ts(optional)]
    pub kind: Option<ValueKind>,
    /// Đơn vị.
    pub unit: Option<String>,
    /// Các tên tùy chọn ban đầu.
    #[serde(default)]
    pub options: Vec<String>,
}
/// Kết quả tạo trường.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiDefinitionCreateRes {
    /// Mã trường mới, hoặc trường đã có ứng với gợi ý. Trường đã có có thể khác kiểu Chữ.
    pub attribute_code: String,
}
/// Tạo trường tự đặt, hoặc trường của một gợi ý. Gợi ý đã có trường cùng mã hay cùng tên thì trả
/// mã trường đó, đang ẩn thì `conflict.state`. Gửi thiếu hoặc gửi lẫn hai cách trả `input.invalid`.
/// Giữ nguyên lỗi khác của M2.
pub fn wiki_definition_create(
    vault: &Vault,
    req: WikiDefinitionCreateReq,
    now: UtcMs,
) -> Result<WikiDefinitionCreateRes, AppError> {
    if let Some(suggestion) = &req.suggestion {
        let mixed = [
            ("name", req.name.is_some()),
            ("kind", req.kind.is_some()),
            ("unit", req.unit.is_some()),
            ("options", !req.options.is_empty()),
        ];
        if let Some((field, _)) = mixed.into_iter().find(|(_, sent)| *sent) {
            return Err(invalid(field));
        }
        let attribute_code = definition::create_suggested(vault, req.scope_id, suggestion, now)?;
        return Ok(WikiDefinitionCreateRes { attribute_code });
    }
    let name = req.name.as_deref().ok_or_else(|| invalid("name"))?;
    let kind = req.kind.ok_or_else(|| invalid("kind"))?;
    let attribute_code = edit::code(req.op_id.0);
    definition::create_custom(
        vault,
        req.scope_id,
        req.op_id.0,
        &NewDefinition {
            code: &attribute_code,
            name,
            kind,
            unit: req.unit.as_deref(),
            time_varying: false,
            sort: 0,
        },
        &req.options.iter().map(String::as_str).collect::<Vec<_>>(),
        now,
    )?;
    Ok(WikiDefinitionCreateRes { attribute_code })
}
/// Yêu cầu liệt kê trường.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiDefinitionListReq {
    /// Phạm vi sở hữu.
    pub scope_id: Uuid,
}
/// Kết quả liệt kê trường.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiDefinitionListRes {
    /// Danh sách trường.
    pub items: Vec<WikiDefinition>,
    /// Gợi ý chưa tạo, theo thứ tự danh mục. Trống khi Wiki tắt.
    pub suggestions: Vec<WikiFieldSuggestion>,
}
/// Liệt kê trường và gợi ý, không ghi gì. Giữ nguyên lỗi của M2.
pub fn wiki_definition_list(
    vault: &Vault,
    req: WikiDefinitionListReq,
) -> Result<WikiDefinitionListRes, AppError> {
    let (definitions, suggestions) = definition::list_with_suggestions(vault, req.scope_id)?;
    let items = definitions
        .into_iter()
        .map(|d| WikiDefinition {
            suggested_section: d.suggested_section().map(str::to_owned),
            code: d.code,
            name: d.name,
            kind: d.kind,
            unit: d.unit,
            ref_kind: d.ref_kind,
            time_varying: d.time_varying,
            hidden: d.hidden,
            builtin: d.builtin,
            sort: d.sort,
        })
        .collect();
    let suggestions = suggestions
        .into_iter()
        .map(|(field, name)| WikiFieldSuggestion {
            code: field.code.clone(),
            name: name.to_owned(),
            section_code: field.section_code.clone(),
        })
        .collect();
    Ok(WikiDefinitionListRes { items, suggestions })
}
/// Yêu cầu thêm tùy chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOptionAddReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Phạm vi sở hữu.
    pub scope_id: Uuid,
    /// Mã trường.
    pub attribute_code: String,
    /// Tên hiển thị.
    pub name: String,
}
/// Kết quả thêm tùy chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOptionAddRes {
    /// ID tùy chọn.
    pub option_id: Uuid,
}
/// Thêm tùy chọn. Giữ nguyên lỗi của M2.
pub fn wiki_option_add(vault: &Vault, req: WikiOptionAddReq) -> Result<WikiOptionAddRes, AppError> {
    let option_id = definition::add_with_id(
        vault,
        req.scope_id,
        &req.attribute_code,
        &req.name,
        None,
        req.op_id.0,
    )?;
    Ok(WikiOptionAddRes { option_id })
}
/// Yêu cầu liệt kê tùy chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOptionListReq {
    /// Phạm vi sở hữu.
    pub scope_id: Uuid,
    /// Mã trường.
    pub attribute_code: String,
}
/// Kết quả liệt kê tùy chọn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOptionListRes {
    /// Danh sách tùy chọn.
    pub items: Vec<WikiOption>,
}
/// Liệt kê tùy chọn. Giữ nguyên lỗi của M2.
pub fn wiki_option_list(
    vault: &Vault,
    req: WikiOptionListReq,
) -> Result<WikiOptionListRes, AppError> {
    let items = definition::list_selectable_options(vault, req.scope_id, &req.attribute_code)?
        .into_iter()
        .map(|o| WikiOption {
            id: o.id,
            name: o.name,
            sort: o.sort,
            hidden: o.hidden,
            builtin: o.builtin,
        })
        .collect();
    Ok(WikiOptionListRes { items })
}
