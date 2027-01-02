//! M3 · Cây kỹ năng và điều kiện học trong giao dịch của bên gọi.
use super::{
    ranks::{Ranks, conflict, holdings::Start, id, invalid, missing, required},
    *,
};
use crate::{
    common::id::{OpId, StoryId},
    contracts::{
        timeline::v1::TimelineProvider,
        wiki::v1::{ResolveRequest, WikiProvider},
    },
    foundation::{
        n1_vault::archive,
        n6_framework::configuration::{ScopeTarget, read_scope_features},
    },
};
use rusqlite::{OptionalExtension, Transaction};
use std::collections::HashMap;
mod changes;
mod learned;
mod read_model;
mod take_over;
pub use changes::{SkillFields, SkillUses};
pub(super) use learned::can_learn;
pub use learned::{LearnedRow, SkillRecord};
pub use read_model::*;
pub use take_over::SkillTakeOver;

/// Cổng cây kỹ năng, dùng chung cách xếp mốc với cấp bậc.
/// Bên gọi chuyển lỗi ra ngoài để hoàn tác.
pub struct Skills<'a, 'db> {
    ranks: Ranks<'a, 'db>,
    tx: &'a Transaction<'db>,
}
/// Cần đủ mọi kỹ năng, hay chỉ cần một.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrereqMode {
    All,
    Any,
}
impl PrereqMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Any => "any",
        }
    }
}
/// Nhóm điều kiện của một kỹ năng, hoặc phần còn thiếu của nhóm đó.
/// Mã xếp theo thứ tự trong cây.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillCondition {
    pub mode: PrereqMode,
    pub node_ids: Vec<String>,
}

struct TreeRow {
    scope: Uuid,
    name: String,
    archived: bool,
}

impl<'a, 'db> Skills<'a, 'db> {
    /// Dùng cổng đọc trong giao dịch hiện tại, không mở thêm kết nối.
    pub fn new(
        tx: &'a Transaction<'db>,
        wiki: &'a dyn WikiProvider<Transaction<'db>>,
        timeline: &'a dyn TimelineProvider<Transaction<'db>>,
    ) -> Self {
        Self {
            ranks: Ranks::new(tx, wiki, timeline),
            tx,
        }
    }
    fn tree(&self, tree: Uuid, write: bool) -> Result<TreeRow, AppError> {
        let row = self
            .tx
            .query_row(
                "SELECT scope_id,name,lifecycle='archived' FROM rel_skill_trees
                 JOIN objects ON object_id=tree_id WHERE tree_id=? AND presence='present'",
                [tree.as_bytes()],
                |r| {
                    Ok(TreeRow {
                        scope: id(r, 0)?,
                        name: r.get(1)?,
                        archived: r.get(2)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(missing)?;
        if write {
            self.ranks.enabled(row.scope, true)?;
            if row.archived {
                return Err(AppError::new("notfound.archived"));
            }
        }
        Ok(row)
    }
    fn has_node(&self, tree: Uuid, node: &str) -> Result<bool, AppError> {
        Ok(self
            .tx
            .prepare("SELECT 1 FROM rel_skill_nodes WHERE tree_id=? AND node_id=?")?
            .exists(params![tree.as_bytes(), node])?)
    }
    fn node(&self, tree: Uuid, node: &str) -> Result<(), AppError> {
        if !self.has_node(tree, node)? {
            return Err(missing().with_detail("node_id"));
        }
        Ok(())
    }
    /// Dùng op_id làm mã cây để gửi lại không sinh cây thứ hai.
    /// Đổi ý định với cùng mã trả conflict.state, thiếu tên trả input.invalid.
    pub fn create_skill_tree(
        &self,
        op_id: OpId,
        scope: Uuid,
        name: &str,
        now: UtcMs,
    ) -> Result<Uuid, AppError> {
        self.ranks.enabled(scope, true)?;
        let tree = op_id.0;
        if self
            .tx
            .prepare("SELECT 1 FROM objects WHERE object_id=?")?
            .exists([tree.as_bytes()])?
        {
            let old = self.tree(tree, true).map_err(|e| {
                if e.code == "notfound.object" {
                    conflict()
                } else {
                    e
                }
            })?;
            return if old.scope == scope && old.name == name {
                Ok(tree)
            } else {
                Err(conflict())
            };
        }
        required(name, "name")?;
        create_object(self.tx, tree, "rel_skill_tree", Some(scope), now)?;
        self.tx.execute(
            "INSERT INTO rel_skill_trees(tree_id,scope_id,name,created_utc_ms) VALUES(?,?,?,?)",
            params![tree.as_bytes(), scope.as_bytes(), name, now],
        )?;
        Ok(tree)
    }
    /// Đổi tên cây đang hoạt động. Tên trống trả input.invalid.
    pub fn rename_skill_tree(&self, tree: Uuid, name: &str) -> Result<(), AppError> {
        self.tree(tree, true)?;
        required(name, "name")?;
        self.tx.execute(
            "UPDATE rel_skill_trees SET name=? WHERE tree_id=?",
            params![name, tree.as_bytes()],
        )?;
        Ok(())
    }
    /// Lưu trữ hoặc khôi phục qua N1, giữ nguyên hàng đã học. Đã đúng trạng thái
    /// thì thành công. Cây thiếu trả notfound.object.
    pub fn set_skill_tree_archived(
        &self,
        tree: Uuid,
        archived: bool,
        op_id: OpId,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let row = self.tree(tree, false)?;
        self.ranks.enabled(row.scope, true)?;
        if row.archived == archived {
            return Ok(());
        }
        let req = archive::ArchiveOperation {
            op_id,
            root_object_id: tree,
            reason: None,
            now,
        };
        if archived {
            archive::archive(self.tx, &req, &[])
        } else {
            archive::restore(self.tx, &req, |_, _| Ok(()))
        }
    }
    /// Thêm kỹ năng bằng UUID của bên gọi, hoặc sửa kỹ năng đã có, kể cả mã chữ cũ.
    /// Không đổi cờ gốc nhánh và màu. Hồ sơ mới gắn phải đang dùng, cùng phạm vi hoặc của Thư viện;
    /// hồ sơ đang gắn sẵn thì giữ được cả khi đã vào Lưu trữ.
    pub fn upsert_skill(
        &self,
        tree: Uuid,
        node: &str,
        name: &str,
        profile: Option<Uuid>,
        sort: i64,
    ) -> Result<(), AppError> {
        let scope = self.tree(tree, true)?.scope;
        let stored = self
            .tx
            .query_row(
                "SELECT profile_id FROM rel_skill_nodes WHERE tree_id=? AND node_id=?",
                params![tree.as_bytes(), node],
                |r| Ok(r.get::<_, Option<[u8; 16]>>(0)?.map(Uuid::from_bytes)),
            )
            .optional()?;
        // Chỉ nhận dạng chuẩn để một UUID không thành hai mã chữ khác nhau.
        if stored.is_none() && !Uuid::try_parse(node).is_ok_and(|uuid| uuid.to_string() == node) {
            return Err(invalid("node_id"));
        }
        required(name, "name")?;
        let current = self.current(profile)?;
        let profile = match profile {
            Some(given) if current != self.current(stored.flatten())? => {
                Some(self.skill_profile(scope, given)?)
            }
            _ => current,
        };
        self.tx.execute(
            "INSERT INTO rel_skill_nodes(tree_id,node_id,name,profile_id,profile_kind,sort)
             VALUES(?,?,?,?,?,?) ON CONFLICT(tree_id,node_id) DO UPDATE SET name=excluded.name,
             profile_id=excluded.profile_id,profile_kind=excluded.profile_kind,sort=excluded.sort",
            params![
                tree.as_bytes(),
                node,
                name,
                profile.map(|p| *p.as_bytes()),
                profile.map(|_| "wiki_profile"),
                sort
            ],
        )?;
        Ok(())
    }
    fn skill_profile(&self, scope: Uuid, profile: Uuid) -> Result<Uuid, AppError> {
        let usable = |profile: Uuid| {
            let state = self
                .tx
                .query_row(
                    "SELECT lifecycle FROM objects JOIN scopes ON scope_id=owner_scope_id
                     WHERE object_id=? AND kind='wiki_profile' AND presence='present'
                     AND (scope_id=? OR scope_kind='library')",
                    params![profile.as_bytes(), scope.as_bytes()],
                    |r| r.get::<_, String>(0),
                )
                .optional()?;
            match state.as_deref() {
                Some("active") => Ok(()),
                Some("archived") => {
                    Err(AppError::new("notfound.archived").with_detail("profile_id"))
                }
                _ => Err(missing().with_detail("profile_id")),
            }
        };
        usable(profile)?;
        let current = self
            .ranks
            .wiki
            .resolve(self.tx, ResolveRequest { id: profile })?;
        usable(current)?;
        Ok(current)
    }
    /// Bỏ kỹ năng cùng điều kiện của chính nó. Còn hàng đã học ở bất kỳ nhánh nào,
    /// hoặc còn là điều kiện của kỹ năng khác, thì trả conflict.state.
    pub fn remove_skill(&self, tree: Uuid, node: &str) -> Result<(), AppError> {
        self.tree(tree, true)?;
        self.node(tree, node)?;
        let key = params![tree.as_bytes(), node];
        let uses = self.skill_uses(tree, node)?;
        if !uses.learned.is_empty() || !uses.dependents.is_empty() {
            return Err(conflict());
        }
        for sql in [
            "DELETE FROM rel_skill_prereqs WHERE tree_id=? AND node_id=?",
            "DELETE FROM rel_skill_nodes WHERE tree_id=? AND node_id=?",
        ] {
            self.tx.execute(sql, key)?;
        }
        Ok(())
    }
    /// Ghi đè cả nhóm điều kiện, danh sách rỗng là bỏ hết.
    /// Mã trùng hoặc lạ trả input.invalid (`ids`), khép vòng trả lý do `cycle`.
    pub fn set_prerequisites(
        &self,
        tree: Uuid,
        node: &str,
        mode: PrereqMode,
        ids: &[&str],
    ) -> Result<(), AppError> {
        self.set_prerequisites_seen(tree, node, mode, ids, None)
    }
    /// Như `set_prerequisites`, không xét thứ tự mã. Kho đã bằng giá trị gửi lên là thành công;
    /// khác `seen` trả conflict.stale, `seen` là `Some(None)` khi màn thấy chưa có điều kiện.
    pub fn set_prerequisites_seen(
        &self,
        tree: Uuid,
        node: &str,
        mode: PrereqMode,
        ids: &[&str],
        seen: Option<Option<&SkillCondition>>,
    ) -> Result<(), AppError> {
        self.tree(tree, true)?;
        self.node(tree, node)?;
        let wanted = changes::edges(mode, ids.iter().copied());
        if wanted.len() != ids.len() {
            return Err(invalid("ids"));
        }
        let stored = self.stored_edges(tree, node)?;
        if stored == wanted {
            return Ok(());
        }
        let seen = seen.map(|seen| match seen {
            Some(c) => changes::edges(c.mode, c.node_ids.iter().map(String::as_str)),
            None => Default::default(),
        });
        if seen.is_some_and(|seen| seen != stored) {
            return Err(AppError::new("conflict.stale"));
        }
        for id in ids {
            if !self.has_node(tree, id)? {
                return Err(invalid("ids"));
            }
        }
        if self.prerequisite_cycle(tree, node, ids)?.is_some() {
            return Err(invalid_fields([("ids", "cycle")]));
        }
        self.tx.execute(
            "DELETE FROM rel_skill_prereqs WHERE tree_id=? AND node_id=?",
            params![tree.as_bytes(), node],
        )?;
        for id in ids {
            self.tx.execute(
                "INSERT INTO rel_skill_prereqs(tree_id,node_id,requires_node_id,mode)
                 VALUES(?,?,?,?)",
                params![tree.as_bytes(), node, id, mode.as_str()],
            )?;
        }
        Ok(())
    }
}
