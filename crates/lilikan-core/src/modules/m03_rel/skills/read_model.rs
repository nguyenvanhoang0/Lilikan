//! M3 · Đọc cây và trạng thái kỹ năng tại một mốc.
use super::{learned::History, *};
use crate::{
    contracts::wiki::v1::{Lifecycle, ProfileGetRequest},
    foundation::n5_search::fold_accents,
};

/// Một kỹ năng trong cây. `level` là đường dài nhất từ gốc, gốc ở tầng 0.
#[derive(Debug, PartialEq, Eq)]
pub struct Skill {
    pub node_id: String,
    pub name: String,
    /// ID hiện hành, đã theo các lượt gộp hồ sơ.
    pub profile_id: Option<Uuid>,
    pub sort: i64,
    pub level: usize,
    pub prerequisites: Option<SkillCondition>,
}
/// Cây và các kỹ năng theo `sort` rồi mã.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillTree {
    pub tree_id: Uuid,
    pub name: String,
    pub archived: bool,
    pub skills: Vec<Skill>,
}
/// Một cây trong danh sách của Truyện.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillTreeSummary {
    pub tree_id: Uuid,
    pub name: String,
    pub archived: bool,
    pub skill_count: u32,
}
/// Trạng thái của người học tại mốc tra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillState {
    NotLearned,
    Learned,
    Lost,
}
/// `learn_id` là hàng quyết định trạng thái. `missing` tính tại mốc học khi đang có,
/// tại mốc tra khi chưa học, đã mất, hoặc khi hàng quyết định là «chỉ trong Chương này».
#[derive(Debug, PartialEq, Eq)]
pub struct SkillAt {
    pub node_id: String,
    pub state: SkillState,
    pub learn_id: Option<Uuid>,
    pub missing: Option<SkillCondition>,
}
/// Mọi kỹ năng của cây. `uncertain` khi có hàng của người học đã mất vị trí.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillsAt {
    pub skills: Vec<SkillAt>,
    pub uncertain: bool,
}
/// Người đang biết một kỹ năng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillLearner {
    pub profile_id: Uuid,
    pub title: String,
}
/// Một kỹ năng và những người đang biết, theo tên bỏ dấu.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillLearners {
    pub node_id: String,
    pub learners: Vec<SkillLearner>,
}
/// Mọi kỹ năng của cây, kể cả kỹ năng chưa ai biết. `uncertain` khi có hàng đã mất vị trí.
#[derive(Debug, PartialEq, Eq)]
pub struct LearnersAt {
    pub skills: Vec<SkillLearners>,
    pub uncertain: bool,
}

/// Điều kiện còn thiếu tại `limit`: `all` nêu phần thiếu, `any` nêu cả nhóm. `chapter` như ở
/// `History::at`.
pub(super) fn lacking(
    condition: Option<&SkillCondition>,
    history: &History,
    limit: u64,
    chapter: Option<Uuid>,
) -> Option<SkillCondition> {
    let condition = condition?;
    let node_ids: Vec<_> = condition
        .node_ids
        .iter()
        .filter(|node| {
            history
                .at(node, limit, chapter)
                .is_none_or(|entry| entry.lost)
        })
        .cloned()
        .collect();
    let unmet = match condition.mode {
        PrereqMode::All => !node_ids.is_empty(),
        PrereqMode::Any => node_ids.len() == condition.node_ids.len(),
    };
    unmet.then_some(SkillCondition {
        mode: condition.mode,
        node_ids,
    })
}

// Tầng tăng dần từ các gốc. Kỹ năng không tới lượt là nằm trên vòng, chỉ có ở kho chép từ gói.
fn levels(
    nodes: &[String],
    conditions: &HashMap<String, SkillCondition>,
) -> Result<HashMap<String, usize>, AppError> {
    let mut waiting: HashMap<&str, usize> = HashMap::new();
    let mut unlocks: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut level: HashMap<&str, usize> = HashMap::new();
    let mut ready = vec![];
    for node in nodes {
        let requires = conditions.get(node).map_or(&[][..], |c| &c.node_ids);
        if requires.is_empty() {
            ready.push(node.as_str());
        }
        waiting.insert(node, requires.len());
        for id in requires {
            unlocks.entry(id).or_default().push(node);
        }
    }
    let mut done = HashMap::new();
    while let Some(node) = ready.pop() {
        let current = level.get(node).copied().unwrap_or(0);
        done.insert(node.to_owned(), current);
        for next in unlocks.get(node).into_iter().flatten() {
            let value = level.entry(next).or_default();
            *value = (*value).max(current + 1);
            if let Some(left) = waiting.get_mut(next) {
                *left -= 1;
                if *left == 0 {
                    ready.push(next);
                }
            }
        }
    }
    if done.len() != nodes.len() {
        return Err(AppError::new("db.integrity").with_detail("Skill prerequisite cycle"));
    }
    Ok(done)
}

impl Skills<'_, '_> {
    // ID hồ sơ đã gộp chỉ phân giải được qua Wiki, nên không đọc nửa vời khi Wiki tắt.
    fn readable(&self, scope: Uuid) -> Result<(), AppError> {
        let features = read_scope_features(self.tx, ScopeTarget::Story(StoryId(scope)))?;
        if !features.get("wiki.prof").is_some_and(|f| f.value) {
            return Err(AppError::new("contract.provider_off").with_detail("wiki.prof"));
        }
        Ok(())
    }
    pub(super) fn conditions(
        &self,
        tree: Uuid,
    ) -> Result<HashMap<String, SkillCondition>, AppError> {
        let mut conditions: HashMap<String, SkillCondition> = HashMap::new();
        let mut stmt = self.tx.prepare(
            "SELECT p.node_id,p.requires_node_id,p.mode='any' FROM rel_skill_prereqs p
             JOIN rel_skill_nodes n ON n.tree_id=p.tree_id AND n.node_id=p.requires_node_id
             WHERE p.tree_id=? ORDER BY n.sort,n.node_id",
        )?;
        for row in stmt.query_map([tree.as_bytes()], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, bool>(2)?))
        })? {
            let (node, requires, any): (String, String, bool) = row?;
            let mode = if any {
                PrereqMode::Any
            } else {
                PrereqMode::All
            };
            let group = conditions.entry(node).or_insert_with(|| SkillCondition {
                mode,
                node_ids: vec![],
            });
            if group.mode != mode {
                return Err(
                    AppError::new("db.integrity").with_detail("Mixed skill prerequisite modes")
                );
            }
            group.node_ids.push(requires);
        }
        Ok(conditions)
    }
    /// Mọi cây của Truyện theo tên, cả cây ở Lưu trữ. Đọc được khi tắt công tắc.
    pub fn list_skill_trees(&self, scope: Uuid) -> Result<Vec<SkillTreeSummary>, AppError> {
        Ok(self
            .tx
            .prepare(
                "SELECT t.tree_id,t.name,o.lifecycle='archived',(SELECT count(*) FROM
                 rel_skill_nodes n WHERE n.tree_id=t.tree_id) FROM rel_skill_trees t
                 JOIN objects o ON o.object_id=t.tree_id
                 WHERE t.scope_id=? AND o.presence='present' ORDER BY t.name,t.tree_id",
            )?
            .query_map([scope.as_bytes()], |r| {
                Ok(SkillTreeSummary {
                    tree_id: id(r, 0)?,
                    name: r.get(1)?,
                    archived: r.get(2)?,
                    skill_count: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?)
    }
    /// Đọc cả cây đang Lưu trữ. Tắt wiki.prof trả contract.provider_off,
    /// nhóm điều kiện trộn mode hoặc khép vòng trả db.integrity.
    pub fn skill_tree(&self, tree: Uuid) -> Result<SkillTree, AppError> {
        let row = self.tree(tree, false)?;
        self.readable(row.scope)?;
        let mut skills = self
            .tx
            .prepare(
                "SELECT node_id,name,profile_id,sort FROM rel_skill_nodes WHERE tree_id=?
                 ORDER BY sort,node_id",
            )?
            .query_map([tree.as_bytes()], |r| {
                Ok(Skill {
                    node_id: r.get(0)?,
                    name: r.get(1)?,
                    profile_id: r.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
                    sort: r.get(3)?,
                    level: 0,
                    prerequisites: None,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut conditions = self.conditions(tree)?;
        let ids: Vec<_> = skills.iter().map(|s| s.node_id.clone()).collect();
        let levels = levels(&ids, &conditions)?;
        for skill in &mut skills {
            skill.level = levels.get(&skill.node_id).copied().unwrap_or_default();
            skill.prerequisites = conditions.remove(&skill.node_id);
            if let Some(profile) = &mut skill.profile_id {
                *profile = self
                    .ranks
                    .wiki
                    .resolve(self.tx, ResolveRequest { id: *profile })?;
            }
        }
        Ok(SkillTree {
            tree_id: tree,
            name: row.name,
            archived: row.archived,
            skills,
        })
    }
    /// Trạng thái mọi kỹ năng của một người tới hết mốc tra, đọc lịch sử trong một lượt.
    /// Mốc không có vị trí trả notfound.object, cảnh khi Timeline tắt trả module.off.
    pub fn skills_at(
        &self,
        context: Uuid,
        tree: Uuid,
        learner: Uuid,
        unit: Bound,
    ) -> Result<SkillsAt, AppError> {
        let scope = self.ranks.scope(context)?;
        if self.tree(tree, false)?.scope != scope {
            return Err(missing());
        }
        self.readable(scope)?;
        let learner = self
            .ranks
            .wiki
            .resolve(self.tx, ResolveRequest { id: learner })?;
        let positions = self.ranks.positions(context, scope)?;
        let here = positions.chapter_of(&unit);
        let limit = positions.at(unit)?;
        let history = self.history(context, tree, learner, &positions)?;
        let conditions = self.conditions(tree)?;
        let skills = self
            .tx
            .prepare("SELECT node_id FROM rel_skill_nodes WHERE tree_id=? ORDER BY sort,node_id")?
            .query_map([tree.as_bytes()], |r| r.get::<_, String>(0))?
            .map(|node_id| {
                let node_id = node_id?;
                let entry = history.at(&node_id, limit, here);
                let (state, moment, chapter) = match entry {
                    None => (SkillState::NotLearned, limit, here),
                    // «Chưa biết» trong Chương này, không phải đã từng có rồi mất.
                    Some(entry) if entry.only_here && entry.lost => {
                        (SkillState::NotLearned, limit, here)
                    }
                    Some(entry) if entry.lost => (SkillState::Lost, limit, here),
                    Some(entry) if entry.only_here => (SkillState::Learned, limit, here),
                    Some(entry) => (SkillState::Learned, entry.limit(), None),
                };
                Ok(SkillAt {
                    missing: lacking(conditions.get(&node_id), &history, moment, chapter),
                    learn_id: entry.map(|e| e.learn_id),
                    state,
                    node_id,
                })
            })
            .collect::<Result<_, rusqlite::Error>>()?;
        Ok(SkillsAt {
            skills,
            uncertain: history.uncertain(),
        })
    }
    /// Ai đang biết từng kỹ năng tới hết mốc tra, bỏ hồ sơ lưu trữ hoặc đã gộp. Cùng luật, cùng lỗi
    /// với `skills_at`; đọc lịch sử của mọi người trong một câu.
    pub fn learners_at(
        &self,
        context: Uuid,
        tree: Uuid,
        unit: Bound,
    ) -> Result<LearnersAt, AppError> {
        let scope = self.ranks.scope(context)?;
        if self.tree(tree, false)?.scope != scope {
            return Err(missing());
        }
        self.readable(scope)?;
        let positions = self.ranks.positions(context, scope)?;
        let here = positions.chapter_of(&unit);
        let limit = positions.at(unit)?;
        let histories = self.histories(context, tree, None, &positions)?;
        let ids: Vec<_> = histories.keys().copied().collect();
        let mut people = vec![];
        // Cận lô của wiki.v1.profile_get.
        for batch in ids.chunks(500) {
            let request = ProfileGetRequest {
                ids: batch.to_vec(),
            };
            let cards = self.ranks.wiki.profile_get(self.tx, request)?.profiles;
            people.extend(cards.into_iter().filter(|card| {
                card.lifecycle == Lifecycle::Active && card.redirected_from.is_none()
            }));
        }
        people.sort_by_cached_key(|card| (fold_accents(&card.title), card.id));
        let people: Vec<_> = people
            .into_iter()
            .filter_map(|card| Some((histories.get(&card.id)?, card)))
            .collect();
        let skills = self
            .tx
            .prepare("SELECT node_id FROM rel_skill_nodes WHERE tree_id=? ORDER BY sort,node_id")?
            .query_map([tree.as_bytes()], |r| r.get::<_, String>(0))?
            .map(|node_id| {
                let node_id = node_id?;
                let knows = |history: &History| {
                    let entry = history.at(&node_id, limit, here);
                    entry.is_some_and(|entry| !entry.lost)
                };
                let learners = people
                    .iter()
                    .filter(|(history, _)| knows(history))
                    .map(|(_, card)| SkillLearner {
                        profile_id: card.id,
                        title: card.title.clone(),
                    })
                    .collect();
                Ok(SkillLearners { node_id, learners })
            })
            .collect::<Result<_, rusqlite::Error>>()?;
        Ok(LearnersAt {
            skills,
            uncertain: people.iter().any(|(history, _)| history.uncertain()),
        })
    }
}
