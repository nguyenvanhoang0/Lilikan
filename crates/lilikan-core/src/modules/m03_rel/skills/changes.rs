//! M3 · So với bản màn đang thấy, và lý do một lượt sửa cây bị từ chối.
use super::{super::ranks::ProfileUse, *};
use crate::modules::m03_rel::ranks::read::bound;
use std::collections::{BTreeSet, VecDeque};

/// Phần sửa được của một kỹ năng, không gồm điều kiện học.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillFields {
    pub name: String,
    pub profile_id: Option<Uuid>,
    pub sort: i64,
}
/// Những gì đang giữ chân một kỹ năng.
#[derive(Debug, PartialEq)]
pub struct SkillUses {
    /// Người từng có hàng ở kỹ năng này, ở mọi ngữ cảnh.
    pub learned: Vec<ProfileUse>,
    /// Kỹ năng đang lấy nó làm điều kiện, theo thứ tự trong cây.
    pub dependents: Vec<String>,
}

/// Nhóm điều kiện không kể thứ tự. Danh sách rỗng thì kiểu nhóm không còn nghĩa.
pub(super) fn edges<'s>(
    mode: PrereqMode,
    ids: impl Iterator<Item = &'s str>,
) -> BTreeSet<(String, bool)> {
    ids.map(|id| (id.to_owned(), mode == PrereqMode::Any))
        .collect()
}

impl Skills<'_, '_> {
    // Đọc cạnh thô, không đòi cùng mode, để ghi đè được nhóm đang trộn.
    pub(super) fn stored_edges(
        &self,
        tree: Uuid,
        node: &str,
    ) -> Result<BTreeSet<(String, bool)>, AppError> {
        Ok(self
            .tx
            .prepare(
                "SELECT requires_node_id,mode='any' FROM rel_skill_prereqs
                 WHERE tree_id=? AND node_id=?",
            )?
            .query_map(params![tree.as_bytes(), node], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?
            .collect::<Result<_, _>>()?)
    }
    /// Vòng ngắn nhất mà nhóm điều kiện `ids` sẽ khép: bắt đầu và kết thúc ở `node`, mỗi kỹ năng
    /// cần kỹ năng đứng ngay sau nó.
    pub fn prerequisite_cycle(
        &self,
        tree: Uuid,
        node: &str,
        ids: &[&str],
    ) -> Result<Option<Vec<String>>, AppError> {
        let mut requires: HashMap<String, Vec<String>> = HashMap::new();
        let mut stmt = self
            .tx
            .prepare("SELECT node_id,requires_node_id FROM rel_skill_prereqs WHERE tree_id=?")?;
        for row in stmt.query_map([tree.as_bytes()], |r| Ok((r.get(0)?, r.get(1)?)))? {
            let (from, to): (String, String) = row?;
            requires.entry(from).or_default().push(to);
        }
        // Kỹ năng đã tới và kỹ năng cần nó trên đường đi.
        let mut needed_by: HashMap<&str, &str> = HashMap::new();
        let mut queue: VecDeque<(&str, &str)> = ids.iter().map(|id| (*id, node)).collect();
        while let Some((next, by)) = queue.pop_front() {
            if next == node {
                let mut path = vec![node.to_owned()];
                let mut step = by;
                while step != node {
                    path.push(step.to_owned());
                    step = needed_by.get(step).copied().unwrap_or(node);
                }
                path.push(node.to_owned());
                path.reverse();
                return Ok(Some(path));
            }
            if needed_by.contains_key(next) {
                continue;
            }
            needed_by.insert(next, by);
            let more = requires.get(next).into_iter().flatten();
            queue.extend(more.map(|id| (id.as_str(), next)));
        }
        Ok(None)
    }
    /// Tên của mọi kỹ năng trong cây.
    pub fn skill_names(&self, tree: Uuid) -> Result<HashMap<String, String>, AppError> {
        Ok(self
            .tx
            .prepare("SELECT node_id,name FROM rel_skill_nodes WHERE tree_id=?")?
            .query_map([tree.as_bytes()], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?)
    }
    /// Người từng học và kỹ năng đang cần `node`. Cả hai rỗng thì bỏ được.
    pub fn skill_uses(&self, tree: Uuid, node: &str) -> Result<SkillUses, AppError> {
        let scope = self.tree(tree, false)?.scope;
        let key = params![tree.as_bytes(), node];
        let learned = self
            .tx
            .prepare(
                "SELECT context_id,learner_id,from_mode,from_chapter_id,from_scene_id,
                 from_world_min,only_here,lost FROM rel_skill_learned WHERE tree_id=? AND node_id=?",
            )?
            .query_map(key, |r| {
                Ok(ProfileUse {
                    context_id: id(r, 0)?,
                    profile_id: id(r, 1)?,
                    from: bound(r, 2)?,
                    chapter_id: None,
                    only_here: r.get(6)?,
                    lost: r.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let dependents = self
            .tx
            .prepare(
                "SELECT n.node_id FROM rel_skill_prereqs p
                 JOIN rel_skill_nodes n ON n.tree_id=p.tree_id AND n.node_id=p.node_id
                 WHERE p.tree_id=? AND p.requires_node_id=? ORDER BY n.sort,n.node_id",
            )?
            .query_map(key, |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(SkillUses {
            learned: self.ranks.first_uses(scope, learned)?,
            dependents,
        })
    }
    /// Hồ sơ đã gộp và hồ sơ hiện hành là một; ID lạ giữ nguyên để lượt ghi báo lỗi.
    pub(super) fn current(&self, profile: Option<Uuid>) -> Result<Option<Uuid>, AppError> {
        let Some(id) = profile else { return Ok(None) };
        match self.ranks.wiki.resolve(self.tx, ResolveRequest { id }) {
            Err(e) if e.code == "notfound.object" => Ok(Some(id)),
            found => found.map(Some),
        }
    }
    /// Như `upsert_skill`. Kho đã bằng `next` là thành công. Không có `seen` là thêm mới: mã đã
    /// dùng cho giá trị khác trả conflict.state. Có `seen` là sửa: kỹ năng đã bỏ trả
    /// notfound.object, khác `seen` trả conflict.stale.
    pub fn save_skill(
        &self,
        tree: Uuid,
        node: &str,
        next: &SkillFields,
        seen: Option<&SkillFields>,
    ) -> Result<(), AppError> {
        self.tree(tree, true)?;
        let stored = self
            .tx
            .query_row(
                "SELECT name,profile_id,sort FROM rel_skill_nodes WHERE tree_id=? AND node_id=?",
                params![tree.as_bytes(), node],
                |r| {
                    Ok(SkillFields {
                        name: r.get(0)?,
                        profile_id: r.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                        sort: r.get(2)?,
                    })
                },
            )
            .optional()?;
        let current = |fields: &SkillFields| {
            Ok::<_, AppError>(SkillFields {
                profile_id: self.current(fields.profile_id)?,
                ..fields.clone()
            })
        };
        match stored {
            None if seen.is_some() => return Err(missing().with_detail("node_id")),
            None => {}
            Some(stored) => {
                let stored = current(&stored)?;
                if stored == current(next)? {
                    return Ok(());
                }
                match seen {
                    None => return Err(conflict()),
                    Some(seen) if current(seen)? != stored => {
                        return Err(AppError::new("conflict.stale"));
                    }
                    Some(_) => {}
                }
            }
        }
        self.upsert_skill(tree, node, &next.name, next.profile_id, next.sort)
    }
}
