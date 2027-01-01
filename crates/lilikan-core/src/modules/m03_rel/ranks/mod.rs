//! M3 · Hệ cấp bậc lớn trong giao dịch của bên gọi.
use super::*;
use crate::{
    common::id::{ContextId, OpId, StoryId},
    contracts::{
        timeline::v1::{NarrativeUnit, NarrativeUnitsRequest, TimelineProvider},
        wiki::v1::{Lifecycle, ProfileGetRequest, ResolveRequest, WikiProvider},
    },
    foundation::{
        n1_vault::archive,
        n5_search::fold_accents,
        n6_framework::configuration::{ScopeTarget, read_scope_features},
    },
};
use rusqlite::{OptionalExtension, Row, Transaction};
use std::collections::{HashMap, HashSet};
pub(super) mod holdings;
pub(super) mod read;
mod uses;
pub use holdings::HoldingValue;
pub use read::*;
pub use uses::*;

/// Cổng M3 dùng cùng giao dịch với Wiki và Timeline. Bên gọi chuyển lỗi ra ngoài để hoàn tác.
pub struct Ranks<'a, 'db> {
    tx: &'a Transaction<'db>,
    pub(super) wiki: &'a dyn WikiProvider<Transaction<'db>>,
    timeline: &'a dyn TimelineProvider<Transaction<'db>>,
}
/// Bậc lớn có mã ổn định khi đổi tên hoặc đổi thứ tự.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankInput {
    pub rank_id: String,
    pub name: String,
}
/// Hệ và các bậc theo thứ tự tăng dần.
pub struct RankSystem {
    pub system_id: Uuid,
    pub name: String,
    pub applies_to: String,
    pub archived: bool,
    pub ranks: Vec<RankInput>,
}
/// Mã bậc chỉ có nghĩa trong một hệ.
pub struct RankRef {
    pub system_id: Uuid,
    pub rank_id: String,
}
/// Hai hệ khác nhau không có thứ tự chung.
#[derive(Debug, PartialEq, Eq)]
pub enum RankOrder {
    Less,
    Equal,
    Greater,
    CrossSystem,
}

pub(super) fn missing() -> AppError {
    AppError::new("notfound.object")
}
pub(super) fn conflict() -> AppError {
    AppError::new("conflict.state")
}
pub(super) fn invalid(field: &str) -> AppError {
    invalid_fields([(field, "invalid")])
}
pub(super) fn id(row: &Row, i: usize) -> rusqlite::Result<Uuid> {
    row.get(i).map(Uuid::from_bytes)
}
pub(super) fn required(value: &str, field: &str) -> Result<(), AppError> {
    if value.trim().is_empty() {
        return Err(invalid_fields([(field, "required")]));
    }
    Ok(())
}
impl<'a, 'db> Ranks<'a, 'db> {
    /// Dùng cổng đọc trong giao dịch hiện tại, không mở thêm kết nối.
    pub fn new(
        tx: &'a Transaction<'db>,
        wiki: &'a dyn WikiProvider<Transaction<'db>>,
        timeline: &'a dyn TimelineProvider<Transaction<'db>>,
    ) -> Self {
        Self { tx, wiki, timeline }
    }
    pub(super) fn enabled(&self, scope: Uuid, write: bool) -> Result<bool, AppError> {
        let features = read_scope_features(self.tx, ScopeTarget::Story(StoryId(scope)))?;
        let on = |key: &str| features.get(key).is_some_and(|v| v.value);
        if write {
            for key in ["wiki.prof", "wiki.stat"] {
                if !on(key) {
                    return Err(AppError::new("module.off").with_detail(key));
                }
            }
        }
        Ok(on("tl.lin"))
    }
    pub(super) fn scope(&self, context: Uuid) -> Result<Uuid, AppError> {
        let sql =
            "SELECT scope_id FROM contexts JOIN stories ON scope_id=story_id WHERE context_id=?";
        self.tx
            .query_row(sql, [context.as_bytes()], |r| id(r, 0))
            .optional()?
            .ok_or_else(missing)
    }
    fn system(&self, s: Uuid, write: bool) -> Result<(Uuid, String), AppError> {
        let sql =
            "SELECT scope_id,applies_to,lifecycle='archived' FROM rel_rank_systems JOIN objects ON
            object_id=system_id WHERE system_id=? AND presence='present'";
        let (scope, kind, archived) = self
            .tx
            .query_row(sql, [s.as_bytes()], |r| {
                Ok((id(r, 0)?, r.get(1)?, r.get::<_, bool>(2)?))
            })
            .optional()?
            .ok_or_else(missing)?;
        if write {
            self.enabled(scope, true)?;
            if archived {
                return Err(AppError::new("notfound.archived"));
            }
        }
        Ok((scope, kind))
    }
    /// Dùng op_id làm mã hệ để gửi lại không sinh hệ thứ hai.
    /// Đổi ý định với cùng mã trả conflict.state, thiếu tên hoặc loại trả input.invalid.
    pub fn create_rank_system(
        &self,
        op_id: OpId,
        scope: Uuid,
        name: &str,
        applies_to: &str,
        now: UtcMs,
    ) -> Result<Uuid, AppError> {
        self.enabled(scope, true)?;
        let s = op_id.0;
        if self
            .tx
            .prepare("SELECT 1 FROM objects WHERE object_id=?")?
            .exists([s.as_bytes()])?
        {
            let (owner, kind) = self.system(s, true).map_err(|e| {
                if e.code == "notfound.object" {
                    conflict()
                } else {
                    e
                }
            })?;
            return if owner == scope
                && kind == applies_to
                && self
                    .tx
                    .prepare("SELECT 1 FROM rel_rank_systems WHERE system_id=? AND name=?")?
                    .exists(params![s.as_bytes(), name])?
            {
                Ok(s)
            } else {
                Err(conflict())
            };
        }
        required(name, "name")?;
        required(applies_to, "applies_to")?;
        create_object(self.tx, s, "rel_rank_system", Some(scope), now)?;
        self.tx.execute(
            "INSERT INTO rel_rank_systems(system_id,scope_id,name,applies_to,created_utc_ms)
            VALUES(?,?,?,?,?)",
            params![s.as_bytes(), scope.as_bytes(), name, applies_to, now],
        )?;
        Ok(s)
    }
    /// Đổi tên hệ đang hoạt động. Tên trống trả input.invalid.
    pub fn rename_rank_system(&self, s: Uuid, name: &str) -> Result<(), AppError> {
        self.system(s, true)?;
        required(name, "name")?;
        self.tx.execute(
            "UPDATE rel_rank_systems SET name=? WHERE system_id=?",
            params![name, s.as_bytes()],
        )?;
        Ok(())
    }
    /// Đối tượng đang ở Lưu trữ hay không.
    pub(super) fn in_archive(&self, object: Uuid) -> Result<bool, AppError> {
        Ok(self
            .tx
            .prepare("SELECT 1 FROM objects WHERE object_id=? AND lifecycle='archived'")?
            .exists([object.as_bytes()])?)
    }
    /// Lưu trữ hoặc khôi phục qua N1, giữ nguyên lịch sử. Đã đúng trạng thái thì thành công.
    /// Hệ thiếu trả notfound.object.
    pub fn set_rank_system_archived(
        &self,
        s: Uuid,
        archived: bool,
        op_id: OpId,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let (scope, _) = self.system(s, false)?;
        self.enabled(scope, true)?;
        if self.in_archive(s)? == archived {
            return Ok(());
        }
        let req = archive::ArchiveOperation {
            op_id,
            root_object_id: s,
            reason: None,
            now,
        };
        if archived {
            archive::archive(self.tx, &req, &[])
        } else {
            archive::restore(self.tx, &req, |_, _| Ok(()))
        }
    }
    fn levels(&self, s: Uuid) -> Result<Vec<RankInput>, AppError> {
        let sql = "SELECT rank_id,name FROM rel_ranks WHERE system_id=? AND parent_rank_id IS NULL ORDER BY
            sort,rank_id";
        Ok(self
            .tx
            .prepare(sql)?
            .query_map([s.as_bytes()], |r| {
                Ok(RankInput {
                    rank_id: r.get(0)?,
                    name: r.get(1)?,
                })
            })?
            .collect::<Result<_, _>>()?)
    }
    /// Trả cả hệ lưu trữ để đọc được lịch sử khi tắt công tắc ghi.
    pub fn list_rank_systems(&self, scope: Uuid) -> Result<Vec<RankSystem>, AppError> {
        let sql = "SELECT system_id,name,applies_to,lifecycle='archived' FROM rel_rank_systems JOIN objects
            ON system_id=object_id WHERE scope_id=? AND presence='present' ORDER BY name,system_id";
        let mut systems = self
            .tx
            .prepare(sql)?
            .query_map([scope.as_bytes()], |r| {
                Ok(RankSystem {
                    system_id: id(r, 0)?,
                    name: r.get(1)?,
                    applies_to: r.get(2)?,
                    archived: r.get(3)?,
                    ranks: vec![],
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for system in &mut systems {
            system.ranks = self.levels(system.system_id)?
        }
        Ok(systems)
    }
    /// Thay danh sách theo thứ tự đầu vào. Không bỏ bậc còn người từng giữ (conflict.state).
    pub fn set_ranks(&self, s: Uuid, input: &[RankInput]) -> Result<(), AppError> {
        self.set_ranks_seen(s, input, None)
    }
    /// Như `set_ranks`. Kho đã bằng `input` là thành công; khác `seen` trả conflict.stale.
    pub fn set_ranks_seen(
        &self,
        s: Uuid,
        input: &[RankInput],
        seen: Option<&[RankInput]>,
    ) -> Result<(), AppError> {
        self.system(s, true)?;
        let existing = self.levels(s)?;
        if existing == input {
            return Ok(());
        }
        if seen.is_some_and(|seen| seen != existing) {
            return Err(AppError::new("conflict.stale"));
        }
        let mut keep = HashSet::new();
        let mut uuids = HashSet::new();
        for r in input {
            required(&r.name, "ranks")?;
            if !keep.insert(&r.rank_id) {
                return Err(invalid("ranks"));
            }
            // Giữ nguyên mã chữ đã lưu, chỉ cấp bậc mới bằng UUID của bên gọi.
            if let Ok(uuid) = Uuid::try_parse(&r.rank_id) {
                if !uuids.insert(uuid) {
                    return Err(invalid("ranks"));
                }
            } else if !existing.iter().any(|old| old.rank_id == r.rank_id) {
                return Err(invalid("ranks"));
            }
        }
        if !self.held_ranks(s, input)?.is_empty() {
            return Err(conflict());
        }
        let removed = existing.iter().filter(|r| !keep.contains(&r.rank_id));
        for r in removed {
            self.tx.execute(
                "DELETE FROM rel_ranks WHERE system_id=? AND rank_id=?",
                params![s.as_bytes(), r.rank_id],
            )?;
        }
        for (sort, r) in (0_i64..).zip(input) {
            self.tx.execute(
                "INSERT INTO rel_ranks(system_id,rank_id,name,sort) VALUES(?,?,?,?) ON
            CONFLICT(system_id,rank_id) DO UPDATE SET name=excluded.name,sort=excluded.sort",
                params![s.as_bytes(), r.rank_id, r.name, sort],
            )?;
        }
        Ok(())
    }
    fn sort(&self, s: Uuid, rank: &str) -> Result<i64, AppError> {
        self.tx
            .query_row(
                "SELECT sort FROM rel_ranks WHERE system_id=? AND rank_id=?",
                params![s.as_bytes(), rank],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(missing)
    }
    /// Kiểm cả hai bậc trước khi so. Thiếu bậc trả notfound.object.
    pub fn compare_ranks(&self, a: RankRef, b: RankRef) -> Result<RankOrder, AppError> {
        use std::cmp::Ordering;
        let x = self.sort(a.system_id, &a.rank_id)?;
        let y = self.sort(b.system_id, &b.rank_id)?;
        if a.system_id != b.system_id {
            return Ok(RankOrder::CrossSystem);
        }
        Ok(match x.cmp(&y) {
            Ordering::Less => RankOrder::Less,
            Ordering::Greater => RankOrder::Greater,
            Ordering::Equal => RankOrder::Equal,
        })
    }
}
