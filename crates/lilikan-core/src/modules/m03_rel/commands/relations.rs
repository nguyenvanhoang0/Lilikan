//! Lệnh quan hệ: danh sách, thêm, sửa, khoảng, gỡ và lấy lại.
use super::*;
use crate::modules::m03_rel::{
    Ranks, Transfer, create_relation, direct::overlaps::overlaps_of_type, edit_relation_seen,
    overlapping_relations, preview_removal, remove_relation, replace_spans_seen, restore_removed,
    transfer_relation, undo_transfer,
};

/// Trần số hồ sơ một lượt đọc, đủ cho một lưới hồ sơ (P-F37).
const MAX_PROFILES: usize = 100;

/// Chiều nhìn từ hồ sơ được hỏi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RelDirection {
    /// Hồ sơ là đầu nguồn.
    Out,
    /// Hồ sơ là đầu đích.
    In,
    /// Loại không hướng.
    Both,
}

/// Một quan hệ nhìn từ hồ sơ được hỏi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelListItem {
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// ID loại.
    pub type_id: Uuid,
    /// Mã loại mẫu, trống khi là loại tự đặt.
    pub type_code: Option<String>,
    /// Số họ của loại.
    #[ts(type = "number")]
    pub family_no: i64,
    /// Tên theo chiều nhìn: tên nghịch khi hồ sơ là đầu đích.
    pub label: String,
    /// Chiều nhìn.
    pub direction: RelDirection,
    /// Hồ sơ ở đầu kia.
    pub other: RelProfile,
    /// Nửa cạnh, là thái độ một phía.
    pub half_edge: bool,
    /// Biến thể.
    pub variant: Option<String>,
    /// Ghi chú.
    pub note: Option<String>,
    /// Mức quan trọng đặt riêng, trống là theo loại.
    pub important: Option<bool>,
    /// Mức quan trọng có hiệu lực.
    pub is_important: bool,
    /// Các khoảng tồn tại, rỗng là suốt Truyện.
    pub spans: Vec<RelSpan>,
    /// Đang trùng lúc với quan hệ khác cùng loại, để màn nhắc.
    pub overlapping: bool,
}

/// Yêu cầu đọc quan hệ của nhiều hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelListReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Từ 1 đến 100 hồ sơ.
    pub profile_ids: Vec<Uuid>,
}

/// Quan hệ của một hồ sơ được hỏi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelListGroup {
    /// ID đã gửi, có thể là ID trước khi gộp.
    pub asked_id: Uuid,
    /// Hồ sơ hiện hành.
    pub profile: RelProfile,
    /// Quan hệ đang hiện, theo giờ tạo.
    pub relations: Vec<RelListItem>,
}

/// Quan hệ xếp theo thứ tự hồ sơ gửi vào.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelListRes {
    /// Mỗi hồ sơ một nhóm.
    pub groups: Vec<RelListGroup>,
    /// ID không có hoặc thuộc Truyện khác.
    pub missing: Vec<Uuid>,
}

/// Đọc quan hệ hai chiều của nhiều hồ sơ. Ngoài 1 đến 100 ID trả `input.invalid` tại
/// `profile_ids`, ngữ cảnh không thuộc Truyện trả `input.invalid` tại `context_id`.
pub fn rel_list(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelListReq,
) -> Result<RelListRes, AppError> {
    if !(1..=MAX_PROFILES).contains(&req.profile_ids.len()) {
        return Err(invalid_fields([("profile_ids", "invalid")]));
    }
    let context = req.context_id.0;
    vault.read_transaction(DbFile::Workspace, |tx| {
        let scope = lists::scope_of(tx, context)?;
        let foreign = lists::foreign_profiles(tx, scope, &req.profile_ids)?;
        let own = req.profile_ids.iter().copied();
        let asked = Names::read(tx, wiki, own.filter(|id| !foreign.contains(id)))?;
        let current: BTreeSet<_> = asked.0.values().map(|p| p.profile_id).collect();
        let current: Vec<_> = current.into_iter().collect();
        let relations = if current.is_empty() {
            vec![]
        } else {
            lists::relations_touching(tx, context, &current)?
        };
        let types: BTreeSet<_> = relations.iter().map(|r| r.type_id).collect();
        let types = lists::types_by_ids(tx, &types.into_iter().collect::<Vec<_>>())?;
        let ends = relations.iter().flat_map(|r| [r.source, r.target]);
        let names = Names::read(tx, wiki, ends)?;
        let mut positions = None;
        let mut overlapping = BTreeSet::new();
        // Chỉ vợ chồng và sư phụ có phép nhắc, nên số câu ở đây không theo số quan hệ.
        for id in types.values().filter(|t| t.reminds()).map(|t| t.id) {
            let positions = match &positions {
                Some(ready) => ready,
                None => positions.insert(Ranks::new(tx, wiki, timeline).positions(context, scope)?),
            };
            overlapping.extend(overlaps_of_type(tx, positions, context, id, None)?.into_keys());
        }
        let item = |r: &Relation, profile: Uuid| -> Option<RelListItem> {
            let incoming = names.get(r.target).profile_id == profile;
            if !incoming && names.get(r.source).profile_id != profile {
                return None;
            }
            let kind = types.get(&r.type_id)?;
            let inverse = kind.spec.inverse_name.as_ref().filter(|_| incoming);
            Some(RelListItem {
                relation_id: r.id,
                type_id: r.type_id,
                type_code: kind.code.clone(),
                family_no: kind.spec.family_no.unwrap_or_default(),
                label: inverse.unwrap_or(&kind.spec.name).clone(),
                direction: match (kind.spec.directed, incoming) {
                    (false, _) => RelDirection::Both,
                    (true, true) => RelDirection::In,
                    (true, false) => RelDirection::Out,
                },
                other: names.get(if incoming { r.source } else { r.target }),
                half_edge: kind.spec.half_edge,
                variant: r.variant.clone(),
                note: r.note.clone(),
                important: r.important,
                is_important: r.important.unwrap_or(kind.spec.important),
                spans: r.spans.iter().cloned().map(Into::into).collect(),
                overlapping: overlapping.contains(&r.id),
            })
        };
        let mut res = RelListRes {
            groups: vec![],
            missing: vec![],
        };
        for &asked_id in &req.profile_ids {
            match asked.0.get(&asked_id) {
                None => res.missing.push(asked_id),
                Some(profile) => res.groups.push(RelListGroup {
                    asked_id,
                    profile: profile.clone(),
                    relations: relations
                        .iter()
                        .filter_map(|r| item(r, profile.profile_id))
                        .collect(),
                }),
            }
        }
        Ok(res)
    })
}

/// Quan hệ sau một lượt ghi, kèm các quan hệ trùng lúc với nó để màn nhắc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelWritten {
    /// Quan hệ như đang lưu.
    pub relation: RelRelation,
    /// Quan hệ cùng loại đang trùng lúc (vợ chồng, sư phụ). Là lời nhắc, không phải lỗi.
    pub overlapping: Vec<RelRelation>,
}

fn written(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    context: Uuid,
    id: Uuid,
) -> Result<RelWritten, AppError> {
    let mut ids = vec![id];
    ids.extend(overlapping_relations(vault, wiki, timeline, context, id)?);
    let mut found = vault
        .read_transaction(DbFile::Workspace, |tx| {
            describe_ids(tx, wiki, context, &ids)
        })?
        .into_iter();
    Ok(RelWritten {
        relation: found
            .next()
            .ok_or_else(|| AppError::new("notfound.object"))?,
        overlapping: found.collect(),
    })
}

/// Yêu cầu thêm quan hệ.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelCreateReq {
    /// ID lượt ghi, cũng là ID quan hệ.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID loại.
    pub type_id: Uuid,
    /// Đầu nguồn.
    pub source_id: Uuid,
    /// Đầu đích.
    pub target_id: Uuid,
    /// Biến thể.
    pub variant: Option<String>,
    /// Ghi chú.
    pub note: Option<String>,
    /// Mức quan trọng đặt riêng, trống là theo loại.
    pub important: Option<bool>,
    /// Các khoảng tồn tại, rỗng là suốt Truyện.
    pub spans: Vec<RelSpan>,
}

/// Kết quả thêm quan hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelCreateRes {
    /// Cặp không hướng đã có quan hệ này: ghi chú, khoảng vừa gửi **không** được ghi.
    pub existing: bool,
    /// Quan hệ đang lưu.
    pub written: RelWritten,
}

/// Thêm quan hệ. Lỗi và quy tắc gửi lại như `create_relation`; hồ sơ Dùng chung trả
/// `input.invalid`, lý do `shared_profile` ở đúng trường hồ sơ.
pub fn rel_create(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelCreateReq,
    now: UtcMs,
) -> Result<RelCreateRes, AppError> {
    let context = req.context_id.0;
    let relation = Relation {
        id: req.op_id.0,
        context,
        type_id: req.type_id,
        source: req.source_id,
        target: req.target_id,
        spans: core_spans(req.spans)?,
        note: req.note,
        variant: req.variant,
        important: req.important,
    };
    let id = create_relation(vault, wiki, &relation, now)
        .map_err(|error| explain_shared(vault, &relation, error))?;
    Ok(RelCreateRes {
        existing: id != relation.id,
        written: written(vault, wiki, timeline, context, id)?,
    })
}

/// Lõi trả chung `invalid` khi hồ sơ không thuộc Truyện; màn cần biết đó là hồ sơ Dùng chung.
fn explain_shared(vault: &Vault, r: &Relation, mut error: AppError) -> AppError {
    for issue in error.fields.iter_mut().flatten() {
        let id = match issue.field.as_str() {
            "source_id" => r.source,
            "target_id" => r.target,
            _ => continue,
        };
        let shared = vault.read(DbFile::Workspace, |c| lists::is_shared_profile(c, id));
        if issue.reason_key == "invalid" && matches!(shared, Ok(true)) {
            issue.reason_key = "shared_profile".into();
        }
    }
    error
}

/// Phần sửa được mà không đổi hai đầu, loại và khoảng.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelDetails {
    /// Biến thể.
    pub variant: Option<String>,
    /// Ghi chú.
    pub note: Option<String>,
    /// Mức quan trọng đặt riêng, trống là theo loại.
    pub important: Option<bool>,
}

/// Yêu cầu sửa biến thể, ghi chú, mức quan trọng, thay cả ba.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Giá trị mới.
    pub details: RelDetails,
    /// Giá trị màn đọc được trước khi sửa.
    pub seen: RelDetails,
}

/// Kết quả sửa quan hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelUpdateRes {
    /// Quan hệ đang lưu.
    pub written: RelWritten,
}

/// Sửa quan hệ. Kho đã bằng giá trị gửi lên là thành công; khác `seen` trả `conflict.stale`.
/// Lỗi khác như `edit_relation`.
pub fn rel_update(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelUpdateReq,
) -> Result<RelUpdateRes, AppError> {
    let context = req.context_id.0;
    let seen = RelationDetails {
        variant: req.seen.variant,
        note: req.seen.note,
        important: req.seen.important,
    };
    // Lõi chỉ đọc ngữ cảnh, ID và ba phần sửa được; phần còn lại lấy từ kho.
    let relation = Relation {
        id: req.relation_id,
        context,
        type_id: Uuid::nil(),
        source: Uuid::nil(),
        target: Uuid::nil(),
        spans: vec![],
        note: req.details.note,
        variant: req.details.variant,
        important: req.details.important,
    };
    edit_relation_seen(vault, &relation, Some(&seen))?;
    Ok(RelUpdateRes {
        written: written(vault, wiki, timeline, context, req.relation_id)?,
    })
}

/// Yêu cầu thay tập khoảng.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSpansSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Tập khoảng mới, rỗng là suốt Truyện.
    pub spans: Vec<RelSpan>,
    /// Tập khoảng màn đọc được trước khi sửa.
    pub seen: Vec<RelSpan>,
}

/// Kết quả thay tập khoảng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSpansSetRes {
    /// Quan hệ đang lưu.
    pub written: RelWritten,
}

/// Thay tập khoảng. Quy tắc `seen` như `rel_update`, lỗi khác như `replace_spans`.
pub fn rel_spans_set(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSpansSetReq,
) -> Result<RelSpansSetRes, AppError> {
    let context = req.context_id.0;
    let (spans, seen) = (core_spans(req.spans)?, core_spans(req.seen)?);
    replace_spans_seen(
        vault,
        Some(timeline),
        context,
        req.relation_id,
        &spans,
        Some(&seen),
    )?;
    Ok(RelSpansSetRes {
        written: written(vault, wiki, timeline, context, req.relation_id)?,
    })
}

/// Yêu cầu chuyển người giữ, chủ hoặc nơi ở từ một Chương.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTransferReq {
    /// Mã lượt ghi, cũng là ID quan hệ nếu lượt này phải tạo mới.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Loại có hướng, tối đa một và chặn khi vượt.
    pub type_id: Uuid,
    /// Hồ sơ ở đầu bị giới hạn: đồ vật của «đang giữ», người của «đang ở».
    pub kept_profile_id: Uuid,
    /// Hồ sơ mới ở đầu kia.
    pub new_profile_id: Uuid,
    /// Chương đầu tiên của lần mới. Không nhận cảnh.
    pub from_chapter_id: ChapterId,
}

/// Hai quan hệ sau lượt chuyển.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTransferRes {
    /// Hồ sơ mới đã nối sẵn ở Chương đó, không ghi gì và không có lượt để hoàn tác.
    pub already_held: bool,
    /// Quan hệ vừa kết thúc ở Chương liền trước, trống khi trước đó chưa có ai.
    pub previous: Option<RelRelation>,
    /// Quan hệ của hồ sơ mới.
    pub current: RelRelation,
}

/// Chuyển trong một lượt. Gửi lại cùng `op_id` trả kết quả cũ. Lỗi như `transfer_relation`.
pub fn rel_transfer(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelTransferReq,
    now: UtcMs,
) -> Result<RelTransferRes, AppError> {
    let context = req.context_id.0;
    let transfer = Transfer {
        context,
        type_id: req.type_id,
        kept: req.kept_profile_id,
        receiver: req.new_profile_id,
        from_chapter: req.from_chapter_id.0,
    };
    let done = transfer_relation(vault, wiki, timeline, req.op_id, transfer, now)?;
    let ids: Vec<_> = [done.current].into_iter().chain(done.previous).collect();
    let mut found = vault
        .read_transaction(DbFile::Workspace, |tx| {
            describe_ids(tx, wiki, context, &ids)
        })?
        .into_iter();
    Ok(RelTransferRes {
        already_held: done.already_held,
        current: found
            .next()
            .ok_or_else(|| AppError::new("notfound.object"))?,
        previous: found.next(),
    })
}

/// Yêu cầu hoàn tác một lượt chuyển.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTransferUndoReq {
    /// Mã lượt ghi.
    pub op_id: OpId,
    /// Mã của lượt chuyển cần hoàn tác.
    pub target_op_id: OpId,
}

/// Các quan hệ sau khi trả lại khoảng cũ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelTransferUndoRes {
    /// Không gồm quan hệ do lượt chuyển tạo, vì quan hệ đó đã được cất.
    pub relations: Vec<RelRelation>,
}

/// Trả đúng các khoảng cũ. Lượt đã hoàn tác, hoặc quan hệ đã đổi tiếp trả `conflict.state`.
pub fn rel_transfer_undo(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelTransferUndoReq,
    now: UtcMs,
) -> Result<RelTransferUndoRes, AppError> {
    let (context, ids) = undo_transfer(vault, timeline, req.op_id, req.target_op_id, now)?;
    let relations = vault.read_transaction(DbFile::Workspace, |tx| {
        describe_ids(tx, wiki, context, &ids)
    })?;
    Ok(RelTransferUndoRes { relations })
}

/// Yêu cầu xem trước khi gỡ quan hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRemovalPreviewReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID quan hệ.
    pub relation_id: Uuid,
}

/// Cặp sắp gỡ và các thái độ chọn gỡ kèm được.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRemovalPreviewRes {
    /// Quan hệ sắp gỡ, kèm tên và tên nghịch.
    pub relation: RelRelation,
    /// Mệnh đề gắn với quan hệ.
    pub proposition_id: Option<Uuid>,
    /// Thái độ đang có giữa hai người, cả hai chiều.
    pub attitudes: Vec<RelRelation>,
}

/// Xem trước lượt gỡ. Lỗi như `preview_removal`.
pub fn rel_removal_preview(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    req: RelRemovalPreviewReq,
) -> Result<RelRemovalPreviewRes, AppError> {
    let preview = preview_removal(vault, req.context_id.0, req.relation_id)?;
    let mut relations = vec![preview.relation];
    relations.extend(preview.attitudes);
    let mut found = vault
        .read_transaction(DbFile::Workspace, |tx| describe(tx, wiki, relations))?
        .into_iter();
    Ok(RelRemovalPreviewRes {
        relation: found
            .next()
            .ok_or_else(|| AppError::new("notfound.object"))?,
        proposition_id: preview.proposition_id,
        attitudes: found.collect(),
    })
}

/// Yêu cầu gỡ quan hệ.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Thái độ gỡ kèm, chọn trong bản xem trước.
    pub attitude_ids: Vec<Uuid>,
}

/// Kết quả gỡ quan hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRemoveRes {
    /// ID quan hệ.
    pub relation_id: Uuid,
}

/// Gỡ quan hệ. Gửi lại đúng tập thái độ là thành công, khác tập trả `conflict.state`.
/// Lỗi khác như `remove_relation`.
pub fn rel_remove(vault: &Vault, req: RelRemoveReq, now: UtcMs) -> Result<RelRemoveRes, AppError> {
    remove_relation(
        vault,
        req.context_id.0,
        req.op_id,
        req.relation_id,
        &req.attitude_ids,
        now,
    )?;
    Ok(RelRemoveRes {
        relation_id: req.relation_id,
    })
}

/// Yêu cầu lấy lại quan hệ đã gỡ.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID quan hệ.
    pub relation_id: Uuid,
}

/// Kết quả lấy lại quan hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRestoreRes {
    /// Quan hệ đang lưu.
    pub written: RelWritten,
}

/// Lấy lại cả lượt gỡ, gồm thái độ đi cùng. Lỗi như `restore_removed`.
pub fn rel_restore(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRestoreReq,
    now: UtcMs,
) -> Result<RelRestoreRes, AppError> {
    let context = req.context_id.0;
    restore_removed(vault, context, req.op_id, req.relation_id, now)?;
    Ok(RelRestoreRes {
        written: written(vault, wiki, timeline, context, req.relation_id)?,
    })
}

/// Yêu cầu đọc quan hệ đã gỡ của một hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRemovedListReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Hồ sơ.
    pub profile_id: Uuid,
}

/// Một quan hệ đã gỡ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRemoved {
    /// Quan hệ. Tên và trạng thái Lưu trữ của đầu kia nằm ở `source`, `target`.
    pub relation: RelRelation,
    /// Lúc gỡ.
    #[ts(type = "number")]
    pub removed_utc_ms: UtcMs,
    /// Số thái độ đi cùng lượt gỡ, lấy lại thì về theo.
    pub attitudes: u32,
    /// Loại đã bỏ, phải lấy lại loại trước.
    pub type_removed: bool,
    /// Hồ sơ ở đầu kia đang Lưu trữ, phải lấy lại hồ sơ trước.
    pub other_archived: bool,
}

/// Quan hệ đã gỡ, mới gỡ đứng trước.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRemovedListRes {
    /// Hồ sơ hiện hành.
    pub profile: RelProfile,
    /// Các quan hệ là gốc của lượt gỡ.
    pub relations: Vec<RelRemoved>,
}

/// Đọc quan hệ đã gỡ. Không gồm quan hệ đi theo loại đã bỏ và cạnh do gộp hồ sơ cất đi. Thiếu hồ sơ
/// hoặc hồ sơ thuộc Truyện khác trả `notfound.object`.
pub fn rel_removed_list(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    merges: &dyn ProfileMergeLog,
    req: RelRemovedListReq,
) -> Result<RelRemovedListRes, AppError> {
    let context = req.context_id.0;
    vault.read_transaction(DbFile::Workspace, |tx| {
        let scope = lists::scope_of(tx, context)?;
        let missing = || AppError::new("notfound.object");
        if !lists::foreign_profiles(tx, scope, &[req.profile_id])?.is_empty() {
            return Err(missing());
        }
        let mut asked = Names::read(tx, wiki, [req.profile_id])?;
        let profile = asked.0.remove(&req.profile_id).ok_or_else(missing)?;
        let rows = lists::removed_relations(tx, merges, scope, context, profile.profile_id)?;
        let ids: Vec<_> = rows.iter().map(|row| row.relation_id).collect();
        let found = lists::relations_by_ids(tx, context, &ids)?;
        let types: BTreeSet<_> = found.iter().map(|r| r.type_id).collect();
        let types = lists::types_by_ids(tx, &types.into_iter().collect::<Vec<_>>())?;
        let relations = describe(tx, wiki, found)?;
        Ok(RelRemovedListRes {
            relations: rows
                .into_iter()
                .zip(relations)
                .map(|(row, relation)| {
                    let ends = [&relation.source, &relation.target];
                    let other_archived = ends
                        .iter()
                        .any(|end| end.profile_id != profile.profile_id && end.archived);
                    RelRemoved {
                        removed_utc_ms: row.removed_at,
                        attitudes: row.attitudes,
                        type_removed: types.get(&relation.type_id).is_none_or(|t| t.removed),
                        other_archived,
                        relation,
                    }
                })
                .collect(),
            profile,
        })
    })
}
