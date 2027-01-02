//! M3 · Hàng đã học và ghi mất theo mốc.
use super::{read_model::lacking, *};
use crate::modules::m03_rel::ranks::{
    holdings::constraint,
    read::{Positions, bound, in_effect, is_chapter, moment_order},
};
use rusqlite::params_from_iter;

/// Kết quả ghi. `missing` chỉ để báo, không chặn lượt ghi.
#[derive(Debug, PartialEq, Eq)]
pub struct SkillRecord {
    pub learn_id: Uuid,
    pub missing: Option<SkillCondition>,
}

/// Một hàng học hoặc mất, kể cả hàng «chỉ trong Chương này».
#[derive(Debug, PartialEq)]
pub struct LearnedRow {
    pub learn_id: Uuid,
    pub node_id: String,
    pub lost: bool,
    pub only_here: bool,
    pub from: Bound,
    /// Trống khi mốc không xếp được vào mạch kể, và khi chưa rõ mốc.
    pub position: Option<u64>,
}

pub(super) struct Entry {
    pub learn_id: Uuid,
    pub lost: bool,
    /// «Chỉ trong Chương này»: không thuộc chuỗi thường.
    pub only_here: bool,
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
#[derive(Default)]
pub(super) struct History(HashMap<String, Vec<Entry>>);
impl History {
    /// Hàng quyết định trạng thái. Có `chapter` thì hàng «chỉ trong Chương này» của đúng Chương đó
    /// thắng; `None` chỉ xét chuỗi thường.
    pub(super) fn at(&self, node: &str, limit: u64, chapter: Option<Uuid>) -> Option<&Entry> {
        let rows = self.0.get(node)?;
        rows.iter()
            .find(|e| e.only_here && is_chapter(&e.from, chapter))
            .or_else(|| {
                rows.iter()
                    .rfind(|e| !e.only_here && in_effect(&e.from, e.position, limit) == Some(true))
            })
    }
    pub(super) fn uncertain(&self) -> bool {
        self.0
            .values()
            .flatten()
            .any(|e| !e.only_here && in_effect(&e.from, e.position, 0).is_none())
    }
}

struct Stored {
    context: Uuid,
    tree: Uuid,
    node: String,
    learner: Uuid,
    from: Bound,
    lost: bool,
    only_here: bool,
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
        let mut found = self.histories(context, tree, Some(learner), positions)?;
        Ok(found.remove(&learner).unwrap_or_default())
    }
    /// Hàng của một người, hoặc của mọi người từng có hàng trong cây, đọc bằng một câu.
    pub(super) fn histories(
        &self,
        context: Uuid,
        tree: Uuid,
        learner: Option<Uuid>,
        positions: &Positions,
    ) -> Result<HashMap<Uuid, History>, AppError> {
        let mut found: HashMap<Uuid, History> = HashMap::new();
        let only = if learner.is_some() {
            " AND learner_id=?"
        } else {
            ""
        };
        let mut stmt = self.tx.prepare(&format!(
            "SELECT node_id,learn_id,lost,from_mode,from_chapter_id,from_scene_id,from_world_min,
                    only_here,learner_id
             FROM rel_skill_learned WHERE context_id=? AND tree_id=?{only}"
        ))?;
        for row in stmt.query_map(
            params_from_iter(
                [context, tree]
                    .into_iter()
                    .chain(learner)
                    .map(Uuid::into_bytes),
            ),
            |r| {
                let from = bound(r, 3)?;
                Ok((
                    id(r, 8)?,
                    r.get::<_, String>(0)?,
                    Entry {
                        learn_id: id(r, 1)?,
                        lost: r.get(2)?,
                        only_here: r.get(7)?,
                        position: positions.index(&from),
                        from,
                    },
                ))
            },
        )? {
            let (learner, node, entry) = row?;
            let history = found.entry(learner).or_default();
            history.0.entry(node).or_default().push(entry);
        }
        for rows in found
            .values_mut()
            .flat_map(|history| history.0.values_mut())
        {
            rows.sort_by_key(|e| (moment_order(&e.from, e.position), e.learn_id));
        }
        Ok(found)
    }
    /// Mọi hàng của một người trong một cây theo thứ tự kể, đọc bằng một câu.
    /// Cây hoặc nhánh của Truyện khác trả notfound.object.
    pub fn skill_history(
        &self,
        context: Uuid,
        tree: Uuid,
        learner: Uuid,
    ) -> Result<Vec<LearnedRow>, AppError> {
        let scope = self.ranks.scope(context)?;
        if self.tree(tree, false)?.scope != scope {
            return Err(missing());
        }
        let learner = self
            .ranks
            .wiki
            .resolve(self.tx, ResolveRequest { id: learner })?;
        let positions = self.ranks.positions(context, scope)?;
        let history = self.history(context, tree, learner, &positions)?;
        let mut rows: Vec<_> = history
            .0
            .into_iter()
            .flat_map(|(node, entries)| {
                entries.into_iter().map(move |e| LearnedRow {
                    learn_id: e.learn_id,
                    node_id: node.clone(),
                    lost: e.lost,
                    only_here: e.only_here,
                    from: e.from,
                    position: e.position,
                })
            })
            .collect();
        rows.sort_by_key(|r| (moment_order(&r.from, r.position), r.only_here, r.learn_id));
        Ok(rows)
    }
    fn stored(&self, learn_id: Uuid) -> Result<Option<Stored>, AppError> {
        Ok(self
            .tx
            .query_row(
                "SELECT context_id,tree_id,node_id,learner_id,lost,
                        from_mode,from_chapter_id,from_scene_id,from_world_min,only_here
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
                        only_here: r.get(9)?,
                    })
                },
            )
            .optional()?)
    }
    /// Ghi học, hoặc ghi mất khi `lost`. Gửi lại cùng ý định trả ID cũ và tính lại `missing`.
    /// Trùng mốc trả conflict.state. Ghi mất khi ngay trước mốc không có kỹ năng trả
    /// input.invalid (`lost`, `not_learned`).
    /// `only_here` là «Chỉ trong Chương này»: mốc phải là Chương, `lost` nghĩa là chưa biết ở đó
    /// và không đòi đang có kỹ năng.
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
        only_here: bool,
    ) -> Result<SkillRecord, AppError> {
        let learn_id = op_id.0;
        let old = self.stored(learn_id)?;
        if let Some(old) = &old
            && (
                old.context,
                old.tree,
                old.node.as_str(),
                old.lost,
                old.only_here,
            ) != (context, tree, node, lost, only_here)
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
            let chapter = positions.chapter_of(&from).filter(|_| only_here);
            let position = positions.index(&from);
            return self.recorded(learn_id, tree, node, lost, &history, position, chapter);
        }
        self.node(tree, node)?;
        let learner = self.ranks.holder(scope, learner, &LEARNERS, "learner_id")?;
        let start = self
            .ranks
            .start_of(scope, context, from.clone(), only_here)?;
        let positions = self.ranks.positions(context, scope)?;
        let position = positions.index(&from);
        let chapter = positions.chapter_of(&from).filter(|_| only_here);
        // Trùng mốc của hàng có cờ do chỉ mục duy nhất chặn.
        if lost && !only_here {
            let history = self.history(context, tree, learner, &positions)?;
            self.can_lose(&history, node, &from, position)?;
        }
        self.insert(
            learn_id, context, tree, node, learner, &start, lost, only_here,
        )?;
        let history = self.history(context, tree, learner, &positions)?;
        self.recorded(learn_id, tree, node, lost, &history, position, chapter)
    }
    // Chỉ xét chuỗi thường. Mốc không xếp được thì không chứng minh được là đang có kỹ năng, nên cũng từ chối.
    fn can_lose(
        &self,
        history: &History,
        node: &str,
        from: &Bound,
        position: Option<u64>,
    ) -> Result<(), AppError> {
        let rows = history.0.get(node).map_or(&[][..], Vec::as_slice);
        let mut chain = rows.iter().filter(|e| !e.only_here);
        if !matches!(from, Bound::Unknown) && chain.clone().any(|e| e.from == *from) {
            return Err(conflict());
        }
        let moment = moment_order(from, position);
        let before = chain.rfind(|e| moment_order(&e.from, e.position) < moment);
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
        only_here: bool,
    ) -> Result<(), AppError> {
        self.tx
            .execute(
                "INSERT INTO rel_skill_learned(learn_id,context_id,tree_id,node_id,learner_id,
                 learner_kind,from_mode,from_chapter_id,from_scene_id,lost,only_here)
                 VALUES(?,?,?,?,?,'wiki_profile',?,?,?,?,?)",
                params![
                    learn_id.as_bytes(),
                    context.as_bytes(),
                    tree.as_bytes(),
                    node,
                    learner.as_bytes(),
                    start.mode,
                    start.chapter,
                    start.scene,
                    lost,
                    only_here
                ],
            )
            .map_err(constraint)?;
        Ok(())
    }
    // `chapter` là Chương của hàng có cờ: điều kiện của nó xét cả các hàng có cờ cùng Chương.
    // Mốc chưa có vị trí tính như unknown: chỉ điều kiện học ở unknown là chắc chắn có trước.
    #[allow(clippy::too_many_arguments)]
    fn recorded(
        &self,
        learn_id: Uuid,
        tree: Uuid,
        node: &str,
        lost: bool,
        history: &History,
        position: Option<u64>,
        chapter: Option<Uuid>,
    ) -> Result<SkillRecord, AppError> {
        let missing = if lost {
            None
        } else {
            lacking(
                self.conditions(tree)?.get(node),
                history,
                position.unwrap_or(0),
                chapter,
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
