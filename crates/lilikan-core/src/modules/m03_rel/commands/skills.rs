//! Lệnh Cây kỹ năng: cây, kỹ năng, điều kiện và hàng đã học (P-E62). Lệnh ghi giữ nguyên lỗi của
//! lõi.
use super::{
    ranks::{already_gone, explain_shared, explained, named_uses},
    *,
};
use crate::modules::m03_rel::{
    PrereqMode, SkillCondition, SkillFields, SkillLearner, SkillState, Skills,
};

/// Cần đủ mọi kỹ năng, hay chỉ cần một.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RelSkillMode {
    /// Đủ mọi kỹ năng.
    All,
    /// Một trong các kỹ năng.
    Any,
}

/// Nhóm điều kiện của một kỹ năng, hoặc phần còn thiếu của nhóm đó.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillCondition {
    /// Cần đủ hay cần một.
    pub mode: RelSkillMode,
    /// Các kỹ năng. Rỗng là không có điều kiện.
    pub node_ids: Vec<String>,
}

impl From<SkillCondition> for RelSkillCondition {
    fn from(condition: SkillCondition) -> Self {
        Self {
            mode: match condition.mode {
                PrereqMode::All => RelSkillMode::All,
                PrereqMode::Any => RelSkillMode::Any,
            },
            node_ids: condition.node_ids,
        }
    }
}

impl From<RelSkillCondition> for SkillCondition {
    fn from(condition: RelSkillCondition) -> Self {
        Self {
            mode: match condition.mode {
                RelSkillMode::All => PrereqMode::All,
                RelSkillMode::Any => PrereqMode::Any,
            },
            node_ids: condition.node_ids,
        }
    }
}

/// Yêu cầu đọc danh sách cây của một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeListReq {
    /// Truyện.
    pub story_id: StoryId,
}

/// Một cây trong danh sách.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeItem {
    /// ID cây.
    pub tree_id: Uuid,
    /// Tên.
    pub name: String,
    /// Số kỹ năng.
    pub skill_count: u32,
    /// Cây đang ở Lưu trữ.
    pub archived: bool,
}

/// Cây theo tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeListRes {
    /// Các cây, cả cây ở Lưu trữ.
    pub trees: Vec<RelSkillTreeItem>,
}

/// Đọc danh sách cây. Đọc được khi tắt Wiki và công tắc cấp bậc.
pub fn rel_skill_tree_list(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillTreeListReq,
) -> Result<RelSkillTreeListRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let trees = Skills::new(tx, wiki, timeline).list_skill_trees(req.story_id.0)?;
        let trees = trees.into_iter().map(|t| RelSkillTreeItem {
            tree_id: t.tree_id,
            name: t.name,
            skill_count: t.skill_count,
            archived: t.archived,
        });
        Ok(RelSkillTreeListRes {
            trees: trees.collect(),
        })
    })
}

/// Yêu cầu đọc một cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeGetReq {
    /// ID cây.
    pub tree_id: Uuid,
}

/// Một kỹ năng trong cây.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkill {
    /// ID kỹ năng.
    pub node_id: String,
    /// Tên.
    pub name: String,
    /// Hồ sơ Wiki gắn với kỹ năng.
    pub profile: Option<RelProfile>,
    /// Thứ tự trong cây.
    #[ts(type = "number")]
    pub sort: i64,
    /// Tầng: đường dài nhất từ gốc, gốc ở tầng 0.
    pub level: u32,
    /// Điều kiện học, trống là không có.
    pub prerequisites: Option<RelSkillCondition>,
}

/// Cây và các kỹ năng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeGetRes {
    /// ID cây.
    pub tree_id: Uuid,
    /// Tên.
    pub name: String,
    /// Cây đang ở Lưu trữ.
    pub archived: bool,
    /// Kỹ năng theo thứ tự trong cây.
    pub skills: Vec<RelSkill>,
}

/// Đọc một cây. Lỗi như `skill_tree`.
pub fn rel_skill_tree_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillTreeGetReq,
) -> Result<RelSkillTreeGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let tree = Skills::new(tx, wiki, timeline).skill_tree(req.tree_id)?;
        let names = Names::read(tx, wiki, tree.skills.iter().filter_map(|s| s.profile_id))?;
        let skills = tree.skills.into_iter().map(|s| RelSkill {
            node_id: s.node_id,
            name: s.name,
            profile: s.profile_id.map(|id| names.get(id)),
            sort: s.sort,
            level: u32::try_from(s.level).unwrap_or(u32::MAX),
            prerequisites: s.prerequisites.map(Into::into),
        });
        Ok(RelSkillTreeGetRes {
            tree_id: tree.tree_id,
            name: tree.name,
            archived: tree.archived,
            skills: skills.collect(),
        })
    })
}

/// Yêu cầu tra kỹ năng của một người tại một mốc.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillAtGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cây.
    pub tree_id: Uuid,
    /// Hồ sơ.
    pub learner_id: Uuid,
    /// Tra tới hết Chương hoặc cảnh này.
    pub unit: RelBound,
}

/// Trạng thái của một kỹ năng tại mốc tra.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RelSkillState {
    /// Chưa học.
    NotLearned,
    /// Đang có.
    Learned,
    /// Từng có, đã mất.
    Lost,
}

/// Một kỹ năng tại mốc tra.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillAt {
    /// ID kỹ năng.
    pub node_id: String,
    /// Trạng thái.
    pub state: RelSkillState,
    /// Hàng quyết định trạng thái.
    pub learn_id: Option<Uuid>,
    /// Điều kiện còn thiếu, chỉ để nhắc.
    pub missing: Option<RelSkillCondition>,
}

/// Mọi kỹ năng của cây tại mốc tra.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillAtGetRes {
    /// Hồ sơ hiện hành.
    pub learner: RelProfile,
    /// Kỹ năng theo thứ tự trong cây.
    pub skills: Vec<RelSkillAt>,
    /// Có hàng mất vị trí trong mạch kể nên chưa chắc.
    pub uncertain: bool,
}

/// Tra kỹ năng của một người. Lỗi như `skills_at`.
pub fn rel_skill_at_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillAtGetReq,
) -> Result<RelSkillAtGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        let unit = req.unit.into();
        let at = skills.skills_at(req.context_id.0, req.tree_id, req.learner_id, unit)?;
        let skills = at.skills.into_iter().map(|s| RelSkillAt {
            node_id: s.node_id,
            state: match s.state {
                SkillState::NotLearned => RelSkillState::NotLearned,
                SkillState::Learned => RelSkillState::Learned,
                SkillState::Lost => RelSkillState::Lost,
            },
            learn_id: s.learn_id,
            missing: s.missing.map(Into::into),
        });
        Ok(RelSkillAtGetRes {
            learner: Names::read(tx, wiki, [req.learner_id])?.get(req.learner_id),
            skills: skills.collect(),
            uncertain: at.uncertain,
        })
    })
}

/// Yêu cầu tra ai đang biết từng kỹ năng của một cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillLearnersGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cây.
    pub tree_id: Uuid,
    /// Tra tới hết Chương hoặc cảnh này.
    pub unit: RelBound,
}

/// Một kỹ năng và những người đang biết.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillLearners {
    /// ID kỹ năng.
    pub node_id: String,
    /// Hồ sơ đang dùng, theo tên bỏ dấu.
    pub learners: Vec<RelProfile>,
}

/// Cả cây tại mốc tra.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillLearnersGetRes {
    /// Mọi kỹ năng theo thứ tự trong cây, kể cả kỹ năng chưa ai biết.
    pub skills: Vec<RelSkillLearners>,
    /// Có hàng mất vị trí trong mạch kể nên chưa chắc.
    pub uncertain: bool,
}

/// Tra cả cây. Lỗi như `learners_at`.
pub fn rel_skill_learners_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillLearnersGetReq,
) -> Result<RelSkillLearnersGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        let at = skills.learners_at(req.context_id.0, req.tree_id, req.unit.into())?;
        // Thẻ hồ sơ đã có tên, không hỏi Wiki lần hai.
        let named = |learner: SkillLearner| RelProfile {
            profile_id: learner.profile_id,
            title: Some(learner.title),
            archived: false,
        };
        let skills = at.skills.into_iter().map(|s| RelSkillLearners {
            node_id: s.node_id,
            learners: s.learners.into_iter().map(named).collect(),
        });
        Ok(RelSkillLearnersGetRes {
            skills: skills.collect(),
            uncertain: at.uncertain,
        })
    })
}

/// Yêu cầu tạo cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeCreateReq {
    /// ID lượt ghi, cũng là ID cây.
    pub op_id: OpId,
    /// Truyện.
    pub story_id: StoryId,
    /// Tên.
    pub name: String,
}

/// Kết quả tạo cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeCreateRes {
    /// ID cây.
    pub tree_id: Uuid,
}

/// Tạo cây rỗng. Lỗi và quy tắc gửi lại như `create_skill_tree`.
pub fn rel_skill_tree_create(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillTreeCreateReq,
    now: UtcMs,
) -> Result<RelSkillTreeCreateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        let tree_id = skills.create_skill_tree(req.op_id, req.story_id.0, &req.name, now)?;
        Ok(RelSkillTreeCreateRes { tree_id })
    })
}

/// Yêu cầu đổi tên cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeRenameReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID cây.
    pub tree_id: Uuid,
    /// Tên mới.
    pub name: String,
}

/// Cây vừa đổi tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeRenameRes {
    /// ID cây.
    pub tree_id: Uuid,
}

/// Đổi tên cây. Lỗi như `rename_skill_tree`.
pub fn rel_skill_tree_rename(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillTreeRenameReq,
) -> Result<RelSkillTreeRenameRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        Skills::new(tx, wiki, timeline).rename_skill_tree(req.tree_id, &req.name)?;
        Ok(RelSkillTreeRenameRes {
            tree_id: req.tree_id,
        })
    })
}

/// Yêu cầu cất vào Lưu trữ một cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID cây.
    pub tree_id: Uuid,
}

/// Cây vừa cất vào Lưu trữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeArchiveRes {
    /// ID cây.
    pub tree_id: Uuid,
}

/// Cất vào Lưu trữ, giữ nguyên hàng đã học. Cây đã ở đúng chỗ thì thành công.
pub fn rel_skill_tree_archive(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillTreeArchiveReq,
    now: UtcMs,
) -> Result<RelSkillTreeArchiveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        skills.set_skill_tree_archived(req.tree_id, true, req.op_id, now)?;
        Ok(RelSkillTreeArchiveRes {
            tree_id: req.tree_id,
        })
    })
}

/// Yêu cầu lấy lại từ Lưu trữ một cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID cây.
    pub tree_id: Uuid,
}

/// Cây vừa lấy lại từ Lưu trữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillTreeRestoreRes {
    /// ID cây.
    pub tree_id: Uuid,
}

/// Lấy lại từ Lưu trữ, giữ nguyên hàng đã học. Cây đã ở đúng chỗ thì thành công.
pub fn rel_skill_tree_restore(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillTreeRestoreReq,
    now: UtcMs,
) -> Result<RelSkillTreeRestoreRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        skills.set_skill_tree_archived(req.tree_id, false, req.op_id, now)?;
        Ok(RelSkillTreeRestoreRes {
            tree_id: req.tree_id,
        })
    })
}

/// Yêu cầu đọc mọi hàng học, mất của một người trong một cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillHistoryGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cây.
    pub tree_id: Uuid,
    /// Hồ sơ.
    pub learner_id: Uuid,
}

/// Một hàng học hoặc mất.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillRecord {
    /// ID hàng.
    pub learn_id: Uuid,
    /// ID kỹ năng.
    pub node_id: String,
    /// Ghi mất, hoặc «chưa biết» khi `only_here`.
    pub lost: bool,
    /// Mốc.
    pub from: RelBound,
    /// Chỉ trong Chương này.
    pub only_here: bool,
    /// Mốc xếp được vào mạch kể. Chưa rõ mốc thì sai.
    pub placed: bool,
}

/// Lịch sử kỹ năng của một người trong một cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillHistoryGetRes {
    /// Hồ sơ hiện hành.
    pub learner: RelProfile,
    /// Các hàng theo thứ tự kể.
    pub records: Vec<RelSkillRecord>,
}

/// Đọc lịch sử kỹ năng. Lỗi như `skill_history`.
pub fn rel_skill_history_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillHistoryGetReq,
) -> Result<RelSkillHistoryGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        let rows = skills.skill_history(req.context_id.0, req.tree_id, req.learner_id)?;
        let records = rows.into_iter().map(|r| RelSkillRecord {
            learn_id: r.learn_id,
            node_id: r.node_id,
            lost: r.lost,
            from: r.from.into(),
            only_here: r.only_here,
            placed: r.position.is_some(),
        });
        Ok(RelSkillHistoryGetRes {
            learner: Names::read(tx, wiki, [req.learner_id])?.get(req.learner_id),
            records: records.collect(),
        })
    })
}

/// Phần sửa được của một kỹ năng.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillFields {
    /// Tên.
    pub name: String,
    /// Hồ sơ Wiki gắn với kỹ năng, của Truyện hoặc Dùng chung.
    pub profile_id: Option<Uuid>,
    /// Thứ tự trong cây.
    #[ts(type = "number")]
    pub sort: i64,
}

impl From<RelSkillFields> for SkillFields {
    fn from(fields: RelSkillFields) -> Self {
        Self {
            name: fields.name,
            profile_id: fields.profile_id,
            sort: fields.sort,
        }
    }
}

/// Yêu cầu thêm hoặc sửa một kỹ năng.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillSaveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID cây.
    pub tree_id: Uuid,
    /// ID kỹ năng; thêm mới thì là UUID màn tự đặt.
    pub node_id: String,
    /// Giá trị mới.
    pub fields: RelSkillFields,
    /// Giá trị màn đọc được trước khi sửa; trống khi thêm mới.
    pub seen: Option<RelSkillFields>,
}

/// Kỹ năng vừa lưu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillSaveRes {
    /// ID kỹ năng.
    pub node_id: String,
}

/// Thêm hoặc sửa một kỹ năng. Lỗi và quy tắc gửi lại như `save_skill`.
pub fn rel_skill_save(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillSaveReq,
) -> Result<RelSkillSaveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let seen = req.seen.map(Into::into);
        let skills = Skills::new(tx, wiki, timeline);
        skills.save_skill(req.tree_id, &req.node_id, &req.fields.into(), seen.as_ref())?;
        Ok(RelSkillSaveRes {
            node_id: req.node_id,
        })
    })
}

/// Mã và tên của một kỹ năng.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillName {
    /// ID kỹ năng.
    pub node_id: String,
    /// Tên.
    pub name: String,
}

/// `detail` của `conflict.state` khi bỏ kỹ năng đang được dùng.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillUsed {
    /// Những người từng học.
    pub learners: Vec<RelProfileUse>,
    /// Kỹ năng đang lấy nó làm điều kiện.
    pub dependents: Vec<RelSkillName>,
}

/// Yêu cầu bỏ một kỹ năng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID cây.
    pub tree_id: Uuid,
    /// ID kỹ năng.
    pub node_id: String,
}

/// Kỹ năng đã bỏ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillRemoveRes {
    /// ID kỹ năng.
    pub node_id: String,
}

/// Ghép tên kỹ năng, giữ thứ tự mã gửi vào.
fn named_skills(
    skills: &Skills<'_, '_>,
    tree: Uuid,
    ids: Vec<String>,
) -> Result<Vec<RelSkillName>, AppError> {
    let names = skills.skill_names(tree)?;
    let named = |node_id: String| RelSkillName {
        name: names.get(&node_id).cloned().unwrap_or_default(),
        node_id,
    };
    Ok(ids.into_iter().map(named).collect())
}

/// Bỏ kỹ năng cùng điều kiện của nó; đã bỏ từ trước cũng là thành công. Còn người từng học hoặc
/// kỹ năng khác đang cần thì trả `conflict.state`, `detail` là JSON của `RelSkillUsed`.
pub fn rel_skill_remove(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillRemoveReq,
) -> Result<RelSkillRemoveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        match skills.remove_skill(req.tree_id, &req.node_id) {
            Err(error) if error.code == "conflict.state" => {
                let uses = skills.skill_uses(req.tree_id, &req.node_id)?;
                let names = Names::read(tx, wiki, uses.learned.iter().map(|u| u.profile_id))?;
                let reason = RelSkillUsed {
                    learners: named_uses(&names, uses.learned),
                    dependents: named_skills(&skills, req.tree_id, uses.dependents)?,
                };
                return Err(explained(error, &reason)?);
            }
            // Cây không có thì lỗi không kèm trường: đó là ID sai, không phải đã bỏ.
            Err(error) if error.detail.as_deref() != Some("node_id") => return Err(error),
            result => already_gone(result)?,
        }
        Ok(RelSkillRemoveRes {
            node_id: req.node_id,
        })
    })
}

/// Yêu cầu thay cả nhóm điều kiện của một kỹ năng.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillPrereqsSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID cây.
    pub tree_id: Uuid,
    /// ID kỹ năng.
    pub node_id: String,
    /// Nhóm mới.
    pub condition: RelSkillCondition,
    /// Nhóm màn đọc được trước khi sửa, trống là chưa có điều kiện.
    pub seen: Option<RelSkillCondition>,
}

/// Kỹ năng vừa đổi điều kiện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillPrereqsSetRes {
    /// ID kỹ năng.
    pub node_id: String,
}

/// `detail` của `input.invalid` (`ids`, `cycle`) khi điều kiện khép vòng.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillCycle {
    /// Đường đi khép vòng: bắt đầu và kết thúc ở kỹ năng đang sửa, mỗi kỹ năng cần kỹ năng đứng
    /// ngay sau.
    pub path: Vec<RelSkillName>,
}

/// Thay nhóm điều kiện, không xét thứ tự. Kho đã bằng nhóm gửi lên là thành công; khác `seen` trả
/// `conflict.stale`. Khép vòng trả `input.invalid`, `detail` là JSON của `RelSkillCycle`. Lỗi khác
/// như `set_prerequisites`.
pub fn rel_skill_prereqs_set(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillPrereqsSetReq,
) -> Result<RelSkillPrereqsSetRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let skills = Skills::new(tx, wiki, timeline);
        let (tree, node) = (req.tree_id, req.node_id.as_str());
        let next = SkillCondition::from(req.condition);
        let ids: Vec<_> = next.node_ids.iter().map(String::as_str).collect();
        let seen = req.seen.map(SkillCondition::from);
        skills
            .set_prerequisites_seen(tree, node, next.mode, &ids, Some(seen.as_ref()))
            .or_else(|error| {
                let cyclic = error
                    .fields
                    .iter()
                    .flatten()
                    .any(|f| f.reason_key == "cycle");
                if !cyclic {
                    return Err(error);
                }
                let path = skills.prerequisite_cycle(tree, node, &ids)?;
                let path = named_skills(&skills, tree, path.unwrap_or_default())?;
                Err(explained(error, &RelSkillCycle { path })?)
            })?;
        Ok(RelSkillPrereqsSetRes {
            node_id: req.node_id,
        })
    })
}

/// Yêu cầu ghi học hoặc ghi mất.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillRecordAddReq {
    /// ID lượt ghi, cũng là ID hàng.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID cây.
    pub tree_id: Uuid,
    /// ID kỹ năng.
    pub node_id: String,
    /// Hồ sơ.
    pub learner_id: Uuid,
    /// Mốc: một Chương, một cảnh hoặc chưa rõ.
    pub from: RelBound,
    /// Ghi mất; với `only_here` là «chưa biết» ở Chương này.
    pub lost: bool,
    /// Chỉ trong Chương này; mốc phải là Chương. Thiếu thì là sai.
    #[serde(default)]
    pub only_here: bool,
}

/// Kết quả ghi học.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillRecordAddRes {
    /// ID hàng.
    pub learn_id: Uuid,
    /// Điều kiện còn thiếu, chỉ để nhắc.
    pub missing: Option<RelSkillCondition>,
}

/// Ghi học hoặc ghi mất. Lỗi và quy tắc gửi lại như `record_skill`; hồ sơ Dùng chung trả
/// `input.invalid` tại `learner_id`, lý do `shared_profile`.
pub fn rel_skill_record_add(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillRecordAddReq,
) -> Result<RelSkillRecordAddRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let learner = req.learner_id;
        let record = Skills::new(tx, wiki, timeline)
            .record_skill(
                req.op_id,
                req.context_id.0,
                req.tree_id,
                &req.node_id,
                learner,
                req.from.into(),
                req.lost,
                req.only_here,
            )
            .map_err(|error| explain_shared(tx, learner, "learner_id", error))?;
        Ok(RelSkillRecordAddRes {
            learn_id: record.learn_id,
            missing: record.missing.map(Into::into),
        })
    })
}

/// Yêu cầu xóa một hàng học hoặc mất.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillRecordRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hàng.
    pub learn_id: Uuid,
}

/// Hàng đã xóa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSkillRecordRemoveRes {
    /// ID hàng.
    pub learn_id: Uuid,
}

/// Xóa một hàng; đã xóa từ trước cũng là thành công. Lỗi khác như `delete_skill_record`.
pub fn rel_skill_record_remove(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelSkillRecordRemoveReq,
) -> Result<RelSkillRecordRemoveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        already_gone(Skills::new(tx, wiki, timeline).delete_skill_record(req.learn_id))?;
        Ok(RelSkillRecordRemoveRes {
            learn_id: req.learn_id,
        })
    })
}
