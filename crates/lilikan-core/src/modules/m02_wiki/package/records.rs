//! Các bản ghi v1 và phép kiểm độc lập từng bản ghi trước khi dựng vùng tạm.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{
        PROFILE_KIND, WikiProfileRecord,
        definition::ValueKind,
        lifecycle::{Dropped, MovedLinks},
    },
    chapter_marks::{ChapterReview, SuggestionMark},
    cited::Citation,
    placed::{Adoption, TextLink},
};
use crate::common::{UtcMs, error::AppError};

pub(super) const VERSION: u64 = 1;
pub(super) const CATALOG: &str = "wiki_catalog";
pub(super) const MERGE: &str = "wiki_merge";
/// Bản ghi con của Doc: một hàng `wiki_text_links`.
pub(super) const TEXT_LINK: &str = "wiki_text_link";
/// Bản ghi con của ý: một hàng `wiki_adoptions`.
pub(super) const ADOPTION: &str = "wiki_adoption";
/// Bản ghi riêng, không khai cha: một hàng `wiki_citations`.
pub(super) const CITATION: &str = "wiki_citation";
/// Bản ghi con của Doc: một hàng `wiki_suggestion_marks`.
pub(super) const SUGGESTION_MARK: &str = "wiki_suggestion_mark";
/// Bản ghi con của Doc: một hàng `wiki_chapter_reviews`.
pub(super) const CHAPTER_REVIEW: &str = "wiki_chapter_review";
pub(super) const IDEA_KIND: &str = "idea";

pub(super) enum Record {
    Profile(WikiProfileRecord, Box<Profile>),
    Catalog(Catalog),
    Merge(Merge),
    Link(TextLink),
    Adoption(Adoption),
    Citation(Citation),
    Mark(SuggestionMark),
    Review(ChapterReview),
}

impl Record {
    pub(super) fn decode(value: &Value) -> Result<Self, AppError> {
        if value["codec_version"].as_u64() != Some(VERSION) {
            return Err(unreadable("Unsupported Wiki codec version"));
        }
        match value["kind"].as_str() {
            Some(PROFILE_KIND) => {
                let base = WikiProfileRecord::from_package_record(value)?;
                let mut profile: Profile = decode(value)?;
                if let Some(fields) = value.as_object()
                    && [
                        "types",
                        "names",
                        "sections",
                        "attributes",
                        "tags",
                        "redirects",
                        "placements",
                        "summary",
                        "body_doc_id",
                        "cover_asset_id",
                    ]
                    .iter()
                    .any(|key| fields.contains_key(*key))
                {
                    if ["summary", "body_doc_id", "cover_asset_id"]
                        .iter()
                        .any(|key| !fields.contains_key(*key))
                    {
                        return Err(unreadable("Missing extended Wiki profile field"));
                    }
                    let mut details: Details = decode(value)?;
                    details.validate(profile.profile_type.as_deref())?;
                    details.sort();
                    profile.details = Some(details);
                }
                Ok(Self::Profile(base, Box::new(profile)))
            }
            Some(CATALOG) => {
                let data: Catalog = decode(value)?;
                unique(data.types.iter().map(|item| &item.type_code))?;
                unique(data.sections.iter().map(|item| &item.section_code))?;
                unique(data.outside_profile_ids.iter().copied())?;
                unique(data.attribute_defs.iter().map(|item| &item.attribute_code))?;
                unique(
                    data.attribute_defs
                        .iter()
                        .flat_map(|item| &item.options)
                        .map(|option| option.option_id),
                )?;
                for item in &data.attribute_defs {
                    item.validate()?;
                }
                Ok(Self::Catalog(data))
            }
            Some(MERGE) => {
                let row: Merge = decode(value)?;
                if row.log.kept_profile_id == row.log.merged_profile_id
                    || !row.log.field_choices.is_object()
                    || (row.kept_stub.is_some() && row.log.undone_utc_ms.is_some())
                {
                    return Err(unreadable("Invalid Wiki merge"));
                }
                let _: MovedLinks = decode(&row.log.moved_links)?;
                let _: Vec<Dropped> = decode(&row.log.dropped)?;
                Ok(Self::Merge(row))
            }
            Some(TEXT_LINK) => {
                let link: TextLink = decode(value)?;
                link.validate()?;
                Ok(Self::Link(link))
            }
            Some(ADOPTION) => {
                let adoption: Adoption = decode(value)?;
                adoption.validate()?;
                Ok(Self::Adoption(adoption))
            }
            Some(CITATION) => {
                let citation: Citation = decode(value)?;
                citation.validate()?;
                Ok(Self::Citation(citation))
            }
            Some(SUGGESTION_MARK) => {
                let mark: SuggestionMark = decode(value)?;
                mark.validate()?;
                Ok(Self::Mark(mark))
            }
            Some(CHAPTER_REVIEW) => Ok(Self::Review(decode(value)?)),
            _ => Err(unreadable("Unknown Wiki record kind")),
        }
    }
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Profile {
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_scope_kind: Option<ScopeKind>,
    pub title: String,
    /// Trống khi và chỉ khi hồ sơ không có nhãn nào.
    pub profile_type: Option<String>,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
    #[serde(skip_deserializing, flatten)]
    pub details: Option<Details>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ScopeKind {
    Library,
    Story,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Details {
    pub summary: Option<String>,
    pub body_doc_id: Option<Uuid>,
    pub cover_asset_id: Option<Uuid>,
    pub types: Vec<String>,
    pub names: Vec<Name>,
    pub sections: Vec<Section>,
    pub attributes: Vec<Attribute>,
    pub tags: Vec<Tag>,
    pub redirects: Vec<Redirect>,
    /// Vắng ở gói cũ và khi chưa xếp Quyển, nên gói không có chỗ xếp giữ nguyên từng byte.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub placements: Vec<Placement>,
}

impl Details {
    pub(super) fn sort(&mut self) {
        self.types.sort();
        self.names.sort_by_key(|item| item.name_id);
        self.sections
            .sort_by(|left, right| left.section_code.cmp(&right.section_code));
        self.attributes.sort_by_key(|item| item.attribute_id);
        for item in &mut self.attributes {
            item.refs.sort_by_key(|link| link.position);
        }
        self.tags.sort_by(|left, right| left.name.cmp(&right.name));
        self.redirects.sort_by_key(|item| item.from_profile_id);
        self.placements.sort_by_key(|item| item.context_id);
    }

    /// Không nhãn chính thì danh sách phải rỗng; có nhãn chính thì danh sách phải chứa nó.
    pub(super) fn matches_primary_type(&self, primary_type: Option<&str>) -> bool {
        match primary_type {
            Some(primary) => self.types.iter().any(|kind| kind == primary),
            None => self.types.is_empty(),
        }
    }

    fn validate(&self, primary_type: Option<&str>) -> Result<(), AppError> {
        unique(self.types.iter())?;
        unique(self.names.iter().map(|item| item.name_id))?;
        unique(self.sections.iter().map(|item| &item.section_code))?;
        unique(self.sections.iter().filter_map(|item| item.body_doc_id))?;
        unique(self.attributes.iter().map(|item| item.attribute_id))?;
        unique(self.tags.iter().map(|item| &item.name))?;
        unique(self.redirects.iter().map(|item| item.from_profile_id))?;
        unique(self.placements.iter().map(|item| item.context_id))?;
        if !self.matches_primary_type(primary_type)
            || self.names.iter().any(|name| {
                !matches!(
                    name.name_role.as_str(),
                    "primary" | "alias" | "title" | "nickname" | "translated"
                ) || !matches!(
                    name.review_code.as_str(),
                    "confirmed" | "pending" | "rejected"
                )
            })
            || self
                .sections
                .iter()
                .any(|item| item.parent_section_code.as_ref() == Some(&item.section_code))
        {
            return Err(unreadable("Invalid Wiki profile details"));
        }
        for item in &self.attributes {
            item.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Placement {
    pub context_id: Uuid,
    pub volume_id: Uuid,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Name {
    pub name_id: Uuid,
    pub language_tag: String,
    pub name_text: String,
    pub name_role: String,
    pub review_code: String,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Section {
    pub section_code: String,
    pub name: Option<String>,
    pub parent_section_code: Option<String>,
    pub position: i64,
    #[serde(with = "flag")]
    pub collapsed: bool,
    #[serde(with = "flag")]
    pub hidden: bool,
    /// Bài viết của mục. Vắng ở gói cũ và khi chưa viết, nên hồ sơ chưa có bài giữ nguyên từng
    /// byte. Không có thao tác gỡ bài khỏi mục, nên vắng không có nghĩa là bài đã bị bỏ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_doc_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Attribute {
    pub attribute_id: Uuid,
    pub section_code: String,
    pub attribute_code: String,
    pub value: Value,
    pub position: i64,
    pub updated_utc_ms: UtcMs,
    pub definition: Definition,
    pub option: Option<FieldOption>,
    pub refs: Vec<Reference>,
}

impl Attribute {
    fn validate(&self) -> Result<(), AppError> {
        let kind = self.definition.kind()?;
        unique(self.refs.iter().map(|item| item.position))?;
        if self
            .refs
            .iter()
            .any(|item| item.target_kind != PROFILE_KIND)
            || (kind != ValueKind::Ref && !self.refs.is_empty())
            || (kind == ValueKind::Option) != self.option.is_some()
        {
            return Err(unreadable("Invalid Wiki field dependencies"));
        }
        let value_valid = match kind {
            ValueKind::Text | ValueKind::Date => self.value.is_string(),
            ValueKind::Number => self.value.is_number(),
            ValueKind::Option => self.option.as_ref().is_some_and(|option| {
                self.value.as_str().and_then(|id| Uuid::parse_str(id).ok())
                    == Some(option.option_id)
            }),
            ValueKind::Ref => self.value.as_array().is_some_and(Vec::is_empty),
        };
        if !value_valid {
            return Err(unreadable("Invalid Wiki attribute value"));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Definition {
    pub name: String,
    pub value_kind: String,
    pub ref_kind: Option<String>,
    pub unit: Option<String>,
    pub function_key: Option<String>,
    #[serde(with = "flag")]
    pub time_varying: bool,
    #[serde(with = "flag")]
    pub hidden: bool,
    #[serde(with = "flag")]
    pub builtin: bool,
    pub sort: i64,
    pub created_utc_ms: UtcMs,
    // Gói xuất trước P-G14 không có, đọc là một giá trị.
    #[serde(default, with = "flag")]
    pub many: bool,
}

impl Definition {
    fn kind(&self) -> Result<ValueKind, AppError> {
        let kind = ValueKind::parse(&self.value_kind)
            .map_err(|_| unreadable("Unknown Wiki field value kind"))?;
        if self.ref_kind.as_deref() != (kind == ValueKind::Ref).then_some(PROFILE_KIND) {
            return Err(unreadable("Invalid Wiki field dependencies"));
        }
        Ok(kind)
    }
}

/// Một trường trong từ điển của phạm vi, kèm mọi lựa chọn, kể cả khi chưa hồ sơ nào dùng. Trường đã
/// đổi sang kiểu khác vẫn giữ lựa chọn cũ trong kho, nên kiểu nào cũng có thể kèm lựa chọn.
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct AttributeDef {
    pub attribute_code: String,
    #[serde(flatten)]
    pub definition: Definition,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<FieldOption>,
}

impl AttributeDef {
    fn validate(&self) -> Result<(), AppError> {
        if self.definition.kind()? != ValueKind::Text && self.definition.many {
            return Err(unreadable("Invalid Wiki field definition"));
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct FieldOption {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builtin_code: Option<String>,
    pub option_id: Uuid,
    /// ID trong gói khi `option_id` đã đổi theo phạm vi được chép.
    #[serde(skip)]
    pub package_id: Option<Uuid>,
    pub name: String,
    pub sort: i64,
    #[serde(with = "flag")]
    pub hidden: bool,
    #[serde(with = "flag")]
    pub builtin: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RefState {
    InPackage,
    Library,
    OutsidePackage,
    PurgedStub,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Reference {
    pub position: i64,
    pub target_id: Uuid,
    pub target_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_scope_id: Option<Uuid>,
    pub state: RefState,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Tag {
    pub tag_id: Uuid,
    pub name: String,
    pub color: Option<String>,
    #[serde(with = "flag")]
    pub builtin: bool,
    #[serde(with = "flag")]
    pub hidden: bool,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Redirect {
    pub from_profile_id: Uuid,
    pub merge_id: Uuid,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct Merge {
    #[serde(flatten)]
    pub log: MergeLog,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept_stub: Option<KeptStub>,
    /// Đích là hồ sơ ở máy, không nạp cùng lô. Danh sách chuyển hướng của đích không được
    /// nạp lại nên phải dựng chuyển hướng từ nhật ký.
    #[serde(skip)]
    pub kept_is_local: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct KeptStub {
    pub owner_scope_id: Option<Uuid>,
    pub owner_scope_kind: Option<ScopeKind>,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct MergeLog {
    pub id: Uuid,
    pub kept_profile_id: Uuid,
    pub merged_profile_id: Uuid,
    pub field_choices: Value,
    pub moved_links: Value,
    pub dropped: Value,
    pub merged_utc_ms: UtcMs,
    pub undone_utc_ms: Option<UtcMs>,
}

impl MergeLog {
    /// Cùng một lượt gộp, không kể bên nào đã hoàn tác: trạng thái đó là của từng máy.
    pub(super) fn same_entry(&self, other: &Self) -> bool {
        let mut other = other.clone();
        other.undone_utc_ms = self.undone_utc_ms;
        self.same_merge(&other)
    }

    /// Cùng một lượt gộp. `replaced_attribute` là dấu mỗi máy tự ghi khi giá trị ở máy đó bị
    /// thay sau lượt gộp, `dropped` bị bỏ trống khi xóa vĩnh viễn một bên, nên cả hai không làm hai
    /// nhật ký thành khác nhau.
    pub(super) fn same_merge(&self, other: &Self) -> bool {
        let shared = |log: &Self| {
            let mut log = log.clone();
            if let Some(links) = log.moved_links.as_object_mut() {
                links.remove("replaced_attribute");
            }
            log.dropped = Value::Null;
            log
        };
        shared(self) == shared(other)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Catalog {
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub types: Vec<TypeCatalog>,
    pub sections: Vec<SectionCatalog>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside_profile_ids: Vec<Uuid>,
    /// Từ điển trường của phạm vi. Vắng ở gói cũ, chỉ có định nghĩa kèm trong trường của hồ sơ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attribute_defs: Vec<AttributeDef>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct TypeCatalog {
    pub type_code: String,
    pub name: String,
    #[serde(with = "flag")]
    pub builtin: bool,
    #[serde(with = "flag")]
    pub hidden: bool,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub(super) struct SectionCatalog {
    pub section_code: String,
    pub name: String,
    pub applies_to: Vec<String>,
    pub feature_key: Option<String>,
    #[serde(with = "flag")]
    pub builtin: bool,
    pub sort: i64,
}

pub(super) fn decode<T: DeserializeOwned>(value: &Value) -> Result<T, AppError> {
    T::deserialize(value).map_err(|error| unreadable(format!("Invalid Wiki record: {error}")))
}

pub(super) fn unreadable(message: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(message.into())
}

fn unique<T: Ord>(keys: impl Iterator<Item = T>) -> Result<(), AppError> {
    let mut seen = BTreeSet::new();
    for key in keys {
        if !seen.insert(key) {
            return Err(unreadable("Duplicate Wiki record field"));
        }
    }
    Ok(())
}

mod flag {
    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(value: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(u8::from(*value))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<bool, D::Error> {
        match u8::deserialize(deserializer)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(serde::de::Error::custom("Expected a SQLite flag of 0 or 1")),
        }
    }
}
