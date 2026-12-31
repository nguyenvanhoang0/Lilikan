//! Lệnh loại quan hệ.
use super::*;
use crate::modules::m03_rel::{
    Ranks, create_relation_type_as, direct::overlaps::overlaps_of_type, preview_type_removal,
    remove_type, restore_type, seed_types,
};

/// Yêu cầu gieo loại mẫu cho một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeSeedReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Truyện.
    pub story_id: StoryId,
}

/// Kết quả gieo loại mẫu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeSeedRes {
    /// Truyện.
    pub story_id: StoryId,
}

/// Gieo loại mẫu còn thiếu, gọi lại không gieo thêm. Lỗi như `seed_types`.
pub fn rel_type_seed(
    vault: &Vault,
    req: RelTypeSeedReq,
    now: UtcMs,
) -> Result<RelTypeSeedRes, AppError> {
    seed_types(vault, req.story_id.0, now)?;
    Ok(RelTypeSeedRes {
        story_id: req.story_id,
    })
}

/// Một loại quan hệ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelType {
    /// ID loại.
    pub type_id: Uuid,
    /// Mã loại mẫu, trống khi là loại tự đặt.
    pub code: Option<String>,
    /// Là loại mẫu.
    pub builtin: bool,
    /// Loại đã bỏ.
    pub removed: bool,
    /// Tên, đọc từ nguồn tới đích.
    pub name: String,
    /// Tên nghịch, đọc từ đích về nguồn.
    pub inverse_name: Option<String>,
    /// Có hướng.
    pub directed: bool,
    /// Nửa cạnh, là thái độ một phía.
    pub half_edge: bool,
    /// Số họ.
    #[ts(type = "number")]
    pub family_no: i64,
    /// Các biến thể chọn được.
    pub variants: Vec<String>,
    /// Loại hồ sơ nhận ở đầu nguồn, rỗng là mọi loại.
    pub from_types: Vec<String>,
    /// Loại hồ sơ nhận ở đầu đích, rỗng là mọi loại.
    pub to_types: Vec<String>,
    /// Mức quan trọng mặc định.
    pub important: bool,
}

/// Yêu cầu đọc loại của một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeListReq {
    /// Truyện.
    pub story_id: StoryId,
    /// Trả cả loại đã bỏ.
    pub include_removed: bool,
}

/// Loại theo họ rồi tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeListRes {
    /// Các loại. Truyện mới chưa gieo mẫu thì rỗng.
    pub types: Vec<RelType>,
}

/// Đọc loại, không tự gieo nên đọc được ở kho chỉ đọc. Đọc được cả khi tắt Wiki, Quan hệ.
pub fn rel_type_list(vault: &Vault, req: RelTypeListReq) -> Result<RelTypeListRes, AppError> {
    let rows = vault.read_transaction(DbFile::Workspace, |tx| {
        lists::types_of_scope(tx, req.story_id.0, req.include_removed)
    })?;
    let types = rows.into_iter().map(|row| RelType {
        type_id: row.id,
        builtin: row.code.is_some(),
        code: row.code,
        removed: row.removed,
        name: row.spec.name,
        inverse_name: row.spec.inverse_name,
        directed: row.spec.directed,
        half_edge: row.spec.half_edge,
        family_no: row.spec.family_no.unwrap_or_default(),
        variants: row.spec.variants.unwrap_or_default(),
        from_types: row.spec.from_types,
        to_types: row.spec.to_types,
        important: row.spec.important,
    });
    Ok(RelTypeListRes {
        types: types.collect(),
    })
}

/// Yêu cầu tạo loại tự đặt.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeCreateReq {
    /// ID lượt ghi, cũng là ID loại.
    pub op_id: OpId,
    /// Truyện.
    pub story_id: StoryId,
    /// Số họ.
    #[ts(type = "number")]
    pub family_no: i64,
    /// Tên, đọc từ nguồn tới đích.
    pub name: String,
    /// Tên nghịch, đọc từ đích về nguồn.
    pub inverse_name: Option<String>,
    /// Có hướng.
    pub directed: bool,
    /// Nửa cạnh, là thái độ một phía.
    pub half_edge: bool,
    /// Các biến thể chọn được, rỗng là không có.
    pub variants: Vec<String>,
    /// Loại hồ sơ nhận ở đầu nguồn, rỗng là mọi loại.
    pub from_types: Vec<String>,
    /// Loại hồ sơ nhận ở đầu đích, rỗng là mọi loại.
    pub to_types: Vec<String>,
    /// Mức quan trọng mặc định.
    pub important: bool,
}

/// Kết quả tạo loại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeCreateRes {
    /// ID loại.
    pub type_id: Uuid,
}

/// Tạo loại. Lỗi và quy tắc gửi lại như `create_relation_type_as`.
pub fn rel_type_create(
    vault: &Vault,
    req: RelTypeCreateReq,
    now: UtcMs,
) -> Result<RelTypeCreateRes, AppError> {
    let request = CreateRelationType {
        scope_id: req.story_id.0,
        family_no: Some(req.family_no),
        name: req.name,
        from_types: req.from_types,
        to_types: req.to_types,
        half_edge: req.half_edge,
        directed: req.directed,
        inverse_name: req.inverse_name,
        max_count: None,
        max_side: None,
        variants: (!req.variants.is_empty()).then_some(req.variants),
        important: req.important,
        must_coexist: false,
        acyclic: false,
        transitive: false,
        min_age_gap: None,
    };
    let type_id = create_relation_type_as(vault, req.op_id, request, now)?;
    Ok(RelTypeCreateRes { type_id })
}

/// Yêu cầu xem trước khi bỏ loại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeRemovalPreviewReq {
    /// ID loại.
    pub type_id: Uuid,
}

/// Một quan hệ đang dùng loại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeMember {
    /// Quan hệ.
    pub relation: RelRelation,
    /// Đã gỡ riêng từ trước.
    pub removed: bool,
}

/// Các quan hệ của loại theo giờ tạo.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeRemovalPreviewRes {
    /// Các quan hệ, kể cả đã gỡ.
    pub members: Vec<RelTypeMember>,
}

/// Xem quan hệ của loại trước khi bỏ. Lỗi như `preview_type_removal`.
pub fn rel_type_removal_preview(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    req: RelTypeRemovalPreviewReq,
) -> Result<RelTypeRemovalPreviewRes, AppError> {
    let (relations, removed): (Vec<_>, Vec<_>) = preview_type_removal(vault, req.type_id)?
        .into_iter()
        .map(|m| (m.relation, m.archived))
        .unzip();
    let relations =
        vault.read_transaction(DbFile::Workspace, |tx| describe(tx, wiki, relations))?;
    let members = relations.into_iter().zip(removed);
    Ok(RelTypeRemovalPreviewRes {
        members: members
            .map(|(relation, removed)| RelTypeMember { relation, removed })
            .collect(),
    })
}

/// Chuyển quan hệ của loại bị bỏ sang loại khác.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeConvert {
    /// Loại nhận.
    pub to_type_id: Uuid,
    /// Quan hệ đổi chiều, chỉ dùng khi chuyển từ loại không hướng sang có hướng.
    pub reversed: Vec<Uuid>,
    /// Quan hệ giữ chiều, chỉ dùng khi chuyển từ loại không hướng sang có hướng.
    pub kept: Vec<Uuid>,
}

/// Yêu cầu bỏ loại.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID loại.
    pub type_id: Uuid,
    /// Trống là gỡ mọi quan hệ của loại.
    pub convert: Option<RelTypeConvert>,
}

/// Kết quả bỏ loại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeRemoveRes {
    /// ID loại.
    pub type_id: Uuid,
    /// Quan hệ của loại nhận đang trùng lúc, để màn nhắc.
    pub overlapping: Vec<RelRelation>,
}

/// Bỏ loại, gửi lại là thành công. Lỗi như `remove_type`.
pub fn rel_type_remove(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelTypeRemoveReq,
    now: UtcMs,
) -> Result<RelTypeRemoveRes, AppError> {
    let receiver = req.convert.as_ref().map(|c| c.to_type_id);
    let mode = match req.convert {
        None => RemovalMode::RemoveAll,
        Some(c) => RemovalMode::Convert {
            to: c.to_type_id,
            reversed: c.reversed,
            kept: c.kept,
        },
    };
    remove_type(vault, wiki, req.op_id, req.type_id, mode, now)?;
    let overlapping = match receiver {
        Some(id) => overlapping_of_type(vault, wiki, timeline, id)?,
        None => vec![],
    };
    Ok(RelTypeRemoveRes {
        type_id: req.type_id,
        overlapping,
    })
}

/// Mọi quan hệ của loại đang trùng lúc với quan hệ khác.
fn overlapping_of_type(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    type_id: Uuid,
) -> Result<Vec<RelRelation>, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let mut relations = vec![];
        for context in lists::contexts_of_type(tx, type_id)? {
            let scope = lists::scope_of(tx, context)?;
            let positions = Ranks::new(tx, wiki, timeline).positions(context, scope)?;
            let found = overlaps_of_type(tx, &positions, context, type_id, None)?;
            let ids: BTreeSet<_> = found.into_keys().collect();
            let ids: Vec<_> = ids.into_iter().collect();
            relations.extend(lists::relations_by_ids(tx, context, &ids)?);
        }
        describe(tx, wiki, relations)
    })
}

/// Yêu cầu lấy lại loại đã bỏ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID loại.
    pub type_id: Uuid,
}

/// Kết quả lấy lại loại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTypeRestoreRes {
    /// ID loại.
    pub type_id: Uuid,
    /// Số quan hệ ở lại loại mới vì đã được chuyển tiếp.
    #[ts(type = "number")]
    pub skipped: i64,
    /// Quan hệ của loại đang trùng lúc, để màn nhắc.
    pub overlapping: Vec<RelRelation>,
}

/// Lấy lại loại, gửi lại là thành công. Lỗi như `restore_type`.
pub fn rel_type_restore(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelTypeRestoreReq,
    now: UtcMs,
) -> Result<RelTypeRestoreRes, AppError> {
    let skipped = restore_type(vault, req.op_id, req.type_id, now)?;
    Ok(RelTypeRestoreRes {
        type_id: req.type_id,
        skipped,
        overlapping: overlapping_of_type(vault, wiki, timeline, req.type_id)?,
    })
}
