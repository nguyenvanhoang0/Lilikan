//! M3 · Hàng đã học và ghi mất theo mốc.
use super::{read_model::lacking, *};
use crate::modules::m03_rel::ranks::{
    holdings::constraint,
    read::{Positions, bound, in_effect, moment_order},
};

/// Kết quả ghi. `missing` chỉ để báo, không chặn lượt ghi.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillRecord {
    pub learn_id: Uuid,
    pub missing: Option<SkillCondition>,
}

pub(super) struct Entry {
    pub learn_id: Uuid,
    pub lost: bool,
    from: Bound,
    position: Option<u64>,
}
impl Entry {
    /// Giới hạn đọc tại chính mốc này. Unknown đứng trước đơn vị 1, nên bằng 0.
    pub(super) fn limit(&self) -> u64 {
        self.position.unwrap_or(0)
    }
}

/// Hàng của một người trong một cây, mỗi kỹ năng xếp theo thứ tự kể.
pub(super) struct History(HashMap<String, Vec<Entry>>);
impl History {
    pub(super) fn at(&self, node: &str, limit: u64) -> Option<&Entry> {
        self.0
            .get(node)?
            .iter()
            .rfind(|e| in_effect(&e.from, e.position, limit) == Some(true))
    }
    pub(super) fn uncertain(&self) -> bool {
        self.0
            .values()
            .flatten()
            .any(|e| in_effect(&e.from, e.position, 0).is_none())
    }
}

struct Stored {
    context: Uuid,
    tree: Uuid,
    node: String,
    learner: Uuid,
    from: Bound,
    lost: bool,
}

const LEARNERS: [&str; 2] = ["character", "creature"];
/// Nhãn được học kỹ năng, dùng cả khi gộp hồ sơ. Tổ chức không học (đặc tả 30/11 §4.3).
pub(in super::super) fn can_learn(types: &[String]) -> bool {
    types.iter().any(|t| LEARNERS.contains(&t.as_str()))
}

impl Skills<'_, '_> {
    pub(super) fn history(
        &self,
        context: Uuid,
        tree: Uuid,
        learner: Uuid,
        positions: &Positions,
    ) -> Result<History, AppError> {
        let mut nodes: HashMap<String, Vec<Entry>> = HashMap::new();
        let mut stmt = self.tx.prepare(
            "SELECT node_id,learn_id,lost,from_mode,from_chapter_id,from_scene_id,from_world_min
             FROM rel_skill_learned WHERE learner_id=? AND context_id=? AND tree_id=?",
        )?;
        for row in stmt.query_map(
            params![learner.as_bytes(), context.as_bytes(), tree.as_bytes()],
            |r| {
                let from = bound(r, 3)?;
                Ok((
                    r.get::<_, String>(0)?,
                    Entry {
                        learn_id: id(r, 1)?,
                        lost: r.get(2)?,
                        position: positions.index(&from),
                        from,
                    },
                ))
            },
        )? {
            let (node, entry) = row?;
            nodes.entry(node).or_default().push(entry);
        }
        for rows in nodes.values_mut() {
            rows.sort_by_key(|e| (moment_order(&e.from, e.position), e.learn_id));
        }
        Ok(History(nodes))
    }
    fn stored(&self, learn_id: Uuid) -> Result<Option<Stored>, AppError> {
        Ok(self
            .tx
            .query_row(
                "SELECT context_id,tree_id,node_id,learner_id,lost,
                        from_mode,from_chapter_id,from_scene_id,from_world_min
                 FROM rel_skill_learned WHERE learn_id=?",
                [learn_id.as_bytes()],
                |r| {
                    Ok(Stored {
                        context: id(r, 0)?,
                        tree: id(r, 1)?,
                        node: r.get(2)?,
                        learner: id(r, 3)?,
                        lost: r.get(4)?,
                        from: bound(r, 5)?,
                    })
                },
            )
            .optional()?)
    }
    /// Ghi học, hoặc ghi mất khi `lost`. Gửi lại cùng ý định trả ID cũ và tính lại `missing`.
    /// Trùng mốc trả conflict.state. Ghi mất khi ngay trước mốc không có kỹ năng trả
    /// input.invalid (`lost`, `not_learned`).
    #[allow(clippy::too_many_arguments)]
    pub fn record_skill(
        &self,
        op_id: OpId,
        context: Uuid,
        tree: Uuid,
        node: &str,
        learner: Uuid,
        from: Bound,
        lost: bool,
    ) -> Result<SkillRecord, AppError> {
        let learn_id = op_id.0;
        let old = self.stored(learn_id)?;
        if let Some(old) = &old
            && (old.context, old.tree, old.node.as_str(), old.lost) != (context, tree, node, lost)
        {
            return Err(conflict());
        }
        let scope = self.tree(tree, true)?.scope;
        if self.ranks.scope(context)? != scope {
            return Err(missing());
        }
        // MHT-06: so ý định đã lưu trước khi kiểm loại hồ sơ của một lượt ghi mới.
        if let Some(old) = old {
            self.ranks
                .same_profile(scope, learner, old.learner, "learner_id")?;
            if old.from != from {
                return Err(conflict());
            }
            let positions = self.ranks.positions(context, scope)?;
            let history = self.history(context, tree, old.learner, &positions)?;
            return self.recorded(learn_id, tree, node, lost, &history, positions.index(&from));
        }
        self.node(tree, node)?;
        let learner = self.ranks.holder(scope, learner, &LEARNERS, "learner_id")?;
        let start = self.ranks.start(scope, context, from.clone())?;
        let positions = self.ranks.positions(context, scope)?;
        let position = positions.index(&from);
        if lost {
            let history = self.history(context, tree, learner, &positions)?;
            self.can_lose(&history, node, &from, position)?;
        }
        self.insert(learn_id, context, tree, node, learner, &start, lost)?;
        let history = self.history(context, tree, learner, &positions)?;
        self.recorded(learn_id, tree, node, lost, &history, position)
    }
    // Mốc không xếp được thì không chứng minh được là đang có kỹ năng, nên cũng từ chối.
    fn can_lose(
        &self,
        history: &History,
        node: &str,
        from: &Bound,
        position: Option<u64>,
    ) -> Result<(), AppError> {
        let rows = history.0.get(node).map_or(&[][..], Vec::as_slice);
        if !matches!(from, Bound::Unknown) && rows.iter().any(|e| e.from == *from) {
            return Err(conflict());
        }
        let moment = moment_order(from, position);
        let before = rows
            .iter()
            .rfind(|e| moment_order(&e.from, e.position) < moment);
        if position.is_none() || before.is_none_or(|e| e.lost) {
            return Err(invalid_fields([("lost", "not_learned")]));
        }
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn insert(
        &self,
        learn_id: Uuid,
        context: Uuid,
        tree: Uuid,
        node: &str,
        learner: Uuid,
        start: &Start,
        lost: bool,
    ) -> Result<(), AppError> {
        self.tx
            .execute(
                "INSERT INTO rel_skill_learned(learn_id,context_id,tree_id,node_id,learner_id,
                 learner_kind,from_mode,from_chapter_id,from_scene_id,lost)
                 VALUES(?,?,?,?,?,'wiki_profile',?,?,?,?)",
                params![
                    learn_id.as_bytes(),
                    context.as_bytes(),
                    tree.as_bytes(),
                    node,
                    learner.as_bytes(),
                    start.mode,
                    start.chapter,
                    start.scene,
                    lost
                ],
            )
            .map_err(constraint)?;
        Ok(())
    }
    // Mốc chưa có vị trí tính như unknown: chỉ điều kiện học ở unknown là chắc chắn có trước.
    fn recorded(
        &self,
        learn_id: Uuid,
        tree: Uuid,
        node: &str,
        lost: bool,
        history: &History,
        position: Option<u64>,
    ) -> Result<SkillRecord, AppError> {
        let missing = if lost {
            None
        } else {
            lacking(
                self.conditions(tree)?.get(node),
                history,
                position.unwrap_or(0),
            )
        };
        Ok(SkillRecord { learn_id, missing })
    }
    /// Xóa một hàng, hàng mất phía sau vẫn đọc ra đã mất. Cây lưu trữ trả notfound.archived.
    pub fn delete_skill_record(&self, learn_id: Uuid) -> Result<(), AppError> {
        let old = self.stored(learn_id)?.ok_or_else(missing)?;
        self.tree(old.tree, true)?;
        self.tx.execute(
            "DELETE FROM rel_skill_learned WHERE learn_id=?",
            [learn_id.as_bytes()],
        )?;
        Ok(())
    }
}
