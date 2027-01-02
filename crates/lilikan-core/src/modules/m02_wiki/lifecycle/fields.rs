//! Trường, tóm tắt, ảnh đại diện và loại của hồ sơ qua gộp và hoàn tác (phiếu P-K22).
//! Gộp chép trường của nguồn sang đích, hàng của nguồn ở yên. Nhật ký nhớ hàng nào sang hàng nào để
//! nguồn trích dẫn hiện đúng trường và hoàn tác gỡ đúng phần đã chép.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    super::{
        PROFILE_KIND,
        definition::{self, ValueKind},
        edit, invalid,
        profile::read_types,
        read_model::{StoredField, WikiFieldValue, WikiProfileField, read_fields},
        section::{ProfileSection, read_sections},
        summary::written,
    },
    bodies::Pair,
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
    },
    contracts::profile_merge::ProfileMergeHook,
};

/// Điều của hồ sơ mà hai bên có thể ghi khác nhau.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeField")]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MergeField {
    /// Trường ở một mục. Cùng mục và cùng mã thì là một trường.
    Attribute {
        section_code: String,
        attribute_code: String,
    },
    /// Tóm tắt một dòng.
    Summary,
    /// Ảnh đại diện.
    Cover,
}

/// Lựa chọn của tác giả cho một trường khác nhau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergePick")]
#[serde(rename_all = "snake_case")]
pub enum MergePick {
    /// Theo hồ sơ bị gộp.
    Source,
    /// Theo hồ sơ giữ lại.
    Destination,
    /// Giữ cả hai, giá trị của hồ sơ bị gộp sang một trường riêng «… (từ …)».
    Both,
}

/// Một lựa chọn gửi kèm lượt gộp.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeChoice")]
pub struct MergeChoice {
    pub field: MergeField,
    pub pick: MergePick,
}

/// Điều một bên đang ghi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeContent")]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MergeContent {
    /// Mọi giá trị của trường, theo thứ tự trên trang.
    Attribute {
        items: Vec<WikiProfileField>,
    },
    Summary {
        text: String,
    },
    Cover {
        asset_id: Uuid,
    },
}

/// Điều sẽ được bổ sung vào hồ sơ giữ lại mà không phải hỏi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeAddition")]
pub struct MergeAddition {
    pub field: MergeField,
    /// Tên trường sau khi gộp, trống ở tóm tắt, ảnh và trường không có trong từ điển.
    pub name: Option<String>,
    /// Tên mục chứa trường.
    pub section_name: Option<String>,
    /// Chỉ phần hồ sơ giữ lại chưa có.
    pub content: MergeContent,
}

/// Trường hai bên ghi khác nhau, tác giả phải chọn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeConflict")]
pub struct MergeConflict {
    pub field: MergeField,
    /// Tên trường, trống ở tóm tắt, ảnh và trường không có trong từ điển.
    pub name: Option<String>,
    /// Tên mục chứa trường.
    pub section_name: Option<String>,
    /// Hồ sơ bị gộp ghi gì.
    pub source: MergeContent,
    /// Hồ sơ giữ lại ghi gì.
    pub destination: MergeContent,
    /// Chọn được «giữ cả hai».
    pub can_keep_both: bool,
}

impl MergeConflict {
    /// Số giá trị hồ sơ bị gộp đang ghi.
    pub(super) fn source_values(&self) -> u32 {
        match &self.source {
            MergeContent::Attribute { items } => items.len() as u32,
            MergeContent::Summary { .. } | MergeContent::Cover { .. } => 0,
        }
    }
}

/// Lựa chọn đã dùng, lưu ở `wiki_merges.field_choices`. Nhật ký trước P-K22 là `{}`.
#[derive(Serialize)]
pub(super) struct ChoiceLog<'a> {
    pub choices: &'a [MergeChoice],
}

/// Phần `profile` của nhật ký gộp. Trống ở nhật ký trước P-K22: hoàn tác không đụng trường nào.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(in crate::modules::m02_wiki) struct MovedProfile {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    fields: Vec<MovedField>,
    /// Mã các trường tự tạo «… (từ …)».
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    created_fields: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    added_types: Vec<String>,
    /// Đích lấy tóm tắt của nguồn.
    #[serde(default, skip_serializing_if = "is_false")]
    took_summary: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    took_cover: bool,
}

fn is_false(flag: &bool) -> bool {
    !flag
}

/// Một hàng của nguồn đang hiện ở hàng nào của đích.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct MovedField {
    from: Uuid,
    to: Uuid,
    /// Hàng `to` do lượt gộp chép ra, nên hoàn tác gỡ cả hàng.
    #[serde(default, skip_serializing_if = "is_false")]
    added: bool,
    /// Vị trí ở `from` và vị trí đã nối thêm vào `to`, khi `to` có sẵn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    refs: Vec<(i64, i64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Side {
    Source,
    Destination,
}

/// Một giá trị không được chọn, lưu ở `wiki_merges.dropped`. Giá trị của nguồn vẫn còn ở hàng của
/// nguồn; giá trị của đích chỉ còn ở đây.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(in crate::modules::m02_wiki) struct Dropped {
    side: Side,
    value: DroppedValue,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum DroppedValue {
    Attribute {
        attribute_id: Uuid,
        section_code: String,
        attribute_code: String,
        /// JSON đúng như ở `wiki_attributes`.
        json: String,
        /// `json` là ID lựa chọn, phải đổi theo khi nhập gói.
        #[serde(default, skip_serializing_if = "is_false")]
        option: bool,
        position: i64,
        updated_utc_ms: UtcMs,
        /// Nguồn trích dẫn đã rời hàng này lên cấp hồ sơ.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        citations: Vec<Uuid>,
    },
    Summary {
        text: String,
    },
    Cover {
        asset_id: Uuid,
    },
}

/// Cách đưa một trường của nguồn sang đích.
enum Rule {
    /// Đích chưa có gì ở trường này.
    Fill,
    /// Trường giữ nhiều điều, hoặc hai bên đã giống nhau: chỉ thêm điều đích chưa có.
    Append,
    /// Trường trỏ tới hồ sơ: nối danh sách.
    Union,
    /// Đích có trường khác mã mà cùng tên.
    Variant,
    Conflict,
}

struct Group {
    section: String,
    code: String,
    section_name: Option<String>,
    source: Vec<StoredField>,
    destination: Vec<StoredField>,
    rule: Rule,
}

enum Single<T> {
    Keep,
    Fill(T),
    Conflict { source: T, destination: T },
}

impl<T: PartialEq> Single<T> {
    fn compare(source: Option<T>, destination: Option<T>) -> Self {
        match (source, destination) {
            (Some(source), Some(destination)) if source != destination => Self::Conflict {
                source,
                destination,
            },
            (Some(source), None) => Self::Fill(source),
            _ => Self::Keep,
        }
    }
}

/// Mọi điều của hồ sơ nguồn sẽ sang đích. Lập trên dữ liệu trước khi gộp, nên xem trước và lượt gộp
/// nói cùng một điều.
pub(super) struct Plan {
    title: String,
    groups: Vec<Group>,
    summary: Single<String>,
    cover: Single<Uuid>,
    added_types: Vec<String>,
    /// Khóa tên đã có trong phạm vi.
    names: Vec<String>,
    /// Tên của trường «… (từ …)» theo mã trường gốc.
    variants: BTreeMap<String, String>,
}

fn is_blank(row: &StoredField) -> bool {
    match &row.field.value {
        None => !row.field.unreadable,
        Some(WikiFieldValue::Text { text } | WikiFieldValue::Date { date: text }) => {
            text.trim().is_empty()
        }
        Some(_) => false,
    }
}

fn same(a: &StoredField, b: &StoredField) -> bool {
    match (&a.field.value, &b.field.value) {
        (Some(WikiFieldValue::Text { text: a }), Some(WikiFieldValue::Text { text: b }))
        | (Some(WikiFieldValue::Date { date: a }), Some(WikiFieldValue::Date { date: b })) => {
            a.trim() == b.trim()
        }
        (
            Some(WikiFieldValue::Number { number: a }),
            Some(WikiFieldValue::Number { number: b }),
        ) => a == b || (a.is_f64() != b.is_f64() && a.as_f64() == b.as_f64()),
        _ => a.json == b.json,
    }
}

fn has(rows: &[StoredField], row: &StoredField) -> bool {
    rows.iter().any(|item| same(item, row))
}

fn is_ref(rows: &[StoredField]) -> bool {
    rows.iter()
        .any(|row| row.field.kind == Some(ValueKind::Ref))
}

impl Plan {
    pub(super) fn read(
        conn: &Connection,
        scope: Uuid,
        source: Uuid,
        destination: Uuid,
    ) -> Result<Self, AppError> {
        let sections = read_sections(conn, scope, source, true)?;
        let mut into = read_fields(conn, scope, destination)?;
        let definitions = definition::read_names(conn, scope)?;
        let mut names: Vec<_> = definitions
            .iter()
            .filter_map(|(_, name, _)| edit::key(name).ok())
            .collect();
        let many: BTreeSet<_> = definitions
            .iter()
            .filter(|(.., many)| *many)
            .map(|(code, ..)| code.as_str())
            .collect();
        let named = |row: &StoredField| {
            let name = row.field.name.as_deref()?;
            Some((row.section_code.clone(), edit::key(name).ok()?))
        };
        let taken: BTreeSet<_> = into
            .iter()
            .filter(|row| !is_blank(row))
            .filter_map(named)
            .collect();
        let mut groups: Vec<Group> = Vec::new();
        for row in read_fields(conn, scope, source)? {
            if is_blank(&row) {
                continue;
            }
            match groups
                .iter_mut()
                .find(|item| item.section == row.section_code && item.code == row.field.code)
            {
                Some(group) => group.source.push(row),
                None => groups.push(Group {
                    section: row.section_code.clone(),
                    code: row.field.code.clone(),
                    section_name: section_name(&sections, &row),
                    source: vec![row],
                    destination: Vec::new(),
                    rule: Rule::Fill,
                }),
            }
        }
        for group in &mut groups {
            let (mine, rest) = into
                .into_iter()
                .partition(|row| row.section_code == group.section && row.field.code == group.code);
            (group.destination, into) = (mine, rest);
            let (there, here) = (&group.destination, &group.source);
            group.rule = if is_ref(there) {
                Rule::Union
            } else if there.iter().all(is_blank) {
                if there.is_empty()
                    && here
                        .first()
                        .and_then(named)
                        .is_some_and(|k| taken.contains(&k))
                {
                    Rule::Variant
                } else {
                    Rule::Fill
                }
            } else if many.contains(group.code.as_str())
                || (here.iter().all(|row| has(there, row))
                    && there.iter().all(|row| is_blank(row) || has(here, row)))
            {
                Rule::Append
            } else {
                Rule::Conflict
            };
        }

        let head = |id: Uuid| -> Result<(String, Option<String>, Option<Uuid>), AppError> {
            Ok(conn.query_row(
                "SELECT title, summary, cover_asset_id FROM wiki_profiles WHERE profile_id = ?1",
                [id.as_bytes()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
                    ))
                },
            )?)
        };
        let (title, from_summary, from_cover) = head(source)?;
        let (_, into_summary, into_cover) = head(destination)?;
        let text = |summary: Option<String>| Some(written(summary.as_deref())?.trim().to_owned());
        let held = read_types(conn, destination)?;
        let mut variants = BTreeMap::new();
        for group in &groups {
            if matches!(group.rule, Rule::Variant) && !variants.contains_key(&group.code) {
                variants.insert(group.code.clone(), variant_name(group, &title, &mut names)?);
            }
        }
        Ok(Self {
            title,
            groups,
            summary: Single::compare(text(from_summary), text(into_summary)),
            cover: Single::compare(from_cover, into_cover),
            added_types: read_types(conn, source)?
                .into_iter()
                .filter(|code| !held.contains(code))
                .collect(),
            names,
            variants,
        })
    }

    /// Điều sẽ bổ sung và điều phải chọn, theo thứ tự của trang nguồn; tóm tắt và ảnh đứng đầu.
    pub(super) fn describe(&self, pair: (Uuid, Uuid)) -> (Vec<MergeAddition>, Vec<MergeConflict>) {
        let (mut added, mut conflicts) = (Vec::new(), Vec::new());
        let summary = |text: &String| MergeContent::Summary { text: text.clone() };
        let cover = |id: &Uuid| MergeContent::Cover { asset_id: *id };
        let singles = [
            (MergeField::Summary, self.summary.describe(summary)),
            (MergeField::Cover, self.cover.describe(cover)),
        ];
        for (field, found) in singles {
            match found {
                Single::Keep => {}
                Single::Fill(content) => added.push(MergeAddition {
                    field,
                    name: None,
                    section_name: None,
                    content,
                }),
                Single::Conflict {
                    source,
                    destination,
                } => conflicts.push(MergeConflict {
                    field,
                    name: None,
                    section_name: None,
                    source,
                    destination,
                    can_keep_both: false,
                }),
            }
        }
        for group in &self.groups {
            let items = |rows: Vec<&StoredField>| MergeContent::Attribute {
                items: rows.into_iter().map(|row| row.field.clone()).collect(),
            };
            let name = group.name();
            let content = match group.rule {
                Rule::Conflict => {
                    let filled = group.destination.iter().filter(|row| !is_blank(row));
                    conflicts.push(MergeConflict {
                        field: group.key(),
                        name,
                        section_name: group.section_name.clone(),
                        source: items(group.source.iter().collect()),
                        destination: items(filled.collect()),
                        can_keep_both: group.source.iter().all(|row| row.field.kind.is_some()),
                    });
                    continue;
                }
                Rule::Union => MergeContent::Attribute {
                    items: group.missing_targets(pair),
                },
                _ => items(group.missing()),
            };
            if matches!(&content, MergeContent::Attribute { items } if items.is_empty()) {
                continue;
            }
            added.push(MergeAddition {
                field: group.key(),
                name: self
                    .variants
                    .get(&group.code)
                    .filter(|_| matches!(group.rule, Rule::Variant))
                    .cloned()
                    .or(name),
                section_name: group.section_name.clone(),
                content,
            });
        }
        (added, conflicts)
    }

    /// Mỗi trường khác nhau phải có đúng một lựa chọn. Thiếu thì trả `input.invalid`, `fields` nêu
    /// từng trường; thừa, trùng hoặc không hợp với trường cũng trả `input.invalid`.
    fn settle(&self, choices: &[MergeChoice]) -> Result<BTreeMap<MergeField, MergePick>, AppError> {
        let mut picked = BTreeMap::new();
        for choice in choices {
            if picked.insert(choice.field.clone(), choice.pick).is_some() {
                return Err(invalid("choices"));
            }
        }
        let mut open: BTreeMap<_, _> = self
            .groups
            .iter()
            .filter(|group| matches!(group.rule, Rule::Conflict))
            .map(|group| {
                let both = group.source.iter().all(|row| row.field.kind.is_some());
                (group.key(), both)
            })
            .collect();
        for (field, conflict) in [
            (MergeField::Summary, self.summary.is_conflict()),
            (MergeField::Cover, self.cover.is_conflict()),
        ] {
            if conflict {
                open.insert(field, false);
            }
        }
        let missing: Vec<_> = open
            .keys()
            .filter(|field| !picked.contains_key(field))
            .map(|field| FieldError {
                field: match field {
                    MergeField::Attribute {
                        section_code,
                        attribute_code,
                    } => format!("{section_code}/{attribute_code}"),
                    MergeField::Summary => "summary".into(),
                    MergeField::Cover => "cover".into(),
                },
                reason_key: "required".into(),
            })
            .collect();
        if !missing.is_empty() {
            let mut error = AppError::new("input.invalid").with_detail("Missing merge choices");
            error.fields = Some(missing);
            return Err(error);
        }
        let fits = |(field, pick): (&MergeField, &MergePick)| {
            open.get(field)
                .is_some_and(|both| *both || *pick != MergePick::Both)
        };
        if !picked.iter().all(fits) {
            return Err(invalid("choices"));
        }
        Ok(picked)
    }

    /// Loại của đích sau khi gộp.
    pub(super) fn merged_types(
        &self,
        conn: &Connection,
        destination: Uuid,
    ) -> Result<Vec<String>, AppError> {
        let mut types = read_types(conn, destination)?;
        types.extend(self.added_types.iter().cloned());
        Ok(types)
    }
}

impl<T> Single<T> {
    fn is_conflict(&self) -> bool {
        matches!(self, Self::Conflict { .. })
    }

    fn describe(&self, show: impl Fn(&T) -> MergeContent) -> Single<MergeContent> {
        match self {
            Self::Keep => Single::Keep,
            Self::Fill(value) => Single::Fill(show(value)),
            Self::Conflict {
                source,
                destination,
            } => Single::Conflict {
                source: show(source),
                destination: show(destination),
            },
        }
    }
}

impl Group {
    fn key(&self) -> MergeField {
        MergeField::Attribute {
            section_code: self.section.clone(),
            attribute_code: self.code.clone(),
        }
    }

    fn name(&self) -> Option<String> {
        self.source.first().and_then(|row| row.field.name.clone())
    }

    fn missing(&self) -> Vec<&StoredField> {
        self.source
            .iter()
            .filter(|row| !has(&self.destination, row))
            .collect()
    }

    /// Chỉ các hồ sơ mà đích chưa trỏ tới. Sau khi gộp, trỏ tới nguồn là trỏ tới đích.
    fn missing_targets(&self, (source, destination): (Uuid, Uuid)) -> Vec<WikiProfileField> {
        let current = |id: Uuid| if id == source { destination } else { id };
        let mut known: BTreeSet<Uuid> = self
            .destination
            .iter()
            .filter_map(|row| match &row.field.value {
                Some(WikiFieldValue::Ref { targets }) => Some(targets),
                _ => None,
            })
            .flatten()
            .map(|target| current(target.id))
            .collect();
        let mut missing = Vec::new();
        for row in &self.source {
            let mut field = row.field.clone();
            if let Some(WikiFieldValue::Ref { targets }) = &mut field.value {
                targets.retain(|target| known.insert(current(target.id)));
                if !targets.is_empty() {
                    missing.push(field);
                }
            }
        }
        missing
    }
}

fn section_name(sections: &[ProfileSection], row: &StoredField) -> Option<String> {
    sections
        .iter()
        .find(|section| section.code == row.section_code)
        .and_then(|section| section.name.clone())
        .or_else(|| row.section_name.clone())
}

fn variant_name(group: &Group, title: &str, names: &mut Vec<String>) -> Result<String, AppError> {
    let name = group.name().unwrap_or_else(|| group.code.clone());
    definition::free_name(names, &format!("{name} (từ {title})"))
}

/// Việc ghi của một lượt gộp, gom dần thành nhật ký.
struct Writer<'a> {
    tx: &'a Transaction<'a>,
    pair: &'a Pair,
    now: UtcMs,
    log: MovedProfile,
    dropped: Vec<Dropped>,
}

impl Writer<'_> {
    fn next_position(&self, section: &str) -> Result<i64, AppError> {
        Ok(self.tx.query_row(
            "SELECT coalesce(max(position), -1) + 1 FROM wiki_attributes
             WHERE profile_id = ?1 AND section_code = ?2",
            params![self.pair.destination.as_bytes(), section],
            |row| row.get(0),
        )?)
    }

    /// Chép một hàng của nguồn cùng các đích của nó, giữ lần sửa cuối.
    fn copy(
        &mut self,
        row: &StoredField,
        code: &str,
        json: &str,
        position: Option<i64>,
    ) -> Result<(), AppError> {
        let from = row.field.attribute_id;
        // ID theo lượt gộp để chạy lại cùng lượt ra cùng hàng.
        let to = Uuid::new_v5(&self.pair.merge_id, from.as_bytes());
        let position = match position {
            Some(position) => position,
            None => self.next_position(&row.section_code)?,
        };
        self.tx.execute(
            "INSERT INTO wiki_attributes (attribute_id, profile_id, section_code, attribute_code,
                                          value, position, updated_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                to.as_bytes(),
                self.pair.destination.as_bytes(),
                row.section_code,
                code,
                json,
                position,
                row.field.updated_utc_ms
            ],
        )?;
        self.tx.execute(
            "INSERT INTO wiki_attribute_refs (attribute_id, position, target_id, target_kind)
             SELECT ?2, position, target_id, target_kind FROM wiki_attribute_refs
             WHERE attribute_id = ?1",
            params![from.as_bytes(), to.as_bytes()],
        )?;
        self.log.fields.push(MovedField {
            from,
            to,
            added: true,
            refs: Vec::new(),
        });
        Ok(())
    }

    fn drop_source(&mut self, row: &StoredField) {
        let value = dropped_row(row, Vec::new());
        self.dropped.push(Dropped {
            side: Side::Source,
            value,
        });
    }

    /// Gỡ một hàng của đích vào nhật ký. Nguồn trích dẫn của nó lên cấp hồ sơ.
    fn drop_destination(&mut self, row: &StoredField) -> Result<(), AppError> {
        let id = row.field.attribute_id;
        let citations = self
            .tx
            .prepare(
                "UPDATE wiki_citations SET attribute_id = NULL WHERE attribute_id = ?1
                 RETURNING citation_id",
            )?
            .query_map([id.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?
            .collect::<Result<Vec<_>, _>>()?;
        // Danh sách hồ sơ luôn được nối, không bao giờ bị thay. Còn hàng đích ở đây là dữ liệu hỏng.
        if self
            .tx
            .prepare("SELECT 1 FROM wiki_attribute_refs WHERE attribute_id = ?1")?
            .exists([id.as_bytes()])?
        {
            return Err(AppError::new("db.integrity").with_detail("Unreadable Wiki references"));
        }
        self.tx.execute(
            "DELETE FROM wiki_attributes WHERE attribute_id = ?1",
            [id.as_bytes()],
        )?;
        self.dropped.push(Dropped {
            side: Side::Destination,
            value: dropped_row(row, citations),
        });
        Ok(())
    }

    /// Ghi nhớ hàng của nguồn mà đích đã có sẵn.
    fn pair_up(&mut self, group: &Group) {
        for row in &group.source {
            if let Some(twin) = group.destination.iter().find(|item| same(item, row)) {
                self.log.fields.push(MovedField {
                    from: row.field.attribute_id,
                    to: twin.field.attribute_id,
                    added: false,
                    refs: Vec::new(),
                });
            }
        }
    }

    fn add_missing(&mut self, group: &Group) -> Result<(), AppError> {
        self.copy_from(group, &group.code, None, |row| row.json.clone())
    }

    /// Chép mọi hàng còn thiếu, nối nhau từ `first` để giữ thứ tự của nguồn. Không dời hàng nào
    /// khác, vì hoàn tác không biết chỗ cũ của chúng.
    fn copy_from(
        &mut self,
        group: &Group,
        code: &str,
        first: Option<i64>,
        json: impl Fn(&StoredField) -> String,
    ) -> Result<(), AppError> {
        for (row, offset) in group.missing().into_iter().zip(0..) {
            let position = first.map(|first| first + offset);
            self.copy(row, code, &json(row), position)?;
        }
        Ok(())
    }

    /// Hàng của nguồn thay các hàng khác nó ở đích, từ đúng chỗ của hàng đầu bị thay.
    fn replace(&mut self, group: &Group) -> Result<(), AppError> {
        let mut position = None;
        for row in &group.destination {
            if !has(&group.source, row) {
                position.get_or_insert(row.field.position);
                self.drop_destination(row)?;
            }
        }
        self.copy_from(group, &group.code, position, |row| row.json.clone())
    }

    /// Nối đích chưa có vào hàng đầu của trường. Chạy sau khi mọi chỗ trỏ tới nguồn đã sang đích.
    fn unite(&mut self, group: &Group) -> Result<(), AppError> {
        let Some(first) = group.destination.first() else {
            return self.add_missing(group);
        };
        let into = first.field.attribute_id;
        let mut read = self.tx.prepare(
            "SELECT position, target_id FROM wiki_attribute_refs WHERE attribute_id = ?1
             ORDER BY position",
        )?;
        let mut targets = |id: Uuid| -> Result<Vec<(i64, Uuid)>, AppError> {
            Ok(read
                .query_map([id.as_bytes()], |row| {
                    Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?)))
                })?
                .collect::<Result<_, _>>()?)
        };
        let mut known = BTreeMap::new();
        for row in &group.destination {
            for (_, target) in targets(row.field.attribute_id)? {
                known.entry(target).or_insert(row.field.attribute_id);
            }
        }
        let mut next = targets(into)?
            .last()
            .map_or(0, |(position, _)| position + 1);
        for row in &group.source {
            let mut refs = Vec::new();
            for (position, target) in targets(row.field.attribute_id)? {
                if known.contains_key(&target) {
                    continue;
                }
                known.insert(target, into);
                self.tx.execute(
                    "INSERT INTO wiki_attribute_refs (attribute_id, position, target_id, target_kind)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![into.as_bytes(), next, target.as_bytes(), PROFILE_KIND],
                )?;
                refs.push((position, next));
                next += 1;
            }
            self.log.fields.push(MovedField {
                from: row.field.attribute_id,
                to: into,
                added: false,
                refs,
            });
        }
        Ok(())
    }

    /// Chép sang trường tự tạo «… (từ …)». Hai mục cùng mã trường dùng chung một trường mới.
    fn add_variant(&mut self, plan: &mut Plan, group: &Group) -> Result<(), AppError> {
        let merge = self.pair.merge_id;
        let code = edit::code(Uuid::new_v5(&merge, group.code.as_bytes()));
        let option_id = |id: Uuid| Uuid::new_v5(&merge, id.as_bytes());
        if !self.log.created_fields.contains(&code) {
            let name = match plan.variants.get(&group.code) {
                Some(name) => name.clone(),
                None => variant_name(group, &plan.title, &mut plan.names)?,
            };
            definition::create_variant(
                self.tx,
                self.pair.scope,
                &group.code,
                (&code, &name),
                option_id,
                self.now,
            )?;
            self.log.created_fields.push(code.clone());
        }
        let beside = group.destination.last().map(|row| row.field.position);
        self.copy_from(group, &code, beside, |row| match &row.field.value {
            Some(WikiFieldValue::Option { id, .. }) => format!("\"{}\"", option_id(*id)),
            _ => row.json.clone(),
        })
    }

    fn group(
        &mut self,
        plan: &mut Plan,
        group: &Group,
        pick: Option<MergePick>,
    ) -> Result<(), AppError> {
        if !matches!(group.rule, Rule::Union) {
            self.pair_up(group);
        }
        match (&group.rule, pick) {
            (Rule::Union, _) => self.unite(group),
            (Rule::Variant, _) | (Rule::Conflict, Some(MergePick::Both)) => {
                self.add_variant(plan, group)
            }
            (Rule::Fill, _) | (Rule::Conflict, Some(MergePick::Source)) => self.replace(group),
            (Rule::Append, _) => self.add_missing(group),
            (Rule::Conflict, _) => {
                for row in group.missing() {
                    self.drop_source(row);
                }
                Ok(())
            }
        }
    }

    /// Trả đúng khi đích lấy giá trị của nguồn.
    fn single<T: Clone>(
        &mut self,
        column: &str,
        found: &Single<T>,
        pick: Option<MergePick>,
        value: impl Fn(T) -> DroppedValue,
    ) -> Result<bool, AppError> {
        let (side, lost) = match (found, pick) {
            (Single::Keep, _) => return Ok(false),
            (Single::Fill(_), _) => (Side::Destination, None),
            (Single::Conflict { destination, .. }, Some(MergePick::Source)) => {
                (Side::Destination, Some(destination))
            }
            (Single::Conflict { source, .. }, _) => (Side::Source, Some(source)),
        };
        if let Some(lost) = lost {
            self.dropped.push(Dropped {
                side,
                value: value(lost.clone()),
            });
        }
        if side == Side::Source {
            return Ok(false);
        }
        self.tx.execute(
            &format!(
                "UPDATE wiki_profiles SET {column} =
                   (SELECT {column} FROM wiki_profiles WHERE profile_id = ?1)
                 WHERE profile_id = ?2"
            ),
            params![
                self.pair.source.as_bytes(),
                self.pair.destination.as_bytes()
            ],
        )?;
        Ok(true)
    }
}

fn dropped_row(row: &StoredField, citations: Vec<Uuid>) -> DroppedValue {
    DroppedValue::Attribute {
        attribute_id: row.field.attribute_id,
        section_code: row.section_code.clone(),
        attribute_code: row.field.code.clone(),
        json: row.json.clone(),
        option: row.field.kind == Some(ValueKind::Option),
        position: row.field.position,
        updated_utc_ms: row.field.updated_utc_ms,
        citations,
    }
}

impl Pair {
    /// Thêm loại của nguồn vào đích. Chạy trước mọi chủ khác vì chúng xét theo loại đang có.
    pub(super) fn add_types(&self, tx: &Transaction<'_>, plan: &Plan) -> Result<(), AppError> {
        for code in &plan.added_types {
            tx.execute(
                "INSERT INTO wiki_profile_types (profile_id, type_code) VALUES (?1, ?2)",
                params![self.destination.as_bytes(), code],
            )?;
        }
        Ok(())
    }

    /// Đưa trường, tóm tắt, ảnh sang đích theo lựa chọn. Mục đích chưa có thì thêm vào `sections`.
    pub(super) fn move_fields(
        &self,
        tx: &Transaction<'_>,
        mut plan: Plan,
        choices: &[MergeChoice],
        sections: &mut Vec<String>,
        now: UtcMs,
    ) -> Result<(MovedProfile, Vec<Dropped>), AppError> {
        let picked = plan.settle(choices)?;
        let from = read_sections(tx, self.scope, self.source, true)?;
        let mut writer = Writer {
            tx,
            pair: self,
            now,
            log: MovedProfile {
                added_types: std::mem::take(&mut plan.added_types),
                ..MovedProfile::default()
            },
            dropped: Vec::new(),
        };
        let pick = |field| picked.get(&field).copied();
        writer.log.took_summary = writer.single(
            "summary",
            &plan.summary,
            pick(MergeField::Summary),
            |text| DroppedValue::Summary { text },
        )?;
        writer.log.took_cover = writer.single(
            "cover_asset_id",
            &plan.cover,
            pick(MergeField::Cover),
            |asset_id| DroppedValue::Cover { asset_id },
        )?;
        for group in std::mem::take(&mut plan.groups) {
            if group.destination.is_empty() {
                self.ensure_section(tx, &from, &group.section, sections)?;
            }
            writer.group(&mut plan, &group, pick(group.key()))?;
        }
        Ok((writer.log, writer.dropped))
    }

    /// Hàng đã chép, tóm tắt và ảnh đã lấy vẫn như lúc gộp. Nguồn không sửa được sau khi gộp, và
    /// lượt gộp khác đổi cả hai bên như nhau, nên chỉ cần so đích với nguồn.
    pub(super) fn unchanged(
        &self,
        conn: &Connection,
        log: &MovedProfile,
    ) -> Result<bool, AppError> {
        let mut row = conn.prepare(
            "SELECT 1 FROM wiki_attributes d JOIN wiki_attributes s ON s.attribute_id = ?1
             WHERE d.attribute_id = ?2 AND d.profile_id = ?3
               AND (d.value = s.value OR d.attribute_code <> s.attribute_code)",
        )?;
        let mut differing = conn.prepare(
            "SELECT position, target_id FROM wiki_attribute_refs WHERE attribute_id IN (?1, ?2)
             GROUP BY position, target_id HAVING count(*) <> 2",
        )?;
        let mut joined = conn.prepare(
            "SELECT 1 FROM wiki_attribute_refs s JOIN wiki_attribute_refs d USING (target_id)
             WHERE s.attribute_id = ?1 AND s.position = ?2 AND d.attribute_id = ?3
               AND d.position = ?4",
        )?;
        for field in &log.fields {
            let (from, to) = (field.from.as_bytes(), field.to.as_bytes());
            if field.added
                && (!row.exists([from, to, self.destination.as_bytes()])?
                    || differing.exists([from, to])?)
            {
                return Ok(false);
            }
            for (old, new) in &field.refs {
                if !joined.exists(params![from, old, to, new])? {
                    return Ok(false);
                }
            }
        }
        for (column, taken) in [
            ("summary", log.took_summary),
            ("cover_asset_id", log.took_cover),
        ] {
            let sql = format!(
                "SELECT 1 FROM wiki_profiles s JOIN wiki_profiles d
                 WHERE s.profile_id = ?1 AND d.profile_id = ?2 AND s.{column} IS d.{column}"
            );
            if taken
                && !conn
                    .prepare(&sql)?
                    .exists([self.source.as_bytes(), self.destination.as_bytes()])?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Gỡ phần đã chép và trả phần của đích từ nhật ký. Bên gọi đã kiểm [`Self::unchanged`].
    pub(super) fn return_fields(
        &self,
        tx: &Transaction<'_>,
        log: &MovedProfile,
        dropped: &[Dropped],
        hooks: &[&dyn ProfileMergeHook],
    ) -> Result<(), AppError> {
        for field in &log.fields {
            for (_, position) in &field.refs {
                tx.execute(
                    "DELETE FROM wiki_attribute_refs WHERE attribute_id = ?1 AND position = ?2",
                    params![field.to.as_bytes(), position],
                )?;
            }
            if !field.added {
                continue;
            }
            // Nguồn tác giả gắn sau khi gộp là của điều này, nên về cùng trường ở hồ sơ cũ.
            tx.execute(
                "UPDATE wiki_citations SET profile_id = ?1, attribute_id = ?2
                 WHERE attribute_id = ?3",
                params![
                    self.source.as_bytes(),
                    field.from.as_bytes(),
                    field.to.as_bytes()
                ],
            )?;
            for table in ["wiki_attribute_refs", "wiki_attributes"] {
                tx.execute(
                    &format!("DELETE FROM {table} WHERE attribute_id = ?1"),
                    [field.to.as_bytes()],
                )?;
            }
        }
        for (column, taken) in [
            ("summary", log.took_summary),
            ("cover_asset_id", log.took_cover),
        ] {
            if taken {
                tx.execute(
                    &format!("UPDATE wiki_profiles SET {column} = NULL WHERE profile_id = ?1"),
                    [self.destination.as_bytes()],
                )?;
            }
        }
        for item in dropped.iter().filter(|d| d.side == Side::Destination) {
            self.return_dropped(tx, &item.value)?;
        }
        for code in &log.created_fields {
            let mut used = false;
            for hook in hooks {
                used |= hook.uses_field(tx, self.scope, code)?;
            }
            if !used {
                definition::remove_unused(tx, self.scope, code)?;
            }
        }
        Ok(())
    }

    fn return_dropped(&self, tx: &Transaction<'_>, value: &DroppedValue) -> Result<(), AppError> {
        let kept = self.destination.as_bytes();
        match value {
            DroppedValue::Attribute {
                attribute_id,
                section_code,
                attribute_code,
                json,
                position,
                updated_utc_ms,
                citations,
                ..
            } => {
                // Nhập lại gói cũ có thể đã trả hàng này về trước.
                tx.execute(
                    "INSERT INTO wiki_attributes (attribute_id, profile_id, section_code,
                       attribute_code, value, position, updated_utc_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) ON CONFLICT (attribute_id) DO NOTHING",
                    params![
                        attribute_id.as_bytes(),
                        kept,
                        section_code,
                        attribute_code,
                        json,
                        position,
                        updated_utc_ms
                    ],
                )?;
                for citation in citations {
                    tx.execute(
                        "UPDATE wiki_citations SET attribute_id = ?1
                         WHERE citation_id = ?2 AND profile_id = ?3 AND attribute_id IS NULL",
                        params![attribute_id.as_bytes(), citation.as_bytes(), kept],
                    )?;
                }
            }
            DroppedValue::Summary { text } => {
                tx.execute(
                    "UPDATE wiki_profiles SET summary = ?2 WHERE profile_id = ?1",
                    params![kept, text],
                )?;
            }
            // Ảnh có thể đã bị dọn, khi đó hồ sơ về trạng thái không có ảnh.
            DroppedValue::Cover { asset_id } => {
                tx.execute(
                    "UPDATE wiki_profiles SET cover_asset_id =
                       (SELECT asset_id FROM asset_items WHERE asset_id = ?2)
                     WHERE profile_id = ?1",
                    params![kept, asset_id.as_bytes()],
                )?;
            }
        }
        Ok(())
    }

    /// Gỡ các loại đã thêm. Chạy sau mọi chủ khác.
    pub(super) fn remove_types(
        &self,
        tx: &Transaction<'_>,
        log: &MovedProfile,
    ) -> Result<(), AppError> {
        for code in &log.added_types {
            tx.execute(
                "DELETE FROM wiki_profile_types WHERE profile_id = ?1 AND type_code = ?2",
                params![self.destination.as_bytes(), code],
            )?;
        }
        Ok(())
    }
}

impl MovedProfile {
    pub(super) fn is_empty(&self) -> bool {
        self.fields.is_empty()
            && self.created_fields.is_empty()
            && self.added_types.is_empty()
            && !self.took_summary
            && !self.took_cover
    }

    /// Các trường của đích mà lượt gộp đã chép hoặc nối thêm.
    pub(super) fn written(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.fields
            .iter()
            .filter(|field| field.added || !field.refs.is_empty())
            .map(|field| field.to)
    }

    /// Nhật ký cho bản sao của hồ sơ. `kept`, `merged` là ID mới của bên được chép. Đích không được
    /// chép thì hoàn tác ở bản sao không được đụng tới nó, chỉ giữ chỗ hiện của nguồn trích dẫn.
    pub(in crate::modules::m02_wiki) fn remap(
        &mut self,
        kept: Option<Uuid>,
        merged: Option<Uuid>,
        child: impl Fn(Uuid, &str, Uuid) -> Uuid,
    ) {
        let moved = |parent: Option<Uuid>, id| match parent {
            Some(parent) => child(parent, "attribute_id", id),
            None => id,
        };
        for field in &mut self.fields {
            field.from = moved(merged, field.from);
            field.to = moved(kept, field.to);
        }
        if kept.is_none() {
            let mut fields = std::mem::take(&mut self.fields);
            for field in &mut fields {
                field.added = false;
                field.refs.clear();
            }
            *self = Self {
                fields,
                ..Self::default()
            };
        }
    }
}

impl Dropped {
    pub(in crate::modules::m02_wiki) fn cover(&self) -> Option<Uuid> {
        match self.value {
            DroppedValue::Cover { asset_id } => Some(asset_id),
            _ => None,
        }
    }

    /// Đổi ID của hàng và của nguồn trích dẫn cho bản sao; `kept`, `merged` như ở
    /// [`MovedProfile::remap`].
    pub(in crate::modules::m02_wiki) fn remap(
        &mut self,
        (kept, merged): (Option<Uuid>, Option<Uuid>),
        attribute: impl Fn(Uuid, Uuid) -> Uuid,
        citation: impl Fn(Uuid, Uuid) -> Uuid,
        asset: impl Fn(Uuid) -> Uuid,
    ) {
        let parent = match self.side {
            Side::Source => merged,
            Side::Destination => kept,
        };
        match &mut self.value {
            DroppedValue::Attribute {
                attribute_id,
                citations,
                ..
            } => {
                if let Some(parent) = parent {
                    *attribute_id = attribute(parent, *attribute_id);
                    for id in citations {
                        *id = citation(parent, *id);
                    }
                }
            }
            DroppedValue::Cover { asset_id } => *asset_id = asset(*asset_id),
            DroppedValue::Summary { .. } => {}
        }
    }

    /// Lựa chọn của gói có thể mang ID khác ở máy.
    pub(in crate::modules::m02_wiki) fn map_option(
        &mut self,
        local: impl Fn(Uuid) -> Uuid,
    ) -> Result<(), AppError> {
        if let DroppedValue::Attribute {
            json, option: true, ..
        } = &mut self.value
        {
            let id: Uuid = serde_json::from_str(json)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
            *json = format!("\"{}\"", local(id));
        }
        Ok(())
    }
}

/// Trường của nguồn gộp đang hiện ở trường nào của hồ sơ hiện hành.
pub(in crate::modules::m02_wiki) struct ShownFields {
    own: BTreeSet<Uuid>,
    moved: BTreeMap<Uuid, Uuid>,
}

impl ShownFields {
    pub(in crate::modules::m02_wiki) fn read(
        conn: &Connection,
        profile: Uuid,
    ) -> Result<Self, AppError> {
        let id = [profile.as_bytes()];
        let own = conn
            .prepare("SELECT attribute_id FROM wiki_attributes WHERE profile_id = ?1")?
            .query_map(id, |row| row.get(0).map(Uuid::from_bytes))?
            .collect::<Result<_, _>>()?;
        let mut logs = conn.prepare(
            "WITH RECURSIVE kept(id) AS (
               SELECT ?1 UNION
               SELECT r.from_profile_id FROM kept JOIN wiki_redirects r ON r.to_profile_id = kept.id
             )
             SELECT json_extract(f.value, '$.from'), json_extract(f.value, '$.to')
             FROM kept JOIN wiki_redirects r ON r.to_profile_id = kept.id
             JOIN wiki_merges m USING (merge_id)
             JOIN json_each(m.moved_links, '$.profile.fields') f",
        )?;
        let mut moved = BTreeMap::new();
        for row in logs.query_map(id, |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })? {
            let (from, to) = row?;
            moved.insert(parse(&from)?, parse(&to)?);
        }
        Ok(Self { own, moved })
    }

    /// Trống khi trường không có ở hồ sơ hiện hành, khi đó nguồn của nó hiện ở cấp hồ sơ.
    pub(in crate::modules::m02_wiki) fn find(&self, attribute: Uuid) -> Option<Uuid> {
        let mut id = attribute;
        // Mỗi lượt gộp đi một bước; chặn số bước để nhật ký hỏng không làm lặp mãi.
        for _ in 0..=self.moved.len() {
            if self.own.contains(&id) {
                return Some(id);
            }
            id = *self.moved.get(&id)?;
        }
        None
    }
}

fn parse(id: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(id)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}

/// Điều kiện SQL cho hàng `a` của `wiki_attributes`: chưa được chép sang hồ sơ giữ lại. Hàng gốc và
/// bản chép nói cùng một điều nên chỗ nào đếm cả kho thì chỉ tính một.
pub(in crate::modules::m02_wiki) const NOT_COPIED: &str = "NOT EXISTS (
    SELECT 1 FROM wiki_redirects gone JOIN wiki_merges merged USING (merge_id)
    JOIN json_each(merged.moved_links, '$.profile.fields') field
    WHERE gone.from_profile_id = a.profile_id
      AND replace(json_extract(field.value, '$.from'), '-', '') = lower(hex(a.attribute_id)))";

/// Chỗ trỏ tới hồ sơ mà lượt gộp khác đã chép đi, để hoàn tác một lượt đổi theo cả bản chép.
pub(super) struct CopiedRefs(Vec<(bool, Option<Uuid>, Vec<MovedField>)>);

impl CopiedRefs {
    pub(super) fn read(conn: &Connection, except: Uuid) -> Result<Self, AppError> {
        let mut logs = conn.prepare(
            "SELECT undone_utc_ms IS NULL, json_extract(moved_links, '$.replaced_attribute'),
                    json_extract(moved_links, '$.profile.fields')
             FROM wiki_merges
             WHERE merge_id <> ?1 AND json_type(moved_links, '$.profile.fields') = 'array'",
        )?;
        let rows = logs.query_map([except.as_bytes()], |row| {
            Ok((
                row.get(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut found = Vec::new();
        for row in rows {
            let (active, replaced, fields) = row?;
            let fields = serde_json::from_str(&fields)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
            found.push((active, replaced.as_deref().map(parse).transpose()?, fields));
        }
        Ok(Self(found))
    }

    /// Chỗ này do một lượt đã hoàn tác gỡ đi, không phải tác giả sửa.
    pub(super) fn taken_back(&self, (attribute, position): (Uuid, i64)) -> bool {
        self.0.iter().any(|(active, _, fields)| {
            !active
                && fields.iter().any(|field| {
                    field.to == attribute
                        && (field.added || field.refs.iter().any(|(_, to)| *to == position))
                })
        })
    }

    /// Mọi bản chép còn hiệu lực của một chỗ, kể cả bản chép của bản chép.
    pub(super) fn copies(&self, place: (Uuid, i64)) -> Vec<(Uuid, i64)> {
        let mut found = Vec::new();
        let mut open = vec![place];
        while let Some((attribute, position)) = open.pop() {
            for (_, replaced, fields) in self.0.iter().filter(|(active, ..)| *active) {
                for field in fields.iter().filter(|field| field.from == attribute) {
                    let to = if field.added {
                        Some(position)
                    } else {
                        let same = field.refs.iter().find(|(from, _)| *from == position);
                        same.map(|(_, to)| *to)
                    };
                    if let Some(to) = to
                        && *replaced != Some(field.to)
                        && !found.contains(&(field.to, to))
                    {
                        found.push((field.to, to));
                        open.push((field.to, to));
                    }
                }
            }
        }
        found
    }
}

/// Trường của đích trỏ về chính nó sau khi gộp, trong số `changed`.
pub(super) fn self_fields(
    conn: &Connection,
    destination: Uuid,
    changed: &BTreeSet<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let mut query = conn.prepare(
        "SELECT DISTINCT a.attribute_id FROM wiki_attribute_refs r
         JOIN wiki_attributes a ON a.attribute_id = r.attribute_id
         WHERE r.target_id = ?1 AND r.target_kind = ?2 AND a.profile_id = ?1 ORDER BY 1",
    )?;
    let rows = query
        .query_map(params![destination.as_bytes(), PROFILE_KIND], |row| {
            row.get(0).map(Uuid::from_bytes)
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows.into_iter().filter(|id| changed.contains(id)).collect())
}
