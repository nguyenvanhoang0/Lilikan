//! Lệnh Cấp bậc: hệ bậc và lần giữ (P-E62). Lệnh ghi giữ nguyên lỗi của lõi.
use super::*;
use crate::modules::m03_rel::{HoldingValue, ProfileUse, RankInput, Ranks};

/// Một bậc trong hệ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRank {
    /// Mã ổn định khi đổi tên hoặc đổi thứ tự; bậc mới dùng UUID màn tự đặt.
    pub rank_id: String,
    /// Tên.
    pub name: String,
}

impl From<RankInput> for RelRank {
    fn from(rank: RankInput) -> Self {
        Self {
            rank_id: rank.rank_id,
            name: rank.name,
        }
    }
}

fn core_ranks(ranks: Vec<RelRank>) -> Vec<RankInput> {
    let core = |r: RelRank| RankInput {
        rank_id: r.rank_id,
        name: r.name,
    };
    ranks.into_iter().map(core).collect()
}

/// Một hệ bậc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystem {
    /// ID hệ.
    pub system_id: Uuid,
    /// Tên.
    pub name: String,
    /// Loại hồ sơ giữ được bậc.
    pub applies_to: String,
    /// Hệ đang ở Lưu trữ.
    pub archived: bool,
    /// Các bậc từ thấp tới cao.
    pub ranks: Vec<RelRank>,
}

/// Yêu cầu đọc hệ bậc của một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemListReq {
    /// Truyện.
    pub story_id: StoryId,
}

/// Hệ bậc theo tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemListRes {
    /// Các hệ, cả hệ ở Lưu trữ.
    pub systems: Vec<RelRankSystem>,
}

/// Đọc hệ bậc. Đọc được khi tắt Wiki và công tắc cấp bậc.
pub fn rel_rank_system_list(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankSystemListReq,
) -> Result<RelRankSystemListRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let systems = Ranks::new(tx, wiki, timeline).list_rank_systems(req.story_id.0)?;
        let systems = systems.into_iter().map(|s| RelRankSystem {
            system_id: s.system_id,
            name: s.name,
            applies_to: s.applies_to,
            archived: s.archived,
            ranks: s.ranks.into_iter().map(Into::into).collect(),
        });
        Ok(RelRankSystemListRes {
            systems: systems.collect(),
        })
    })
}

/// Yêu cầu tạo hệ bậc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemCreateReq {
    /// ID lượt ghi, cũng là ID hệ.
    pub op_id: OpId,
    /// Truyện.
    pub story_id: StoryId,
    /// Tên.
    pub name: String,
    /// Loại hồ sơ giữ được bậc.
    pub applies_to: String,
}

/// Kết quả tạo hệ bậc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemCreateRes {
    /// ID hệ.
    pub system_id: Uuid,
}

/// Tạo hệ chưa có bậc. Lỗi và quy tắc gửi lại như `create_rank_system`.
pub fn rel_rank_system_create(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankSystemCreateReq,
    now: UtcMs,
) -> Result<RelRankSystemCreateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let ranks = Ranks::new(tx, wiki, timeline);
        let (scope, kind) = (req.story_id.0, &req.applies_to);
        let system_id = ranks.create_rank_system(req.op_id, scope, &req.name, kind, now)?;
        Ok(RelRankSystemCreateRes { system_id })
    })
}

/// Yêu cầu đổi tên hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemRenameReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hệ.
    pub system_id: Uuid,
    /// Tên mới.
    pub name: String,
}

/// Hệ vừa đổi tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemRenameRes {
    /// ID hệ.
    pub system_id: Uuid,
}

/// Đổi tên hệ. Lỗi như `rename_rank_system`.
pub fn rel_rank_system_rename(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankSystemRenameReq,
) -> Result<RelRankSystemRenameRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        Ranks::new(tx, wiki, timeline).rename_rank_system(req.system_id, &req.name)?;
        Ok(RelRankSystemRenameRes {
            system_id: req.system_id,
        })
    })
}

/// Yêu cầu cất vào Lưu trữ một hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hệ.
    pub system_id: Uuid,
}

/// Hệ vừa cất vào Lưu trữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemArchiveRes {
    /// ID hệ.
    pub system_id: Uuid,
}

/// Cất vào Lưu trữ, giữ nguyên lịch sử. Hệ đã ở đúng chỗ thì thành công.
pub fn rel_rank_system_archive(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankSystemArchiveReq,
    now: UtcMs,
) -> Result<RelRankSystemArchiveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let ranks = Ranks::new(tx, wiki, timeline);
        ranks.set_rank_system_archived(req.system_id, true, req.op_id, now)?;
        Ok(RelRankSystemArchiveRes {
            system_id: req.system_id,
        })
    })
}

/// Yêu cầu lấy lại từ Lưu trữ một hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hệ.
    pub system_id: Uuid,
}

/// Hệ vừa lấy lại từ Lưu trữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankSystemRestoreRes {
    /// ID hệ.
    pub system_id: Uuid,
}

/// Lấy lại từ Lưu trữ, giữ nguyên lịch sử. Hệ đã ở đúng chỗ thì thành công.
pub fn rel_rank_system_restore(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankSystemRestoreReq,
    now: UtcMs,
) -> Result<RelRankSystemRestoreRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let ranks = Ranks::new(tx, wiki, timeline);
        ranks.set_rank_system_archived(req.system_id, false, req.op_id, now)?;
        Ok(RelRankSystemRestoreRes {
            system_id: req.system_id,
        })
    })
}

/// Yêu cầu thay cả danh sách bậc.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankLevelsSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hệ.
    pub system_id: Uuid,
    /// Danh sách mới từ thấp tới cao.
    pub ranks: Vec<RelRank>,
    /// Danh sách màn đọc được trước khi sửa.
    pub seen: Vec<RelRank>,
}

/// Danh sách bậc đang lưu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankLevelsSetRes {
    /// Các bậc từ thấp tới cao.
    pub ranks: Vec<RelRank>,
}

/// Mốc sớm nhất của một người đang giữ chân bậc hay kỹ năng.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelProfileUse {
    /// Ngữ cảnh.
    pub context_id: ContextId,
    /// Hồ sơ, kể cả hồ sơ ở Lưu trữ.
    pub profile: RelProfile,
    /// Mốc.
    pub from: RelBound,
    /// Chương của mốc, trống khi chưa rõ hoặc cảnh không xếp được.
    pub chapter_id: Option<ChapterId>,
    /// Chỉ trong Chương này.
    pub only_here: bool,
    /// Người này chỉ có hàng ghi mất hoặc chưa biết. Với bậc thì luôn sai.
    pub lost: bool,
}

/// Ghép tên vào các hàng của lõi, giữ thứ tự.
pub(super) fn named_uses(names: &Names, uses: Vec<ProfileUse>) -> Vec<RelProfileUse> {
    let named = |u: ProfileUse| RelProfileUse {
        context_id: ContextId(u.context_id),
        profile: names.get(u.profile_id),
        from: u.from.into(),
        chapter_id: u.chapter_id.map(ChapterId),
        only_here: u.only_here,
        lost: u.lost,
    };
    uses.into_iter().map(named).collect()
}

/// Gắn lý do đọc được bằng máy vào lỗi: `detail` là JSON của `reason`.
pub(super) fn explained(error: AppError, reason: &impl Serialize) -> Result<AppError, AppError> {
    let detail = serde_json::to_string(reason)
        .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))?;
    Ok(error.with_detail(detail))
}

/// Lõi trả chung `notfound.object` khi hồ sơ không thuộc Truyện; màn cần biết đó là hồ sơ Dùng
/// chung: `input.invalid` ở `field`, lý do `shared_profile`.
pub(super) fn explain_shared(
    tx: &Transaction,
    profile: Uuid,
    field: &str,
    error: AppError,
) -> AppError {
    let about_profile = error.code == "notfound.object" && error.detail.as_deref() == Some(field);
    if about_profile && matches!(lists::is_shared_profile(tx, profile), Ok(true)) {
        invalid_fields([(field, "shared_profile")])
    } else {
        error
    }
}

/// Xóa rồi gửi lại là thành công: hàng đã không còn.
pub(super) fn already_gone(result: Result<(), AppError>) -> Result<(), AppError> {
    match result {
        Err(error) if error.code == "notfound.object" => Ok(()),
        result => result,
    }
}

/// Một bậc không bỏ được.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelHeldRank {
    /// Mã bậc.
    pub rank_id: String,
    /// Tên bậc.
    pub name: String,
    /// Những người từng giữ.
    pub holders: Vec<RelProfileUse>,
}

/// `detail` của `conflict.state` khi bỏ bậc còn người từng giữ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRanksHeld {
    /// Các bậc đó theo thứ tự trong hệ.
    pub ranks: Vec<RelHeldRank>,
}

/// Thay danh sách bậc. Kho đã bằng danh sách gửi lên là thành công; khác `seen` trả
/// `conflict.stale`. Bỏ bậc còn người từng giữ trả `conflict.state`, `detail` là JSON của
/// `RelRanksHeld`.
pub fn rel_rank_levels_set(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankLevelsSetReq,
) -> Result<RelRankLevelsSetRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let ranks = Ranks::new(tx, wiki, timeline);
        let (next, seen) = (core_ranks(req.ranks), core_ranks(req.seen));
        match ranks.set_ranks_seen(req.system_id, &next, Some(&seen)) {
            Err(error) if error.code == "conflict.state" => {
                let held = ranks.held_ranks(req.system_id, &next)?;
                let people = held.iter().flat_map(|r| &r.uses).map(|u| u.profile_id);
                let names = Names::read(tx, wiki, people)?;
                let held = held.into_iter().map(|r| RelHeldRank {
                    rank_id: r.rank_id,
                    name: r.name,
                    holders: named_uses(&names, r.uses),
                });
                let reason = RelRanksHeld {
                    ranks: held.collect(),
                };
                return Err(explained(error, &reason)?);
            }
            result => result?,
        }
        Ok(RelRankLevelsSetRes {
            ranks: next.into_iter().map(Into::into).collect(),
        })
    })
}

/// Một lần giữ bậc hoặc rời hệ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHolding {
    /// ID lần giữ.
    pub holding_id: Uuid,
    /// ID hệ.
    pub system_id: Uuid,
    /// Bậc, trống là rời hệ.
    pub rank_id: Option<String>,
    /// Mốc: một Chương, một cảnh hoặc chưa rõ.
    pub from: RelBound,
    /// Chỉ trong Chương này; mốc phải là Chương.
    pub only_here: bool,
    /// Mốc xếp được vào mạch kể. Chưa rõ mốc thì sai.
    pub placed: bool,
}

/// Yêu cầu đọc mọi lần giữ của một người.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHistoryGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Hồ sơ.
    pub holder_id: Uuid,
}

/// Lịch sử bậc của một người ở mọi hệ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHistoryGetRes {
    /// Hồ sơ hiện hành.
    pub holder: RelProfile,
    /// Các lần giữ theo thứ tự kể.
    pub holdings: Vec<RelRankHolding>,
}

/// Đọc lịch sử bậc. Lỗi như `rank_history`.
pub fn rel_rank_history_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankHistoryGetReq,
) -> Result<RelRankHistoryGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let rows = Ranks::new(tx, wiki, timeline).rank_history(req.context_id.0, req.holder_id)?;
        let holdings = rows.into_iter().map(|h| RelRankHolding {
            holding_id: h.holding_id,
            system_id: h.system_id,
            rank_id: h.rank_id,
            from: h.from.into(),
            only_here: h.only_here,
            placed: h.position.is_some(),
        });
        Ok(RelRankHistoryGetRes {
            holder: Names::read(tx, wiki, [req.holder_id])?.get(req.holder_id),
            holdings: holdings.collect(),
        })
    })
}

/// Yêu cầu tra bậc của một người tại một mốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankAtGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID hệ.
    pub system_id: Uuid,
    /// Hồ sơ.
    pub holder_id: Uuid,
    /// Tra tới hết Chương hoặc cảnh này.
    pub unit: RelBound,
}

/// Bậc tại mốc tra.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankAtGetRes {
    /// Hồ sơ hiện hành.
    pub holder: RelProfile,
    /// Lần giữ quyết định, trống khi chưa từng giữ.
    pub holding_id: Option<Uuid>,
    /// Bậc, trống khi chưa giữ hoặc đã rời hệ.
    pub rank_id: Option<String>,
    /// Có lần giữ mất vị trí trong mạch kể nên chưa chắc.
    pub uncertain: bool,
}

/// Tra bậc của một người. Lỗi như `rank_at`.
pub fn rel_rank_at_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankAtGetReq,
) -> Result<RelRankAtGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let ranks = Ranks::new(tx, wiki, timeline);
        let unit = req.unit.into();
        let at = ranks.rank_at(req.context_id.0, req.system_id, req.holder_id, unit)?;
        Ok(RelRankAtGetRes {
            holder: Names::read(tx, wiki, [req.holder_id])?.get(req.holder_id),
            holding_id: at.holding_id,
            rank_id: at.rank_id,
            uncertain: at.uncertain,
        })
    })
}

/// Yêu cầu tra cả hệ tại một mốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldersGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID hệ.
    pub system_id: Uuid,
    /// Tra tới hết Chương hoặc cảnh này.
    pub unit: RelBound,
}

/// Một bậc và những người đang giữ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankGroup {
    /// Mã bậc.
    pub rank_id: String,
    /// Hồ sơ đang dùng, theo tên bỏ dấu.
    pub holders: Vec<RelProfile>,
}

/// Cả hệ tại mốc tra.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldersGetRes {
    /// Mọi bậc từ thấp tới cao, kể cả bậc chưa có ai.
    pub groups: Vec<RelRankGroup>,
    /// Có lần giữ mất vị trí trong mạch kể nên chưa chắc.
    pub uncertain: bool,
}

/// Tra cả hệ. Lỗi như `ranks_at`.
pub fn rel_rank_holders_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankHoldersGetReq,
) -> Result<RelRankHoldersGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let ranks = Ranks::new(tx, wiki, timeline);
        let at = ranks.ranks_at(req.context_id.0, req.system_id, req.unit.into())?;
        let people = at.groups.iter().flat_map(|g| &g.holders).copied();
        let names = Names::read(tx, wiki, people)?;
        let groups = at.groups.into_iter().map(|g| RelRankGroup {
            rank_id: g.rank_id,
            holders: g.holders.into_iter().map(|id| names.get(id)).collect(),
        });
        Ok(RelRankHoldersGetRes {
            groups: groups.collect(),
            uncertain: at.uncertain,
        })
    })
}

/// Yêu cầu ghi một lần giữ hoặc rời hệ.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldingAddReq {
    /// ID lượt ghi, cũng là ID lần giữ.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID hệ.
    pub system_id: Uuid,
    /// Hồ sơ.
    pub holder_id: Uuid,
    /// Bậc, trống là rời hệ.
    pub rank_id: Option<String>,
    /// Mốc: một Chương, một cảnh hoặc chưa rõ.
    pub from: RelBound,
    /// Chỉ trong Chương này; mốc phải là Chương. Thiếu thì là sai.
    #[serde(default)]
    pub only_here: bool,
}

/// Kết quả ghi lần giữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldingAddRes {
    /// ID lần giữ.
    pub holding_id: Uuid,
}

/// Ghi một lần giữ. Lỗi và quy tắc gửi lại như `hold_rank`; hồ sơ Dùng chung trả
/// `input.invalid` tại `holder_id`, lý do `shared_profile`.
pub fn rel_rank_holding_add(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankHoldingAddReq,
) -> Result<RelRankHoldingAddRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (holder, from) = (req.holder_id, req.from.into());
        let holding_id = Ranks::new(tx, wiki, timeline)
            .hold_rank(
                req.op_id,
                req.context_id.0,
                req.system_id,
                holder,
                req.rank_id.as_deref(),
                from,
                req.only_here,
            )
            .map_err(|error| explain_shared(tx, holder, "holder_id", error))?;
        Ok(RelRankHoldingAddRes { holding_id })
    })
}

/// Phần sửa được của một lần giữ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldingValue {
    /// Bậc, trống là rời hệ.
    pub rank_id: Option<String>,
    /// Mốc: một Chương, một cảnh hoặc chưa rõ.
    pub from: RelBound,
    /// Chỉ trong Chương này; mốc phải là Chương. Thiếu thì là sai.
    #[serde(default)]
    pub only_here: bool,
}

impl From<RelRankHoldingValue> for HoldingValue {
    fn from(value: RelRankHoldingValue) -> Self {
        Self {
            rank_id: value.rank_id,
            from: value.from.into(),
            only_here: value.only_here,
        }
    }
}

/// Yêu cầu sửa đúng một lần giữ.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldingUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lần giữ.
    pub holding_id: Uuid,
    /// Giá trị mới.
    pub value: RelRankHoldingValue,
    /// Hàng màn đang hiện.
    pub seen: RelRankHoldingValue,
}

/// Lần giữ vừa sửa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldingUpdateRes {
    /// ID lần giữ.
    pub holding_id: Uuid,
}

/// Sửa bậc, mốc và cờ. Kho đã bằng giá trị gửi lên là thành công; khác `seen` trả
/// `conflict.stale`. Lỗi khác như `edit_holding`.
pub fn rel_rank_holding_update(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankHoldingUpdateReq,
) -> Result<RelRankHoldingUpdateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let seen = req.seen.into();
        let ranks = Ranks::new(tx, wiki, timeline);
        ranks.edit_holding_seen(req.holding_id, req.value.into(), Some(&seen))?;
        Ok(RelRankHoldingUpdateRes {
            holding_id: req.holding_id,
        })
    })
}

/// Yêu cầu xóa một lần giữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldingRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID lần giữ.
    pub holding_id: Uuid,
}

/// Lần giữ đã xóa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRankHoldingRemoveRes {
    /// ID lần giữ.
    pub holding_id: Uuid,
}

/// Xóa một lần giữ; đã xóa từ trước cũng là thành công. Lỗi khác như `delete_holding`.
pub fn rel_rank_holding_remove(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelRankHoldingRemoveReq,
) -> Result<RelRankHoldingRemoveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        already_gone(Ranks::new(tx, wiki, timeline).delete_holding(req.holding_id))?;
        Ok(RelRankHoldingRemoveRes {
            holding_id: req.holding_id,
        })
    })
}
